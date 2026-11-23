import asyncio
import json

import torch

from optcg_ai.imitation import HumanGameRecord
from optcg_ai.play import HumanMatchmaker, PlayConfig, Session
from optcg_ai.ppo import PPOConfig, Step, Trajectory, all_finite, ppo_update
from optcg_ai.protocol import Decision, GameEnd, Hello, encode
from optcg_ai.model import PolicyValueNet
from optcg_ai.train import Trainer, parse_args
from tests.test_encode import DB
from tests.test_imitation import record_from_fixtures
from tests.test_ppo import _policy, _two_action_decision


def small_run(tmp_path):
    """A run folder with untrained Rocks and Buggy players, as the trainer leaves it."""
    Trainer(parse_args(["--run", "r", "--runs-dir", str(tmp_path), "--d-model", "16", "--layers", "1"]))
    return PlayConfig(run="r", runs_dir=str(tmp_path), you_bc_epochs=8, bc_batch=8, measure_games=0, notify=False)


def small_run_again(tmp_path):
    """The same run folder for a later session."""
    return PlayConfig(run="r", runs_dir=str(tmp_path), you_bc_epochs=8, bc_batch=8, measure_games=0, notify=False)


def zach_record(winner: int, first: int, reason: str = "win", game: int = 1) -> HumanGameRecord:
    """A game record where Zach played Buggy, built from the decision fixtures (they put Buggy in seat 1, so here
    he is seat 1)."""
    rec = record_from_fixtures(human_seat=1)
    return HumanGameRecord(game=game, human_seat=1, first=first, decks=rec.decks, winner=winner, reason=reason,
                           moves=rec.moves)


def rocks_traj(steps: int) -> Trajectory:
    net = PolicyValueNet(DB.size, d=16, layers=1, heads=2)
    enc = _two_action_decision()
    logp, value = _policy(net, enc)
    return Trajectory(player="rocks", steps=[Step(enc=enc, action=0, logp=float(logp[0]), value=value)] * steps,
                      reward=1.0)


def test_first_alternates_and_the_batch_stops_at_six():
    mm = HumanMatchmaker(games=6, start_game=100)
    firsts = []
    for _ in range(6):
        firsts.append(mm.next_game(0).first)
        mm.finish_game(broken=False)
    assert firsts == [0, 1, 0, 1, 0, 1] and mm.next_game(0) is None


def test_going_first_carries_on_alternating_from_earlier_sessions():
    mm = HumanMatchmaker(games=5, start_game=100, played_before=1)
    firsts = []
    for _ in range(5):
        firsts.append(mm.next_game(0).first)
        mm.finish_game(broken=False)
    assert firsts == [1, 0, 1, 0, 1], "with game 1 played first, the six games stay three first and three second"


def test_the_session_counts_games_in_the_record(tmp_path):
    s = Session(small_run(tmp_path))
    s.after_game(zach_record(winner=1, first=1))
    assert Session(small_run_again(tmp_path)).matchmaker.next_game(0).first == 1


def test_a_broken_game_is_replayed_with_the_same_first_player():
    mm = HumanMatchmaker(games=6, start_game=0)
    assert mm.next_game(0).first == 0
    mm.finish_game(broken=True)
    assert mm.next_game(0).first == 0, "the batch still ends up 3 first and 3 second"


def test_two_broken_games_in_a_row_end_the_session():
    mm = HumanMatchmaker(games=6, start_game=0)
    mm.next_game(0)
    mm.finish_game(broken=True)
    mm.next_game(0)
    mm.finish_game(broken=True)
    assert mm.next_game(0) is None


def test_the_human_game_matchup():
    m = HumanMatchmaker(games=6, start_game=40).next_game(0)
    assert (m.deck_a, m.deck_b, m.agents, m.mode, m.human_seat) == ("buggy_user", "rocks", ("human", "rocks"), "human", 0)


def file_hash(path):
    import hashlib
    return hashlib.sha256(path.read_bytes()).hexdigest()


def test_a_finished_game_is_saved_and_updates_the_record(tmp_path):
    s = Session(small_run(tmp_path))
    s.after_game(zach_record(winner=1, first=1))
    saved = list((tmp_path / "r" / "human_games").glob("*.json"))
    assert len(saved) == 1 and json.loads(saved[0].read_text())["ai_update"] == s.update
    assert s.record_line == "You won going first. Record 1-0 (first 1-0, second 0-0)"
    assert json.loads((tmp_path / "r" / "play_record.json").read_text())[-1]["result"] == "win"


def test_a_play_session_changes_neither_ai(tmp_path):
    cfg = small_run(tmp_path)
    ckpts = tmp_path / "r" / "checkpoints"
    before = {n: file_hash(ckpts / f"{n}@latest.pt") for n in ("rocks", "buggy_user")}
    s = Session(cfg)
    s.after_game(zach_record(winner=1, first=1, game=1))
    s.after_game(zach_record(winner=0, first=0, game=2))
    s.rebuild_you_bot()
    assert {n: file_hash(ckpts / f"{n}@latest.pt") for n in before} == before
    assert (ckpts / "you@latest.pt").exists()


def test_a_concession_counts_as_a_loss(tmp_path):
    s = Session(small_run(tmp_path))
    s.after_game(zach_record(winner=0, first=0, reason="concede"))
    assert s.record_line == "You conceded going second. Record 0-1 (first 0-0, second 0-1)"


def test_a_broken_game_saves_nothing(tmp_path):
    s = Session(small_run(tmp_path))
    s.policy.begin_game(0, s.matchmaker.next_game(0))
    s.policy.abort_game(0, game=s.matchmaker.current_game, reason="human_unmatched")
    assert s.finished == 0
    assert not (tmp_path / "r" / "human_games").exists() or not list((tmp_path / "r" / "human_games").glob("*.json"))
    assert "human_unmatched" in (tmp_path / "r" / "play_broken.log").read_text()


def test_the_you_bot_starts_from_the_current_buggy(tmp_path, monkeypatch):
    from optcg_ai import play
    monkeypatch.setattr(play, "imitation_update", lambda *a, **k: {"loss_bc": 0.0, "acc": 0.0})
    s = Session(small_run(tmp_path))
    s.after_game(zach_record(winner=1, first=1))
    s.rebuild_you_bot()
    you = torch.load(tmp_path / "r" / "checkpoints" / "you@latest.pt", weights_only=True)["state_dict"]
    buggy = s.nets["buggy_user"].state_dict()
    assert all(torch.equal(you[k], buggy[k]) for k in buggy)


def test_the_you_bot_is_scored_on_new_games_before_training_on_them(tmp_path, monkeypatch):
    from optcg_ai import play
    calls = []
    real_acc, real_update = play.imitation_accuracy, play.imitation_update
    monkeypatch.setattr(play, "imitation_accuracy", lambda *a, **k: calls.append("score") or real_acc(*a, **k))
    monkeypatch.setattr(play, "imitation_update", lambda *a, **k: calls.append("train") or real_update(*a, **k))
    s = Session(small_run(tmp_path))
    s.after_game(zach_record(winner=1, first=1, game=1))
    acc, n = s.rebuild_you_bot()
    assert calls == ["score", "train"], "no earlier games: scored as plain Buggy, then trained on everything"
    assert 0.0 <= acc <= 1.0 and n > 0


def _stub_measure(monkeypatch, you: float, buggy: float):
    from optcg_ai import play
    monkeypatch.setattr(play, "measure_winrate",
                        lambda a, b, a_deck, b_deck, games, workers=4, log_dir=None:
                        ((you if a.name.startswith("you") else buggy), games if you is not None else 0))


def test_the_you_bot_is_admitted_only_when_it_wins_as_often_as_buggy(tmp_path, monkeypatch):
    from optcg_ai.play import finish_session
    cfg = small_run(tmp_path)
    cfg.measure_games = 200
    for you, buggy, admitted in ((0.10, 0.11, False), (0.11, 0.11, True)):
        _stub_measure(monkeypatch, you=you, buggy=buggy)
        s = Session(cfg)
        s.after_game(zach_record(winner=1, first=1))
        report = finish_session(s, cfg)
        got = json.loads((tmp_path / "r" / "checkpoints" / "you_admission.json").read_text())
        assert got["admitted"] is admitted and (got["you"], got["buggy"], got["games"]) == (you, buggy, [200, 200])
        assert ("joins Rocks's training" if admitted else "stays out of Rocks's training") in report.read_text()


def test_an_unmeasured_you_bot_is_not_admitted(tmp_path):
    from optcg_ai.play import finish_session
    cfg = small_run(tmp_path)
    s = Session(cfg)
    s.after_game(zach_record(winner=1, first=1))
    finish_session(s, cfg)
    assert json.loads((tmp_path / "r" / "checkpoints" / "you_admission.json").read_text())["admitted"] is False


def test_session_with_no_finished_games_leaves_the_you_bot_alone(tmp_path):
    from optcg_ai.play import finish_session
    cfg = small_run(tmp_path)
    assert finish_session(Session(cfg), cfg) is None
    ckpts = tmp_path / "r" / "checkpoints"
    assert not (ckpts / "you@latest.pt").exists() and not (ckpts / "you_admission.json").exists()


def test_report_shows_record_and_the_you_bot_check(tmp_path):
    from optcg_ai.play import write_report
    p = write_report(tmp_path, "rocks_v2", results=[("win", True), ("loss", False), ("loss", True)], you_acc=0.71,
                     n_decisions=412, you_rate=0.08, buggy_rate=0.14, games=(200, 200), admitted=False)
    text = p.read_text()
    assert p.parent == tmp_path / "sessions"
    assert "Record 1-2 (first 1-1, second 0-1)" in text
    assert "Neither AI changed during the session" in text
    assert "412 of your decisions" in text and "71%" in text and "before it trained on them" in text
    assert "you bot won 8% (±4, 200 games)" in text and "Buggy AI 14% (±5, 200 games)" in text
    assert "stays out of Rocks's training" in text


def test_report_without_measurement_says_so(tmp_path):
    from optcg_ai.play import write_report
    text = write_report(tmp_path, "r", results=[("win", True)], you_acc=0.5, n_decisions=3, you_rate=None,
                        buggy_rate=None, games=(0, 0), admitted=False).read_text()
    assert "not measured" in text and "stays out of Rocks's training" in text


def test_a_one_step_rocks_game_updates_finitely():
    net = PolicyValueNet(DB.size, d=16, layers=1, heads=2)
    opt = torch.optim.Adam(net.parameters(), lr=3e-4)
    stats = ppo_update(net, opt, [rocks_traj(steps=1)], PPOConfig(), "cpu")
    assert all_finite(stats)


def test_a_halted_run_refuses_a_session(tmp_path):
    cfg = small_run(tmp_path)
    (tmp_path / "r" / "halt.json").write_text(json.dumps({"halted_at": 3, "reason": "x", "exit_code": 5, "code": {}}))
    try:
        Session(cfg)
    except SystemExit as e:
        assert "stopped itself" in str(e)
    else:
        raise AssertionError("a halted run must be fixed before playing on it")


def test_a_closed_window_ends_the_session_cleanly(tmp_path):
    """The window is closed mid-game: the game is dropped, nothing is saved, and the session ends."""
    s = Session(small_run(tmp_path))

    class FakeProc:
        def __init__(self):
            self.code = None

        def poll(self):
            return self.code

    proc = FakeProc()

    async def fake_window(port):
        reader, writer = await asyncio.open_connection("127.0.0.1", port)
        writer.write(encode(Hello(worker=0, pid=1, sim_version="test")))
        await writer.drain()
        await reader.readline()  # the game config
        writer.write(encode(Decision(game=s.matchmaker.current_game, step=0, actor=1, state={}, log=[],
                                     actions=[{"kind": "end_turn"}], last_noop=False)))
        await writer.drain()
        writer.close()  # the window is closed
        proc.code = 0

    class FakePool:
        def __init__(self, port):
            self.procs = {0: proc}
            self.task = asyncio.get_running_loop().create_task(fake_window(port))

        def stop(self):
            pass

    asyncio.run(asyncio.wait_for(s.serve(FakePool), timeout=20))
    assert s.finished == 0
    assert not (tmp_path / "r" / "human_games").exists() or not list((tmp_path / "r" / "human_games").glob("*.json"))


def test_the_session_passes_human_moves_to_rocks_tracker(tmp_path):
    from optcg_ai.protocol import HumanMove
    s = Session(small_run(tmp_path))
    s.policy.begin_game(0, s.matchmaker.next_game(0))
    s.policy.observe_human(0, HumanMove(game=s.matchmaker.current_game, step=0, actor=0, state={},
                                        log=["RZ1|1|1|OP09-056|6|0|1|0|1|1|0|0|0"], actions=[{"kind": "end_turn"}],
                                        chosen=0))
    assert s.policy.inner._games[0].tracker.known_in_hand(0)["OP09-056"] == 1


def test_a_crashed_window_is_reopened_for_the_next_game(tmp_path):
    """The window dies (crash, or the 15-minute timeout kills it): the game is dropped and a new window opens."""
    s = Session(small_run(tmp_path))

    class Proc:
        def __init__(self, code):
            self.code = code

        def poll(self):
            return self.code

    class FakePool:
        def __init__(self, port):
            self.procs = {0: Proc(-9)}  # killed
            self.restarts = 0

        def restart_dead(self):
            self.restarts += 1
            self.procs = {0: Proc(0)}  # the new window; it then closes normally
            return [0]

        def stop(self):
            pass

    pools = []
    asyncio.run(asyncio.wait_for(s.serve(lambda port: pools.append(FakePool(port)) or pools[-1]), timeout=20))
    assert pools[0].restarts == 1


def test_a_measurement_where_no_game_finished_admits_nothing(tmp_path, monkeypatch):
    from optcg_ai.play import finish_session
    cfg = small_run(tmp_path)
    cfg.measure_games = 200
    _stub_measure(monkeypatch, you=None, buggy=None)  # measure_winrate's answer when no game finished
    s = Session(cfg)
    s.after_game(zach_record(winner=1, first=1))
    text = finish_session(s, cfg).read_text()
    assert json.loads((tmp_path / "r" / "checkpoints" / "you_admission.json").read_text())["admitted"] is False
    assert "not measured" in text


def test_an_interrupted_measurement_leaves_the_new_you_bot_out(tmp_path, monkeypatch):
    """The new you bot is saved before ~400 measuring games; if those are cut short, an earlier session's admission
    must not let the unchecked bot into Rocks's training."""
    import pytest
    from optcg_ai import play
    from optcg_ai.play import finish_session
    cfg = small_run(tmp_path)
    cfg.measure_games = 200
    ckpts = tmp_path / "r" / "checkpoints"
    (ckpts / "you_admission.json").write_text(json.dumps({"update": 0, "you": 0.2, "buggy": 0.1, "games": 200,
                                                          "admitted": True}))

    def interrupted(*a, **k):
        raise KeyboardInterrupt

    monkeypatch.setattr(play, "measure_winrate", interrupted)
    s = Session(cfg)
    s.after_game(zach_record(winner=1, first=1))
    with pytest.raises(KeyboardInterrupt):
        finish_session(s, cfg)
    assert json.loads((ckpts / "you_admission.json").read_text())["admitted"] is False


def test_a_win_rate_over_no_finished_games_is_none():
    from optcg_ai.play import _winrate
    from optcg_ai.server import Matchup
    assert _winrate([], "buggy_user") == (None, 0)
    games = [(Matchup(game=0, deck_a="buggy_user", deck_b="rocks", agents=("buggy_user", "rocks"), mode="eval"), 0),
             (Matchup(game=1, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "buggy_user"), mode="eval"), 0)]
    assert _winrate(games, "buggy_user") == (0.5, 2)  # the range is computed on games that finished


def test_measurement_logs_are_kept_only_when_a_sim_crashed(tmp_path):
    from optcg_ai.play import _tidy_logs
    quiet, crashed = tmp_path / "quiet", tmp_path / "crashed"
    for d in (quiet, crashed):
        d.mkdir()
        (d / "worker0.log").write_text("x")
    (crashed / "worker1.crash.log").write_text("boom")
    _tidy_logs(quiet)
    _tidy_logs(crashed)
    assert not quiet.exists() and (crashed / "worker1.crash.log").exists()


def test_broken_games_leave_an_existing_you_bot_and_its_admission_alone(tmp_path):
    from optcg_ai.play import finish_session
    cfg = small_run(tmp_path)
    s = Session(cfg)
    s.after_game(zach_record(winner=1, first=1))
    finish_session(s, cfg)  # a first session: a you bot and an admission now exist
    ckpts = tmp_path / "r" / "checkpoints"
    before = {f: file_hash(ckpts / f) for f in ("you@latest.pt", "you_admission.json")}
    s2 = Session(small_run_again(tmp_path))
    for _ in range(2):  # two broken games in a row end the session
        s2.policy.begin_game(0, s2.matchmaker.next_game(0))
        s2.policy.abort_game(0, game=s2.matchmaker.current_game, reason="human_unmatched")
    assert s2.matchmaker.done and finish_session(s2, small_run_again(tmp_path)) is None
    assert {f: file_hash(ckpts / f) for f in before} == before


def test_rocks_plays_its_favourite_move_against_him(tmp_path):
    """Against Zach, Rocks takes the move it rates highest every time instead of rolling for one; self-play keeps
    rolling, which training needs to try other moves."""
    s = Session(small_run(tmp_path))
    assert s.policy.inner.registry.current["rocks"].greedy is True


def test_the_move_record_carries_the_lookahead_info():
    from optcg_ai.agents import NetAgent
    from optcg_ai.play import HumanSessionPolicy
    from optcg_ai.selfplay import AgentRegistry, SelfPlayPolicy
    from optcg_ai.server import Matchup
    from tests.test_imitation import DECKS
    from tests.test_selfplay import FakeFollower, FakeLookahead
    from types import SimpleNamespace
    rec = record_from_fixtures(human_seat=1)
    ai = next(m for m in rec.moves if m["by"] == "ai")
    d = Decision(game=7, step=ai["step"], actor=ai["actor"], state=ai["state"], log=ai["log"], actions=ai["actions"],
                 last_noop=False)
    captured = []
    session = SimpleNamespace(update=3, ai_update=3, ai_checkpoint=None, after_game=captured.append, on_broken=lambda g, r: None)
    net = PolicyValueNet(n_cards=DB.size, d=32, layers=1, heads=2).eval()
    agent = FakeLookahead()
    inner = SelfPlayPolicy(DECKS, DB, AgentRegistry({"rocks": agent, "buggy_user": NetAgent(net, "cpu")},
                                                    frozen_loader=None),
                           follower_factory=lambda matchup, decks: FakeFollower(matchup, decks, []))
    policy = HumanSessionPolicy(session, inner)
    m = Matchup(game=7, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "buggy_user"), mode="human", human_seat=1)

    async def go():
        policy.begin_game(0, m)
        await policy.act(0, d)
        await policy.act(0, replace_actor(d))  # a net move: no "lookahead" key, no stale info

    def replace_actor(dec):
        return Decision(game=7, step=dec.step + 1, actor=1, state=dec.state, log=[], actions=dec.actions,
                        last_noop=False)

    asyncio.run(go())
    first, second = policy.moves[0]
    assert first["lookahead"] == {"pick": "last", "n": 1} and "lookahead" not in second
    policy.end_game(0, GameEnd(game=7, winner=0, turns=1, reason="win", decisions=2, forced=0, noops=0))
    assert captured[0].lookahead is True
    assert captured[0].ai_checkpoint is None


def _other_rocks(tmp_path, name="rocks@600.pt", update=600):
    """A Rocks checkpoint with different weights from rocks@latest, saved outside the run's checkpoints (as the
    fixed rocks@600 lives); the run's state.json says 700."""
    ckpts = tmp_path / "r" / "checkpoints"
    blob = torch.load(ckpts / "rocks@latest.pt", map_location="cpu", weights_only=True)
    torch.manual_seed(1234)
    net = PolicyValueNet(**blob["config"])
    other = tmp_path / "fixed" / name
    other.parent.mkdir(exist_ok=True)
    torch.save({"config": blob["config"], "state_dict": net.state_dict(), "update": update}, other)
    state = json.loads((tmp_path / "r" / "state.json").read_text())
    state["update"] = 700
    (tmp_path / "r" / "state.json").write_text(json.dumps(state))
    return other


def test_the_checkpoint_option_loads_that_rocks(tmp_path):
    cfg = small_run(tmp_path)
    other = _other_rocks(tmp_path)
    cfg.checkpoint = str(other)
    s = Session(cfg)
    want = torch.load(other, map_location="cpu", weights_only=True)["state_dict"]
    assert all(torch.equal(s.nets["rocks"].state_dict()[k], v) for k, v in want.items())
    latest = torch.load(tmp_path / "r" / "checkpoints" / "rocks@latest.pt", map_location="cpu",
                        weights_only=True)["state_dict"]
    assert any(not torch.equal(latest[k], v) for k, v in want.items())
    assert all(torch.equal(s.rocks_infer.state_dict()[k], v) for k, v in want.items())
    assert s.ai_update == 600 and s.ai_checkpoint == "rocks@600.pt"


def test_records_carry_the_checkpoints_own_update(tmp_path):
    cfg = small_run(tmp_path)
    cfg.checkpoint = str(_other_rocks(tmp_path))
    s = Session(cfg)
    assert s.update == 700
    s.after_game(zach_record(winner=1, first=1))
    saved = json.loads(next((tmp_path / "r" / "human_games").glob("*.json")).read_text())
    assert saved["ai_update"] == 600 and saved["ai_checkpoint"] == "rocks@600.pt"


def test_the_batch_measures_against_the_same_checkpoint(tmp_path, monkeypatch):
    from optcg_ai import play
    cfg = small_run(tmp_path)
    cfg.measure_games = 4
    other = _other_rocks(tmp_path)
    cfg.checkpoint = str(other)
    seen = []
    monkeypatch.setattr(play, "measure_winrate",
                        lambda a, b, a_deck, b_deck, games, workers=4, log_dir=None: (seen.append(b), (0.5, games))[1])
    s = Session(cfg)
    s.after_game(zach_record(winner=1, first=1))
    play.finish_session(s, cfg)
    assert seen == [other, other]
    cfg.checkpoint = None
    seen.clear()
    s = Session(cfg)
    s.after_game(zach_record(winner=1, first=1))
    play.finish_session(s, cfg)
    assert seen == [tmp_path / "r" / "checkpoints" / "rocks@latest.pt"] * 2


def test_no_checkpoint_option_keeps_todays_behavior(tmp_path):
    cfg = small_run(tmp_path)
    _other_rocks(tmp_path)
    s = Session(cfg)
    assert s.ai_checkpoint is None and s.ai_update == s.update == 700
    s.after_game(zach_record(winner=1, first=1))
    saved = json.loads(next((tmp_path / "r" / "human_games").glob("*.json")).read_text())
    assert saved["ai_update"] == 700 and saved["ai_checkpoint"] is None


def test_the_checkpoint_option_refuses_a_relative_or_missing_path(tmp_path):
    import pytest
    cfg = small_run(tmp_path)
    other = _other_rocks(tmp_path)
    cfg.checkpoint = "fixed/rocks@600.pt"
    with pytest.raises(SystemExit, match="absolute"):
        Session(cfg)
    cfg.checkpoint = str(other.with_name("missing.pt"))
    with pytest.raises(SystemExit, match="no such"):
        Session(cfg)


def test_parse_args_takes_the_checkpoint_option():
    from optcg_ai.play import parse_args as play_args
    assert play_args(["--run", "r", "--checkpoint", "/x/rocks@600.pt"]).checkpoint == "/x/rocks@600.pt"
    assert play_args(["--run", "r"]).checkpoint is None


class _FakeNet:
    def eval(self):
        return self


def _fake_measure_env(monkeypatch, winners):
    """measure_winrate with the sim faked: the server hands out its matchups and ends each with the next scripted winner
    (a seat), the pool has no processes, and checkpoints load as stub nets. Returns the policies it built."""
    from optcg_ai import play
    built = []

    class FakeServer:
        def __init__(self, policy, matchmaker, idle_timeout=0):
            self.policy, self.mm = policy, matchmaker
            built.append(policy)

        async def start(self):
            i = 0
            while (m := self.mm.next_game(0)) is not None:
                self.policy.begin_game(0, m)
                self.policy.end_game(0, GameEnd(game=m.game, winner=winners[i], turns=3, reason="win", decisions=1,
                                                forced=0, noops=0))
                i += 1
            return 0

        async def stop(self):
            pass

    class FakePool:
        procs: dict = {}

        def __init__(self, *a, **k):
            pass

        def start(self):
            pass

        def stop(self):
            pass

    monkeypatch.setattr(play, "load_net", lambda path, size: _FakeNet())
    monkeypatch.setattr(play, "BridgeServer", FakeServer)
    monkeypatch.setattr(play, "WorkerPool", FakePool)
    return built


def test_greedy_decks_play_their_top_move(monkeypatch, tmp_path):
    from optcg_ai.play import measure_winrate
    built = _fake_measure_env(monkeypatch, [0, 0])
    measure_winrate(tmp_path / "a.pt", tmp_path / "b.pt", "rocks", "buggy_user", 2, greedy=frozenset({"rocks"}),
                    log_dir=tmp_path / "logs")
    current = built[0].registry.current
    assert current["rocks"].greedy is True and current["buggy_user"].greedy is False


def test_without_greedy_both_decks_sample(monkeypatch, tmp_path):
    from optcg_ai.play import measure_winrate
    built = _fake_measure_env(monkeypatch, [0, 1])
    got = measure_winrate(tmp_path / "a.pt", tmp_path / "b.pt", "rocks", "buggy_user", 2, log_dir=tmp_path / "logs")
    current = built[0].registry.current
    assert not current["rocks"].greedy and not current["buggy_user"].greedy
    assert got == (1.0, 2)  # game 0: rocks (seat 0) wins; game 1: rocks is seat 1 and seat 1 wins


def test_each_game_is_written_with_its_seats(monkeypatch, tmp_path):
    from optcg_ai.play import measure_winrate
    _fake_measure_env(monkeypatch, [0, 0, 1])
    out = tmp_path / "games.jsonl"
    measure_winrate(tmp_path / "a.pt", tmp_path / "b.pt", "rocks", "buggy_user", 3, results_out=out,
                    log_dir=tmp_path / "logs")
    rows = [json.loads(line) for line in out.read_text().splitlines()]
    assert rows == [{"game": 0, "rocks_seat": 0, "first": None, "winner": 0},
                    {"game": 1, "rocks_seat": 1, "first": None, "winner": 0},
                    {"game": 2, "rocks_seat": 0, "first": None, "winner": 1}]


def _gated_session_policy():
    """A HumanSessionPolicy whose Rocks decisions wait for the agent's gate; finished games land in `saved`."""
    from types import SimpleNamespace

    from optcg_ai.agents import NetAgent
    from optcg_ai.play import HumanSessionPolicy
    from optcg_ai.selfplay import AgentRegistry, SelfPlayPolicy
    from tests.test_imitation import DECKS
    from tests.test_selfplay import FakeFollower, GatedLookahead
    saved, broken = [], []
    session = SimpleNamespace(update=3, ai_update=3, ai_checkpoint=None, after_game=saved.append,
                              on_broken=lambda g, r: broken.append((g, r)))
    agent = GatedLookahead()
    net = PolicyValueNet(n_cards=DB.size, d=32, layers=1, heads=2).eval()
    inner = SelfPlayPolicy(DECKS, DB, AgentRegistry({"rocks": agent, "buggy_user": NetAgent(net, "cpu")},
                                                    frozen_loader=None),
                           follower_factory=lambda matchup, decks: FakeFollower(matchup, decks, []))
    return HumanSessionPolicy(session, inner), agent, saved, broken


def _rocks_decision():
    rec = record_from_fixtures(human_seat=1)
    ai = next(m for m in rec.moves if m["by"] == "ai")
    return Decision(game=7, step=ai["step"], actor=ai["actor"], state=ai["state"], log=ai["log"], actions=ai["actions"],
                    last_noop=False)


def _session_matchup(game):
    from optcg_ai.server import Matchup
    return Matchup(game=game, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "buggy_user"), mode="human",
                   human_seat=1, first=0)


def test_an_old_decision_returning_after_the_next_game_began_stays_out_of_it():
    policy, agent, saved, _ = _gated_session_policy()
    d = _rocks_decision()

    async def go():
        agent.gate = asyncio.Event()
        policy.begin_game(0, _session_matchup(7))
        thinking = asyncio.create_task(policy.act(0, d))
        await asyncio.sleep(0.01)
        policy.begin_game(0, _session_matchup(8))  # the window was reopened mid-think
        agent.gate.set()
        await thinking

    asyncio.run(go())
    assert policy.moves[0] == []
    policy.end_game(0, GameEnd(game=8, winner=1, turns=1, reason="win", decisions=0, forced=0, noops=0))
    assert [r.game for r in saved] == [8] and saved[0].moves == []


def test_an_old_games_abort_after_the_next_game_began_keeps_the_new_one():
    policy, agent, saved, broken = _gated_session_policy()
    policy.begin_game(0, _session_matchup(7))
    new = _session_matchup(8)
    policy.begin_game(0, new)
    policy.abort_game(0, 7, "disconnect")  # the old connection notices its window is gone
    assert broken == [(7, "disconnect")]  # the old game is still reported broken
    assert policy.matchups[0] is new and policy.moves[0] == []
    policy.end_game(0, GameEnd(game=7, winner=1, turns=1, reason="win", decisions=0, forced=0, noops=0))
    assert saved == [] and policy.matchups[0] is new  # nor does a stray end of the old game touch it
    policy.end_game(0, GameEnd(game=8, winner=1, turns=1, reason="win", decisions=0, forced=0, noops=0))
    assert [r.game for r in saved] == [8]


def test_the_report_says_rocks_does_not_train_on_pinned_or_lookahead_games(tmp_path):
    from optcg_ai.play import finish_session
    plain = "Rocks trains on these games in its next self-play updates."
    cfg = small_run(tmp_path)
    s = Session(cfg)
    s.after_game(zach_record(winner=1, first=1, game=1))
    assert plain in finish_session(s, cfg).read_text()
    s = Session(cfg)  # a game Rocks played with the look-ahead
    rec = zach_record(winner=1, first=1, game=2)
    rec.lookahead = True
    s.after_game(rec)
    text = finish_session(s, cfg).read_text()
    assert plain not in text and "Rocks does not train on these games" in text
    cfg.checkpoint = str(_other_rocks(tmp_path))  # a pinned checkpoint
    s = Session(cfg)
    s.after_game(zach_record(winner=1, first=1, game=3))
    text = finish_session(s, cfg).read_text()
    assert plain not in text and "Rocks does not train on these games" in text
