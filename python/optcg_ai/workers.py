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


def launch(app: Path, port: int, worker: int, log_dir: Path, extra_args: list[str] | None = None,
           windowed: bool = False) -> subprocess.Popen:
    """Start one sim worker that connects back to the trainer on `port`: headless for self-play, or in a
    window for a person to play in."""
    log_dir.mkdir(parents=True, exist_ok=True)
    exe = app / "Contents" / "MacOS" / "OPTCGSim"
    display = (["-screen-fullscreen", "0", "-screen-width", "1600", "-screen-height", "900"] if windowed
               else ["-batchmode", "-nographics"])
    cmd = [str(exe), *display, "-logFile", str(log_dir / f"worker{worker}.log"),
           "-optcgPort", str(port), "-optcgWorker", str(worker), *(extra_args or [])]
    # A window gets its own session, so Ctrl-C in the person's terminal reaches the play session (which stops
    # after the game in progress) and not the sim. Self-play workers stay in the trainer's group.
    extra = {"start_new_session": True} if windowed else {}
    return subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, **extra)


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
    """A fixed set of sim workers that are relaunched when they exit.

    Workers exit cleanly (code 0) when the server recycles them every N games; their debug log is then
    deleted, since the training data already came over the socket. A worker that dies any other way leaves
    the tail of its log as worker<i>.crash.log (one per worker, at most crash_log_bytes) for debugging.
    """

    def __init__(self, app: Path, port: int, log_dir: Path, n: int, extra_args: list[str] | None = None,
                 launcher=launch, crash_log_bytes: int = 5_000_000, windowed: bool = False, keep_logs: bool = False):
        self.app, self.port, self.log_dir, self.n = app, port, log_dir, n
        self.extra_args = extra_args or []
        self.launcher = launcher
        self.crash_log_bytes = crash_log_bytes
        self.windowed = windowed
        self.keep_logs = keep_logs  # a play window's log is evidence for fixing a broken game; keep it
        self.procs: dict[int, subprocess.Popen] = {}

    def _launch(self, worker: int) -> subprocess.Popen:
        extra = {"windowed": True} if self.windowed else {}
        return self.launcher(self.app, self.port, worker, self.log_dir, self.extra_args, **extra)

    def start(self) -> None:
        for i in range(self.n):
            self.procs[i] = self._launch(i)

    def restart_dead(self) -> list[int]:
        """Relaunch any worker whose process has exited; return their ids."""
        restarted = []
        for i, proc in self.procs.items():
            if proc.poll() is not None:
                self._retire_log(i, clean=proc.returncode == 0)
                self.procs[i] = self._launch(i)
                restarted.append(i)
        return restarted

    def _retire_log(self, worker: int, clean: bool) -> None:
        log = self.log_dir / f"worker{worker}.log"
        if not log.exists():
            return
        if not clean:
            with log.open("rb") as f:
                f.seek(max(0, log.stat().st_size - self.crash_log_bytes))
                (self.log_dir / f"worker{worker}.crash.log").write_bytes(f.read())
        log.unlink()

    def stop(self) -> None:
        """Stop every worker and delete their debug logs (crash logs stay)."""
        for proc in self.procs.values():
            if proc.poll() is None:
                proc.terminate()
        for proc in self.procs.values():
            try:
                proc.wait(timeout=10)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait(timeout=10)
        if not self.keep_logs:
            for i in self.procs:
                self._retire_log(i, clean=True)
