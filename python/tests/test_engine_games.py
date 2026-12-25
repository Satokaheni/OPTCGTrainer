"""The engine game loop: games between two agents on the Rust engine, with records and a results line per game."""
from __future__ import annotations

import gzip
import json
import random
from pathlib import Path

import pytest

optcg_engine = pytest.importorskip("optcg_engine", exc_type=ImportError)  # the module skips without the wheel

from optcg_ai import engine_games
from optcg_ai.engine_games import AgentSpec, play_engine_games
from optcg_ai.engine_link import SeatOnly
from optcg_ai.imitation import HumanGameRecord
from optcg_ai.lookahead.agent import LookaheadAgent
from optcg_ai.lookahead.flat import FlatConfig
from optcg_ai.misplays import count_misplays
from tests.conftest import REPO

CKPT = REPO / "runs" / "rocks_v3" / "checkpoints"
ROCKS = AgentSpec("net", CKPT / "rocks@600.pt", "rocks", greedy=True)
BUGGY = AgentSpec("net", CKPT / "buggy_user@600.pt", "buggy_user")


def load_record(path: Path) -> HumanGameRecord:
    with gzip.open(path, "rt") as f:
        return HumanGameRecord.from_json(json.load(f))


def read_results(out: Path) -> list[dict]:
    return [json.loads(line) for line in (out / "results.jsonl").read_text().splitlines()]


@pytest.fixture
def short_games(monkeypatch):
    """Cap every game at 30 decisions, so a test that only reads the results lines stays fast."""
    monkeypatch.setattr(engine_games, "MAX_DECISIONS", 30)


def test_seats_alternate_and_first_is_seeded(tmp_path, short_games):
    rows = play_engine_games(ROCKS, BUGGY, 8, 5, tmp_path / "x", procs=1)
    assert [r["game"] for r in rows] == list(range(8))
    assert [r["a_seat"] for r in rows] == [0, 1, 0, 1, 0, 1, 0, 1]
    assert [r["first"] for r in rows] == [random.Random(5 + i).randrange(2) for i in range(8)]
    again = play_engine_games(ROCKS, BUGGY, 8, 5, tmp_path / "y", procs=1)
    assert [r["first"] for r in again] == [r["first"] for r in rows]
    assert {"game", "a_seat", "first", "winner", "fallbacks", "seconds", "reason"} <= set(rows[0])
    # a capped game: no winner, no record file
    assert all(r["winner"] is None and r["reason"] == "decision_cap" for r in rows)
    assert not list((tmp_path / "x").glob("*.json.gz"))
    assert len(read_results(tmp_path / "x")) == 8


def test_records_feed_count_misplays_unchanged(tmp_path):
    rows = play_engine_games(ROCKS, BUGGY, 2, 3, tmp_path, procs=1)
    assert [r["reason"] for r in rows] == ["win", "win"]
    recs = [load_record(tmp_path / f"{r['game']}.json.gz") for r in rows]
    for rec, row in zip(recs, rows):
        assert rec.human_seat == 1 - row["a_seat"] and rec.ai_update == 600 and rec.lookahead is False
        assert rec.first == row["first"] and rec.winner == row["winner"] and rec.reason == "win"
        assert rec.decks == {row["a_seat"]: "rocks", 1 - row["a_seat"]: "buggy_user"}
        assert {m["by"] for m in rec.moves} == {"ai", "human"}
        assert all(m["by"] == ("ai" if m["actor"] == row["a_seat"] else "human") for m in rec.moves)
        assert [m["step"] for m in rec.moves] == sorted(m["step"] for m in rec.moves)
        assert all(m["logp"] is not None for m in rec.moves if m["by"] == "ai")
    counts = count_misplays(recs, lambda r: 1 - r.human_seat)
    assert counts["attacks"] > 0


def test_a_stopped_run_resumes(tmp_path, short_games, monkeypatch):
    full = play_engine_games(ROCKS, BUGGY, 4, 9, tmp_path / "full", procs=1)
    out = tmp_path / "out"
    play_engine_games(ROCKS, BUGGY, 2, 9, out, procs=1)  # the run stops after two games
    assert len(read_results(out)) == 2
    played = []
    real_play = engine_games.play_one
    monkeypatch.setattr(engine_games, "play_one", lambda *a, **k: (played.append(a[1]), real_play(*a, **k))[1])
    rows = play_engine_games(ROCKS, BUGGY, 4, 9, out, procs=1)
    assert sorted(played) == [2, 3]  # only the games not on disk are played
    assert [r["game"] for r in read_results(out)] == [0, 1, 2, 3]
    assert [(r["game"], r["a_seat"], r["first"], r["winner"], r["reason"]) for r in rows] == \
           [(r["game"], r["a_seat"], r["first"], r["winner"], r["reason"]) for r in full]


def test_a_game_with_a_record_but_no_results_line_is_not_replayed(tmp_path, monkeypatch):
    rows = play_engine_games(ROCKS, BUGGY, 1, 4, tmp_path, procs=1)
    (tmp_path / "results.jsonl").unlink()  # stopped between saving the record and the results line
    monkeypatch.setattr(engine_games, "play_one", lambda *a, **k: pytest.fail("replayed a finished game"))
    again = play_engine_games(ROCKS, BUGGY, 1, 4, tmp_path, procs=1)
    assert [(r["game"], r["winner"], r["first"], r["a_seat"], r["reason"]) for r in again] == \
           [(r["game"], r["winner"], r["first"], r["a_seat"], r["reason"]) for r in rows]
    assert len(read_results(tmp_path)) == 1


def test_a_lookahead_agent_gets_only_seat_copies(tmp_path, monkeypatch):
    sources = []
    real_decide = LookaheadAgent.decide

    def spy(self, worker, ctx):
        sources.append(ctx.source)
        return real_decide(self, worker, ctx)

    monkeypatch.setattr(LookaheadAgent, "decide", spy)
    monkeypatch.setattr(engine_games, "MAX_DECISIONS", 25)
    look = AgentSpec("lookahead", CKPT / "rocks@600.pt", "rocks", passes=2, k=2)
    rows = play_engine_games(look, BUGGY, 1, 2, tmp_path, procs=1, guess_checkpoint=CKPT / "buggy_user@600.pt")
    assert sources and all(isinstance(s, SeatOnly) for s in sources)
    assert rows[0]["winner"] is None and rows[0]["reason"] == "decision_cap"
    assert isinstance(rows[0]["fallbacks"], int)


def test_agent_spec_parsing():
    s = engine_games.parse_spec("lookahead:/x/r.pt:rocks:greedy:passes=8:k=3:sampled")
    assert (s.kind, s.checkpoint, s.deck, s.greedy, s.passes, s.k, s.sampled) == \
           ("lookahead", Path("/x/r.pt"), "rocks", True, 8, 3, True)
    s = engine_games.parse_spec("net:/x/b.pt:buggy_user")
    assert (s.kind, s.greedy, s.passes, s.k, s.sampled) == ("net", False, None, 4, False)
    with pytest.raises(ValueError):
        engine_games.parse_spec("net:/x/b.pt:buggy_user:bogus")


def test_agent_spec_parses_the_tree_flag():
    s = engine_games.parse_spec("lookahead:/x/r.pt:rocks:passes=72:tree")
    assert s.tree is True and s.passes == 72 and s.k == 4
    assert engine_games.parse_spec("lookahead:/x/r.pt:rocks:passes=72").tree is False
    cfg = engine_games.lookahead_config(s, {"margin": 0.05})
    assert cfg.tree is True and cfg.passes == 72 and cfg.flat.margin == 0.05
    assert engine_games.lookahead_config(engine_games.parse_spec("lookahead:/x/r.pt:rocks"), None).tree is False


REAL_PLAY_ONE = engine_games.play_one


class Panic(BaseException):
    """Stands in for pyo3's PanicException, which is a BaseException."""


def panics_on_game_1(runner, i):  # module level, so a spawned worker can import it
    if i == 1:
        raise Panic("engine panicked at table (hidden card OP01-001)"[:30])
    return REAL_PLAY_ONE(runner, i)


def _error_checks(rows, out):
    assert [r["game"] for r in rows] == [0, 1, 2]
    bad = rows[1]
    assert bad["winner"] is None and bad["reason"] == "error: Panic: engine panicked at table (hidd"
    assert [r["reason"] for r in rows if r is not bad] == ["win", "win"]
    assert sorted(r["game"] for r in read_results(out)) == [0, 1, 2]
    assert "error" in engine_games.summary(rows) and "1 errors" in engine_games.summary(rows)


def test_a_failing_game_is_an_error_row_in_process(tmp_path, monkeypatch, caplog):
    monkeypatch.setattr(engine_games, "play_one", panics_on_game_1)
    rows = play_engine_games(ROCKS, BUGGY, 3, 7, tmp_path, procs=1)
    _error_checks(rows, tmp_path)
    assert any("game 1 failed" in rec.getMessage() and rec.exc_info for rec in caplog.records)
    monkeypatch.setattr(engine_games, "play_one", lambda *a: pytest.fail("replayed"))
    again = play_engine_games(ROCKS, BUGGY, 3, 7, tmp_path, procs=1)  # resume skips the error row too
    assert [r["reason"] for r in again] == [r["reason"] for r in rows]


def test_a_failing_game_is_an_error_row_in_the_pool(tmp_path):
    import signal

    def timed_out(*_):
        raise TimeoutError("the pool hung on a failed game")

    old = signal.signal(signal.SIGALRM, timed_out)
    signal.alarm(90)
    try:
        rows = play_engine_games(ROCKS, BUGGY, 3, 7, tmp_path, procs=2, _play=panics_on_game_1)
    finally:
        signal.alarm(0)
        signal.signal(signal.SIGALRM, old)
    _error_checks(rows, tmp_path)


# --- F5: the same game twice -------------------------------------------------------------------------------------

SAMPLING_ROCKS = AgentSpec("net", CKPT / "rocks@600.pt", "rocks")  # not greedy: both sides sample


def test_a_game_repeats_move_for_move_with_both_sides_sampling(tmp_path):
    import torch
    runs = []
    for n, torch_seed in enumerate((11, 22)):  # a fresh process would start torch's global RNG from anywhere
        torch.manual_seed(torch_seed)
        out = tmp_path / str(n)
        rows = play_engine_games(SAMPLING_ROCKS, BUGGY, 2, 13, out, procs=1)
        recs = [load_record(out / f"{r['game']}.json.gz") for r in rows if r["winner"] is not None]
        runs.append(([(r["game"], r["winner"], r["reason"]) for r in rows],
                     [[(m["step"], m["chosen"]) for m in rec.moves] for rec in recs]))
    assert runs[0][0] == runs[1][0] and runs[0][1] == runs[1][1] and runs[0][1]


# --- F3: knobs and the run's configuration -----------------------------------------------------------------------

def _look(**kw):
    return AgentSpec("lookahead", CKPT / "rocks@600.pt", "rocks", passes=2, k=2, **kw)


def test_knobs_are_applied_to_every_lookahead_agent_and_unknown_names_are_refused(tmp_path):
    knobs = {"margin": 0.11, "lethal_slack_games": 5, "lethal_worlds": 9}
    r = engine_games._Runner(_look(), _look(), 1, tmp_path, CKPT / "buggy_user@600.pt", knobs=knobs)
    for agent in r.agents:
        f = agent.cfg.flat
        assert (f.k, f.margin, f.lethal_slack_games, f.lethal_worlds, f.node_cap) == (2, 0.11, 5, 9, 5000)
    with pytest.raises(ValueError, match="lethal_slak"):
        engine_games.load_knobs_dict({"lethal_slak": 3})


def test_the_knobs_option_reads_a_json_file_of_flat_config_fields(tmp_path, capsys):
    f = tmp_path / "knobs.json"
    f.write_text(json.dumps({"margin": 0.2, "bogus_knob": 1}))
    with pytest.raises(SystemExit):
        engine_games.main(["--a", f"net:{CKPT}/rocks@600.pt:rocks", "--b", f"net:{CKPT}/buggy_user@600.pt:buggy_user",
                           "--games", "1", "--seed", "1", "--out", str(tmp_path / "o"), "--knobs", str(f)])
    assert "bogus_knob" in capsys.readouterr().err and not (tmp_path / "o").exists()
    with pytest.raises(SystemExit):  # a relative path is refused too
        engine_games.main(["--a", f"net:{CKPT}/rocks@600.pt:rocks", "--b", f"net:{CKPT}/buggy_user@600.pt:buggy_user",
                           "--games", "1", "--seed", "1", "--out", str(tmp_path / "o"), "--knobs", "k.json"])
    f.write_text(json.dumps({"margin": 0.2}))
    assert engine_games.read_knobs(f) == {"margin": 0.2}


def test_the_config_is_written_before_the_first_game_and_resume_refuses_a_different_one(tmp_path, short_games,
                                                                                     monkeypatch):
    out = tmp_path / "out"
    seen = []
    monkeypatch.setattr(engine_games, "play_one", lambda r, i: (seen.append((out / "config.json").exists()),
                                                                 REAL_PLAY_ONE(r, i))[1])
    play_engine_games(ROCKS, BUGGY, 1, 9, out, procs=1, knobs={"margin": 0.3})
    assert seen == [True]
    cfg = json.loads((out / "config.json").read_text())
    assert cfg["seed"] == 9 and cfg["max_decisions"] == 30 and cfg["knobs"] == {"margin": 0.3}
    assert cfg["a"]["deck"] == "rocks" and cfg["b"]["deck"] == "buggy_user"
    assert cfg["guess_net"].endswith("buggy_user@600.pt")
    look = tmp_path / "look"
    play_engine_games(_look(), BUGGY, 1, 9, look, procs=1, knobs={"margin": 0.3}, guess_checkpoint=CKPT / "buggy_user@600.pt")
    cfg = json.loads((look / "config.json").read_text())
    assert cfg["flat"]["a"]["margin"] == 0.3 and cfg["flat"]["a"]["k"] == 2 and cfg["flat"]["b"] is None
    assert cfg["lookahead"]["a"]["flat"] == cfg["flat"]["a"] and cfg["lookahead"]["b"] is None
    # resuming with the same configuration is fine; a different seed, spec, knob or cap is refused, and named
    play_engine_games(ROCKS, BUGGY, 2, 9, out, procs=1, knobs={"margin": 0.3})
    with pytest.raises(RuntimeError, match="seed"):
        play_engine_games(ROCKS, BUGGY, 2, 10, out, procs=1, knobs={"margin": 0.3})
    with pytest.raises(RuntimeError, match=r"a\.deck|a\.greedy"):
        play_engine_games(AgentSpec("net", CKPT / "rocks@600.pt", "rocks"), BUGGY, 2, 9, out, procs=1,
                          knobs={"margin": 0.3})
    with pytest.raises(RuntimeError, match="knobs"):
        play_engine_games(ROCKS, BUGGY, 2, 9, out, procs=1, knobs={"margin": 0.4})
    monkeypatch.setattr(engine_games, "MAX_DECISIONS", 31)
    with pytest.raises(RuntimeError, match="max_decisions"):
        play_engine_games(ROCKS, BUGGY, 2, 9, out, procs=1, knobs={"margin": 0.3})


# --- F6: no wheel, no run ----------------------------------------------------------------------------------------

def test_a_missing_wheel_refuses_the_run_instead_of_writing_error_rows(tmp_path, monkeypatch):
    from optcg_ai import engine_link
    monkeypatch.setattr(engine_link, "available", lambda: False)
    with pytest.raises(RuntimeError, match=r"uv pip install --offline .*\.whl"):
        play_engine_games(ROCKS, BUGGY, 1, 1, tmp_path / "x", procs=1)
    assert not (tmp_path / "x").exists()  # nothing was written, so a rerun starts clean
    with pytest.raises(SystemExit, match="uv pip install --offline"):
        engine_games.main(["--a", f"net:{CKPT}/rocks@600.pt:rocks", "--b", f"net:{CKPT}/buggy_user@600.pt:buggy_user",
                           "--games", "1", "--seed", "1", "--out", str(tmp_path / "y")])
