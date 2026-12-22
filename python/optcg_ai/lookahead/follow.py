"""Keeps the engine in step with a live sim game and hands the look-ahead a seat-copy source when it can.

`FollowStatus.difference` and the engine's error text come from the full sim table and can name real hidden cards
(Zach's hand, say). They go into `breaks` and the log, and nowhere else.
"""
from __future__ import annotations

import logging

from optcg_ai.engine_link import DeckRefused, SeatOnly, TableRefused, follower

log = logging.getLogger(__name__)

__all__ = ["GameFollower"]


class GameFollower:
    """One live game's follower, as selfplay's `GameFollower` protocol wants it.

    `sync(decision)` is called on every decision of both seats, `apply(action)` with the pick, `source()` before a
    look-ahead. A break (an unexcused difference) or a refused restart is handled here, never raised: while broken,
    `source()` is None and each later decision tries `restart` in place of `sync` (a table with no effect resolving,
    else the engine refuses it and we try the next one).

    `breaks` has one dict per break: `step` is the index of the decision at which it was found (0 is the first
    `sync` of this follow), `difference` the engine's text, `restarted_at` the step of the restart that ended it
    (None while broken).
    """

    def __init__(self, deck_texts: dict[int, str], first: int, human_seat: int | None = None):
        self._decks = deck_texts
        self._first = first
        self._human_seat = human_seat
        self._follower = None
        self._broken = False
        self._ready = False  # the engine holds the current decision (ok and at_decision)
        self._step = -1
        self.breaks: list[dict] = []

    def sync(self, decision: dict) -> bool:
        """Take the sim's next decision. True when `source()` will return a source for it."""
        self._step += 1
        if self._follower is None:
            self._start(decision)
        elif self._broken:
            self._try_restart(decision)
        else:
            self._take(self._follower.sync(decision))
        return self._ready

    def apply(self, action: dict) -> None:
        """Take the pick for the decision just synced. Skipped while broken."""
        if self._follower is not None and not self._broken:
            self._follower.apply(action)

    def source(self) -> SeatOnly | None:
        return SeatOnly(self._follower) if self._ready else None

    def _start(self, decision: dict) -> None:
        # DeckRefused goes through: a refused deck stops the session
        try:
            self._follower = follower(self._decks[0], self._decks[1], self._first, decision,
                                      human_seat=self._human_seat)
        except TableRefused as e:
            self._ready = False
            if not self._broken:  # one break per episode: later refused starts add nothing
                self._record_break(f"the engine refused the first table: {e}")
            return
        self._take(self._follower.status())

    def _try_restart(self, decision: dict) -> None:
        self._ready = False
        if decision["state"].get("effect") or self._follower is None:
            return  # cheap pre-filter: the engine refuses such a table anyway
        try:
            status = self._follower.restart(decision)
        except TableRefused as e:
            log.debug("step %d: restart refused (%s)", self._step, e)
            return
        self._take(status)

    def _take(self, status) -> None:
        """Read a FollowStatus: `ok` false is a break; ok but not at the decision is a skipped decision."""
        was_broken = self._broken
        self._broken = not status.ok
        self._ready = bool(status.ok and status.at_decision)
        if not status.ok:
            if not was_broken:
                self._record_break(status.difference)
            return
        if was_broken:
            open_break = next(b for b in reversed(self.breaks) if b["restarted_at"] is None)
            open_break["restarted_at"] = self._step
            log.info("step %d: the follow restarted (broke at step %d)", self._step, open_break["step"])

    def _record_break(self, difference: str | None) -> None:
        self._broken = True
        self.breaks.append({"step": self._step, "difference": difference, "restarted_at": None})
        # the text can quote real hidden cards (the sim's table, Rocks's hand): it goes to DEBUG only
        log.warning("step %d: the engine and the sim differ; following is off until a restart", self._step)
        log.debug("step %d: the difference: %s", self._step, difference)
