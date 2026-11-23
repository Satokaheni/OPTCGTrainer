"""The lethal check: does one side have a forced win in the rest of its turn, in a guessed game?"""
from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass
from time import monotonic

from optcg_ai.lookahead.guesses import Guess, match_action
from optcg_ai.lookahead.playout import Cancelled
from optcg_ai.lookahead.protocols import GuessedGame

END_KINDS = ("end", "end_turn")


def attacker_moves(d: dict) -> list[int]:
    """Every action but the ones that end the turn; ending is offered only when nothing else is."""
    actions = d["actions"]
    moves = [i for i, a in enumerate(actions) if a["kind"] not in END_KINDS]
    return moves or list(range(len(actions)))


class _CapHit(Exception):
    pass


def _past(deadline: float | None) -> bool:
    return deadline is not None and monotonic() > deadline


def forced_win(game: GuessedGame, attacker: int, node_cap: int,
               moves: Callable[[dict], list[int]] = attacker_moves,
               cancel: Callable[[], bool] = lambda: False, *, deadline: float | None = None) -> bool | None:
    """True if `attacker` wins by force before their turn ends, False if not, None (unknown) if over `node_cap`
    decisions or past `deadline` (a time.monotonic() value)."""
    visited = 0

    def search(g: GuessedGame) -> bool:
        nonlocal visited
        if cancel():
            raise Cancelled()
        visited += 1
        if visited > node_cap or _past(deadline):
            raise _CapHit
        d = g.decision()
        if d is None:
            return g.winner() == attacker
        if d["state"]["turn_player"] != attacker:
            return False
        if d["actor"] == attacker:
            for i in moves(d):
                child = g.copy()
                child.apply(i)
                if search(child):
                    return True
            return False
        for i in range(len(d["actions"])):
            child = g.copy()
            child.apply(i)
            if not search(child):
                return False
        return True

    try:
        return search(game)
    except _CapHit:
        return None


@dataclass
class LethalResult:
    kept: list[int]
    dropped: list[int]
    counts: dict[int, int]
    unknown: int
    forced: int | None
    unmatched: int = 0  # options dropped only because guesses couldn't play them


def _after(guess: Guess, live_actions: list[dict], option: int) -> GuessedGame | None:
    """A copy of the guess's game with `option` played, or None if the option can't be matched in it. The tracker
    is not copied: the lethal check never reads it."""
    g = guess.game.copy()
    d = g.decision()
    if d is None:
        return None
    i = match_action(d["actions"], live_actions[option])
    if i is None:
        return None
    g.apply(i)
    return g


def defensive(options: list[int], live_actions: list[dict], guesses: list[Guess], rocks_seat: int,
              node_cap: int, slack_games: int, cancel: Callable[[], bool] = lambda: False, *,
              deadline: float | None = None) -> LethalResult:
    """Drop options after which Zach wins by force in clearly more guessed games than after the best option.

    A guess that can't play an option counts as a Zach win for it (never preferred over an option the guesses can play),
    but not as unknown. `unknown` counts searches that hit the node cap or the deadline, and those veto nothing: the
    guesses are searched one at a time for every option, and a guess the deadline cuts short counts for no option, so
    options are always compared on the same guesses.
    """
    zach = 1 - rocks_seat
    counts = {o: 0 for o in options}
    misses = {o: 0 for o in options}  # guesses that couldn't play the option
    unknown = 0
    for n, guess in enumerate(guesses):
        row: list[tuple[int, bool | None, bool]] = []  # (option, Zach wins by force, the guess couldn't play it)
        for option in options:
            if _past(deadline):
                break
            game = _after(guess, live_actions, option)
            if game is None:  # the guess can't play this option: pessimistic, count it as a Zach win
                row.append((option, True, True))
                continue
            result = forced_win(game, zach, node_cap, cancel=cancel, deadline=deadline)
            if result is None and _past(deadline):
                break
            row.append((option, result, False))
        if len(row) < len(options):  # out of time: this guess and the rest are unknown for every option
            unknown += len(options) * (len(guesses) - n)
            break
        for option, result, missed in row:
            counts[option] += result is True
            misses[option] += missed
            unknown += result is None
    limit = min(counts.values(), default=0) + slack_games
    kept = [o for o in options if counts[o] <= limit]
    dropped = [o for o in options if counts[o] > limit]
    unmatched = sum(counts[o] - misses[o] <= limit for o in dropped)
    return LethalResult(kept, dropped, counts, unknown, None, unmatched)


def offensive(options: list[int], live_actions: list[dict], guesses: list[Guess], rocks_seat: int,
              node_cap: int, probs: list[float], cancel: Callable[[], bool] = lambda: False, *,
              deadline: float | None = None) -> int | None:
    """The most likely option that wins by force in every guessed game, if there is one. Past `deadline`, nothing
    more is proven."""
    if not guesses:
        return None
    for k in sorted(range(len(options)), key=lambda k: -probs[k]):
        for guess in guesses:
            if _past(deadline):
                return None
            game = _after(guess, live_actions, options[k])
            if game is None or forced_win(game, rocks_seat, node_cap, cancel=cancel, deadline=deadline) is not True:
                break
        else:
            return options[k]
    return None
