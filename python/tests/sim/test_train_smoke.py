import csv
import json
import signal
import subprocess
import sys
import threading
import time
from pathlib import Path

import pytest

from optcg_ai import train
from tests.conftest import SIM_EXE

pytestmark = pytest.mark.sim

SMOKE = ["--workers", "2", "--games-per-update", "4", "--eval-every", "1", "--eval-games", "2",
         "--checkpoint-every", "1", "--d-model", "32", "--layers", "1"]


def rows(path: Path) -> list[dict]:
    return list(csv.DictReader(path.open())) if path.exists() else []


def kill_one_worker(metrics: Path, timeout: float = 300) -> None:
    """After the first update lands, kill one sim worker mid-game."""
    deadline = time.time() + timeout
    while time.time() < deadline and not rows(metrics):
        time.sleep(1)
    subprocess.run(["pkill", "-n", "-f", f"{SIM_EXE}.*-optcgWorker 0"], check=False)


def test_train_smoke_kill_and_resume(tmp_path):
    if not SIM_EXE.exists():
        pytest.skip("sim copy missing")
    run_dir = tmp_path / "smoke"
    metrics = run_dir / "metrics.csv"
    killer = threading.Thread(target=kill_one_worker, args=(metrics,), daemon=True)
    killer.start()
    code = train.main(["--run", "smoke", "--runs-dir", str(tmp_path), "--max-updates", "2", *SMOKE])
    killer.join(timeout=5)
    assert code == 0

    ckpts = {p.name for p in (run_dir / "checkpoints").glob("*.pt")}
    assert {"rocks@2.pt", "buggy_user@2.pt"} <= ckpts
    first = rows(metrics)
    assert [r["update"] for r in first] == ["1", "2"]
    assert int(first[-1]["disconnects"]) >= 1
    assert first[-1]["eval_meta_vs_random"] != ""

    code = train.main(["--run", "smoke", "--runs-dir", str(tmp_path), "--max-updates", "3", "--resume", *SMOKE])
    assert code == 0
    assert [r["update"] for r in rows(metrics)] == ["1", "2", "3"]


@pytest.mark.parametrize("sig", [signal.SIGTERM, signal.SIGINT])
def test_signal_checkpoints_and_exits_cleanly(tmp_path, sig):
    """A detached run stopped with kill (or Ctrl-C) saves where it got to and leaves no sim copies behind."""
    if not SIM_EXE.exists():
        pytest.skip("sim copy missing")
    run_dir = tmp_path / "sig"
    proc = subprocess.Popen([sys.executable, "-m", "optcg_ai.train", "--run", "sig", "--runs-dir", str(tmp_path),
                             "--max-updates", "50", *SMOKE], cwd=Path(train.__file__).parents[1])
    try:
        deadline = time.time() + 300
        while time.time() < deadline and not rows(run_dir / "metrics.csv"):
            time.sleep(1)
        assert rows(run_dir / "metrics.csv"), "no update landed"
        proc.send_signal(sig)
        assert proc.wait(timeout=120) == 0
    finally:
        if proc.poll() is None:
            proc.kill()
    state = json.loads((run_dir / "state.json").read_text())
    assert state["update"] >= 1
    assert (run_dir / "checkpoints" / f"rocks@{state['update']}.pt").exists()
    assert not (run_dir / "sim_logs" / "worker0.log").exists(), "workers stopped and their logs retired"
