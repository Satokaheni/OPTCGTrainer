"""The one module that imports the Rust engine's Python module, `optcg_engine`.

It sits outside the look-ahead package because it names `FullGame`. The look-ahead imports only `follower`,
`SeatOnly`, `TableRefused` and `DeckRefused` from here, and plays the `GuessedGame`s that `seat_copy` returns.

`FollowStatus.difference` and the Follower's error text come from the full table and can name real hidden cards.
They pass through here unchanged and are never copied anywhere else by this module.
"""
from __future__ import annotations

from functools import cache
from pathlib import Path

try:
    import optcg_engine
    from optcg_engine import DeckRefused, IllegalMove, TableRefused
except ImportError:  # the wheel is not installed: available() says so, and the names below stay importable
    optcg_engine = None

    class DeckRefused(ValueError):  # type: ignore[no-redef]
        cards: dict[str, list[str]]

    class TableRefused(ValueError):  # type: ignore[no-redef]
        pass

    class IllegalMove(ValueError):  # type: ignore[no-redef]
        pass

REPO = Path(__file__).resolve().parents[2]

__all__ = ["DeckRefused", "TableRefused", "IllegalMove", "SeatOnly", "available", "deck_text", "new_game",
           "from_sim_table", "follower", "check_decks"]


def available() -> bool:
    """Whether the engine module is installed."""
    return optcg_engine is not None


@cache
def _db():
    if optcg_engine is None:
        raise RuntimeError("optcg_engine is not installed")
    return optcg_engine.CardDb.load()


def deck_text(name: str) -> str:
    """The text of `decks/<name>.txt` (`NxCARDID` lines, leader first)."""
    return (REPO / "decks" / f"{name}.txt").read_text()


def new_game(deck0: str, deck1: str, first: int, seed: int):
    """A fresh full game from two deck texts. `first` is the seat that goes first."""
    return optcg_engine.FullGame.new(_db(), deck0, deck1, first, seed)


def from_sim_table(deck0: str, deck1: str, table: dict, first: int, seed: int):
    """A full game from a sim table. Raises TableRefused for a table the engine can't import."""
    return optcg_engine.FullGame.from_sim_table(_db(), deck0, deck1, table, first, seed)


def follower(deck0: str, deck1: str, first: int, start: dict, human_seat: int | None = None):
    """A Follower that keeps the engine in step with a live sim game, starting at its first decision `start`."""
    return optcg_engine.Follower(_db(), deck0, deck1, first, start, human_seat=human_seat)


def check_decks(deck0: str, deck1: str) -> None:
    """Build a full game from the two decks; DeckRefused (its `.cards` names each refused card) goes through."""
    new_game(deck0, deck1, 0, 0)


class SeatOnly:
    """Wraps a full game or a follower and exposes only `seat_copy(seat, seed)`.

    A guard against accidental use of the full table, not a sandbox: every other attribute raises AttributeError.
    """

    __slots__ = ("_source",)

    def __init__(self, game_or_follower):
        object.__setattr__(self, "_source", game_or_follower)

    def seat_copy(self, seat: int, seed: int):
        return self._source.seat_copy(seat, seed)

    def __getattr__(self, name: str):
        raise AttributeError(f"SeatOnly exposes only seat_copy, not {name!r}")
