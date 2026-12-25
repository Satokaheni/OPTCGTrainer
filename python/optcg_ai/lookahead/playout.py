"""Play guessed games forward, all together, to the look-ahead's stopping point."""
from __future__ import annotations

import asyncio
from collections.abc import Callable
from enum import Enum

from optcg_ai.lookahead.guesses import Guess
from optcg_ai.lookahead.players import Item, Players


class Horizon(Enum):
    NEXT_ROCKS_TURN = "next_rocks_turn"  # stop at Rocks's first decision once Rocks's next turn has started
    GAME_END = "game_end"


class Cancelled(Exception):
    pass


# Never caught: these stop the process or a task. Anything else, pyo3's PanicException (a BaseException) included,
# is a failed guess or a failed decision.
PASS_THROUGH = (KeyboardInterrupt, SystemExit, asyncio.CancelledError, GeneratorExit)


def playout_many(guesses: list[Guess], players: Players, rocks_seat: int,
                 horizon: Horizon = Horizon.NEXT_ROCKS_TURN, max_steps: int = 1500,
                 cancel: Callable[[], bool] = lambda: False,
                 root_turn_player: int | None = None,
                 choose: Callable[[list[int], list[Item]], list[int]] | None = None) -> list[float | None]:
    """Step every guess in lockstep (one `players.pick` per step) until each reaches the stopping point; return
    Rocks's score for each, lined up with `guesses`. Call it after the candidate move has been applied.

    A guess fails, with None for its score, when its own game or tracker raises or when it is still playing after
    `max_steps` steps; the others go on. An error from `players` (one call covers every guess) and `Cancelled` end
    the whole call.

    `root_turn_player` is whose turn it was at the decision being searched. Without it, each guess starts from the
    turn player of its first decision here.

    `choose`, when given, makes each step's moves in place of `players.pick`: it gets the positions in `guesses` of
    the guesses still playing and their (guess, decision) items, and returns an index into each d["actions"]. The
    search tree uses it to walk its nodes; an error from it ends the whole call, as one from `players` does."""
    results: list[float | None] = [None] * len(guesses)
    prev: list[int | None] = [root_turn_player] * len(guesses)
    reached = [False] * len(guesses)  # Rocks's next turn has started
    live = list(range(len(guesses)))
    steps = 0
    while live:
        if cancel():
            raise Cancelled()
        playing: list[tuple[int, dict]] = []
        stopped: list[tuple[int, dict]] = []
        for i in live:
            try:
                d = guesses[i].next_decision()
                if d is None:
                    results[i] = 1.0 if guesses[i].game.winner() == rocks_seat else -1.0
                    continue
                tp = d["state"]["turn_player"]
            except PASS_THROUGH:
                raise
            except BaseException:
                continue  # this guess failed
            if prev[i] is not None and prev[i] != rocks_seat and tp == rocks_seat:
                reached[i] = True
            prev[i] = tp
            if horizon is Horizon.NEXT_ROCKS_TURN and reached[i] and d["actor"] == rocks_seat and tp == rocks_seat:
                stopped.append((i, d))
            else:
                playing.append((i, d))
        if stopped:
            scores = players.score([(guesses[i], d) for i, d in stopped])
            for (i, _), s in zip(stopped, scores):
                results[i] = s
        live = []
        if playing and steps < max_steps:  # past max_steps, the guesses still playing fail
            steps += 1
            items = [(guesses[i], d) for i, d in playing]
            picks = players.pick(items) if choose is None else choose([i for i, _ in playing], items)
            for (i, _), p in zip(playing, picks):
                try:
                    guesses[i].apply(p)
                except PASS_THROUGH:
                    raise
                except BaseException:
                    continue  # this guess failed
                live.append(i)
    return results
