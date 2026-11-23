"""Integration-test harness: run real games in the patched sim copy against a Python policy."""
from __future__ import annotations

import asyncio
import time
from dataclasses import dataclass, field
from pathlib import Path
from typing import Callable

import pytest

from optcg_ai.protocol import Decision, GameEnd
from optcg_ai.server import BridgeServer, Matchup, Policy
from optcg_ai.workers import WorkerPool
from tests.conftest import SIM_APP, SIM_EXE


class AlternatingMatchmaker:
    """Hands out n_games in total, swapping which seat each deck sits in every game."""

    def __init__(self, decks: tuple[str, str] = ("rocks", "buggy_user"), n_games: int = 5,
                 firsts: list[int] | None = None):
        self.decks = decks
        self.n_games = n_games
        self.firsts = firsts  # seat that goes first in each game, cycled; None lets the sim decide
        self.matchups: list[Matchup] = []

    def next_game(self, worker: int) -> Matchup | None:
        g = len(self.matchups)
        if g >= self.n_games:
            return None
        a, b = self.decks if g % 2 == 0 else self.decks[::-1]
        first = self.firsts[g % len(self.firsts)] if self.firsts else None
        m = Matchup(game=g, deck_a=a, deck_b=b, agents=(a, b), mode="train", first=first)
        self.matchups.append(m)
        return m


@dataclass
class CapturingPolicy:
    """Wraps a policy and keeps every decision, game end and abort it sees."""

    inner: Policy
    decisions: list[Decision] = field(default_factory=list)
    ends: list[GameEnd] = field(default_factory=list)
    aborts: list[tuple[int, int, str]] = field(default_factory=list)
    human_moves: list = field(default_factory=list)

    def begin_game(self, worker, m):
        self.inner.begin_game(worker, m)

    async def act(self, worker, d):
        self.decisions.append(d)
        return await self.inner.act(worker, d)

    def end_game(self, worker, e):
        self.ends.append(e)
        self.inner.end_game(worker, e)

    def abort_game(self, worker, game, reason):
        self.aborts.append((worker, game, reason))
        self.inner.abort_game(worker, game, reason)

    def observe_human(self, worker, m):
        self.human_moves.append(m)
        if hasattr(self.inner, "observe_human"):
            self.inner.observe_human(worker, m)


@dataclass
class RunResult:
    ends: list[GameEnd]
    aborts: list[tuple[int, int, str]]
    decisions: list[Decision]
    matchups: list[Matchup]
    stats: dict[str, int]
    human_moves: list = field(default_factory=list)


def run_games(policy_factory: Callable[[], Policy], n_games: int, workers: int = 1,
              extra_args: list[str] | None = None, log_dir: Path | None = None,
              timeout: float = 900, windowed: bool = False, firsts: list[int] | None = None) -> RunResult:
    """Play n_games through real sim workers and return everything that crossed the wire."""
    if not SIM_EXE.exists():
        pytest.skip("sim copy missing: run scripts/make_sim_copy.sh")
    log_dir = log_dir or Path(f"/tmp/optcg-sim-tests/{int(time.time())}")
    log_dir.mkdir(parents=True, exist_ok=True)
    policy = CapturingPolicy(policy_factory())
    matchmaker = AlternatingMatchmaker(n_games=n_games, firsts=firsts)

    async def main() -> dict[str, int]:
        server = BridgeServer(policy, matchmaker)
        port = await server.start()
        pool = WorkerPool(SIM_APP, port, log_dir, workers, extra_args or [], windowed=windowed)
        pool.start()
        try:
            deadline = time.time() + timeout
            while len(policy.ends) + len(policy.aborts) < n_games:
                if time.time() > deadline:
                    raise TimeoutError(f"only {len(policy.ends)} of {n_games} games ended; logs in {log_dir}")
                if all(p.poll() is not None for p in pool.procs.values()):
                    raise RuntimeError(f"every sim worker exited after {len(policy.ends)} of {n_games} games; logs in {log_dir}")
                await asyncio.sleep(0.5)
        finally:
            pool.stop()
            await server.stop()
        return dict(server.stats)

    stats = asyncio.run(main())
    return RunResult(policy.ends, policy.aborts, policy.decisions, matchmaker.matchups, stats, policy.human_moves)
