import copy
import random
import time

import pytest

from optcg_ai.lookahead.clock import Budget
from optcg_ai.lookahead.flat import FlatConfig, RootInfo, flat_search
from optcg_ai.lookahead.guesses import Guess, deal
from optcg_ai.lookahead.playout import Cancelled
from optcg_ai.lookahead.tree import TreeConfig, tree_search
from tests.lookahead.toy import CarelessPlayers, ScriptedGame, ScriptedPlayers, ToyGame, ToyTracker, toy_key

ATTACH, ATTACK, END = 0, 1, 2


# ---- helpers -----------------------------------------------------------------------------------------------------

def _root(n, probs=None):
    probs = probs or [1.0 / n] * n
    return RootInfo([{"kind": "opt", "i": i} for i in range(n)], list(range(n)), probs, rocks_seat=0, own_turn=True)


def _scripted(n_options, start=0, short=()):
    """deal_one() for ScriptedGame worlds with consecutive seeds; seeds in `short` offer only one option."""
    state = {"next": start}

    def deal_one():
        seed = state["next"]
        state["next"] += 1
        return Guess(ScriptedGame(1 if seed in short else n_options, seed), ToyTracker())
    return deal_one


def _toy_dealer(game, seat=0, start=1):
    """deal_one() and deal_block(n) over one shared seed counter: seat copies of a real toy game."""
    state = {"next": start}

    def deal_block(n):
        seeds = list(range(state["next"], state["next"] + n))
        state["next"] += n
        return deal(game, seat, seeds, ToyTracker())
    return (lambda: deal_block(1)[0]), deal_block


def _search(root, deal_one, players, budget, *, cfg=None, flat=None, allowed=None, reuse=None, seed=0,
            must_keep=None, key=toy_key, root_key="root", turn=1, cancel=lambda: False):
    return tree_search(root, deal_one, players, budget, flat or FlatConfig(), cfg or TreeConfig(), allowed, reuse,
                       cancel, key=key, seed=seed, must_keep=must_keep, root_key=root_key, turn=turn)


def two_step(zach_deck=(2, 2, 2)):
    """Rocks (seat 0) to move on turn 1 with [attach, attack, end]. Zach has no life and a 2-counter in hand (his
    deck is all 2s): attack alone is 3 power against 2 + 2 and misses; attach first makes it 4 against 4, a hit and
    the win. Rocks has life to spare for Zach's turn."""
    return ToyGame.position(0, life=[3, 0], hands=[[], [2]], decks=[[1, 1, 1], list(zach_deck)], seed=5, don=1,
                            attacks=1)


def _toy_root(game, probs):
    d = game.full_decision()
    return RootInfo(d["actions"], list(range(len(d["actions"]))), probs, rocks_seat=0, own_turn=True), d


# ---- the plan's five ---------------------------------------------------------------------------------------------

def test_keys_ignore_the_guessed_hidden_cards():
    # on the toy: guesses that differ in Zach's hidden hand reach Rocks's next decision with equal keys, and land on
    # one node
    game = two_step(zach_deck=(1, 2, 1, 2))
    root, d = _toy_root(game, [0.4, 0.3, 0.3])
    seen: dict[str, set] = {}

    def key(g, dd):
        k = toy_key(g, dd)
        seen.setdefault(k, set()).add(tuple(g.game.hidden_hand(1)))
        return k

    deal_one, _ = _toy_dealer(game)
    _, tree = _search(root, deal_one, CarelessPlayers(), Budget.passes(48), allowed=[ATTACH, END], key=key,
                      root_key=toy_key(None, d))
    (child,) = tree.root.children[ATTACH]
    assert len(seen[child]) >= 2  # Zach's guessed hands differed
    node = tree.nodes[child]
    assert sum(node.done.values()) == tree.root.done[ATTACH] > 1  # every attach pass went through that one node


def test_it_finds_a_two_step_line_flat_misses():
    game = two_step()
    probs = [0.2, 0.3, 0.5]  # the net would end its turn
    root, d = _toy_root(game, probs)
    deal_one, deal_block = _toy_dealer(game)
    flat = flat_search(root, deal_block, CarelessPlayers(), Budget.passes(72), FlatConfig())
    assert flat.pick == END and not flat.overrode  # every candidate's play-out ends the turn badly: all score -0.5
    res, tree = _search(root, _toy_dealer(game)[0], CarelessPlayers(), Budget.passes(72), root_key=toy_key(None, d))
    assert res.default == END and res.pick == ATTACH and res.overrode
    assert res.passes == 72 and res.worlds == 72 and res.worlds_mismatched == res.worlds_failed == 0
    by = {c.index: c for c in res.candidates}
    assert by[ATTACH].mean > 0.5 and by[END].mean == -0.5
    assert tree.max_depth >= 1 and len(tree.nodes) > 1


def test_the_override_rule_still_guards_the_net_pick():
    # a small edge keeps the default
    res, _ = _search(_root(2, [0.6, 0.4]), _scripted(2), ScriptedPlayers({0: 0.0, 1: 0.03}, noise_sd=0.02),
                     Budget.passes(64))
    assert res.pick == res.default == 0 and not res.overrode
    # a clear edge with enough visits overrides
    res, _ = _search(_root(2, [0.6, 0.4]), _scripted(2), ScriptedPlayers({0: 0.0, 1: 0.3}, 0.1, 0.1),
                     Budget.passes(64))
    assert res.default == 0 and res.pick == 1 and res.overrode
    by = {c.index: c for c in res.candidates}
    assert by[0].diff == 0.0 and by[1].diff == pytest.approx(0.3, abs=0.1) and by[1].passes == 32
    # fewer than min_override_worlds visits on a side: no override, even for a huge edge
    res, _ = _search(_root(2, [0.6, 0.4]), _scripted(2), ScriptedPlayers({0: 0.0, 1: 0.9}, noise_sd=0.01),
                     Budget.passes(14))
    assert {c.index: c.passes for c in res.candidates} == {0: 7, 1: 7}
    assert res.pick == res.default == 0 and not res.overrode
    # a lethal-dropped net pick is never the default, never a candidate and never picked, however well it scores
    res, _ = _search(_root(3, [0.6, 0.3, 0.1]), _scripted(3), ScriptedPlayers({0: 0.9, 1: 0.0, 2: 0.0}),
                     Budget.passes(48), allowed=[1, 2])
    assert res.default == 1 and res.pick != 0 and 0 not in [c.index for c in res.candidates]


def _first_tree():
    game = two_step()
    root, d = _toy_root(game, [0.2, 0.3, 0.5])
    _, tree = _search(root, _toy_dealer(game)[0], CarelessPlayers(), Budget.passes(36), root_key=toy_key(None, d))
    game.apply(ATTACH)  # the real game moves on: Rocks's next decision in the same turn
    root1, d1 = _toy_root(game, [0.3, 0.7])
    return game, tree, root1, toy_key(None, d1)


def test_the_tree_is_reused_within_a_turn_only():
    game, tree, root1, k1 = _first_tree()
    assert not tree.reused and k1 in tree.root.children[ATTACH]
    node = tree.nodes[k1]
    before = sum(node.done.values())
    assert before > 0
    res, tree1 = _search(root1, _toy_dealer(game, start=100)[0], CarelessPlayers(), Budget.passes(8), reuse=tree,
                         root_key=k1, turn=1)
    assert tree1.reused and tree1.root is node and tree1.root_key == k1
    assert sum(node.done.values()) == before + res.worlds and res.worlds == 8  # the new budget, on top
    # a new turn: fresh
    game, tree, root1, k1 = _first_tree()
    _, fresh = _search(root1, _toy_dealer(game, start=100)[0], CarelessPlayers(), Budget.passes(8), reuse=tree,
                       root_key=k1, turn=2)
    assert not fresh.reused and fresh.root is not tree.nodes[k1] and sum(fresh.root.done.values()) == 8
    # a key that is not a child of the old root (the old root itself, or no node at all): fresh
    game, tree, root1, k1 = _first_tree()
    for k in (tree.root_key, "nowhere"):
        _, fresh = _search(root1, _toy_dealer(game, start=100)[0], CarelessPlayers(), Budget.passes(8), reuse=tree,
                           root_key=k, turn=1)
        assert not fresh.reused and sum(fresh.root.done.values()) == 8
    # no tree to reuse: fresh
    _, fresh = _search(root1, _toy_dealer(game, start=100)[0], CarelessPlayers(), Budget.passes(8), reuse=None,
                       root_key=k1, turn=1)
    assert not fresh.reused and sum(fresh.root.done.values()) == 8


def test_the_budget_is_never_overspent():
    for passes in (1, 4, 7, 18, 72):
        for m in (2, 4, 8):
            budget = Budget.passes(passes)
            res, _ = _search(_root(8), _scripted(8), ScriptedPlayers({i: 0.0 for i in range(8)}), budget,
                             cfg=TreeConfig(m=m))
            assert res.passes <= passes and budget.used_passes == res.passes, (passes, m)
            if passes >= 2 * m:  # enough for a pass per candidate in each phase: all of it goes but an odd one out
                assert passes - res.passes < 2, (passes, m)
    # a seconds budget ends close to its deadline
    players = SlowScriptedPlayers({0: 0.0, 1: 0.0, 2: 0.0}, delay=0.005)
    started = time.monotonic()
    res, _ = _search(_root(3), _scripted(3), players, Budget.seconds(0.4))
    elapsed = time.monotonic() - started
    assert 0.25 <= elapsed <= 0.8
    assert res.passes > 3 * FlatConfig().block  # more than the first wave


class SlowScriptedPlayers(ScriptedPlayers):
    def __init__(self, table, delay):
        super().__init__(table)
        self.delay = delay

    def pick(self, items):
        time.sleep(self.delay)
        return super().pick(items)

    def score(self, items):
        time.sleep(self.delay)
        return super().score(items)


# ---- also --------------------------------------------------------------------------------------------------------

def test_a_seconds_budget_always_runs_the_first_wave():
    res, _ = _search(_root(2), _scripted(2), ScriptedPlayers({0: 0.0, 1: 0.0}), Budget.seconds(0.0))
    assert res.passes == 2 * FlatConfig().block and res.worlds == res.passes


def test_every_dealt_guess_spends_a_pass():
    budget = Budget.passes(32)
    # the passes alternate the two root actions; the odd seeds go to action 1, and these three offer only option 0
    res, _ = _search(_root(2), _scripted(2, short={1, 5, 9}), ScriptedPlayers({0: 0.0, 1: 0.0}), budget)
    assert res.passes == budget.used_passes == 32
    assert res.worlds_mismatched == 3 and res.worlds == 29 and res.worlds_failed == 0

    def raising():
        raise RuntimeError("the source refused")

    budget = Budget.passes(16)
    res, _ = _search(_root(2), raising, ScriptedPlayers({0: 0.0, 1: 0.0}), budget)
    assert res.passes == budget.used_passes == 16 and res.worlds_failed == 16 and res.worlds == 0
    assert res.pick == res.default == 0 and not res.overrode


def test_the_default_and_must_keep_are_searched_and_never_dropped():
    probs = [0.4, 0.2, 0.15, 0.1, 0.08, 0.05, 0.02]
    table = {0: -0.9, 1: 0.5, 2: 0.4, 3: 0.3, 4: 0.2, 5: 0.1, 6: -0.9}  # the default and must_keep score worst
    for seed in range(5):
        res, _ = _search(_root(7, probs), _scripted(7), ScriptedPlayers(table, noise_sd=0.05), Budget.passes(72),
                         cfg=TreeConfig(m=4), must_keep=[6], seed=seed)
        by = {c.index: c for c in res.candidates}
        assert res.default == 0 and 0 in by and 6 in by and len(by) == 4
        last = max(c.passes for c in res.candidates)
        assert by[0].passes == by[6].passes == last  # searched in every phase


def test_the_same_seed_repeats_and_another_seed_changes_the_candidates():
    def run(seed):
        res, _ = _search(_root(8), _scripted(8), ScriptedPlayers({i: i / 10 for i in range(8)}, 0.1, 0.1),
                         Budget.passes(24), cfg=TreeConfig(m=2), seed=seed)
        return res

    assert run(3) == run(3)
    assert len({tuple(c.index for c in run(s).candidates) for s in range(8)}) > 1


def test_a_cancel_stops_the_search():
    with pytest.raises(Cancelled):
        _search(_root(2), _scripted(2), ScriptedPlayers({0: 0.0, 1: 0.0}), Budget.passes(64), cancel=lambda: True)
    # a cancel that comes mid-search, inside a wave's play-out
    game = two_step()
    root, d = _toy_root(game, [0.2, 0.3, 0.5])
    calls = {"n": 0}

    def cancel():
        calls["n"] += 1
        return calls["n"] > 40

    with pytest.raises(Cancelled):
        _search(root, _toy_dealer(game)[0], CarelessPlayers(), Budget.passes(72), root_key=toy_key(None, d),
                cancel=cancel)


def test_new_nodes_reached_in_one_step_share_one_evaluate():
    game = two_step()
    root, d = _toy_root(game, [0.2, 0.3, 0.5])
    players = CarelessPlayers()
    _, tree = _search(root, _toy_dealer(game)[0], players, Budget.passes(36), allowed=[ATTACH, END],
                      root_key=toy_key(None, d))
    # 18 attach passes in one wave reach the same new decision in the same step: one node, one evaluate row
    assert players.evaluated[0] == 1
    node = tree.nodes[next(iter(tree.root.children[ATTACH]))]
    assert sum(node.done.values()) == 18
    assert node.done[0] > 0 and node.done[1] > 0  # attack and end: the virtual visits spread the passes


# ---- the engine --------------------------------------------------------------------------------------------------

def _engine():
    from optcg_ai import engine_link
    if not engine_link.available():
        pytest.skip("the engine wheel (optcg_engine) is not installed")
    return engine_link


def _decks():
    from optcg_ai.cards import load_deck
    from optcg_ai.engine_link import REPO
    return {0: load_deck(REPO / "decks" / "rocks.txt"), 1: load_deck(REPO / "decks" / "buggy_user.txt")}


def _real_rocks_decisions(game, decks, n, seed, min_turn=2):
    """Play `game` (a full engine game; Rocks is seat 0) with random moves, feeding a live tracker every log line as
    engine_games does. Yields (decision, tracker, keep) at up to n Rocks decisions with more than one offered option
    from `min_turn` on."""
    from optcg_ai.moves import cuts_for, offered
    from optcg_ai.reveals import RevealTracker
    tracker, cuts, rng, found = RevealTracker(), cuts_for(decks.values()), random.Random(seed), 0
    for _ in range(1500):
        d = game.full_decision()
        if d is None or found >= n:
            return
        tracker.feed(d["log"])
        keep = offered(d["state"], d["actions"], cuts)
        if d["actor"] == 0 and len(keep) > 1 and d["state"]["turn"] >= min_turn:
            found += 1
            yield d, tracker, keep
        game.apply(rng.randrange(len(d["actions"])))


def _traded(table, seat, n=3, life=0):
    """The table with n of `seat`'s hand cards traded for deck cards, and `life` face-down life cards too."""
    out = copy.deepcopy(table)
    p = out["players"][seat]
    for i in range(n):
        p["hand"][i], p["deck"][i] = p["deck"][i], p["hand"][i]
        p["hand"][i]["face_up"], p["deck"][i]["face_up"] = p["deck"][i]["face_up"], p["hand"][i]["face_up"]
    down = [i for i, c in enumerate(p["life"]) if not c["face_up"]][:life]
    for j, i in enumerate(down):
        k = n + j
        p["life"][i], p["deck"][k] = p["deck"][k], p["life"][i]
        p["life"][i]["face_up"], p["deck"][k]["face_up"] = False, False
    return out


def test_keys_ignore_the_guessed_hidden_cards_on_the_engine():
    link = _engine()
    from optcg_ai.lookahead.tree import rocks_view_key
    decks = _decks()
    key = rocks_view_key(decks, 0)
    rocks, buggy = link.deck_text("rocks"), link.deck_text("buggy_user")
    game = link.new_game(rocks, buggy, 0, 11)
    checked, table = 0, None
    for d, tracker, _ in _real_rocks_decisions(game, decks, 6, seed=3):
        # the real root's key (from the tracker the agent deals from) equals each fresh seat copy's first decision's,
        # and two guesses from different seeds give the same key
        redacted = tracker.redacted(0)
        real_key = key(Guess(None, redacted), d)
        guesses = deal(link.SeatOnly(game), 0, [1, 2], redacted)
        assert [key(g, g.next_decision()) for g in guesses] == [real_key, real_key]
        checked += 1
        if table is None and d["state"]["phase"] == "PlayerTurn_Action":
            table = game.full_table()
    assert checked == 6 and table is not None
    # two real tables that differ only in Zach's hidden hand and face-down life give equal keys, on the real
    # decision and on seat copies; trading Rocks's own hand changes the key
    def keys(t):
        g = link.from_sim_table(rocks, buggy, t, 0, 1)
        real = key(Guess(None, _fresh_tracker()), g.full_decision())
        guess = deal(link.SeatOnly(g), 0, [4], _fresh_tracker())[0]
        return real, key(guess, guess.next_decision())

    base = keys(table)
    zach = _traded(table, 1, n=3, life=1)
    assert [c["id"] for c in zach["players"][1]["hand"]] != [c["id"] for c in table["players"][1]["hand"]]
    assert keys(zach) == base and base[0] == base[1]
    rocks_traded = _traded(table, 0, n=2)
    assert [c["id"] for c in rocks_traded["players"][0]["hand"]] != [c["id"] for c in table["players"][0]["hand"]]
    assert keys(rocks_traded)[0] != base[0]


def _fresh_tracker():
    """A fresh live tracker: an imported table has no log behind it."""
    from optcg_ai.reveals import RevealTracker
    return RevealTracker()


def test_a_tree_search_on_real_decisions(rocks600, buggy600, db):
    link = _engine()
    import torch
    from optcg_ai.encode import encode
    from optcg_ai.infofilter import build_view
    from optcg_ai.lookahead.players import NetPlayers, forward
    from optcg_ai.lookahead.tree import rocks_options, rocks_view_key
    decks = _decks()
    key = rocks_view_key(decks, 0)
    game = link.new_game(link.deck_text("rocks"), link.deck_text("buggy_user"), 0, 21)
    searched = 0
    for d, tracker, keep in _real_rocks_decisions(game, decks, 3, seed=5, min_turn=3):
        enc = encode(build_view(d["state"], 0, tracker, decks), [d["actions"][k] for k in keep], db)
        logits, _ = forward(rocks600, [enc])
        probs = torch.softmax(logits[0, :len(keep)], dim=0).tolist()
        root = RootInfo(d["actions"], keep, probs, rocks_seat=0, own_turn=d["state"]["turn_player"] == 0)
        redacted = tracker.redacted(0)
        seeds = iter(range(1000, 2000))
        budget = Budget.passes(72)
        res, tree = tree_search(root, lambda: deal(link.SeatOnly(game), 0, [next(seeds)], redacted)[0],
                                NetPlayers(rocks600, buggy600, db, decks, 0, seed=7), budget, FlatConfig(),
                                TreeConfig(), None, None, key=key, seed=1, root_key=key(Guess(None, redacted), d),
                                turn=d["state"]["turn"], options=rocks_options(decks))
        assert res.pick in keep and res.default in keep
        assert res.passes == budget.used_passes <= 72 and res.worlds_failed == 0 and res.worlds > 0
        assert not tree.reused and tree.nodes
        searched += 1
    assert searched == 3
