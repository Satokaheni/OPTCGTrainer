"""The lethal check: does one side have a forced win in the rest of its turn, in a guessed game?"""
from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass, field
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


# The card ids of decks/rocks.txt and decks/buggy_user.txt, whose text was read for what could break the bound in
# `hits_out_of_reach`: no Double Attack, no Banish, nothing that removes or adds Life, untaps a card or lets one attack
# again; Rush only on OP17-048 (Rush: Character, which can't hit the Leader the turn it is played); the only forced
# draw is Mohji (ST25-005, [On K.O.]), which can empty a deck. Every id of a deck that gains a card must be read
# again before it is added here (a test fails until it is).
VETTED_CARD_IDS = frozenset("""
OP17-039 OP08-051 OP17-050 OP17-045 OP17-052 OP17-054 OP17-046 OP17-044 EB05-028 OP17-049 OP17-040 OP17-048 OP17-118
OP17-055 OP17-056
OP09-042 OP09-056 OP16-056 ST25-001 ST25-002 ST25-005 OP09-048 OP16-051 ST33-004 P-084 ST25-003 EB05-021 OP09-051
OP09-057 OP06-058
""".split())
RUSH_IDS = frozenset({"OP17-048"})
MOHJI = "ST25-005"
ZONES = ("characters", "stage", "hand", "life", "trash", "deck")


def hits_out_of_reach(state: dict, attacker: int) -> bool:
    """True when `attacker` has too few attacks left this turn to win: the other leader needs one hit more than it has
    Life cards, and every attack lands at most one. An upper bound on the attacks: the unrested leader, the unrested
    Characters that aren't summoning sick (or have Rush), Rush cards in hand, and the attack declared, whenever a
    battle is on (also at a Life [Trigger] prompt, where the hit card is still in Life).

    Only for the vetted cards (VETTED_CARD_IDS): with any other card id in the state it never prunes. It also never
    prunes when the defender's deck holds no more cards than it can draw: its own draw at the start of its next turn
    (`forced_win` counts that deck-out as a win) plus one per Mohji on its field (each K.O. forces a draw, and a card
    drawn this turn, a Rush Shiki, can make the K.O.). A deck-out wins
    without a Life hit. A state it can't read is never out of reach."""
    try:
        me, other = state["players"][attacker], state["players"][1 - attacker]
        for p in state["players"]:
            if p["leader"]["id"] not in VETTED_CARD_IDS or any(
                    c["id"] not in VETTED_CARD_IDS for z in ZONES for c in p[z]):
                return False
        attacks = (not me["leader"]["rested"]) + sum(
            not c["rested"] and (not c["sick"] or c["id"] in RUSH_IDS) for c in me["characters"])
        attacks += sum(c["id"] in RUSH_IDS for c in me["hand"])
        attacks += state["attacker"] is not None
        draws = 1 + sum(c["id"] == MOHJI for c in other["characters"])
        return attacks < len(other["life"]) + 1 and len(other["deck"]) > draws
    except (KeyError, TypeError, IndexError):
        return False


class _CapHit(Exception):
    pass


def _past(deadline: float | None) -> bool:
    return deadline is not None and monotonic() > deadline


def forced_win(game: GuessedGame, attacker: int, node_cap: int,
               moves: Callable[[dict], list[int]] = attacker_moves,
               cancel: Callable[[], bool] = lambda: False, *, deadline: float | None = None,
               prune: bool = True) -> bool | None:
    """True if `attacker` wins by force before their turn ends (or by the other seat decking out at its draw right
    after, which also counts as a win), False if not, None (unknown) if over `node_cap`
    decisions or past `deadline` (a time.monotonic() value). With `prune`, a position where the attacker has too few
    attacks left (`hits_out_of_reach`) is a False without a search.

    A game with its own `forced_win` method (the engine's guessed game) is searched natively, in Rust, with the GIL
    released: it has the default `attacker_moves` rule built in, so any other `moves` (anything but that very function)
    takes the Python search below, as does a game without the method (the toy game). The native search has no prune:
    with `prune`, only the root is checked here (it is a node of the search, which the Python search prunes too), so
    a native `prune=True` result may differ from the Python one in node count, never in a win. `cancel` is asked once
    before the native call, which is short (callers check it between guessed games), and `deadline` goes to the engine
    as the seconds left."""
    if moves is attacker_moves and hasattr(game, "forced_win"):
        return _native(game, attacker, node_cap, cancel, deadline, prune)
    return _python(game, attacker, node_cap, moves, cancel, deadline, prune)


def _native(game: GuessedGame, attacker: int, node_cap: int, cancel: Callable[[], bool], deadline: float | None,
            prune: bool) -> bool | None:
    if cancel():
        raise Cancelled()
    left = None if deadline is None else deadline - monotonic()
    if node_cap < 1 or (left is not None and left <= 0):  # the first node is already over the cap or the deadline
        return None
    if prune:
        d = game.decision()  # the pre-filter reads the root's state; the engine search itself needs no decision() call
        if d is not None and d["state"]["turn_player"] == attacker and hits_out_of_reach(d["state"], attacker):
            return False
    return game.forced_win(attacker, node_cap, left)


def _python(game: GuessedGame, attacker: int, node_cap: int, moves: Callable[[dict], list[int]],
            cancel: Callable[[], bool], deadline: float | None, prune: bool) -> bool | None:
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
        if prune and hits_out_of_reach(d["state"], attacker):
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
    unknown_by_option: dict[int, int] = field(default_factory=dict)  # per option: searches that hit the cap or deadline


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
    but not as unknown. `unknown` counts searches that hit the node cap or the deadline (`unknown_by_option` per
    option), and those veto nothing: an option is dropped only when its known Zach wins exceed, by more than the
    slack, the worst case of every option (its known wins plus its unknown searches, all of them taken as wins). The
    guesses are searched one at a time for every option, and a guess the deadline cuts short counts for no option, so
    options are always compared on the same guesses.
    """
    zach = 1 - rocks_seat
    counts = {o: 0 for o in options}
    misses = {o: 0 for o in options}  # guesses that couldn't play the option
    unknown_by = {o: 0 for o in options}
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
            for option in options:
                unknown_by[option] += len(guesses) - n
            break
        for option, result, missed in row:
            counts[option] += result is True
            misses[option] += missed
            unknown_by[option] += result is None
    limit = min((counts[o] + unknown_by[o] for o in options), default=0) + slack_games
    kept = [o for o in options if counts[o] <= limit]
    dropped = [o for o in options if counts[o] > limit]
    unmatched = sum(counts[o] - misses[o] <= limit for o in dropped)
    return LethalResult(kept, dropped, counts, sum(unknown_by.values()), None, unmatched, unknown_by)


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
