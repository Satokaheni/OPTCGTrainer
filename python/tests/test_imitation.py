import copy
import json
import math

import torch

from optcg_ai.cards import load_deck
from optcg_ai.imitation import HumanGameRecord, HumanGameStore, imitation_examples, imitation_update
from optcg_ai.model import PolicyValueNet
from tests.conftest import REPO
from tests.test_encode import DB, FIXTURES

DECKS = {name: load_deck(REPO / "decks" / f"{name}.txt") for name in ("rocks", "buggy_user")}


def record_from_fixtures(human_seat: int = 1) -> HumanGameRecord:
    """A game record built from the decision fixtures where Buggy sits in seat 1 (Zach's deck there)."""
    moves = []
    for path in FIXTURES:
        fx = json.loads(path.read_text())
        if fx["decks"] != {"0": "rocks", "1": "buggy_user"}:
            continue
        actor = fx["state"]["actor"]
        kinds = [a["kind"] for a in fx["actions"]]
        chosen = kinds.index("end_turn") if "end_turn" in kinds else 0  # a consistent style, like a person's
        moves.append({"by": "human" if actor == human_seat else "ai", "step": len(moves), "actor": actor,
                      "state": fx["state"], "log": [], "actions": fx["actions"], "chosen": chosen})
    return HumanGameRecord(game=7, human_seat=human_seat, first=0, decks={0: "rocks", 1: "buggy_user"},
                           winner=1, reason="win", moves=moves)


def scramble_seat_hidden(rec: HumanGameRecord, seat: int) -> HumanGameRecord:
    """The same game with `seat`'s hand, deck and face-down life replaced by other card ids."""
    other = copy.deepcopy(rec)
    for m in other.moves:
        p = m["state"]["players"][seat]
        for zone in ("hand", "deck"):
            for c in p[zone]:
                c["id"] = "OP01-001"
        for c in p["life"]:
            if not c["face_up"]:
                c["id"] = "OP01-001"
    return other


def encodings_equal(a, b) -> bool:
    return len(a) == len(b) and all(
        la == lb and all(torch.equal(getattr(ea, f), getattr(eb, f)) for f in ea.__dataclass_fields__)
        for (ea, la), (eb, lb) in zip(a, b))


def test_store_round_trips(tmp_path):
    rec = record_from_fixtures()
    for m in rec.moves:
        m["state"]["power_on_owners_turn"] = True  # saved by the fixed bridge, so loading changes nothing
    HumanGameStore(tmp_path).save(rec)
    assert HumanGameStore(tmp_path).load_all() == [rec]


def _card(uid, cid, power, don=0, silenced=False):
    return {"uid": uid, "id": cid, "power": power, "cost": 0, "rested": False, "face_up": True, "don": don,
            "sick": False, "silenced": silenced}


def _old_game():
    """Buggy's turn (seat 1), saved before the power fix: every power as on the other player's turn."""
    state = {"turn": 5, "turn_player": 1, "players": [
        {"leader": _card(1, "OP17-039", 5000, don=1), "characters": [_card(2, "OP17-045", 5000)]},
        {"leader": _card(-1, "OP09-042", 5000, don=2),
         "characters": [_card(-2, "ST25-002", 1000, don=1), _card(-3, "OP09-048", 6000)]}]}
    return {"game": 1, "human_seat": 1, "first": 0, "decks": {"0": "rocks", "1": "buggy_user"}, "winner": 1,
            "reason": "win", "moves": [{"by": "human", "step": 0, "actor": 1, "state": state, "log": [], "actions": [],
                                        "chosen": 0}]}


def test_games_saved_before_the_power_fix_are_corrected_when_loaded(tmp_path):
    """Until 2026-11-08 the bridge left attached DON out of every card's power. Loading adds it for the turn player's
    cards, the only ones it counts for; turn effects were already right (Cabaji showed 1000 on his own turn and
    6000 on the other, in his saved games and in the sim's fixtures alike)."""
    (tmp_path / "1.json").write_text(json.dumps(_old_game()))
    (rec,) = HumanGameStore(tmp_path).load_all()
    state = rec.moves[0]["state"]
    rocks, buggy = state["players"]
    assert buggy["leader"]["power"] == 7000
    assert [c["power"] for c in buggy["characters"]] == [2000, 6000]  # Cabaji 1000 + his DON; Mihawk as he was
    assert rocks["leader"]["power"] == 5000 and rocks["characters"][0]["power"] == 5000
    assert state["power_on_owners_turn"] is True


def test_games_saved_after_the_power_fix_load_as_saved(tmp_path):
    raw = _old_game()
    raw["moves"][0]["state"]["power_on_owners_turn"] = True
    (tmp_path / "1.json").write_text(json.dumps(raw))
    (rec,) = HumanGameStore(tmp_path).load_all()
    assert rec.moves[0]["state"] == raw["moves"][0]["state"]


def test_examples_cover_only_human_moves_and_use_his_view():
    rec = record_from_fixtures(human_seat=1)
    ex = imitation_examples([rec], DB, DECKS)
    assert len(ex) == sum(m["by"] == "human" for m in rec.moves) > 0
    assert all(0 <= label < enc.act_kind.shape[0] for enc, label in ex)
    # Rocks's hidden cards never reach the encoding: scrambling them changes nothing Zach's examples contain.
    assert encodings_equal(ex, imitation_examples([scramble_seat_hidden(rec, seat=0)], DB, DECKS))
    # ...while his own hand does (the scramble is a real change).
    assert not encodings_equal(ex, imitation_examples([scramble_seat_hidden(rec, seat=1)], DB, DECKS))


def test_his_don_drags_become_examples_of_their_own():
    """Two DON dragged onto his leader at once: the bridge recorded nothing for them, the log line brings back one
    attach example per DON."""
    rec = record_from_fixtures(human_seat=0)  # the fixtures with a leader that can attack (DON on it is offered)
    i = next(i for i, m in enumerate(rec.moves) if m["by"] == "human" and m["state"]["phase"] == "PlayerTurn_Action"
             and m["state"]["turn_player"] == 0
             and {"kind": "attack", "card": m["state"]["players"][0]["leader"]["uid"]} in m["actions"])
    dragged = copy.deepcopy(rec)
    leader = dragged.moves[i]["state"]["players"][0]["leader"]
    leader["don"] += 2
    leader["power"] += 2000
    dragged.moves[i]["log"] = [f'[You] Attach 2 Don to Buggy [<mark><link="{leader["id"]}">{leader["id"]}</link>'
                               f'</mark>] ({leader["don"]} Total)']
    assert len(imitation_examples([dragged], DB, DECKS)) == len(imitation_examples([rec], DB, DECKS)) + 2


def test_imitation_update_learns_his_choices():
    torch.manual_seed(0)
    net = PolicyValueNet(DB.size, d=32, layers=1, heads=2)
    ex = imitation_examples([record_from_fixtures()], DB, DECKS)
    stats = imitation_update(net, torch.optim.Adam(net.parameters(), lr=1e-3), ex, steps=300, batch=32, device="cpu")
    assert stats["acc"] >= 0.9 and math.isfinite(stats["loss_bc"])


def test_imitation_update_with_no_examples_does_nothing():
    net = PolicyValueNet(DB.size, d=32, layers=1, heads=2)
    before = [p.clone() for p in net.parameters()]
    stats = imitation_update(net, torch.optim.Adam(net.parameters(), lr=1e-3), [], steps=10, batch=32, device="cpu")
    assert stats == {"loss_bc": 0.0, "acc": 0.0}
    assert all(torch.equal(a, b) for a, b in zip(before, net.parameters()))


def test_imitation_steps_cover_his_decisions_a_few_times():
    """Copying him is a nudge on top of self-play: each decision is seen about `epochs` times, however few there
    are (200 steps of 256 on one game's 37 decisions was ~1400 passes, and wiped out Buggy's self-play play)."""
    from optcg_ai.imitation import imitation_steps
    assert imitation_steps(n=37, batch=64, epochs=4) == 3
    assert imitation_steps(n=220, batch=64, epochs=4) == 14
    assert imitation_steps(n=0, batch=64, epochs=4) == 0


# --- Rocks's side of his games, reused by PPO for the 10 updates after the session that played them ---------------
import asyncio  # noqa: E402
from types import SimpleNamespace  # noqa: E402

from optcg_ai.agents import NetAgent  # noqa: E402
from optcg_ai.encode import collate  # noqa: E402
from optcg_ai.imitation import human_trajectories  # noqa: E402
from optcg_ai.play import HumanSessionPolicy  # noqa: E402
from optcg_ai.protocol import Decision, GameEnd, HumanMove  # noqa: E402
from optcg_ai.selfplay import AgentRegistry, SelfPlayPolicy  # noqa: E402
from optcg_ai.server import Matchup  # noqa: E402

FIXTURE_GAMES_V1 = REPO / "python" / "tests" / "fixtures" / "human_games_v1"


def record_with_ai_probs(ai_update: int) -> HumanGameRecord:
    rec = record_from_fixtures(human_seat=1)
    for m in rec.moves:
        if m["by"] == "ai":
            m["logp"], m["value"] = -0.5, 0.0
    rec.ai_update = ai_update
    return rec


def test_his_games_train_rocks_for_ten_updates_then_retire():
    rec = record_with_ai_probs(ai_update=5)
    assert [bool(human_trajectories([rec], DB, DECKS, u, 10)) for u in (4, 5, 14, 15)] == [False, True, True, False]
    (traj,) = human_trajectories([rec], DB, DECKS, 5, 10)
    assert traj.player == "rocks" and traj.reward == -1.0  # he (seat 1) won this one
    assert len(traj.steps) == sum(m["by"] == "ai" for m in rec.moves)


def test_old_records_without_rocks_probabilities_are_skipped():
    recs = HumanGameStore(FIXTURE_GAMES_V1).load_all()
    assert len(recs) == 6 and all(r.ai_update is None for r in recs)
    assert human_trajectories(recs, DB, DECKS, 0, 10) == []


def test_reencoded_rocks_decisions_match_what_rocks_saw():
    """Replay one of his v1 games through the live play policy (a fixed seeded Rocks net, no sim), keep the record it
    builds, then rebuild Rocks's trajectory from that record: each saved log-prob is what the same net gives the
    re-encoded decision."""
    from optcg_ai.cardtext import load_text_table
    from optcg_ai.model import text_net
    old = HumanGameStore(FIXTURE_GAMES_V1).load_all()[0]
    torch.manual_seed(0)
    net = text_net(DB, load_text_table(DB), d=16, layers=1, heads=2).eval()  # reads text and battle marks too
    captured = []
    session = SimpleNamespace(update=7, ai_update=7, ai_checkpoint=None, after_game=lambda record, rocks=None: captured.append(record),
                              on_broken=lambda game, reason: None)
    inner = SelfPlayPolicy(DECKS, DB, AgentRegistry({"rocks": NetAgent(net, "cpu")}, frozen_loader=None))
    policy = HumanSessionPolicy(session, inner)
    ai_seat = 1 - old.human_seat

    async def replay():
        m = Matchup(game=old.game, deck_a=old.decks[0], deck_b=old.decks[1],
                    agents=tuple("rocks" if s == ai_seat else "human" for s in (0, 1)), mode="human",
                    human_seat=old.human_seat, first=old.first)
        policy.begin_game(0, m)
        for mv in sorted(old.moves, key=lambda x: x["step"]):
            if mv["by"] == "ai":
                await policy.act(0, Decision(game=old.game, step=mv["step"], actor=mv["actor"], state=mv["state"],
                                             log=mv["log"], actions=mv["actions"], last_noop=False))
            else:
                policy.observe_human(0, HumanMove(game=old.game, step=mv["step"], actor=mv["actor"], state=mv["state"],
                                                  log=mv["log"], actions=mv["actions"], chosen=mv["chosen"]))
        policy.end_game(0, GameEnd(game=old.game, winner=old.winner, turns=0, reason="win", decisions=0, forced=0,
                                   noops=0))

    asyncio.run(replay())
    (rec,) = captured
    assert rec.ai_update == 7 and all({"logp", "value"} <= m.keys() for m in rec.moves if m["by"] == "ai")
    (traj,) = human_trajectories([rec], DB, DECKS, 7, 10)
    with torch.no_grad():
        recomputed = [torch.log_softmax(net(collate([s.enc]))[0][0], 0)[s.action].item() for s in traj.steps]
    assert len(traj.steps) == sum(m["by"] == "ai" for m in rec.moves)
    assert max(abs(r - s.logp) for r, s in zip(recomputed, traj.steps)) < 1e-5


def test_his_games_against_a_discarded_rocks_are_not_reused():
    """After a restore, games played against the Rocks that was thrown away carry its lineage, not the current one."""
    rec = record_with_ai_probs(ai_update=5)
    rec.ai_lineage = "before-restore"
    assert human_trajectories([rec], DB, DECKS, 5, 10, lineage="after-restore") == []
    assert len(human_trajectories([rec], DB, DECKS, 5, 10, lineage="before-restore")) == 1


def test_saved_games_are_read_once_until_they_change(tmp_path, monkeypatch):
    """The trainer reads his saved games every update; each file is parsed again only when it changes."""
    import optcg_ai.imitation as imitation_mod
    parsed = []
    real = imitation_mod.HumanGameRecord.from_json
    monkeypatch.setattr(imitation_mod.HumanGameRecord, "from_json", staticmethod(lambda raw: parsed.append(1) or real(raw)))
    store = HumanGameStore(tmp_path)
    rec = record_from_fixtures()
    store.save(rec)
    store.load_all()
    store.load_all()
    assert len(parsed) == 1
    rec.reason = "concede"
    store.save(rec)
    assert store.load_all()[0].reason == "concede" and len(parsed) == 2


# --- look-ahead games: Rocks's moves never reach PPO, his still train Buggy ------------------------------------------
def make_record(lookahead: bool = False, ai_update: int = 600) -> HumanGameRecord:
    rec = record_with_ai_probs(ai_update=ai_update)
    rec.lookahead = lookahead
    return rec


def test_rocks_moves_from_lookahead_games_never_reach_ppo():
    rec = make_record(lookahead=True, ai_update=600)
    assert human_trajectories([rec], DB, DECKS, current_update=600, window=10) == []
    assert len(human_trajectories([make_record(lookahead=False)], DB, DECKS, current_update=600, window=10)) == 1


def test_rocks_moves_from_pinned_checkpoint_games_never_reach_ppo():
    rec = make_record()
    rec.ai_checkpoint = "rocks@600.pt"
    assert human_trajectories([rec], DB, DECKS, current_update=600, window=10, lineage=rec.ai_lineage) == []
    assert len(human_trajectories([make_record()], DB, DECKS, current_update=600, window=10, lineage=rec.ai_lineage)) == 1


def test_his_moves_from_pinned_checkpoint_games_still_train_buggy():
    rec = make_record()
    rec.ai_checkpoint = "rocks@600.pt"
    got = imitation_examples([rec], DB, DECKS)
    assert got and encodings_equal(got, imitation_examples([make_record()], DB, DECKS))


def test_his_moves_from_lookahead_games_still_train_buggy():
    rec = make_record(lookahead=True)
    got = imitation_examples([rec], DB, DECKS)
    assert got and encodings_equal(got, imitation_examples([make_record(lookahead=False)], DB, DECKS))


def test_old_records_load_without_the_new_fields(tmp_path):
    raw = json.loads(json.dumps(__import__("dataclasses").asdict(record_from_fixtures())))
    del raw["lookahead"], raw["ai_checkpoint"]  # a record saved before these fields existed
    rec = HumanGameRecord.from_json(raw)
    assert rec.lookahead is False and rec.ai_checkpoint is None
    (tmp_path / "7.json").write_text(json.dumps(raw))
    (loaded,) = HumanGameStore(tmp_path).load_all()
    assert loaded.lookahead is False and loaded.ai_checkpoint is None


def test_a_record_with_a_non_finite_number_is_refused_not_written(tmp_path):
    import pytest
    from optcg_ai.imitation import HumanGameStore
    rec = record_from_fixtures(human_seat=1)
    rec.moves[0]["lookahead"] = {"candidates": [{"index": 0, "se": float("inf")}]}
    store = HumanGameStore(tmp_path)
    with pytest.raises(ValueError):
        store.save(rec)
    assert list(tmp_path.iterdir()) == []
