"""Track which cards in each hand the other player knows about, from the sim's log lines.

RZ1 move records are `RZ1|seq|owner|cardId|oz|os|dz|ds|vp|ve|tapped|powDelta|costDelta`, owner 1 = seat 0,
owner 2 = seat 1. Zones: 0 deck, 1 hand, 2 characters, 3 life, 6 trash, 7 stage, 8 leader.
"""
from __future__ import annotations

import copy
import re
from collections import Counter, deque
from dataclasses import dataclass

from optcg_ai.decks_known import DeckTracker

HAND, DECK, LIFE = 1, 0, 3
PUBLIC_ZONES = {2, 6, 7, 8}
# A reveal's text and the matching draw are logged within this many moves of each other, in either order:
# "revealed: X" (Rocks D. Xebec) comes right before the draw, "Reveal and Draw X" (Cross Guild) right after.
REVEAL_WINDOW = 3
_LINK = re.compile(r'link="([^"]+)"')
_REVEAL = re.compile(r"reveal", re.IGNORECASE)


@dataclass
class _HandEntry:
    seat: int
    card: str
    known: bool


class RevealTracker:
    """known_in_hand(seat) = cards in `seat`'s hand that the other seat is sure are still there (seen entering, and no
    leave since that could have been them). A face-down leave forgets one copy of each known card, because the other
    seat can't tell which one went.

    trust_visibility_flags: use the RZ1 vp/ve flags for draws from deck or life. True only for real
    multiplayer logs. In solo mode (all training games) the sim shows both hands face up, so every draw
    is flagged visible to both seats and trusting the flags would leak every hand.
    """

    def __init__(self, trust_visibility_flags: bool = False):
        self.trust_visibility_flags = trust_visibility_flags
        self.reset()

    def reset(self) -> None:
        self.decks = DeckTracker()  # which cards each deck is known to hold, and where (decks_known.py)
        self._known = [Counter(), Counter()]
        self._pending: list[list] = []  # [card_id, moves_left]: revealed, not yet seen entering a hand
        self._recent: deque[_HandEntry | None] = deque(maxlen=REVEAL_WINDOW)  # last moves; hand entries kept

    def known_in_hand(self, seat: int) -> Counter:
        return +self._known[seat]

    def redacted(self, viewer: int) -> RevealTracker:
        """A copy holding only what `viewer` can know, to deal guessed games from (the live tracker reads every log
        line, both seats', with real card ids):
        - deck cards known only to the other seat (its put-backs, cards it put in from its hand) become unknown;
        - the other seat's recent unseen draws are forgotten, so a reveal in a guessed game can't be matched to the
          card he really drew.
        Kept: cards known in either hand (both seats saw them), pending reveals (logged for both), the viewer's own
        draws, and whether a put-back is under way (its effect is public)."""
        out = copy.deepcopy(self)
        out.decks = self.decks.redacted(viewer)
        out._recent = deque((e if e is None or e.known or e.seat == viewer else None for e in out._recent),
                            maxlen=REVEAL_WINDOW)
        return out

    def sync(self, state: dict) -> None:
        """Check the deck tracking against this board (each deck's count)."""
        self.decks.sync(state)

    def feed(self, lines: list[str]) -> None:
        self.decks.feed(lines)
        for line in lines:
            if line.startswith("RZ1|"):
                self._move(line)
            else:
                m = _REVEAL.search(line)
                if m:
                    # Cards named after the word "reveal" are the revealed ones (earlier links name the source).
                    for card in _LINK.findall(line[m.start():]):
                        self._reveal(card)

    def _reveal(self, card: str) -> None:
        for entry in reversed(self._recent):  # the draw may already have been logged
            if entry is not None and entry.card == card and not entry.known:
                entry.known = True
                self._known[entry.seat][card] += 1
                return
        self._pending.append([card, REVEAL_WINDOW])

    def _move(self, line: str) -> None:
        f = line.split("|")
        if len(f) < 13 or not f[1].isdigit():
            return  # CHK, HDR, PLY and other non-move records
        owner, card = int(f[2]), f[3]
        oz, dz, vp, ve = int(f[4]), int(f[6]), f[8] == "1", f[9] == "1"
        seat = owner - 1
        if seat not in (0, 1):
            return
        entry = None
        if dz == HAND and oz != HAND:
            other_sees = vp if seat == 1 else ve
            known = oz in PUBLIC_ZONES or (self.trust_visibility_flags and oz in (DECK, LIFE) and other_sees)
            if not known:
                for p in self._pending:
                    if p[0] == card:
                        self._pending.remove(p)
                        known = True
                        break
            if known:
                self._known[seat][card] += 1
            entry = _HandEntry(seat, card, known)
        elif oz == HAND and dz != HAND:
            other_sees = vp if seat == 1 else ve
            if dz in PUBLIC_ZONES or (self.trust_visibility_flags and other_sees):
                if self._known[seat][card] > 0:
                    self._known[seat][card] -= 1
            else:  # left face down: the other seat can't tell which card went, so any known one may have
                for c in self._known[seat]:
                    if self._known[seat][c] > 0:
                        self._known[seat][c] -= 1
        self._recent.append(entry)
        for p in self._pending:
            p[1] -= 1
        self._pending = [p for p in self._pending if p[1] > 0]
