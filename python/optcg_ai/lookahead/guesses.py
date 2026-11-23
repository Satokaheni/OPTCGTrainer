"""Guessed games: seeds for dealing them, and a guess paired with its own tracker."""
from __future__ import annotations

import copy
import random
from dataclasses import dataclass

from optcg_ai.lookahead.protocols import GuessedGame, SeatCopier, Tracker


class SeedStream:
    """The look-ahead's own seed source, never tied to the game's seed or random state."""

    def __init__(self, seed: int):
        self._rng = random.Random(seed)

    def next(self) -> int:
        return self._rng.getrandbits(63)


@dataclass
class Guess:
    game: GuessedGame
    tracker: Tracker

    def next_decision(self) -> dict | None:
        d = self.game.decision()
        if d is not None:
            self.tracker.feed(d["log"])
        return d

    def apply(self, index: int) -> None:
        self.game.apply(index)

    def copy(self) -> Guess:
        return Guess(self.game.copy(), copy.deepcopy(self.tracker))


def deal(source: SeatCopier, seat: int, seeds: list[int], tracker: Tracker) -> list[Guess]:
    """One guess per seed, each with its own copy of the tracker."""
    return [Guess(source.seat_copy(seat, s), copy.deepcopy(tracker)) for s in seeds]


def match_action(actions: list[dict], action: dict) -> int | None:
    """The index of the action equal to `action`, if any."""
    for i, a in enumerate(actions):
        if a == action:
            return i
    return None
