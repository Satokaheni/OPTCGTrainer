import json
import math
import subprocess
from pathlib import Path

import pytest

from optcg_ai import sim_reference


def _pgrep(monkeypatch, stdout: str):
    calls = []

    def fake_run(cmd, **kw):
        calls.append(cmd)
        return subprocess.CompletedProcess(cmd, 0 if stdout else 1, stdout=stdout, stderr="")

    monkeypatch.setattr(sim_reference.subprocess, "run", fake_run)
    return calls


def _fake_measure(monkeypatch, winners_by_opp):
    """measure_winrate faked: writes Rocks's games (as the real one does into results_out) and records the calls."""
    seen = []

    def fake(a_ckpt, b_ckpt, a_deck, b_deck, games, workers=4, log_dir=None, greedy=frozenset(), results_out=None):
        seen.append({"b": Path(b_ckpt).name, "a_deck": a_deck, "b_deck": b_deck, "games": games, "greedy": greedy})
        wins = winners_by_opp[Path(b_ckpt).parent.parent.name]
        rows = [{"game": i, "rocks_seat": i % 2, "first": None, "winner": (i % 2) if w else 1 - (i % 2)}
                for i, w in enumerate(wins)]
        Path(results_out).write_text("".join(json.dumps(r) + "\n" for r in rows))
        return (sum(wins) / len(wins) if wins else None), len(wins)

    monkeypatch.setattr(sim_reference.play, "measure_winrate", fake)
    return seen


def test_the_reference_refuses_while_a_sim_runs(monkeypatch, tmp_path, capsys):
    _pgrep(monkeypatch, "4242\n")
    seen = _fake_measure(monkeypatch, {})
    out = tmp_path / "ref" / "sim_reference.json"
    assert sim_reference.main(["--games", "4", "--out", str(out)]) != 0
    text = capsys.readouterr().out
    assert "sim is running" in text and "nothing was started" in text
    assert "local_0042c944-7fd6-45eb-9f9d-baa5e140e1ab" in text and "Taking the sim" in text
    assert seen == [] and not out.parent.exists()


def test_a_relative_out_is_refused(monkeypatch, tmp_path):
    calls = _pgrep(monkeypatch, "")
    seen = _fake_measure(monkeypatch, {})
    assert sim_reference.main(["--games", "4", "--out", "sim_reference.json"]) != 0
    assert seen == [] and calls == []


def test_both_matchups_are_measured_and_written(monkeypatch, tmp_path, capsys):
    _pgrep(monkeypatch, "")
    seen = _fake_measure(monkeypatch, {"hunter_v2": [True, True, False, False],  # Rocks wins 2 of 4: opp 0.5
                                       "rocks_v3": [True, True, True, False]})   # opp 0.25
    out = tmp_path / "ref" / "sim_reference.json"
    assert sim_reference.main(["--games", "4", "--out", str(out)]) == 0
    assert [(s["b"], s["a_deck"], s["b_deck"], s["greedy"]) for s in seen] == [
        ("buggy_user@150.pt", "rocks", "buggy_user", frozenset({"rocks"})),
        ("buggy_user@600.pt", "rocks", "buggy_user", frozenset({"rocks"}))]
    got = json.loads(out.read_text())
    assert set(got) == {"hunter", "buggy"}
    assert got["hunter"]["opp_rate"] == 0.5 and got["hunter"]["n"] == 4
    assert got["hunter"]["se"] == pytest.approx(math.sqrt(0.25 / 4)) and len(got["hunter"]["games"]) == 4
    assert got["buggy"]["opp_rate"] == 0.25
    text = capsys.readouterr().out
    assert "local_0042c944-7fd6-45eb-9f9d-baa5e140e1ab" in text and "free" in text


def test_a_matchup_with_no_finished_games_is_null(monkeypatch, tmp_path):
    _pgrep(monkeypatch, "")
    _fake_measure(monkeypatch, {"hunter_v2": [], "rocks_v3": [True, False]})
    out = tmp_path / "sim_reference.json"
    assert sim_reference.main(["--games", "2", "--out", str(out)]) == 0
    got = json.loads(out.read_text())
    assert got["hunter"] == {"opp_rate": None, "n": 0, "se": None, "games": []}
    assert got["buggy"]["n"] == 2


def test_the_sim_is_free_message_prints_even_when_a_matchup_fails(monkeypatch, tmp_path, capsys):
    _pgrep(monkeypatch, "")

    def broken(*a, **kw):
        raise RuntimeError("the sim crashed")

    monkeypatch.setattr(sim_reference.play, "measure_winrate", broken)
    with pytest.raises(RuntimeError, match="the sim crashed"):
        sim_reference.main(["--games", "2", "--out", str(tmp_path / "sim_reference.json")])
    text = capsys.readouterr().out
    assert "The sim is free" in text
    assert text.count("local_0042c944-7fd6-45eb-9f9d-baa5e140e1ab") == 2  # before taking the sim, and after
