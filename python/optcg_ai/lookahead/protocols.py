"""The small interfaces the look-ahead is written against."""
from __future__ import annotations

from typing import Protocol


class GuessedGame(Protocol):
    """A game whose hidden cards were guessed; the look-ahead only ever plays these."""

    def decision(self) -> dict | None:
        """The next decision as {state, actions, actor, log}, or None once the game is over."""

    def apply(self, index: int) -> None: ...

    def winner(self) -> int | None: ...

    def copy(self) -> GuessedGame: ...


class SeatCopier(Protocol):
    """Something that can deal a guessed game from one seat's point of view."""

    def seat_copy(self, seat: int, seed: int) -> GuessedGame: ...


class Tracker(Protocol):
    """Follows the game log to keep track of what is known."""

    def feed(self, lines: list[str]) -> None: ...
