"""The play session end to end on the real sim: a stand-in plays Zach's seat for two games headless."""
import json

import pytest

from optcg_ai.play import main as play_main
from optcg_ai.train import Trainer, parse_args


@pytest.mark.sim
def test_play_session_smoke(tmp_path):
    Trainer(parse_args(["--run", "p", "--runs-dir", str(tmp_path), "--d-model", "16", "--layers", "1"]))
    code = play_main(["--run", "p", "--runs-dir", str(tmp_path), "--games", "2", "--scripted-human", "4",
                      "--headless", "--ai-delay-ms", "0", "--measure-games", "4", "--you-bc-epochs", "8",
                      "--bc-batch", "8"])
    run = tmp_path / "p"
    assert code == 0
    records = sorted(run.glob("human_games/*.json"))
    assert len(records) == 2
    first = [json.loads(p.read_text()) for p in records]
    assert [r["first"] for r in first] == [0, 1], "Zach goes first in game 1, second in game 2"
    assert all(any(m["by"] == "human" for m in r["moves"]) and any(m["by"] == "ai" for m in r["moves"]) for r in first)
    assert len(json.loads((run / "play_record.json").read_text())) == 2
    assert (run / "checkpoints" / "you@latest.pt").exists()
    assert all(m.get("logp") is not None for r in first for m in r["moves"] if m["by"] == "ai")
    admission = json.loads((run / "checkpoints" / "you_admission.json").read_text())
    assert len(admission["games"]) == 2 and all(0 < n <= 4 for n in admission["games"])
    assert isinstance(admission["admitted"], bool)
    assert list(run.glob("sessions/*.md")), "the session report"


@pytest.mark.sim
def test_measure_winrate_plays_real_games(tmp_path):
    from optcg_ai.play import measure_winrate
    Trainer(parse_args(["--run", "m", "--runs-dir", str(tmp_path), "--d-model", "16", "--layers", "1"]))
    ckpts = tmp_path / "m" / "checkpoints"
    rate, finished = measure_winrate(ckpts / "buggy_user@latest.pt", ckpts / "rocks@latest.pt", "buggy_user", "rocks",
                                     games=10, workers=2)
    assert 0 < finished <= 10 and 0.0 <= rate <= 1.0
