"""The measurement tools: win rates and their agreement, the leaf check, the knob rules, speed, the report writer."""
from __future__ import annotations

import json
import math
from collections import defaultdict

import pytest

optcg_engine = pytest.importorskip("optcg_engine", exc_type=ImportError)  # the module skips without the wheel

from optcg_ai import engine_games
from optcg_ai.engine_link import SeatOnly
from optcg_ai.lookahead import measure
from optcg_ai.lookahead.guesses import Guess
from optcg_ai.lookahead.measure import agree, knobs_from, leaf_check, rate, speed, write_report
from optcg_ai.lookahead.playout import Horizon


def row(game, a_seat, winner, reason="win"):
    return {"game": game, "a_seat": a_seat, "first": 0, "winner": winner, "fallbacks": 0, "seconds": 1.0,
            "reason": reason}


def test_rate_counts_only_finished_games():
    rows = [row(0, 0, 0), row(1, 1, 0), row(2, 0, 0), row(3, 1, 1),  # a wins games 0, 2, 3; b wins game 1
            row(4, 0, None, "decision_cap"), row(5, 1, None, "no_result"), row(6, 0, None, "error: Panic: x")]
    p, n, se = rate(rows, "a")
    assert (p, n) == (0.75, 4) and se == pytest.approx(math.sqrt(0.75 * 0.25 / 4))
    pb, nb, seb = rate(rows, "b")
    assert (pb, nb) == (0.25, 4) and seb == pytest.approx(se)
    assert rate([row(0, 0, None, "decision_cap")], "a")[1] == 0
    with pytest.raises(ValueError):
        rate(rows, "c")


def test_agree_uses_two_standard_errors_of_the_difference():
    assert agree(0.175, 1000, 0.15, 1000)[2] is True
    assert agree(0.25, 1000, 0.15, 1000)[2] is False
    diff, se, _ = agree(0.25, 1000, 0.15, 1000)
    assert diff == pytest.approx(0.10)
    assert se == pytest.approx(math.sqrt(0.25 * 0.75 / 1000 + 0.15 * 0.85 / 1000))


def bins(errors):
    """Five calibration bins whose mean score is `e` away from their mean outcome (bin centers -0.8 .. 0.8)."""
    centers = [-0.8, -0.4, 0.0, 0.4, 0.8]
    return [{"lo": c - 0.2, "hi": c + 0.2, "center": c, "n": 10, "mean_score": c, "mean_outcome": c + e,
             "error": abs(e)} for c, e in zip(centers, errors)]


def leaf_with(sd=None, errors=(0, 0, 0, 0, 0), diffs=(0,)):
    return {"types": {"all": {"worlds_sd": sd or {}, "calibration": bins(errors), "forced_diffs": list(diffs)}}}


def test_knobs_follow_the_rules():
    # worlds: the smallest of 16, 32, 64 whose between-set SD is at most 0.05
    k = knobs_from(leaf_with({"16": 0.08, "32": 0.05, "64": 0.02}))
    assert k["worlds"] == 32
    assert knobs_from(leaf_with({"16": 0.04, "32": 0.03, "64": 0.01}))["worlds"] == 16
    assert knobs_from(leaf_with({"16": 0.2, "32": 0.1, "64": 0.0501}))["worlds"] == 64
    # margin: at least 0.05, else the mean absolute calibration error over the bins with |score| < 0.5
    # (the bins centred on -0.4, 0 and 0.4: errors 0.2, 0.1 and 0.3 -> mean 0.2; the outer bins are ignored)
    k = knobs_from(leaf_with(errors=(0.9, 0.2, -0.1, 0.3, 0.9)))
    assert k["margin"] == pytest.approx(0.2)
    assert knobs_from(leaf_with(errors=(0.9, 0.01, 0.0, 0.02, 0.9)))["margin"] == 0.05
    # lethal slack: the 95th percentile of the forced-win count difference, rounded up
    # the percentile is numpy's linear one: for 90 zeros, 5 ones and 5 threes it is 1.1, rounded up to 2
    assert knobs_from(leaf_with(diffs=[0] * 90 + [1] * 5 + [3] * 5))["lethal_slack"] == 2
    assert knobs_from(leaf_with(diffs=[0] * 80 + [2] * 20))["lethal_slack"] == 2
    assert knobs_from(leaf_with(diffs=[0] * 100))["lethal_slack"] == 0
    assert knobs_from(leaf_with(diffs=[0.0, 0.0, 0.0, 0.0, 0.5]))["lethal_slack"] == 1  # rounded up


def test_knobs_say_so_when_the_leaf_lacks_what_a_rule_needs():
    k = knobs_from(leaf_with({"16": 0.3, "32": 0.2, "64": 0.1}))  # no size reaches 0.05
    assert k["worlds"] == 64 and any("worlds" in n and "0.05" in n for n in k["notes"])
    k = knobs_from(leaf_with({}))  # no SDs at all
    assert k["worlds"] == 64 and any("worlds" in n for n in k["notes"])
    k = knobs_from({"types": {"all": {"worlds_sd": {"16": 0.01}, "calibration": [], "forced_diffs": []}}})
    assert k["worlds"] == 16 and k["margin"] == 0.05 and k["lethal_slack"] == 2
    assert any("margin" in n for n in k["notes"]) and any("slack" in n for n in k["notes"])
    assert knobs_from(leaf_with({"16": 0.01}))["notes"] == []  # nothing missing, nothing said


def test_write_report_writes_markdown(tmp_path):
    path = tmp_path / "sub" / "report.md"
    write_report(path, "Look-ahead", [("Win rates", "a 0.5"), ("Speed", "10 passes/s")])
    assert path.read_text() == "# Look-ahead\n\n## Win rates\n\na 0.5\n\n## Speed\n\n10 passes/s\n"


@pytest.fixture
def short_games(monkeypatch):
    monkeypatch.setattr(engine_games, "MAX_DECISIONS", 70)


def test_leaf_check_scores_and_finishes_the_same_copy(tmp_path, short_games, monkeypatch):
    calls = []  # (horizon, [guess ids], [moves already played in each guess])
    applied = defaultdict(int)
    real_apply, real_playout = Guess.apply, measure.playout_many

    def counting_apply(self, index):
        applied[id(self)] += 1
        return real_apply(self, index)

    def spy_playout(guesses, players, rocks_seat, horizon=Horizon.NEXT_ROCKS_TURN, *a, **k):
        calls.append((horizon, [id(g) for g in guesses], [applied[id(g)] for g in guesses], list(guesses)))
        return real_playout(guesses, players, rocks_seat, horizon, *a, **k)

    sources = []
    real_deal = measure.deal
    monkeypatch.setattr(Guess, "apply", counting_apply)
    monkeypatch.setattr(measure, "playout_many", spy_playout)
    monkeypatch.setattr(measure, "deal", lambda src, *a, **k: (sources.append(src), real_deal(src, *a, **k))[1])

    leaf = leaf_check(games=2, every=10, worlds=2, seed=3, out=tmp_path, set_size=2)

    allr = leaf["types"]["all"]
    assert leaf["errors"] == 0 and allr["n_decisions"] >= 1 and allr["n_worlds"] >= 1
    assert set(leaf["types"]) == {"own", "block", "counter", "all"}
    # the copies that were scored are the very ones that were finished: same Guess objects, already advanced
    finishes = [c for c in calls if c[0] is Horizon.GAME_END]
    assert finishes
    for _, ids, before, guesses in finishes:
        scored = [c for c in calls if c[0] is Horizon.NEXT_ROCKS_TURN and c[1] == ids]
        assert len(scored) == 1 and scored[0][3] == guesses  # the same objects, in the same order
        assert all(b >= 1 for b in before)  # not fresh: the candidate move was played, then the play-out went on
    # every dealt copy came from a seat-only source, never from the full game
    assert sources and all(isinstance(s, SeatOnly) for s in sources)
    # the outputs: one results line per game, the summary on disk
    assert len((tmp_path / "results.jsonl").read_text().splitlines()) == 2
    assert json.loads((tmp_path / "leaf_check.json").read_text()) == json.loads(json.dumps(leaf))
    # scores and outcomes are in range and the statistics are consistent with them
    for line in (tmp_path / "leaf_worlds.jsonl").read_text().splitlines():
        w = json.loads(line)
        assert -1.0 <= w["score"] <= 1.0 and w["outcome"] in (-1.0, 1.0)
        assert w["type"] in ("own", "block", "counter")
    assert 0.0 <= allr["accuracy"] <= 1.0
    assert len(allr["calibration"]) == 5 and sum(b["n"] for b in allr["calibration"]) == allr["n_worlds"]
    assert set(allr["worlds_sd"]) == {"1", "2", "4"}  # sets of 2: halves of 1, the sets themselves, doubled


def test_a_copy_that_cannot_play_the_net_move_is_dropped_and_counted(tmp_path, short_games, monkeypatch):
    plays = []  # (horizon, how many copies went into the play-out)
    real_playout, real_match = measure.playout_many, measure.match_action
    calls = {"n": 0}

    def spy_playout(guesses, players, rocks_seat, horizon=Horizon.NEXT_ROCKS_TURN, *a, **k):
        plays.append((horizon, len(guesses)))
        return real_playout(guesses, players, rocks_seat, horizon, *a, **k)

    def first_match_fails(actions, action):  # the very first copy of the run can't be matched
        calls["n"] += 1
        return None if calls["n"] == 1 else real_match(actions, action)

    monkeypatch.setattr(measure, "playout_many", spy_playout)
    monkeypatch.setattr(measure, "match_action", first_match_fails)
    leaf = leaf_check(games=1, every=10, worlds=2, seed=3, out=tmp_path, set_size=2)
    first_leaf = next(p for p in plays if p[0] is Horizon.NEXT_ROCKS_TURN)
    assert first_leaf[1] == 1  # the unmatched copy never reached the play-out (it would have played another move)
    allr = leaf["types"]["all"]
    assert allr["unmatched_leaf"] == 1 and allr["unmatched_candidates"] == 0
    assert sum(leaf["types"][t]["unmatched_leaf"] for t in ("own", "block", "counter")) == 1
    assert leaf["errors"] == 0
    assert len((tmp_path / "leaf_worlds.jsonl").read_text().splitlines()) == allr["n_worlds"]


def test_an_unmatched_candidate_copy_is_counted_and_an_engine_error_is_not_swallowed(tmp_path, short_games,
                                                                                    monkeypatch):
    real_match = measure.match_action
    seen = {"n": 0}

    def fail_on_candidates(actions, action):  # calls 1-2 are the leaf copies; the third is a candidate copy
        seen["n"] += 1
        return None if seen["n"] == 3 else real_match(actions, action)

    monkeypatch.setattr(measure, "match_action", fail_on_candidates)
    leaf = leaf_check(games=1, every=10, worlds=2, seed=3, out=tmp_path / "a", set_size=2)
    assert leaf["types"]["all"]["unmatched_candidates"] == 1 and leaf["errors"] == 0
    monkeypatch.undo()

    real_apply, fired = Guess.apply, []

    def boom(self, index):
        if not fired:
            fired.append(1)
            raise RuntimeError("engine refused")
        return real_apply(self, index)

    monkeypatch.setattr(Guess, "apply", boom)
    leaf = leaf_check(games=1, every=10, worlds=2, seed=3, out=tmp_path / "b", set_size=2)
    assert leaf["errors"] >= 1 and "engine refused" in leaf["error_messages"][0]


def test_leaf_check_writes_each_decisions_rows_as_it_goes_and_refuses_a_used_directory(tmp_path, short_games,
                                                                                    monkeypatch):
    real = measure._LeafAgent._observe
    seen = {"calls": 0, "lines_before_second": None}

    def crash_on_the_second(self, ctx, kind, probs, idx):
        seen["calls"] += 1
        if seen["calls"] == 2:
            seen["lines_before_second"] = len((tmp_path / "run" / "leaf_worlds.jsonl").read_text().splitlines())
            raise KeyboardInterrupt  # a crash: nothing after this runs
        return real(self, ctx, kind, probs, idx)

    monkeypatch.setattr(measure._LeafAgent, "_observe", crash_on_the_second)
    with pytest.raises(KeyboardInterrupt):
        leaf_check(games=2, every=3, worlds=2, seed=3, out=tmp_path / "run", set_size=2)
    assert seen["lines_before_second"] and seen["lines_before_second"] > 0  # the first decision's rows were on disk
    assert not (tmp_path / "run" / "leaf_check.json").exists()
    monkeypatch.undo()
    with pytest.raises(ValueError, match="run"):  # a directory that already holds files is refused, and untouched
        leaf_check(games=1, every=3, worlds=2, seed=3, out=tmp_path / "run", set_size=2)
    assert (tmp_path / "run" / "leaf_worlds.jsonl").read_text().count("\n") == seen["lines_before_second"]
    (tmp_path / "f.json").write_text("x")
    with pytest.raises(ValueError):  # a file path is not a directory
        leaf_check(games=1, every=3, worlds=2, seed=3, out=tmp_path / "f.json", set_size=2)


def test_the_measure_entry_points_refuse_to_play_without_the_wheel(tmp_path, monkeypatch):
    from optcg_ai import engine_link
    monkeypatch.setattr(engine_link, "available", lambda: False)
    with pytest.raises(RuntimeError, match="uv pip install --offline"):
        leaf_check(games=1, every=3, worlds=2, seed=3, out=tmp_path / "a", set_size=2)
    with pytest.raises(RuntimeError, match="uv pip install --offline"):
        speed(games=1, passes=8, seed=5)
    assert not (tmp_path / "a").exists()


def test_speed_times_the_lethal_check_apart_from_the_playouts(short_games, monkeypatch):
    calls = []
    real_off, real_def = measure.offensive, measure.defensive
    monkeypatch.setattr(measure, "offensive", lambda *a, **k: (calls.append(("own", a, k)), real_off(*a, **k))[1])
    monkeypatch.setattr(measure, "defensive", lambda *a, **k: (calls.append(("def", a, k)), real_def(*a, **k))[1])
    plain = speed(games=1, passes=8, seed=5)
    assert plain["lethal"] is None and not calls  # optional: off by default, so the plain run stays fast
    out = speed(games=1, passes=8, seed=5, lethal=True)
    assert out["passes"] == plain["passes"] and out["shares"].keys() == plain["shares"].keys()
    lethal = out["lethal"]
    assert set(lethal) == {"own", "block", "counter", "all"}
    assert lethal["all"]["count"] == out["decisions"] == len(calls)
    assert sum(lethal[t]["count"] for t in measure.TYPES) == lethal["all"]["count"]
    for kind, args, kw in calls:  # called as the agent calls them: 32 guesses, the node cap, no deadline
        guesses = args[2]
        assert len(guesses) == 32 and args[4] == measure.NODE_CAP
        assert kw.get("deadline") is None
    for t, row in lethal.items():
        assert set(row) == {"count", "mean", "p95", "max", "unknown_rate"}
        if row["count"]:
            assert 0 < row["mean"] <= row["max"] and row["mean"] <= row["p95"] <= row["max"]
            assert 0.0 <= row["unknown_rate"] <= 1.0
        else:
            assert row["mean"] is None and row["max"] is None


def test_forced_diffs_use_known_results_and_report_the_unknowns_beside_them():
    from optcg_ai.lookahead.lethal import LethalResult

    def res(counts, unknown_by):
        return LethalResult([], [], counts, sum(unknown_by.values()), None, 0, unknown_by)

    sets = [res({4: 5, 7: 2}, {4: 0, 7: 9}), res({4: 3, 7: 0}, {4: 1, 7: 0})]
    diffs, unknown = measure._forced_diffs(sets, [4, 7])
    assert diffs == [2, 2]  # known forced wins only, set against set
    assert unknown == [1, 9]  # the searches that hit the cap, per candidate, over both sets


def test_the_decision_type_comes_from_the_phase():
    t = measure.decision_type
    assert t({"turn_player": 0, "turn": 3, "phase": "PlayerTurn_Action"}, 0) == "own"
    assert t({"turn_player": 1, "turn": 3, "phase": "Attack_WaitOnBlocker"}, 0) == "block"
    assert t({"turn_player": 1, "turn": 3, "phase": "Attack_BeforeBlocker"}, 0) == "block"
    assert t({"turn_player": 1, "turn": 3, "phase": "Attack_WaitOnCounters"}, 0) == "counter"
    assert t({"turn_player": 1, "turn": 3, "phase": "Life_ActivateTrigger"}, 0) is None
    assert t({"turn_player": 0, "turn": 0, "phase": "Start_WaitOnMulliganChoice"}, 0) is None


def test_speed_splits_the_time(short_games):
    out = speed(games=1, passes=8, seed=5)
    assert out["passes"] > 0 and out["decisions"] >= 1 and out["passes_per_second"] > 0
    shares = out["shares"]
    assert set(shares) == {"engine", "view", "net"}
    assert sum(shares.values()) == pytest.approx(1.0, abs=1e-6) and all(0 <= s <= 1 for s in shares.values())
    assert 0 <= out["untimed_share"] < 1
    assert out["seconds"] == pytest.approx(out["engine_seconds"] + out["view_seconds"] + out["net_seconds"]
                                          + out["untimed_share"] * out["seconds"], rel=1e-6)
    print(f"speed: {out['passes_per_second']:.1f} passes/s, shares {shares}, untimed {out['untimed_share']:.2f}")
