"""GameFollower against Zach's saved games: the engine follows each one decision by decision."""
from __future__ import annotations

import copy
import gzip
import json
import logging

import pytest

optcg_engine = pytest.importorskip("optcg_engine", exc_type=ImportError)  # the whole module skips without the wheel

from optcg_ai.engine_link import REPO, DeckRefused, SeatOnly, deck_text
from optcg_ai.lookahead.follow import GameFollower

GAMES = REPO / "runs" / "rocks_v3" / "human_games"
RECORDINGS = REPO / "engine" / "recordings-1.45b"

# The tables `restart` takes (engine README, "Following a live game"), mirrored here to find refused ones.
RESTART_PHASES = ("PlayerTurn_Action", "Attack_SelectingTarget", "Attack_WaitOnBlocker", "Attack_WaitOnCounters")


def decision(move: dict) -> dict:
    """A saved move as the bridge sends it: without its pick."""
    return {k: move[k] for k in ("state", "actions", "actor", "log")}


def pick(move: dict) -> dict:
    return move["actions"][move["chosen"]]


def saved_games() -> list[dict]:
    """Raw JSON, not HumanGameRecord.from_json (that rewrites power in the oldest records)."""
    return [json.loads(p.read_text()) for p in sorted(GAMES.glob("*.json"))]


def saved(game: int) -> dict:
    return next(g for g in saved_games() if g["game"] == game)


def decks_of(rec: dict) -> dict[int, str]:
    return {int(s): deck_text(name) for s, name in rec["decks"].items()}


def new_follower(rec: dict) -> GameFollower:
    return GameFollower(decks_of(rec), rec["first"], human_seat=rec["human_seat"])


def restartable(move: dict, first: int) -> bool:
    s = move["state"]
    if s["effect"] is not None or s["shown"] or s["action_choices"]:
        return False
    if s["phase"] == "Start_WaitOnMulliganChoice":
        return move["actor"] == first
    return s["phase"] in RESTART_PHASES


def change_a_card(move: dict) -> dict:
    """The decision with one card of the actor's hand turned into another: a difference nothing excuses."""
    d = decision(move)
    d["state"] = copy.deepcopy(d["state"])
    d["state"]["players"][d["actor"]]["hand"][0]["id"] = "OP17-040"
    return d


def follow(rec: dict, mutate: dict[int, dict] | None = None, upto: int | None = None):
    """Drive a GameFollower through the record. `mutate` maps a decision index to the table to send instead.
    Returns the follower and, per decision, (synced, had_source)."""
    f = new_follower(rec)
    seen = []
    for k, m in enumerate(rec["moves"][:upto]):
        d = (mutate or {}).get(k) or decision(m)
        synced = f.sync(d)
        seen.append((synced, f.source() is not None))
        f.apply(pick(m))
    return f, seen


@pytest.fixture(scope="module")
def whole_pass():
    """One pass over all saved games, shared by the tests below."""
    out = []
    for rec in saved_games():
        f = new_follower(rec)
        stats = {"game": rec["game"], "rocks": 0, "with_source": 0, "skipped": 0, "mismatch": []}
        for k, m in enumerate(rec["moves"]):
            synced = f.sync(decision(m))
            src = f.source()
            assert synced == (src is not None)
            if m["actor"] != rec["human_seat"]:
                stats["rocks"] += 1
                if src is None:
                    stats["skipped"] += 1  # ok but the engine skips it, or broken: a break shows in f.breaks
                else:
                    stats["with_source"] += 1
                    d = src.seat_copy(m["actor"], 1000 + k).decision()
                    if (d["actor"], d["actions"]) != (m["actor"], m["actions"]):
                        stats["mismatch"].append(k)
            f.apply(pick(m))
        stats["breaks"] = f.breaks
        out.append(stats)
    return out


def test_all_24_saved_games_stay_followed_to_the_end(whole_pass):
    assert len(whole_pass) == 24
    for s in whole_pass:
        assert s["breaks"] == [], (s["game"], s["breaks"])
    rocks = sum(s["rocks"] for s in whole_pass)
    assert rocks > 1000
    assert sum(s["skipped"] for s in whole_pass) == 0
    assert sum(s["with_source"] for s in whole_pass) == rocks


def test_every_rocks_decision_gets_matching_seat_copies(whole_pass):
    assert sum(s["with_source"] for s in whole_pass) > 1000
    assert [s["game"] for s in whole_pass if s["mismatch"]] == []


def test_following_starts_from_his_mulligan_when_it_comes_first():
    games = saved_games()
    own = [g for g in games if g["first"] == g["human_seat"]]
    assert len(own) == 12
    rec = own[0]
    first = rec["moves"][0]
    assert first["state"]["phase"] == "Start_WaitOnMulliganChoice" and first["actor"] == rec["human_seat"]
    f = new_follower(rec)
    assert f.sync(decision(first)) is True  # builds the follower with his mulligan as the start
    src = f.source()
    assert isinstance(src, SeatOnly)
    f.apply(pick(first))
    assert f.sync(decision(rec["moves"][1])) is True
    f.apply(pick(rec["moves"][1]))
    assert f.breaks == []


def test_a_forced_break_restarts_at_the_next_table_with_no_effect(caplog):
    rec = saved(1000006)
    moves, k = rec["moves"], 33
    d = next(j for j in range(k + 1, len(moves)) if restartable(moves[j], rec["first"]))
    with caplog.at_level(logging.DEBUG):
        f, seen = follow(rec, {k: change_a_card(moves[k])}, upto=d + 4)
    assert all(ok for ok, _ in seen[:k]) and all(src for _, src in seen[:k])
    assert [(ok, src) for ok, src in seen[k:d]] == [(False, False)] * (d - k)
    assert [(ok, src) for ok, src in seen[d:]] == [(True, True)] * 4
    assert len(f.breaks) == 1
    b = f.breaks[0]
    assert set(b) == {"step", "difference", "restarted_at"}
    assert b["step"] == k and b["restarted_at"] == d
    assert b["difference"].startswith(f"decision {k}")
    # the difference text can quote hidden cards: it stays in `breaks`, and the log shows it only at DEBUG
    assert any(r.levelno == logging.WARNING and f"step {k}" in r.getMessage() for r in caplog.records)
    assert not any(b["difference"] in r.getMessage() for r in caplog.records if r.levelno >= logging.INFO)
    assert any(b["difference"] in r.getMessage() for r in caplog.records if r.levelno == logging.DEBUG)


def test_a_refused_restart_tries_again_later():
    rec = saved(1000002)
    moves, first, k = rec["moves"], rec["first"], 42
    refused = next(j for j in range(k + 1, len(moves))
                   if moves[j]["state"]["effect"] is None and not restartable(moves[j], first))
    assert moves[refused]["state"]["phase"] == "Life_ActivateTrigger"
    d = next(j for j in range(refused + 1, len(moves)) if restartable(moves[j], first))
    f, seen = follow(rec, {k: change_a_card(moves[k])}, upto=d + 3)
    assert all(src is False for _, src in seen[k:d])
    assert all(ok is False for ok, _ in seen[k:d])  # the refused table too: still broken, not raised
    assert [src for _, src in seen[d:]] == [True] * 3
    assert len(f.breaks) == 1
    assert f.breaks[0]["step"] == k and f.breaks[0]["restarted_at"] == d
    assert d > refused > k


def test_a_skipped_decision_has_no_source_and_is_no_break():
    for path in sorted(RECORDINGS.glob("*.json.gz"), key=lambda p: int(p.name.split(".")[0])):
        with gzip.open(path, "rt") as fh:
            rec = json.load(fh)
        f = GameFollower({int(s): deck_text(n) for s, n in rec["decks"].items()}, rec["first"],
                         human_seat=rec.get("human_seat"))
        for k, m in enumerate(rec["moves"]):
            synced = f.sync(decision(m))
            if f.breaks:
                break
            if not synced:
                assert f.source() is None
                assert f.breaks == []
                f.apply(pick(m))  # not broken: the pick is applied as usual
                nxt = rec["moves"][k + 1]
                f.sync(decision(nxt))
                assert f.breaks == []
                return
            f.apply(pick(m))
    raise AssertionError("no decision only the sim asks in the recordings")


def test_a_refused_deck_propagates_at_the_first_sync():
    rec = saved(1000000)
    decks = decks_of(rec)
    decks[1] = deck_text("luffy_rg")
    f = GameFollower(decks, rec["first"], human_seat=rec["human_seat"])
    with pytest.raises(DeckRefused) as e:
        f.sync(decision(rec["moves"][0]))
    assert "EB01-013" in e.value.cards


def test_refused_first_tables_make_one_break_that_the_first_good_table_closes():
    rec = saved(1000006)
    moves = rec["moves"]
    mid = [m for m in moves if m["state"]["effect"] is not None][:3]
    assert len(mid) >= 2
    f = new_follower(rec)
    for step, m in enumerate(mid):
        assert f.sync(decision(m)) is False
        assert f.source() is None
        f.apply(pick(m))  # skipped: nothing is followed yet
    assert len(f.breaks) == 1 and f.breaks[0]["step"] == 0 and f.breaks[0]["restarted_at"] is None
    assert f.sync(decision(moves[0])) is True
    assert isinstance(f.source(), SeatOnly)
    assert len(f.breaks) == 1
    assert f.breaks[0]["step"] == 0 and f.breaks[0]["restarted_at"] == len(mid)
