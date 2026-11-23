import pytest

from optcg_ai.lookahead.clock import Budget
from optcg_ai.lookahead.flat import FlatConfig, RootInfo, flat_search
from optcg_ai.lookahead.guesses import Guess
from optcg_ai.lookahead.playout import Cancelled
from tests.lookahead.toy import ScriptedGame, ScriptedPlayers, ToyTracker


def _root(n, probs=None):
    probs = probs or [1.0 / n] * n
    return RootInfo([{"kind": "opt", "i": i} for i in range(n)], list(range(n)), probs, rocks_seat=0, own_turn=True)


def _dealer(n_options, dealt=None, odd_short=False, start=0):
    """deal_block(n): n fresh worlds with consecutive seeds; every world is also appended to `dealt`."""
    state = {"next": start}

    def deal_block(n):
        out = []
        for _ in range(n):
            seed = state["next"]
            state["next"] += 1
            short = odd_short and seed % 4 == 0
            out.append(Guess(ScriptedGame(1 if short else n_options, seed), ToyTracker()))
        if dealt is not None:
            dealt.extend(out)
        return out
    return deal_block


def _run(root, table, passes, world_sd=0.1, noise_sd=0.1, cfg=None, **kw):
    players = ScriptedPlayers(table, world_sd, noise_sd)
    res = flat_search(root, _dealer(len(root.actions)), players, Budget.passes(passes), cfg or FlatConfig(), **kw)
    return res, players


def test_a_clearly_better_move_overrides_the_net():
    res, _ = _run(_root(2, [0.6, 0.4]), {0: 0.0, 1: 0.3}, passes=64)
    assert res.default == 0 and res.pick == 1 and res.overrode
    assert res.worlds == 32 and res.passes == 64
    by = {c.index: c for c in res.candidates}
    assert by[0].diff == 0.0 and by[1].diff == pytest.approx(0.3, abs=0.1)
    assert by[1].mean > by[0].mean


def test_a_small_edge_keeps_the_net_pick():
    res, _ = _run(_root(2, [0.6, 0.4]), {0: 0.0, 1: 0.03}, passes=64, noise_sd=0.02)
    assert res.pick == res.default == 0 and not res.overrode


def _overrides(edge, noise_sd, sets=20):
    """How many of `sets` fixed sets of 8 worlds override the net for a challenger `edge` better, under this noise."""
    overrides = 0
    for start in range(0, sets * 8, 8):
        players = ScriptedPlayers({0: 0.0, 1: edge}, world_sd=0.0, noise_sd=noise_sd)
        res = flat_search(_root(2, [0.6, 0.4]), _dealer(2, start=start), players, Budget.passes(16), FlatConfig())
        assert res.worlds == 8
        overrides += res.overrode
    return overrides


def test_a_noisy_edge_keeps_the_net_pick():
    # a +0.2 edge under noise sd 1.0 is invisible in 8 worlds: the bound is a false-override rate of at most 10%
    # (2 of 20 fixed world sets)
    assert _overrides(0.2, noise_sd=1.0) <= 2
    # the same rule does override when 8 worlds show the edge clearly (so the bound above is not met by never
    # overriding)
    assert _overrides(0.6, noise_sd=0.3) >= 18


def test_fewer_paired_worlds_than_the_minimum_decide_nothing():
    # 2 worlds show a huge edge with almost no noise, but 2 points are not enough to override on
    res = flat_search(_root(2, [0.6, 0.4]), _dealer(2), ScriptedPlayers({0: 0.0, 1: 0.9}, noise_sd=0.01),
                      Budget.passes(4), FlatConfig(block=2))
    assert res.worlds == 2 and res.pick == res.default == 0 and not res.overrode
    # nor to drop a clear loser after a block of 2
    res = flat_search(_root(3, [0.5, 0.3, 0.2]), _dealer(3), ScriptedPlayers({0: 0.0, 1: 0.9, 2: -0.9}, noise_sd=0.01),
                      Budget.passes(12), FlatConfig(block=2))
    assert {c.index: c.passes for c in res.candidates} == {0: 4, 1: 4, 2: 4}
    assert not res.overrode


def test_candidates_share_the_same_worlds():
    dealt = []
    players = ScriptedPlayers({0: 0.0, 1: 0.0, 2: 0.0})
    flat_search(_root(3), _dealer(3, dealt), players, Budget.passes(24), FlatConfig())
    seeds = {c: sorted(w for cc, w in players.scored if cc == c) for c in range(3)}
    assert seeds[0] == seeds[1] == seeds[2] == [g.game.world_seed for g in dealt]
    assert len(dealt) == 8
    # the dealt worlds themselves were only copied from: never advanced, tracker never fed
    assert all(g.game.root_choice is None and g.game.stage == 0 and g.tracker.lines == [] for g in dealt)
    assert players.score_sizes == [24]  # one playout call per block, all copies together


def test_only_the_top_four_are_tried():
    probs = [0.05, 0.3, 0.1, 0.2, 0.02, 0.25, 0.08]
    res, players = _run(_root(7, probs), {i: 0.0 for i in range(7)}, passes=32)
    assert sorted(c.index for c in res.candidates) == [1, 2, 3, 5]
    assert res.default == 1
    assert {c for c, _ in players.scored} == {1, 2, 3, 5}


def test_lethal_kept_options_join_the_candidates():
    probs = [0.4, 0.2, 0.15, 0.1, 0.08, 0.05, 0.02]
    res, _ = _run(_root(7, probs), {i: 0.0 for i in range(7)}, passes=40,
                  allowed=[1, 2, 3, 4, 5, 6], must_keep=[6])
    assert sorted(c.index for c in res.candidates) == [1, 2, 3, 4, 6]
    assert res.default == 1


def test_clear_losers_are_dropped_after_a_block():
    table = {0: 0.0, 1: 0.3, 2: -0.5, 3: -0.5}
    res, _ = _run(_root(4, [0.4, 0.3, 0.2, 0.1]), table, passes=128, noise_sd=0.05)
    by = {c.index: c for c in res.candidates}
    assert by[2].passes == by[3].passes == 8
    assert by[0].passes == by[1].passes == 56  # the default is never dropped; 32 + 6 blocks of 2 x 8 = 128
    assert res.passes == 128 < 4 * res.worlds
    assert res.pick == 1


def test_the_budget_is_never_overspent():
    budget = Budget.passes(40)
    players = ScriptedPlayers({i: 0.0 for i in range(4)})
    res = flat_search(_root(4), _dealer(4), players, budget, FlatConfig())
    assert res.passes == budget.used_passes == 32  # the second full block (32) would not fit in the 8 left
    # a first block that doesn't fit is shrunk to floor(passes_left / n) worlds
    budget = Budget.passes(22)
    res = flat_search(_root(4), _dealer(4), ScriptedPlayers({i: 0.0 for i in range(4)}), budget, FlatConfig())
    assert res.worlds == 5 and res.passes == budget.used_passes == 20
    # fewer passes than candidates: no block at all, the net's pick stands
    budget = Budget.passes(3)
    res = flat_search(_root(4, [0.1, 0.2, 0.6, 0.1]), _dealer(4), ScriptedPlayers({i: 0.0 for i in range(4)}),
                      budget, FlatConfig())
    assert res.passes == res.worlds == 0 and res.pick == res.default == 2 and not res.overrode


def test_a_seconds_budget_always_runs_the_first_block():
    players = ScriptedPlayers({0: 0.0, 1: 0.0})
    res = flat_search(_root(2), _dealer(2), players, Budget.seconds(0.0), FlatConfig())
    assert res.worlds == 8 and res.passes == 16


def test_a_dropped_net_pick_moves_the_default():
    res, _ = _run(_root(3, [0.6, 0.3, 0.1]), {0: 0.9, 1: 0.0, 2: 0.0}, passes=48, allowed=[1, 2])
    assert res.default == 1
    assert 0 not in [c.index for c in res.candidates]


def test_unmatched_worlds_are_counted_and_skipped():
    players = ScriptedPlayers({0: 0.0, 1: 0.0})
    res = flat_search(_root(2), _dealer(2, odd_short=True), players, Budget.passes(16), FlatConfig())
    assert res.worlds_mismatched == 2  # seeds 0 and 4 only offer one option
    assert res.worlds == 6 and res.passes == 12
    assert sorted(w for c, w in players.scored if c == 1) == [1, 2, 3, 5, 6, 7]


def test_a_cancelled_search_raises():
    with pytest.raises(Cancelled):
        flat_search(_root(2), _dealer(2), ScriptedPlayers({0: 0.0, 1: 0.0}), Budget.passes(64), FlatConfig(),
                    cancel=lambda: True)


class FailingScriptedGame(ScriptedGame):
    """A scripted world whose play-out raises after candidate `bad` is played in it."""

    def __init__(self, n_options, world_seed, bad):
        super().__init__(n_options, world_seed)
        self.bad = bad

    def decision(self):
        if self.stage == 1 and self.root_choice == self.bad:
            raise RuntimeError("illegal move in a guessed game")
        return super().decision()


def test_a_world_where_one_play_out_fails_is_dropped_for_every_candidate():
    state = {"next": 0}

    def deal_block(n):
        out = []
        for _ in range(n):
            seed = state["next"]
            state["next"] += 1
            game = FailingScriptedGame(2, seed, bad=1) if seed in (2, 5) else ScriptedGame(2, seed)
            out.append(Guess(game, ToyTracker()))
        return out

    players = ScriptedPlayers({0: 0.0, 1: 0.0})
    res = flat_search(_root(2), deal_block, players, Budget.passes(16), FlatConfig())
    assert res.worlds_failed == 2 and res.worlds == 6 and res.passes == 16
    assert {c.index: c.passes for c in res.candidates} == {0: 6, 1: 6}  # world 2 and 5 left out for 0 too


def test_a_search_where_every_world_fails_uses_none():
    def deal_block(n):
        return [Guess(FailingScriptedGame(2, s, bad=0), ToyTracker()) for s in range(n)]

    res = flat_search(_root(2), deal_block, ScriptedPlayers({0: 0.0, 1: 0.0}), Budget.passes(64), FlatConfig())
    assert res.worlds == 0 and res.worlds_failed == 8 and res.pick == res.default and not res.overrode


class RefusingScriptedGame(ScriptedGame):
    """A scripted world whose engine refuses candidate `bad` itself (an illegal move when it is applied)."""

    def __init__(self, n_options, world_seed, bad):
        super().__init__(n_options, world_seed)
        self.bad = bad

    def apply(self, index):
        if self.stage == 0 and index == self.bad:
            raise RuntimeError("illegal move")
        super().apply(index)


def test_a_world_that_refuses_a_candidate_is_dropped_too():
    state = {"next": 0}

    def deal_block(n):
        out = []
        for _ in range(n):
            seed = state["next"]
            state["next"] += 1
            game = RefusingScriptedGame(2, seed, bad=1) if seed == 3 else ScriptedGame(2, seed)
            out.append(Guess(game, ToyTracker()))
        return out

    res = flat_search(_root(2), deal_block, ScriptedPlayers({0: 0.0, 1: 0.0}), Budget.passes(16), FlatConfig())
    assert res.worlds_failed == 1 and res.worlds == 7 and res.passes == 14
