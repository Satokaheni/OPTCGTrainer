"""Agents that pick an action index for a decision."""
from __future__ import annotations

import random

from optcg_ai.protocol import Decision, GameEnd
from optcg_ai.server import Matchup


class RandomAgent:
    """Picks uniformly among the legal actions. The fixed baseline opponent."""

    def __init__(self, seed: int = 0):
        self._rng = random.Random(seed)

    def choose(self, d: Decision) -> int:
        return self._rng.randrange(len(d.actions))


class RandomPolicy:
    """A server Policy where both seats play RandomAgent and nothing is recorded."""

    def __init__(self, seed: int = 0):
        self._agent = RandomAgent(seed)

    def begin_game(self, worker: int, m: Matchup) -> None:
        pass

    async def act(self, worker: int, d: Decision) -> int:
        return self._agent.choose(d)

    def end_game(self, worker: int, e: GameEnd) -> None:
        pass

    def abort_game(self, worker: int, game: int, reason: str) -> None:
        pass
