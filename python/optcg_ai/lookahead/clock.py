"""How long Rocks may think: per-game time pools and the Budget the search reads."""
from __future__ import annotations

import sys
import time
from dataclasses import dataclass


@dataclass
class ClockConfig:
    own_total: float = 900.0
    reserve: float = 120.0
    his_cap: float = 30.0
    his_pool: float = 300.0
    reserve_floor: float = 1.0
    pool_floor: float = 3.0
    turn_min: float = 30.0
    turn_max: float = 180.0
    expected_turns: int = 6
    expected_decisions: int = 7


def _weight(n: int) -> float:
    return 1.0 if n == 1 else 1.5 if n == 2 else 4.0


class Clock:
    """One per game. Time never switches the look-ahead off: floors keep it running."""

    def __init__(self, cfg: ClockConfig | None = None) -> None:
        self.cfg = cfg or ClockConfig()
        self._own_left = self.cfg.own_total
        self._pool_left = self.cfg.his_pool
        self._turn_left = 0.0
        self._turn = 0
        self._k = 0

    @property
    def own_left(self) -> float:
        return self._own_left

    @property
    def pool_left(self) -> float:
        return self._pool_left

    @property
    def turn_left(self) -> float:
        return self._turn_left

    def begin_own_turn(self) -> None:
        cfg = self.cfg
        self._turn += 1
        self._k = 0
        spare = max(0.0, self._own_left - cfg.reserve)
        last = max(self._turn, cfg.expected_turns)
        share = sum(_weight(i) for i in range(self._turn, last + 1))
        want = spare * _weight(self._turn) / share
        self._turn_left = min(min(max(want, cfg.turn_min), cfg.turn_max), spare)

    def allowance(self, own_turn: bool) -> float:
        cfg = self.cfg
        if not own_turn:
            if self._pool_left > 0.0:
                return min(cfg.his_cap, self._pool_left)
            return cfg.pool_floor
        floor = min(cfg.reserve_floor, self._own_left)
        if self._own_left <= cfg.reserve or self._turn_left <= 0.0:
            return floor
        a = self._turn_left / max(2, cfg.expected_decisions - self._k)
        return min(a, self._own_left)

    def charge(self, own_turn: bool, seconds: float) -> None:
        s = max(0.0, seconds)
        if own_turn:
            self._own_left = max(0.0, self._own_left - s)
            self._turn_left = max(0.0, self._turn_left - s)
            self._k += 1
        else:
            self._pool_left = max(0.0, self._pool_left - s)


class Budget:
    """What the search reads to know when to stop: n passes, or s seconds."""

    def __init__(self, passes: int | None, seconds: float | None) -> None:
        self._passes = passes
        self._deadline = None if seconds is None else time.monotonic() + seconds
        self.used_passes = 0

    @classmethod
    def passes(cls, n: int) -> "Budget":
        return cls(n, None)

    @classmethod
    def seconds(cls, s: float) -> "Budget":
        return cls(None, s)

    def spend(self, n: int = 1) -> None:
        self.used_passes += n

    def seconds_left(self) -> float:
        if self._deadline is None:
            return float("inf")
        return max(0.0, self._deadline - time.monotonic())

    def passes_left(self) -> int:
        if self._passes is None:
            return sys.maxsize
        return max(0, self._passes - self.used_passes)

    def left(self) -> bool:
        if self._deadline is not None:
            return time.monotonic() < self._deadline
        return self.used_passes < self._passes
