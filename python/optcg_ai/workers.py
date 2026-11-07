"""Launch and supervise headless sim workers (copies of the patched OPTCGSim)."""
from __future__ import annotations

import shutil
import subprocess
from pathlib import Path

SIM_DATA_DIR = Path.home() / "Library/Application Support/com.Batsu.OPTCGSim.ai"


def install_decks(decks: dict[str, Path], data_dir: Path = SIM_DATA_DIR) -> None:
    """Copy deck files into the sim copy's data folder as <name>.txt, the name the bridge configures."""
    data_dir.mkdir(parents=True, exist_ok=True)
    for name, path in decks.items():
        shutil.copyfile(path, data_dir / f"{name}.txt")


def launch(app: Path, port: int, worker: int, log_dir: Path, extra_args: list[str] | None = None) -> subprocess.Popen:
    """Start one headless sim worker that connects back to the trainer on `port`."""
    log_dir.mkdir(parents=True, exist_ok=True)
    exe = app / "Contents" / "MacOS" / "OPTCGSim"
    cmd = [str(exe), "-batchmode", "-nographics", "-logFile", str(log_dir / f"worker{worker}.log"),
           "-optcgPort", str(port), "-optcgWorker", str(worker), *(extra_args or [])]
    return subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


class RestartBudget:
    """Trips when workers keep being relaunched with no game finishing in between: a persistent failure
    (broken sim, crashing bridge) rather than a one-off crash."""

    def __init__(self, limit: int):
        self.limit = limit
        self.since_progress = 0

    def restarted(self, n: int) -> None:
        self.since_progress += n

    def game_finished(self) -> None:
        self.since_progress = 0

    @property
    def tripped(self) -> bool:
        return self.since_progress > self.limit


class WorkerPool:
    """A fixed set of sim workers that can be restarted if one dies."""

    def __init__(self, app: Path, port: int, log_dir: Path, n: int, extra_args: list[str] | None = None):
        self.app, self.port, self.log_dir, self.n = app, port, log_dir, n
        self.extra_args = extra_args or []
        self.procs: dict[int, subprocess.Popen] = {}

    def start(self) -> None:
        for i in range(self.n):
            self.procs[i] = launch(self.app, self.port, i, self.log_dir, self.extra_args)

    def restart_dead(self) -> list[int]:
        """Relaunch any worker whose process has exited; return their ids."""
        restarted = []
        for i, proc in self.procs.items():
            if proc.poll() is not None:
                self.procs[i] = launch(self.app, self.port, i, self.log_dir, self.extra_args)
                restarted.append(i)
        return restarted

    def stop(self) -> None:
        for proc in self.procs.values():
            if proc.poll() is None:
                proc.terminate()
        for proc in self.procs.values():
            try:
                proc.wait(timeout=10)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait(timeout=10)
