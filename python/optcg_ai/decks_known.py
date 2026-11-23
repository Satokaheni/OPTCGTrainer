"""Which cards each deck is known to hold, and how deep, from the sim's RZ1 move records.

Every deck change is logged as `RZ1|seq|owner|card|oz|os|dz|ds|...` (owner 1 = seat 0, owner 2 = seat 1; zone 0 is
the deck, slot 0 its bottom and the last slot its top; the card is taken out at `os`, then put in at `ds`). Replaying
them keeps each deck as a list of slots, known or not, so a known card's depth follows it as cards are drawn from the
top or put in below it. The records name every card, so an identity is kept only when the seat it becomes known to
saw the card:
- a card put in from a face-up zone (a Character sent to the bottom of its owner's deck) is known to both seats;
- a card put in from its owner's hand is known to its owner;
- the cards of a put-back (deck-to-deck moves after the owner's `Log.TopDeckToBottom` / `Log.TopDeckToTop`) are known
  to the owner, who looked at them, never to the other seat.
Any other deck-to-deck move is a shuffle (game setup): that deck's knowledge is wiped, never read from it.
"""
from __future__ import annotations

import base64
import copy
from dataclasses import dataclass

DECK, HAND = 0, 1
PUBLIC_ZONES = {2, 6, 7, 8}  # characters, trash, stage, leader
_PUT_BACKS = {base64.b64encode(n.encode()).decode() for n in ("Log.TopDeckToBottom", "Log.TopDeckToTop")}


@dataclass(frozen=True)
class _Known:
    card: str
    seats: frozenset[int]  # the seats that know this card is here


class DeckTracker:
    def __init__(self):
        self._decks: list[list[_Known | None] | None] = [None, None]  # None until a board gives the count
        self._putting_back = [False, False]

    def sync(self, state: dict) -> None:
        """Check each deck against the board: a count the log didn't explain starts that deck over, all unknown."""
        for seat, p in enumerate(state["players"]):
            n = p["deck"] if isinstance(p["deck"], int) else len(p["deck"])
            if self._decks[seat] is None or len(self._decks[seat]) != n:
                self._decks[seat] = [None] * n

    def known(self, owner: int, viewer: int) -> list[tuple[str, int]]:
        """The cards of `owner`'s deck that `viewer` knows, with their depth (0 = top), top first."""
        deck = self._decks[owner] or []
        out = [(k.card, len(deck) - 1 - i) for i, k in enumerate(deck) if k is not None and viewer in k.seats]
        return sorted(out, key=lambda cd: cd[1])

    def redacted(self, viewer: int) -> DeckTracker:
        """A copy that keeps only the cards `viewer` knows: the other seat's own put-backs and the cards it put in
        from its hand become unknown slots (their places stay, so depths still follow the moves)."""
        out = copy.deepcopy(self)
        for deck in out._decks:
            if deck is not None:
                deck[:] = [k if k is not None and viewer in k.seats else None for k in deck]
        return out

    def feed(self, lines: list[str]) -> None:
        for line in lines:
            if not line.startswith("RZ1|"):
                continue
            f = line.split("|")
            if f[1] == "SEM":
                if len(f) > 4 and f[3].isdigit() and int(f[3]) in (1, 2):
                    self._putting_back[int(f[3]) - 1] = f[4] in _PUT_BACKS
            elif f[1].isdigit() and len(f) >= 8:
                self._move(int(f[2]) - 1, f[3], int(f[4]), int(f[5]), int(f[6]), int(f[7]))

    def _move(self, seat: int, card: str, oz: int, os_: int, dz: int, ds: int) -> None:
        if seat not in (0, 1):
            return
        put_back = oz == DECK and dz == DECK and self._putting_back[seat]
        if not (oz == DECK and dz == DECK):
            self._putting_back[seat] = False
        deck = self._decks[seat]
        if deck is None:
            return
        if oz == DECK:
            if not 0 <= os_ < len(deck):
                self._decks[seat] = None  # lost track: the next board starts it over
                return
            deck.pop(os_)
        if dz != DECK:
            return
        if oz == DECK and not put_back:
            deck[:] = [None] * len(deck)  # a shuffle: nobody knows where anything is
            entry = None
        elif put_back:
            entry = _Known(card, frozenset({seat}))
        elif oz in PUBLIC_ZONES:
            entry = _Known(card, frozenset({0, 1}))
        elif oz == HAND:
            entry = _Known(card, frozenset({seat}))
        else:
            entry = None
        if not 0 <= ds <= len(deck):
            self._decks[seat] = None
            return
        deck.insert(ds, entry)
