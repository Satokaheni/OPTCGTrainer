"""The lethal check on real engine positions: tables taken from Zach's saved games, edited by moving cards between zones.

Rocks is seat 1 (Zach, the human, is seat 0 in every saved game). Copy seeds come from the lists and the SeedStream
below, never from the game.
"""
from __future__ import annotations

import copy
import json
import os
import statistics
import time
from collections import Counter

import pytest

optcg_engine = pytest.importorskip("optcg_engine", exc_type=ImportError)  # the whole module skips without the wheel

from optcg_ai.cards import load_deck
from optcg_ai.engine_link import REPO, SeatOnly, deck_text, from_sim_table
from optcg_ai.lookahead.flat import FlatConfig
from optcg_ai.lookahead.follow import GameFollower
from optcg_ai.lookahead.guesses import SeedStream, deal
from optcg_ai.lookahead.lethal import (
    _after,
    END_KINDS, VETTED_CARD_IDS, LethalResult, attacker_moves, defensive, forced_win, hits_out_of_reach,
    offensive,
)
from optcg_ai.lookahead import lethal
from optcg_ai.moves import cuts_for, offered
from optcg_ai.reveals import RevealTracker

FIXTURES = REPO / "python" / "tests" / "lookahead" / "fixtures"
GAMES = REPO / "runs" / "rocks_v3" / "human_games"
ROCKS, ZACH = 1, 0
SEEDS = list(range(1, 9))
CFG = FlatConfig()  # lethal_worlds=32, node_cap=5000, lethal_slack_games=2: what the agent uses


# ---- fixtures: real tables, edited ------------------------------------------------------------------------------

def fixture(name: str) -> dict:
    return json.loads((FIXTURES / f"lethal_{name}.json").read_text())


def game_of(fx: dict, table: dict | None = None):
    """The full game for a fixture, wrapped as the agent would get it (it deals seat copies only)."""
    decks = {int(s): deck_text(n) for s, n in fx["decks"].items()}
    return SeatOnly(from_sim_table(decks[0], decks[1], table or fx["table"], fx["first"], 1))


def guesses_of(fx: dict, table: dict | None = None, seeds: list[int] = SEEDS):
    return deal(game_of(fx, table), ROCKS, seeds, RevealTracker())


def live_actions(guesses) -> list[dict]:
    """The decision's actions as the live bridge would list them (the engine lists the same dicts)."""
    return guesses[0].game.copy().decision()["actions"]


def with_life(table: dict, seat: int, n: int) -> dict:
    """The table with n of `seat`'s trash cards moved back to the top of their Life, face down."""
    t = copy.deepcopy(table)
    p = t["players"][seat]
    for _ in range(n):
        c = p["trash"].pop()
        c["face_up"] = False
        p["life"].append(c)
    return t


def deck_counts(name: str) -> Counter:
    c = Counter()
    for line in deck_text(name).splitlines():
        if line.strip():
            n, cid = line.strip().split("x")
            c[cid] += int(n)
    return c


def py_forced_win(game, attacker, node_cap, **kw):
    """The Python search, on purpose: the pre-filter's soundness tests are about it, and the native search has no prune.
    A `moves` other than the default `attacker_moves` object always takes the Python path."""
    return forced_win(game, attacker, node_cap, moves=lambda d: attacker_moves(d), **kw)


FIXTURE_NAMES = ["zach_main", "rocks_counter", "rocks_counter_busy", "rocks_main", "rocks_trigger", "rocks_deckout",
                 "rocks_mohji"]


@pytest.mark.parametrize("name", FIXTURE_NAMES)
def test_a_fixture_names_its_source_and_keeps_each_seats_cards_as_its_deck(name):
    fx = fixture(name)
    assert fx["source"]["game"] >= 1000000 and fx["source"]["step"] >= 0 and fx["edits"]
    assert (GAMES / f"{fx['source']['game']}.json").exists()
    t = fx["table"]
    assert t["effect"] is None
    for seat, deck in fx["decks"].items():
        p = t["players"][int(seat)]
        ids = Counter([p["leader"]["id"]])
        for zone in ("characters", "stage", "hand", "life", "trash", "deck"):
            ids.update(c["id"] for c in p[zone])
        assert ids == deck_counts(deck)
    guesses_of(fx)  # the engine takes it (it would raise TableRefused otherwise)


# ---- the real lethal --------------------------------------------------------------------------------------------

def test_a_real_lethal_is_found():
    """Zach's turn, main phase: his 2 active attackers and 2 DON against Rocks at 0 Life, no counters, no blockers."""
    fx = fixture("zach_main")
    guesses = guesses_of(fx)
    d = guesses[0].game.copy().decision()
    assert (d["state"]["phase"], d["state"]["turn_player"], d["actor"]) == ("PlayerTurn_Action", ZACH, ZACH)
    assert len(guesses[0].game.copy().decision()["state"]["players"][ROCKS]["life"]) == 0
    assert all(forced_win(g.game.copy(), ZACH, CFG.node_cap) is True for g in guesses)


def test_one_attacker_per_life_card_is_what_the_lethal_needs():
    """With 2 attackers, Rocks at 1 Life still loses, and at 2 Life he doesn't: the lethal is real, not a bug of the
    table (the same table with Life cards moved back from Rocks's trash)."""
    fx = fixture("zach_main")
    won = {n: [forced_win(g.game.copy(), ZACH, CFG.node_cap)
               for g in guesses_of(fx, with_life(fx["table"], ROCKS, n))] for n in (0, 1, 2)}
    assert won[0] == won[1] == [True] * len(SEEDS)
    assert won[2] == [False] * len(SEEDS)


def test_attacker_moves_leave_out_the_engines_end_turn_on_a_real_decision():
    fx = fixture("zach_main")
    d = guesses_of(fx)[0].game.copy().decision()
    kinds = [a["kind"] for a in d["actions"]]
    assert any(k in END_KINDS for k in kinds)
    moves = attacker_moves(d)
    assert moves and all(d["actions"][i]["kind"] not in END_KINDS for i in moves)
    assert len(moves) == len(kinds) - sum(k in END_KINDS for k in kinds)


# ---- a counter that saves it ------------------------------------------------------------------------------------

def test_a_real_counter_that_saves_it_is_kept():
    """Rocks's counter step on Zach's turn, Rocks at 0 Life. Zach's leader (5000) attacks Rocks's leader (5000) and has
    nothing else to attack with. Not countering loses at once; Buckin's +1000 stops the attack."""
    fx = fixture("rocks_counter")
    guesses = guesses_of(fx)
    live = live_actions(guesses)
    assert [a["kind"] for a in live] == ["button", "click"]  # 0: ResolveAttack, 1: Buckin as a counter
    assert live[0]["button"] == "ResolveAttack"
    assert guesses[0].game.copy().decision()["state"]["phase"] == "Attack_WaitOnCounters"
    res = defensive([0, 1], live, guesses, ROCKS, CFG.node_cap, CFG.lethal_slack_games)
    assert res.kept == [1] and res.dropped == [0]
    assert res.counts == {0: len(SEEDS), 1: 0} and res.unknown == 0


def test_a_counter_that_does_not_save_it_drops_nothing():
    """The same step with the 10 DON back on Zach's leader (15000): no counter helps, so every option loses the same
    and none is dropped for it."""
    fx = fixture("rocks_counter")
    t = copy.deepcopy(fx["table"])
    t["players"][ZACH]["leader"]["don"] = 10
    t["players"][ZACH]["don_rested"] -= 10
    guesses = guesses_of(fx, t)
    live = live_actions(guesses)
    res = defensive([0, 1], live, guesses, ROCKS, CFG.node_cap, CFG.lethal_slack_games)
    assert res.counts == {0: len(SEEDS), 1: len(SEEDS)} and res.dropped == []


# ---- the cap -----------------------------------------------------------------------------------------------------

def test_a_real_cap_hit_vetoes_nothing():
    # forced_win: Rocks at 2 Life is a full search (every line fails), so 10 decisions are not enough (the pre-filter
    # would see at once that 2 attackers can't beat 2 Life, so it is off here)
    fx = fixture("zach_main")
    harder = guesses_of(fx, with_life(fx["table"], ROCKS, 2))
    assert forced_win(harder[0].game.copy(), ZACH, 10, prune=False) is None
    assert forced_win(harder[0].game.copy(), ZACH, CFG.node_cap, prune=False) is False
    # defensive: on a busy counter step every guess is unknown for every option, and nothing is dropped
    busy = fixture("rocks_counter_busy")
    guesses = guesses_of(busy)
    live = live_actions(guesses)
    options = list(range(len(live)))
    capped = defensive(options, live, guesses, ROCKS, 10, CFG.lethal_slack_games)
    assert capped.unknown == len(options) * len(guesses)
    assert capped.dropped == [] and capped.kept == options and capped.counts == {o: 0 for o in options}
    assert defensive(options, live, guesses, ROCKS, CFG.node_cap, CFG.lethal_slack_games).unknown == 0


# ---- Rocks's own forced win ---------------------------------------------------------------------------------------

def test_rocks_takes_a_real_forced_win():
    """Rocks's turn, main phase: 2 active attackers and 2 DON against Zach at 0 Life with no hand and no blockers."""
    fx = fixture("rocks_main")
    guesses = guesses_of(fx)
    live = live_actions(guesses)
    d = guesses[0].game.copy().decision()
    assert (d["state"]["phase"], d["state"]["turn_player"], d["actor"]) == ("PlayerTurn_Action", ROCKS, ROCKS)
    options = list(range(len(live)))
    probs = [1 / len(options)] * len(options)
    pick = offensive(options, live, guesses, ROCKS, CFG.node_cap, probs)
    assert pick is not None and live[pick]["kind"] == "attack"
    assert live[pick]["kind"] not in END_KINDS
    # a pick that really wins in every dealt game
    for g in guesses:
        after = g.game.copy()
        after.decision()
        after.apply(pick)
        assert forced_win(after, ROCKS, CFG.node_cap) is True
    # with 2 Life for Zach, two attackers are one short: nothing is forced
    harder = guesses_of(fx, with_life(fx["table"], ZACH, 2))
    assert offensive(options, live_actions(harder), harder, ROCKS, CFG.node_cap, probs) is None


# ---- the pre-filter: an attacker with too few attacks left can't win ------------------------------------------------

def state_of(guesses) -> dict:
    return guesses[0].game.copy().decision()["state"]


def test_the_pre_filter_counts_attacks_left_against_life():
    fx = fixture("zach_main")
    t = fx["table"]
    assert [hits_out_of_reach(state_of(guesses_of(fx, with_life(t, ROCKS, n))), ZACH) for n in (0, 1, 2, 3)] == \
        [False, False, True, True]  # 2 active attackers: a 3rd hit is out of reach
    rx = fixture("rocks_main")
    assert [hits_out_of_reach(state_of(guesses_of(rx, with_life(rx["table"], ZACH, n))), ROCKS) for n in (0, 1, 2)] == \
        [False, False, True]


def test_the_pre_filter_counts_the_attack_in_progress():
    """At the counter step Zach's leader's attack is already declared and the leader is rested: that is one attack."""
    fx = fixture("rocks_counter")
    assert hits_out_of_reach(state_of(guesses_of(fx)), ZACH) is False  # Rocks at 0 Life: the one attack wins
    assert hits_out_of_reach(state_of(guesses_of(fx, with_life(fx["table"], ROCKS, 1))), ZACH) is True


def test_the_pre_filter_sees_an_early_turn_cant_be_won():
    """Zach's 3rd turn against 5 Life with one rested character: the check that cost two minutes."""
    rec = json.loads((GAMES / "1000005.json").read_text())
    s = rec["moves"][35]["state"]
    assert (s["turn_player"], len(s["players"][ROCKS]["life"])) == (ZACH, 5)
    assert hits_out_of_reach(s, ZACH) is True


def test_the_pre_filter_only_trusts_cards_it_was_checked_against():
    """VETTED_CARD_IDS is the card ids of both decks, read by hand for Double Attack, Banish, Life removal, untap and
    forced draws. A deck that gains a card must be read again before the list (and so the pre-filter) takes it."""
    ids = set()
    for name in ("rocks", "buggy_user"):
        ids |= set(deck_counts(name))
    assert ids <= VETTED_CARD_IDS


def test_the_pre_filter_is_off_when_a_card_it_never_checked_is_in_the_state():
    fx = fixture("zach_main")
    s = state_of(guesses_of(fx, with_life(fx["table"], ROCKS, 3)))
    assert hits_out_of_reach(s, ZACH) is True
    for zone, seat in (("deck", ROCKS), ("deck", ZACH), ("life", ROCKS), ("trash", ROCKS), ("characters", ZACH)):
        t = copy.deepcopy(s)
        t["players"][seat][zone][0]["id"] = "OP01-001"
        assert hits_out_of_reach(t, ZACH) is False, zone
    t = copy.deepcopy(s)
    t["players"][ZACH]["leader"]["id"] = "OP01-001"
    assert hits_out_of_reach(t, ZACH) is False


MOHJI = "ST25-005"  # [On K.O.] draw 1: the one forced draw in the two decks


def with_deck_size(table: dict, seat: int, n: int) -> dict:
    """The table with `seat`'s deck cut to n cards (the rest to its trash) or grown to n (from its trash, no Mohji)."""
    t = copy.deepcopy(table)
    p = t["players"][seat]
    while len(p["deck"]) > n:
        c = p["deck"].pop(0)
        c["face_up"] = True
        p["trash"].append(c)
    while len(p["deck"]) < n:
        c = next(c for c in p["trash"] if c["id"] != MOHJI)
        p["trash"].remove(c)
        c["face_up"] = False
        p["deck"].append(c)
    return t


def agree_pruned_and_not(table_fx, table, attacker: int, cap: int = 20000) -> list:
    """(out of reach, unpruned, pruned) per seed 1..5; the pre-filter must lose nothing (prune_is_sound) and the
    pruned and unpruned answers must be the same."""
    rows = []
    for g in guesses_of(table_fx, table, seeds=[1, 2, 3, 4, 5]):
        oor = hits_out_of_reach(g.game.copy().decision()["state"], attacker)
        slow = py_forced_win(g.game.copy(), attacker, cap, prune=False)
        fast = py_forced_win(g.game.copy(), attacker, cap)
        prune_is_sound(g.game, attacker, cap)
        assert slow == fast, (oor, slow, fast)
        rows.append((oor, slow, fast))
    return rows


def test_the_defenders_own_draw_can_deck_it_out_at_the_end_of_the_turn():
    """Rocks has no attacks left, so ending the turn is all he can do: with Zach's deck at 1 card Zach draws his last
    card, with 2 he doesn't. forced_win counts the deck-out at the defender's draw as a win."""
    fx = fixture("rocks_deckout")
    assert {r[1:] for r in agree_pruned_and_not(fx, None, ROCKS)} == {(True, True)}
    rows = agree_pruned_and_not(fx, with_deck_size(fx["table"], ZACH, 2), ROCKS)
    assert {r[1:] for r in rows} == {(False, False)}


def test_a_mohji_ko_forces_a_draw_that_can_deck_the_defender_out():
    """Zach has 2 rested Mohji, Life 2, an empty hand; Rocks has only his leader active, 10 DON and OP17-118 (which
    draws and plays a Rush Shiki): K.O.ing both Mohji empties a deck of 2 or 3 (a draw each plus his own draw), not 4."""
    fx = fixture("rocks_mohji")
    for n, win in ((2, True), (3, True), (4, False)):
        rows = agree_pruned_and_not(fx, with_deck_size(fx["table"], ZACH, n), ROCKS)
        assert {r[1:] for r in rows} == {(win, win)}, n


def test_the_pre_filter_leaves_a_deck_one_draw_from_empty_alone():
    """No prune when the defender's deck is at most 1 (its own draw) plus one per Mohji on its field."""
    fx = fixture("zach_main")
    s = state_of(guesses_of(fx, with_life(fx["table"], ROCKS, 3)))
    assert hits_out_of_reach(s, ZACH) is True
    for mohji in (0, 1, 2):
        for n, pruned in ((1 + mohji, False), (2 + mohji, True)):
            t = copy.deepcopy(s)
            p = t["players"][ROCKS]
            p["characters"] = [dict(p["deck"][0], id=MOHJI, rested=True) for _ in range(mohji)]
            p["deck"] = [p["deck"][0]] * n
            assert hits_out_of_reach(t, ZACH) is pruned, (mohji, n)


def test_the_pre_filter_leaves_a_state_it_cant_read_alone():
    assert hits_out_of_reach({"turn_player": 0}, 0) is False


def test_a_pruned_search_agrees_with_the_unpruned_one_on_the_fixtures():
    for name, attacker, life_seat in (("zach_main", ZACH, ROCKS), ("rocks_main", ROCKS, ZACH)):
        fx = fixture(name)
        for n in (0, 1, 2):
            for g in guesses_of(fx, with_life(fx["table"], life_seat, n)):
                assert py_forced_win(g.game.copy(), attacker, CFG.node_cap) == \
                    py_forced_win(g.game.copy(), attacker, CFG.node_cap, prune=False)


class _OutOfNodes(Exception):
    pass


def winning_line(game, attacker: int, cap: int) -> list[dict] | None:
    """The states of every decision in a winning strategy for `attacker` (unpruned: the same search as forced_win with
    prune off, that keeps what it visited), or None when it finds no win in `cap` decisions."""
    left = [cap]

    def go(g):
        left[0] -= 1
        if left[0] < 0:
            raise _OutOfNodes
        d = g.decision()
        if d is None:
            return [] if g.winner() == attacker else None
        if d["state"]["turn_player"] != attacker:
            return None
        if d["actor"] == attacker:
            for i in attacker_moves(d):
                child = g.copy()
                child.apply(i)
                sub = go(child)
                if sub is not None:
                    return [d["state"]] + sub
            return None
        line = [d["state"]]
        for i in range(len(d["actions"])):
            child = g.copy()
            child.apply(i)
            sub = go(child)
            if sub is None:
                return None
            line += sub
        return line

    try:
        return go(game)
    except _OutOfNodes:
        return None


TRIGGERS = ("OP09-057", "OP06-058")  # the [Trigger] cards of both decks


def test_the_pre_filter_keeps_a_win_through_a_life_trigger():
    """Rocks's leader and Shiki against Zach at 1 Life: both hits are needed. When the first hit lands on a [Trigger]
    Life card the engine stops at Life_ActivateTrigger with the card still in Life; the attack that hit it must still
    count there."""
    fx = fixture("rocks_trigger")
    src = game_of(fx)
    seeds = []
    for seed in range(1, 61):
        g = deal(src, ROCKS, [seed], RevealTracker())[0].game
        if g.copy().decision()["state"]["players"][ZACH]["life"][-1]["id"] in TRIGGERS:
            seeds.append(seed)
    assert len(seeds) >= 3
    seen = set()
    for seed in seeds:
        g = deal(src, ROCKS, [seed], RevealTracker())[0].game
        line = winning_line(g.copy(), ROCKS, CFG.node_cap)
        assert line is not None
        seen.update(s["phase"] for s in line)
        assert py_forced_win(g.copy(), ROCKS, CFG.node_cap) is True
        assert not any(hits_out_of_reach(s, ROCKS) for s in line)
    assert "Life_ActivateTrigger" in seen


def prune_is_sound(game, attacker: int, cap: int) -> bool:
    """Asserts the pre-filter loses nothing at `game`; returns whether the unpruned search proved a win. A win it finds
    must still be found pruned, and no state on its winning line (not just the root) may be out of reach. The pruned
    search may find more within the cap (it has less to search), but never a win the unpruned search refutes."""
    line = winning_line(game.copy(), attacker, cap)
    fast = py_forced_win(game.copy(), attacker, cap)
    if line is not None:
        assert fast is True
        assert not any(hits_out_of_reach(s, attacker) for s in line)
        return True
    if fast is True:
        assert py_forced_win(game.copy(), attacker, cap, prune=False) is not False
    return False


def test_the_pre_filter_never_skips_a_forced_win_on_the_saved_games():
    """On Rocks's last decisions of every saved game (the last turn, where a lethal is most likely): wherever the
    unpruned search finds a forced win after an option, the pruned one does too and the state is not called out of
    reach, and the pruned search never finds a win the unpruned one refutes (it may find more within the cap: it has less to
    search). Both run to the same node cap."""
    decks = {n: load_deck(REPO / "decks" / f"{n}.txt") for n in ("rocks", "buggy_user")}
    cuts = cuts_for(decks.values())
    stream = SeedStream(15)
    found = checked = 0
    for rec in saved_games():
        steps = [(k, m["state"]["turn"]) for k, m, *_ in rocks_decisions(rec, cuts)]  # (a source is good only for its own step)
        last = max(turn for _, turn in steps)
        want = {k for k, turn in steps if turn == last}
        for k, m, keep, own, src in rocks_decisions(rec, cuts):
            if k not in want:
                continue
            attacker = m["state"]["turn_player"]
            g = deal(src, ROCKS, [stream.next()], RevealTracker())[0]
            for option in keep:
                after = _after(g, m["actions"], option)
                root = after.decision() if after is not None else None
                if root is None or root["state"]["turn_player"] != attacker:
                    continue
                checked += 1
                found += prune_is_sound(after, attacker, 60)
    assert checked > 500 and found >= 20  # the check had forced wins to lose


def test_the_pre_filter_is_sound_on_every_state_of_the_fixtures_winning_lines():
    """The same check, with the node cap high enough to prove wins in full, on 60 guesses of each fixture that Zach or
    Rocks can win (one of them reaches the Life [Trigger] prompt)."""
    for name, attacker, life_seat in (("zach_main", ZACH, ROCKS), ("rocks_main", ROCKS, ZACH),
                                      ("rocks_trigger", ROCKS, ZACH)):
        fx = fixture(name)
        found = 0
        for g in guesses_of(fx, seeds=list(range(1, 61))):
            found += prune_is_sound(g.game, attacker, CFG.node_cap)
        assert found >= 30, name


# ---- the cost on the saved games ----------------------------------------------------------------------------------

def saved_games() -> list[dict]:
    """Raw JSON, not HumanGameRecord.from_json (that rewrites power in the oldest records)."""
    return [json.loads(p.read_text()) for p in sorted(GAMES.glob("*.json"))]


def decision_of(move: dict) -> dict:
    return {k: move[k] for k in ("state", "actions", "actor", "log")}


def rocks_decisions(rec: dict, cuts):
    """Walk a game with a GameFollower. Yields (step, move, keep, own_turn, source) for each Rocks decision the agent
    would search: not the mulligan, more than one option, and the follow able to deal."""
    seat_of = {n: int(s) for s, n in rec["decks"].items()}
    f = GameFollower({int(s): deck_text(n) for s, n in rec["decks"].items()}, rec["first"], human_seat=rec["human_seat"])
    for k, m in enumerate(rec["moves"]):
        f.sync(decision_of(m))
        if m["actor"] == seat_of["rocks"] and m["state"]["turn"] != 0 and (src := f.source()) is not None:
            keep = offered(m["state"], m["actions"], cuts)
            if len(keep) > 1:
                yield k, m, keep, m["state"]["turn_player"] == ROCKS, src
        f.apply(m["actions"][m["chosen"]])


def spread(items: list, n: int) -> list:
    """n items evenly spread over the list (all of it when it is shorter)."""
    if len(items) <= n:
        return list(items)
    return [items[(i * len(items)) // n] for i in range(n)]


def percentile(xs: list[float], q: float) -> float:
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(q * len(xs)))]


def check_result(result, keep: list[int], own_turn: bool):
    if own_turn:
        assert result is None or result in keep  # offensive: a forced option or nothing
    else:
        assert isinstance(result, LethalResult)
        assert sorted(result.kept + result.dropped) == sorted(keep) and result.kept
        assert set(result.counts) == set(keep) and all(0 <= c <= CFG.lethal_worlds for c in result.counts.values())
        assert 0 <= result.unknown <= len(keep) * CFG.lethal_worlds


def test_lethal_cost_on_saved_games(monkeypatch):
    """Times the lethal check as the agent calls it (32 guessed games, node cap 5000, no deadline) on Rocks's decisions
    in the 24 saved games: 8 spread over each turn by default (16 decisions, to keep the run short: the full-run
    numbers are in the task report), OPTCG_LETHAL_COST_PER_KIND=25 for about 50, every decision with
    OPTCG_LETHAL_COST_FULL=1."""
    full = os.environ.get("OPTCG_LETHAL_COST_FULL") == "1"
    per_kind = int(os.environ.get("OPTCG_LETHAL_COST_PER_KIND", "8"))
    recs = saved_games()
    assert len(recs) == 24
    decks = {n: load_deck(REPO / "decks" / f"{n}.txt") for n in ("rocks", "buggy_user")}
    cuts = cuts_for(decks.values())
    # first pass: which decisions there are (the follower is cheap next to the search)
    eligible = [(i, k, own) for i, rec in enumerate(recs) for k, _, _, own, _ in rocks_decisions(rec, cuts)]
    assert sum(own for *_, own in eligible) > 50 and sum(not own for *_, own in eligible) > 50
    chosen = set()
    for want in (True, False):
        pool = [(i, k) for i, k, own in eligible if own == want]
        chosen.update(pool if full else spread(pool, per_kind))
    stream = SeedStream(14)
    capped = [0]  # searches that came back unknown; `offensive` returns only an option, so count them where they end
    real_forced_win = lethal.forced_win

    def counting(*a, **kw):
        r = real_forced_win(*a, **kw)
        capped[0] += r is None
        return r

    monkeypatch.setattr(lethal, "forced_win", counting)
    rows = []  # (own_turn, phase, seconds, unknown, forced or dropped)
    for i, rec in enumerate(recs):
        for k, m, keep, own, src in rocks_decisions(rec, cuts):
            if (i, k) not in chosen:
                continue
            seeds = [stream.next() for _ in range(CFG.lethal_worlds)]
            probs = [1 / len(keep)] * len(keep)
            capped[0] = 0
            t0 = time.monotonic()
            guesses = deal(src, ROCKS, seeds, RevealTracker())
            if own:
                result = offensive(keep, m["actions"], guesses, ROCKS, CFG.node_cap, probs)
                unknown, acted = capped[0], result is not None
            else:
                result = defensive(keep, m["actions"], guesses, ROCKS, CFG.node_cap, CFG.lethal_slack_games)
                unknown, acted = result.unknown, bool(result.dropped)
                assert capped[0] == unknown  # the count agrees with defensive's own
            seconds = time.monotonic() - t0
            check_result(result, keep, own)
            rows.append((own, m["state"]["phase"], seconds, unknown, acted))
    assert rows and len(rows) == len(chosen)
    if not full:
        assert len(rows) <= 2 * per_kind

    def summary(sel):
        ts = [r[2] for r in sel]
        return {"n": len(sel), "mean_s": statistics.fmean(ts), "median_s": statistics.median(ts),
                "p95_s": percentile(ts, 0.95), "max_s": max(ts),
                "unknown_rate": sum(r[3] > 0 for r in sel) / len(sel), "acted": sum(r[4] for r in sel)}

    report = {"all": summary(rows), "own turn (offensive)": summary([r for r in rows if r[0]]),
              "Zach's turn (defensive)": summary([r for r in rows if not r[0]])}
    for phase in sorted({r[1] for r in rows}):
        report[phase] = summary([r for r in rows if r[1] == phase])
    report["eligible_own"] = sum(own for *_, own in eligible)
    report["eligible_zach"] = sum(not own for *_, own in eligible)
    print("\nLETHAL COST", "FULL" if full else "SAMPLE", json.dumps(report, indent=1))
    assert all(r[2] >= 0 for r in rows) and all(r[3] >= 0 for r in rows)


# ---- the native search: the engine's own forced_win ---------------------------------------------------------------

class Spy:
    """An engine game with a `forced_win` that records its calls and passes them on (a pyo3 method can't be patched)."""

    def __init__(self, game):
        self.game, self.calls = game, []

    def forced_win(self, attacker, node_cap, deadline_s=None):
        self.calls.append((attacker, node_cap, deadline_s))
        return self.game.forced_win(attacker, node_cap, deadline_s)

    def __getattr__(self, name):
        return getattr(self.game, name)


class NoNative:
    """The same game without a `forced_win` attribute: what the toy game looks like to the dispatch."""

    def __init__(self, game):
        self.game = game

    def decision(self):
        return self.game.decision()

    def apply(self, i):
        self.game.apply(i)

    def winner(self):
        return self.game.winner()

    def copy(self):
        return NoNative(self.game.copy())


def sampled_roots(per_kind: int) -> list[tuple[object, int, bool]]:
    """(guessed game at a Rocks decision of a saved game, the seat whose turn it is, own turn) for `per_kind` decisions
    of each turn kind, spread over the 24 saved games."""
    decks = {n: load_deck(REPO / "decks" / f"{n}.txt") for n in ("rocks", "buggy_user")}
    cuts = cuts_for(decks.values())
    recs = saved_games()
    eligible = [(i, k, own) for i, rec in enumerate(recs) for k, _, _, own, _ in rocks_decisions(rec, cuts)]
    chosen = set()
    for want in (True, False):
        chosen.update(spread([(i, k) for i, k, own in eligible if own == want], per_kind))
    stream = SeedStream(31)
    roots = []
    for i, rec in enumerate(recs):
        for k, m, keep, own, src in rocks_decisions(rec, cuts):
            if (i, k) in chosen:
                g = deal(src, ROCKS, [stream.next()], RevealTracker())[0].game
                roots.append((g, m["state"]["turn_player"], own))
    return roots


@pytest.mark.parametrize("cap", [50, 2000])
def test_the_native_search_equals_the_python_one_on_every_fixture(cap):
    compared = unknown = 0
    for name, attackers in (("zach_main", (ZACH, ROCKS)), ("rocks_counter", (ZACH, ROCKS)),
                            ("rocks_counter_busy", (ZACH, ROCKS)), ("rocks_main", (ROCKS, ZACH)),
                            ("rocks_trigger", (ROCKS, ZACH)), ("rocks_deckout", (ROCKS, ZACH)),
                            ("rocks_mohji", (ROCKS, ZACH))):
        fx = fixture(name)
        tables = [fx["table"]] + [with_life(fx["table"], s, n) for s in (ROCKS, ZACH) for n in (1, 2)]
        for table in tables:
            for g in guesses_of(fx, table):
                for attacker in attackers:
                    native = forced_win(g.game.copy(), attacker, cap, prune=False)
                    assert native == py_forced_win(g.game.copy(), attacker, cap, prune=False), (name, attacker)
                    compared += 1
                    unknown += native is None
    assert compared >= 7 * 5 * 8 * 2
    assert 0 < unknown < compared if cap == 50 else True  # a cap of 50 cuts some searches short, and both agree on which


@pytest.mark.parametrize("cap", [50, 2000])
def test_the_native_search_equals_the_python_one_on_saved_game_decisions(cap):
    roots = sampled_roots(per_kind=25)
    assert sum(own for *_, own in roots) >= 25 and sum(not own for *_, own in roots) >= 25 and len(roots) >= 50
    seen = Counter()
    for g, turn_player, own in roots:
        for attacker in (turn_player, 1 - turn_player):
            native = forced_win(g.copy(), attacker, cap, prune=False)
            assert native == py_forced_win(g.copy(), attacker, cap, prune=False), (turn_player, attacker, own)
            seen[native] += 1
    assert seen[None] > 0 if cap == 50 else True
    assert seen[True] + seen[False] > 0


def test_an_engine_game_goes_native_and_is_left_unchanged():
    fx = fixture("zach_main")
    g = guesses_of(fx)[0].game
    before = g.copy().decision()
    spy = Spy(g.copy())
    assert forced_win(spy, ZACH, 5000, prune=False) is True
    assert spy.calls == [(ZACH, 5000, None)]
    assert spy.decision() == before


def test_the_native_call_gets_the_time_left_to_the_deadline():
    spy = Spy(guesses_of(fixture("zach_main"))[0].game.copy())
    assert forced_win(spy, ZACH, 5000, deadline=time.monotonic() + 30, prune=False) is True
    (_, _, left), = spy.calls
    assert 0 < left <= 30


def test_a_past_deadline_is_unknown_on_the_native_path_with_or_without_the_prune():
    fx = fixture("zach_main")
    for table in (fx["table"], with_life(fx["table"], ROCKS, 3)):  # the second is out of reach for the pre-filter
        for prune in (False, True):
            spy = Spy(guesses_of(fx, table)[0].game.copy())
            assert forced_win(spy, ZACH, 5000, deadline=time.monotonic() - 1, prune=prune) is None


def test_a_set_cancel_raises_before_the_native_call():
    spy = Spy(guesses_of(fixture("zach_main"))[0].game.copy())
    with pytest.raises(lethal.Cancelled):
        forced_win(spy, ZACH, 5000, cancel=lambda: True)
    assert spy.calls == []
    calls = []
    spy = Spy(guesses_of(fixture("zach_main"))[0].game.copy())
    forced_win(spy, ZACH, 5000, cancel=lambda: calls.append(1) or False)
    assert calls == [1]  # asked once, before the call


def test_a_game_without_the_native_search_goes_python():
    fx = fixture("zach_main")
    plain = NoNative(guesses_of(fx)[0].game.copy())
    assert not hasattr(plain, "forced_win")
    assert forced_win(plain, ZACH, 5000) is True  # the Python search needs only decision, apply, winner and copy
    harder = NoNative(guesses_of(fx, with_life(fx["table"], ROCKS, 2))[0].game.copy())
    assert forced_win(harder, ZACH, 10, prune=False) is None


def test_the_toy_game_goes_python():
    from tests.lookahead.test_lethal import pos
    game = pos([1]).seat_copy(1, 1)
    assert not hasattr(game, "forced_win")
    assert forced_win(game, 0, 5000) is True


def test_a_non_default_moves_goes_python():
    spy = Spy(guesses_of(fixture("zach_main"))[0].game.copy())
    assert forced_win(spy, ZACH, 5000, moves=lambda d: attacker_moves(d), prune=False) is True
    assert spy.calls == []
    assert forced_win(spy, ZACH, 5000, moves=attacker_moves, prune=False) is True
    assert len(spy.calls) == 1  # the default object itself still goes native


def test_the_prune_stops_the_native_path_before_the_call_when_out_of_reach():
    fx = fixture("zach_main")
    spy = Spy(guesses_of(fx, with_life(fx["table"], ROCKS, 3))[0].game.copy())
    assert forced_win(spy, ZACH, 5000) is False
    assert spy.calls == []
    spy = Spy(guesses_of(fx)[0].game.copy())  # in reach: it searches
    assert forced_win(spy, ZACH, 5000) is True and len(spy.calls) == 1


def test_a_node_cap_of_zero_is_unknown_on_both_paths():
    g = guesses_of(fixture("zach_main"))[0].game
    assert forced_win(g.copy(), ZACH, 0, prune=False) is None
    assert py_forced_win(g.copy(), ZACH, 0, prune=False) is None
