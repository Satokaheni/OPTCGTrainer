"""The training report Zach reads before the next play batch or any overnight run."""
import shutil
from pathlib import Path

from optcg_ai import report
from optcg_ai.report import write_training_report
from optcg_ai.train import Trainer, parse_args
from tests.test_misplays import RECS


def _runs(tmp_path: Path) -> None:
    """A tiny new run "t" with two of his games, and an "old" rocks_v1 whose update-127 players are copies of it."""
    Trainer(parse_args(["--run", "t", "--runs-dir", str(tmp_path), "--d-model", "16", "--layers", "1"]))
    old = tmp_path / "rocks_v1" / "checkpoints"
    old.mkdir(parents=True)
    for p in ("rocks", "buggy_user"):
        shutil.copy(tmp_path / "t" / "checkpoints" / f"{p}@latest.pt", old / f"{p}@127.pt")
    games = tmp_path / "t" / "human_games"
    games.mkdir()
    for r in sorted((Path(__file__).parent / "fixtures" / "human_games_v1").glob("*.json"))[:2]:
        shutil.copy(r, games / r.name)


def stub_measurements(monkeypatch, new_buggy: float, new_rocks: float, old_buggy: float = 0.11):
    def fake(a, b, a_deck, b_deck, games, workers=4, log_dir=None):
        if a_deck == "buggy_user":
            return (old_buggy if "rocks_v1" in str(a) else new_buggy), games
        return new_rocks, games
    monkeypatch.setattr(report, "measure_winrate", fake)
    monkeypatch.setattr(report, "record_games",
                        lambda a, b, a_deck, b_deck, games, out_dir, workers=4, on_record=None: RECS[:2])


def test_report_sections_and_verdict(tmp_path, monkeypatch):
    _runs(tmp_path)
    stub_measurements(monkeypatch, new_buggy=0.12, new_rocks=0.90)
    text = write_training_report("t", runs_dir=tmp_path).read_text()
    for heading in ("Self-play", "New against old", "Today's level", "Misplays", "Alvida", "Sureness", "Card text"):
        assert heading in text, heading
    assert "Today's level: reached" in text
    assert "new Buggy against old Rocks: 12%" in text and "new Rocks against old Buggy: 90%" in text
    assert "old Buggy against old Rocks: 11%" in text
    assert "trained on these: may be memory" in text


def test_report_says_not_reached_when_buggy_is_short(tmp_path, monkeypatch):
    _runs(tmp_path)
    stub_measurements(monkeypatch, new_buggy=0.10, new_rocks=0.95)
    text = write_training_report("t", runs_dir=tmp_path).read_text()
    assert "Today's level: not reached: Zach decides whether to train on" in text


def test_report_counts_misplays_as_n_of_m(tmp_path, monkeypatch):
    _runs(tmp_path)
    stub_measurements(monkeypatch, new_buggy=0.12, new_rocks=0.90)
    text = write_training_report("t", runs_dir=tmp_path).read_text()
    assert "DON on a card that already attacked" in text and " of " in text


def test_recorded_games_stream_out_instead_of_piling_up():
    import asyncio
    from optcg_ai.protocol import Decision, GameEnd
    from optcg_ai.server import Matchup

    class Inner:
        def begin_game(self, worker, m):
            pass

        async def act(self, worker, d):
            return 0

        def end_game(self, worker, e):
            pass

        def abort_game(self, worker, game, reason):
            pass

    got = []
    policy = report._RecordingPolicy(Inner(), "rocks", on_record=got.append)
    policy.begin_game(0, Matchup(game=1, deck_a="buggy_user", deck_b="rocks", agents=("buggy_user", "rocks"),
                                 mode="eval"))
    asyncio.run(policy.act(0, Decision(game=1, step=0, actor=0, state={}, log=[], actions=[{"kind": "end_turn"}],
                                       last_noop=False)))
    policy.end_game(0, GameEnd(game=1, winner=0, turns=1, reason="win", decisions=1, forced=0, noops=0))
    assert len(got) == 1 and policy.records == [] and policy.moves == {}


def test_a_game_summary_adds_up_like_counting_all_games_at_once():
    from optcg_ai.misplays import alvida_checks, count_misplays
    from optcg_ai.report import BUGGY, META, GameSummary, _seat_of
    from optcg_ai.cards import CardDB
    from optcg_ai.train import REPO
    summary = GameSummary(CardDB.from_dump(REPO / "data" / "cards_dump.jsonl"))
    for rec in RECS:
        summary.add(rec)
    assert summary.misplays[META] == count_misplays(RECS, _seat_of(META))
    assert summary.misplays[BUGGY] == count_misplays(RECS, _seat_of(BUGGY))
    assert summary.alvida == alvida_checks(RECS, _seat_of(BUGGY)) and summary.games == len(RECS)
    assert summary.decisions


# --- ranked section and the training-alone baseline (Task 6) -----------------------------------------------------
# The header and "New against old" lines of the real rocks_v3 reports, copied verbatim (no player names).
REAL_SECTIONS = {
    "2026-11-08-1449": (
        "# Training report 2026-11-08-1449 (rocks_v3 against rocks_v2@194)\n\n## New against old\n\n"
        "- new Buggy against old Rocks: 22% (±6), 198 games\n"
        "- new Rocks against old Buggy: 77% (±6), 200 games\n"
        "- old Buggy against old Rocks: 24% (±6), 200 games\n"),
    "2026-11-08-1902": (
        "# Training report 2026-11-08-1902 (rocks_v3 against rocks_v3@50)\n\n## New against old\n\n"
        "- new Buggy against old Rocks: 22% (±6), 200 games\n"
        "- new Rocks against old Buggy: 92% (±4), 200 games\n"
        "- old Buggy against old Rocks: 14% (±5), 200 games\n"),
    "2026-11-09-1233": (
        "# Training report 2026-11-09-1233 (rocks_v3 against rocks_v3@100)\n\n## New against old\n\n"
        "- new Buggy against old Rocks: 10% (±4), 200 games\n"
        "- new Rocks against old Buggy: 88% (±5), 200 games\n"
        "- old Buggy against old Rocks: 12% (±5), 200 games\n"),
    "2026-11-13-2219": (
        "# Training report 2026-11-13-2219 (rocks_v3 against rocks_v3@200)\n\n## New against old\n\n"
        "- new Buggy against old Rocks: 19% (±5), 200 games\n"
        "- new Rocks against old Buggy: 92% (±4), 200 games\n"
        "- old Buggy against old Rocks: 13% (±5), 200 games\n"),
    "2026-11-14-0542": (
        "# Training report 2026-11-14-0542 (rocks_v3 against rocks_v3@300)\n\n## New against old\n\n"
        "- new Buggy against old Rocks: 10% (±4), 200 games\n"
        "- new Rocks against old Buggy: 91% (±4), 200 games\n"
        "- old Buggy against old Rocks: 13% (±5), 200 games\n"),
    "2026-11-14-1638": (
        "# Training report 2026-11-14-1638 (rocks_v3 against rocks_v3@400)\n\n## New against old\n\n"
        "- new Buggy against old Rocks: 20% (±6), 200 games\n"
        "- new Rocks against old Buggy: 88% (±4), 200 games\n"
        "- old Buggy against old Rocks: 12% (±4), 200 games\n"),
    "2026-11-14-2254": (
        "# Training report 2026-11-14-2254 (rocks_v3 against rocks_v3@500)\n\n## New against old\n\n"
        "- new Buggy against old Rocks: 24% (±6), 200 games\n"
        "- new Rocks against old Buggy: 86% (±5), 200 games\n"
        "- old Buggy against old Rocks: 22% (±6), 200 games\n"),
}


def _real_sections(tmp_path: Path) -> Path:
    out = tmp_path / "reports"
    out.mkdir()
    for name, text in REAL_SECTIONS.items():
        (out / f"{name}.md").write_text(text)
    return out


def test_drift_baseline_reads_the_runs_own_earlier_reports(tmp_path):
    reports = _real_sections(tmp_path)
    # the 2026-11-08-1449 report is "rocks_v3 against rocks_v2@194": another run's players, never in the baseline
    assert "rocks_v2@194" in (reports / "2026-11-08-1449.md").read_text()
    (reports / "2026-11-15-0900.md").write_text(
        "# Training report 2026-11-15-0900 (rocks_v3 against rocks_v3@600)\n\n## New against old\n\n"
        "- new Buggy against old Rocks: 30% (±6), 200 games\n- new Rocks against old Buggy: 70% (±6), 200 games\n"
        "- old Buggy against old Rocks: 10% (±4), 200 games\n")
    got = report.drift_baseline(reports, "rocks_v3", before=600)
    assert [u for u, _, _ in got] == [50, 100, 200, 300, 400, 500]
    assert [b for _, b, _ in got] == [8, -2, 6, -3, 8, 2]
    assert [r for _, _, r in got] == [6, 0, 5, 4, 0, 8]
    assert report.drift_baseline(reports, "rocks_v3", before=601)[-1] == (600, 20, -20)


def test_drift_verdict_needs_more_than_the_range_plus_noise():
    base = [-3, 8]
    assert report.drift_verdict(15, base, 6) == "gain beyond training alone"
    assert report.drift_verdict(14, base, 6) == "no clear change"
    assert report.drift_verdict(-10, base, 6) == "weaker than training alone"
    assert report.drift_verdict(-9, base, 6) == "below training alone's range (within noise)"
    assert report.drift_verdict(-4, base, 6) == "below training alone's range (within noise)"
    assert report.drift_verdict(-3, base, 6) == "no clear change"


def _ranked_sets():
    from tests.test_train import fake_ranked_set
    return {"rocks": fake_ranked_set(), "buggy_user": fake_ranked_set()}


def _mark_ranked(tmp_path: Path, ranked_from: int | None = 5) -> None:
    import json
    path = tmp_path / "t" / "state.json"
    state = json.loads(path.read_text())
    state["ranked_from"] = ranked_from
    state["config"]["ranked"] = str(tmp_path / "ranked")
    path.write_text(json.dumps(state))


def test_report_has_the_ranked_sections_after_ranked_training(tmp_path, monkeypatch):
    _runs(tmp_path)
    _mark_ranked(tmp_path)
    loads = []
    monkeypatch.setattr(report, "load_ranked", lambda *a, **k: loads.append(a) or _ranked_sets())
    stub_measurements(monkeypatch, new_buggy=0.12, new_rocks=0.90)
    reports = tmp_path / "t" / "reports"
    reports.mkdir()
    (reports / "2026-01-01-0000.md").write_text(
        "# Training report 2026-01-01-0000 (t against t@3)\n\n## New against old\n\n"
        "- new Buggy against old Rocks: 20% (±6), 200 games\n- new Rocks against old Buggy: 80% (±6), 200 games\n"
        "- old Buggy against old Rocks: 15% (±5), 200 games\n")
    text = write_training_report("t", runs_dir=tmp_path).read_text()
    assert "## Ranked games (held back)" in text and "## Against training alone" in text
    assert loads and str(loads[0][0]) == str(tmp_path / "ranked")
    assert "| main |" in text and "| all |" in text and "Winner guess" in text
    assert "- against t@3: Buggy +5, Rocks -5" in text
    assert "new Buggy:" in text and "new Rocks:" in text
    assert ("- new Buggy: +1 points (training alone: 5 to 5; noise ±6): "
            "below training alone's range (within noise)") in text
    assert "- new Rocks: +1 points (training alone: -5 to -5; noise ±6): no clear change" in text
    # the held-back sets' sizes, the winner guess with its count, the training sample next to the held-back games
    assert "Rocks: 2 held-back games, 3 seats" in text and "Buggy: 2 held-back games, 3 seats" in text
    table = [l for l in text.splitlines() if l.startswith("| ")]
    head = next(l for l in table if l.startswith("| Decision"))
    assert head.count("training sample") == 2 and "new Rocks" in head and "old Buggy" in head
    winner = next(l for l in table if l.startswith("| Winner guess"))
    import re
    assert len(re.findall(r"\d+% \(\d+ of 4\)", winner)) == 6
    assert "small" in text and "noise" in text


def test_no_ranked_sections_without_ranked_from(tmp_path, monkeypatch):
    _runs(tmp_path)
    monkeypatch.setattr(report, "load_ranked", lambda *a, **k: (_ for _ in ()).throw(AssertionError("loaded")))
    stub_measurements(monkeypatch, new_buggy=0.12, new_rocks=0.90)
    text = write_training_report("t", runs_dir=tmp_path).read_text()
    assert "Ranked games" not in text and "Against training alone" not in text
