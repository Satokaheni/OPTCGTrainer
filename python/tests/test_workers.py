import math
import subprocess
import time

from optcg_ai.ppo import all_finite
from optcg_ai.workers import RestartBudget, WorkerPool


def fake_launcher(exit_code: int):
    """Stands in for the sim: writes some log output, then exits with `exit_code`."""
    def launch(app, port, worker, log_dir, extra_args=None):
        log_dir.mkdir(parents=True, exist_ok=True)
        (log_dir / f"worker{worker}.log").write_text("x" * 10_000_000 + "\nLAST LINE\n")
        return subprocess.Popen(["sh", "-c", f"exit {exit_code}"])
    return launch


def wait_dead(pool):
    for _ in range(100):
        if all(p.poll() is not None for p in pool.procs.values()):
            return
        time.sleep(0.02)


def test_clean_exit_deletes_the_old_log(tmp_path):
    pool = WorkerPool(tmp_path, 0, tmp_path / "logs", 1, launcher=fake_launcher(0))
    pool.start()
    wait_dead(pool)
    pool.launcher = fake_launcher(0)
    assert pool.restart_dead() == [0]
    assert not (tmp_path / "logs" / "worker0.crash.log").exists()
    pool.stop()


def test_crash_keeps_a_bounded_crash_log(tmp_path):
    pool = WorkerPool(tmp_path, 0, tmp_path / "logs", 1, launcher=fake_launcher(1), crash_log_bytes=1_000_000)
    pool.start()
    wait_dead(pool)
    assert pool.restart_dead() == [0]
    crash = tmp_path / "logs" / "worker0.crash.log"
    assert crash.exists()
    assert crash.stat().st_size <= 1_000_000
    assert crash.read_text().endswith("LAST LINE\n"), "keeps the tail, where the crash is"
    pool.stop()


def test_restart_budget_trips_after_limit_without_progress():
    budget = RestartBudget(limit=3)
    budget.restarted(2)
    assert not budget.tripped
    budget.restarted(2)
    assert budget.tripped


def test_finished_game_resets_restart_budget():
    budget = RestartBudget(limit=3)
    budget.restarted(3)
    budget.game_finished()
    budget.restarted(2)
    assert not budget.tripped


def test_all_finite():
    assert all_finite({"loss_pi": 0.1, "loss_v": 2.0})
    assert not all_finite({"loss_pi": math.nan, "loss_v": 2.0})
    assert not all_finite({"loss_pi": math.inf})


def test_a_play_window_keeps_its_log(tmp_path):
    """The play session's window log is kept when it stops: it is the evidence for fixing a broken game."""
    pool = WorkerPool(tmp_path, 0, tmp_path / "logs", 1, launcher=fake_launcher(0), keep_logs=True)
    pool.start()
    wait_dead(pool)
    pool.stop()
    assert (tmp_path / "logs" / "worker0.log").exists()


def test_a_window_is_launched_in_its_own_session(monkeypatch, tmp_path):
    """Ctrl-C in Zach's terminal reaches the play session (which stops after the game), not the sim window."""
    from optcg_ai import workers
    seen = {}

    class FakePopen:
        def __init__(self, cmd, **kw):
            seen.update(kw, cmd=cmd)

    monkeypatch.setattr(workers.subprocess, "Popen", FakePopen)
    workers.launch(tmp_path, 1, 0, tmp_path, windowed=True)
    assert seen.get("start_new_session") is True and "-batchmode" not in seen["cmd"]
    workers.launch(tmp_path, 1, 0, tmp_path)
    assert not seen.get("start_new_session") or "-batchmode" in seen["cmd"]
