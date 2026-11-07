"""Track which cards in each hand the other player knows about, from the sim's log lines.

RZ1 move records are `RZ1|seq|owner|cardId|oz|os|dz|ds|vp|ve|tapped|powDelta|costDelta`, owner 1 = seat 0,
owner 2 = seat 1. Zones: 0 deck, 1 hand, 2 characters, 3 life, 6 trash, 7 stage, 8 leader.
"""
from __future__ import annotations

import re
from collections import Counter

HAND, DECK, LIFE = 1, 0, 3
PUBLIC_ZONES = {2, 6, 7, 8}
_LINK = re.compile(r'link="([^"]+)"')


class RevealTracker:
    """known_in_hand(seat) = cards in `seat`'s hand that the other seat has seen and not seen leave.

    trust_visibility_flags: use the RZ1 vp/ve flags for draws from deck or life. True only for real
    multiplayer logs. In solo mode (all training games) the sim shows both hands face up, so every draw
    is flagged visible to both seats and trusting the flags would leak every hand.
    """

    def __init__(self, trust_visibility_flags: bool = False):
        self.trust_visibility_flags = trust_visibility_flags
        self.reset()

    def reset(self) -> None:
        self._known = [Counter(), Counter()]
        self._pending: Counter = Counter()

    def known_in_hand(self, seat: int) -> Counter:
        return +self._known[seat]

    def feed(self, lines: list[str]) -> None:
        for line in lines:
            if line.startswith("RZ1|"):
                self._move(line)
            elif "Reveal" in line:
                # Cards named after the word "Reveal" are the revealed ones (earlier links name the source card).
                self._pending.update(_LINK.findall(line[line.index("Reveal"):]))

    def _move(self, line: str) -> None:
        f = line.split("|")
        if len(f) < 13 or not f[1].isdigit():
            return  # CHK, HDR, PLY and other non-move records
        owner, card = int(f[2]), f[3]
        oz, dz, vp, ve = int(f[4]), int(f[6]), f[8] == "1", f[9] == "1"
        seat = owner - 1
        if seat not in (0, 1):
            return
        if dz == HAND and oz != HAND:
            other_sees = vp if seat == 1 else ve
            if self._pending[card] > 0:
                self._pending[card] -= 1
                self._known[seat][card] += 1
            elif oz in PUBLIC_ZONES or (self.trust_visibility_flags and oz in (DECK, LIFE) and other_sees):
                self._known[seat][card] += 1
        elif oz == HAND and dz != HAND and self._known[seat][card] > 0:
            self._known[seat][card] -= 1
