import asyncio
import json
import logging
import random

import pytest
import torch

from optcg_ai.agents import NetAgent
from optcg_ai.cards import load_deck
from optcg_ai.model import PolicyValueNet
from optcg_ai.protocol import Decision, GameEnd
from optcg_ai.selfplay import (
    NOT_PLATEAUED, AgentRegistry, LeagueMatchmaker, SelfPlayPolicy, improvement, is_done, plateau_entry,
    prune_league, too_many_aborts,
)
from optcg_ai.server import Matchup
from tests.conftest import REPO
from tests.test_encode import DB, FIXTURES

PLAYERS = ("rocks", "buggy_user")


def decks():
    return {name: load_deck(REPO / "decks" / f"{name}.txt") for name in PLAYERS}


def test_matchmaker_alternates_seats():
    mm = LeagueMatchmaker(PLAYERS, league_prob=0.0, rng=random.Random(0))
    games = [mm.next_game(0) for _ in range(4)]
    assert [g.deck_a for g in games] == ["rocks", "buggy_user", "rocks", "buggy_user"]
    assert all(g.agents == (g.deck_a, g.deck_b) and g.mode == "train" for g in games)
    assert [g.game for g in games] == [0, 1, 2, 3]


def test_league_fraction_near_league_prob():
    mm = LeagueMatchmaker(PLAYERS, league_prob=0.2, rng=random.Random(1))
    mm.league = {"rocks": [0, 5, 10], "buggy_user": [0, 5, 10]}
    with_past = sum(any("@" in a for a in mm.next_game(0).agents) for _ in range(1000))
    assert 100 <= with_past <= 300


def test_eval_schedule_covers_four_pairings():
    mm = LeagueMatchmaker(PLAYERS, league_prob=0.0, rng=random.Random(0))
    ids = mm.queue_eval(games_per_pairing=2, lookback={"rocks": 3, "buggy_user": 4})
    games = [mm.next_game(0) for _ in range(8)]
    assert {g.game for g in games} == set(ids)
    assert all(g.mode == "eval" for g in games)

    def seats(g):  # agent playing each deck
        return {g.deck_a: g.agents[0], g.deck_b: g.agents[1]}

    pairings = {(seats(g)["rocks"], seats(g)["buggy_user"]) for g in games}
    assert pairings == {("rocks", "random"), ("random", "buggy_user"), ("rocks@3", "buggy_user"), ("rocks", "buggy_user@4")}
    assert mm.next_game(0).mode == "train", "eval queue drains back to training"


def make_policy():
    torch.manual_seed(0)
    nets = {name: PolicyValueNet(n_cards=DB.size, d=32, layers=1, heads=2).eval() for name in PLAYERS}
    registry = AgentRegistry({n: NetAgent(net, "cpu") for n, net in nets.items()},
                             frozen_loader=lambda name: NetAgent(nets[name.split("@")[0]], "cpu"), seed=0)
    return SelfPlayPolicy(decks(), DB, registry)


def fixture_decisions(n=6):
    out = []
    for path in FIXTURES:
        fx = json.loads(path.read_text())
        if fx["decks"] == {"0": "rocks", "1": "buggy_user"}:
            out.append(Decision(game=7, step=len(out), actor=fx["state"]["actor"], state=fx["state"],
                                log=fx["log_so_far"] if not out else [], actions=fx["actions"], last_noop=False))
        if len(out) == n:
            break
    assert {d.actor for d in out} == {0, 1}, "need decisions from both seats"
    return out


def play(policy, matchup, decisions, end=None):
    async def go():
        policy.begin_game(0, matchup)
        for d in decisions:
            idx = await policy.act(0, d)
            assert 0 <= idx < len(d.actions)
        if end is not None:
            policy.end_game(0, end)
    asyncio.run(go())


def test_records_steps_only_for_current_net_seats():
    policy = make_policy()
    decisions = fixture_decisions()
    m = Matchup(game=7, deck_a="rocks", deck_b="buggy_user", agents=("rocks@0", "buggy_user"), mode="train")
    play(policy, m, decisions, GameEnd(game=7, winner=1, turns=9, reason="win", decisions=6, forced=0, noops=0))
    trajs = policy.take_trajectories()
    assert [t.player for t in trajs] == ["buggy_user"]
    assert len(trajs[0].steps) == sum(d.actor == 1 for d in decisions)
    assert trajs[0].reward == 1.0
    assert policy.results[-1] == (m, 1)


def test_both_current_seats_get_opposite_rewards():
    policy = make_policy()
    m = Matchup(game=7, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "buggy_user"), mode="train")
    play(policy, m, fixture_decisions(), GameEnd(game=7, winner=0, turns=9, reason="win", decisions=6, forced=0, noops=0))
    rewards = {t.player: t.reward for t in policy.take_trajectories()}
    assert rewards == {"rocks": 1.0, "buggy_user": -1.0}


def test_eval_games_record_no_steps():
    policy = make_policy()
    m = Matchup(game=7, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "random"), mode="eval")
    play(policy, m, fixture_decisions(), GameEnd(game=7, winner=0, turns=9, reason="win", decisions=6, forced=0, noops=0))
    assert policy.take_trajectories() == []
    assert policy.results[-1] == (m, 0)


def test_decision_cap_counts_as_a_loss_for_the_staller():
    policy = make_policy()
    base = fixture_decisions()
    by_seat = {seat: next(d for d in base if d.actor == seat) for seat in (0, 1)}
    # Seat 0 plays twice, then seat 1 keeps acting without the game moving on: seat 1 is stalling.
    stalled = [by_seat[0]] * 2 + [by_seat[1]] * 10
    m = Matchup(game=7, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "buggy_user"), mode="train")
    play(policy, m, stalled)
    policy.abort_game(0, 7, "decision_cap")
    assert policy.pending_train_games == 1, "a penalized stall counts toward the update batch"
    trajs = policy.take_trajectories()
    assert [(t.player, t.reward) for t in trajs] == [("buggy_user", -1.0)]
    assert len(trajs[0].steps) == 10


def test_decision_cap_logs_what_the_staller_kept_doing(caplog):
    policy = make_policy()
    base = fixture_decisions()
    by_seat = {seat: next(d for d in base if d.actor == seat) for seat in (0, 1)}
    m = Matchup(game=7, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "buggy_user"), mode="train")
    play(policy, m, [by_seat[0]] * 2 + [by_seat[1]] * 10)
    with caplog.at_level(logging.WARNING, logger="optcg_ai.selfplay"):
        policy.abort_game(0, 7, "decision_cap")
    assert "seat 1 made 10 of the last 12" in caplog.text
    assert by_seat[1].state["phase"] in caplog.text
    assert any(a["kind"] in caplog.text for a in by_seat[1].actions)


def test_outcomes_record_finished_and_cut_off_games_for_the_watchdog():
    policy = make_policy()
    for game, end in ((7, True), (8, False), (9, True)):
        m = Matchup(game=game, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "buggy_user"), mode="train")
        play(policy, m, fixture_decisions(n=2),
             GameEnd(game=game, winner=0, turns=9, reason="win", decisions=2, forced=0, noops=0) if end else None)
        if not end:
            policy.abort_game(0, game, "decision_cap")
    assert list(policy.outcomes) == [True, False, True]
    assert "decision_cap game 8" in policy.last_cap


def test_bad_games_count_cut_off_games_but_not_sim_crashes():
    policy = make_policy()
    for game, reason in ((7, "decision_cap"), (8, "disconnect"), (9, "stall:no_progress"), (10, "timeout")):
        m = Matchup(game=game, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "buggy_user"), mode="train")
        play(policy, m, fixture_decisions(n=2))
        policy.abort_game(0, game, reason)
    assert policy.bad_games == 2


def test_prune_league_never_drops_a_protected_snapshot():
    kept = prune_league(list(range(0, 205, 5)), current=200, keep_recent=55, keep_every=50, protect={115})
    assert 115 in kept and 110 not in kept


def test_too_many_aborts():
    assert not too_many_aborts([False] * 49, max_rate=0.05), "too few games to judge"
    assert too_many_aborts([False] * 50, max_rate=0.05)
    assert not too_many_aborts([True] * 190 + [False] * 10, max_rate=0.05), "5% is the limit, not over it"
    assert too_many_aborts([True] * 189 + [False] * 11, max_rate=0.05)


def test_decision_cap_in_eval_records_nothing():
    policy = make_policy()
    m = Matchup(game=7, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "random"), mode="eval")
    play(policy, m, fixture_decisions())
    policy.abort_game(0, 7, "decision_cap")
    assert policy.take_trajectories() == []


def test_abort_discards_the_game():
    policy = make_policy()
    m = Matchup(game=7, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "buggy_user"), mode="train")
    play(policy, m, fixture_decisions())
    policy.abort_game(0, 7, "disconnect")
    assert policy.take_trajectories() == [] and policy.results == []


def test_improvement_score():
    assert improvement(current=0.60, old=0.40) == pytest.approx(0.60)
    assert improvement(current=0.45, old=0.45) == pytest.approx(0.50)


def test_plateau_entry_waits_for_a_full_lookback():
    early = plateau_entry(update=20, lookback={"m": 0, "b": 0}, plateau_lookback=50,
                          current=0.45, old_meta=0.45, vs_old_buggy=0.45)
    assert early == NOT_PLATEAUED
    real = plateau_entry(update=60, lookback={"m": 10, "b": 10}, plateau_lookback=50,
                         current=0.50, old_meta=0.40, vs_old_buggy=0.50)
    assert real == pytest.approx((0.55, 0.50))


def test_plateau_entry_for_incomplete_eval_breaks_the_streak():
    assert plateau_entry(update=60, lookback={"m": 10, "b": 10}, plateau_lookback=50,
                         current=0.45, old_meta=None, vs_old_buggy=0.45) == NOT_PLATEAUED
    assert not is_done([(0.52, 0.53), NOT_PLATEAUED], selfplay_meta_winrate=0.46, expected=0.453, band=0.05,
                       threshold=0.55)


def test_prune_league_keeps_recent_and_sparse_history():
    updates = list(range(0, 205, 5))  # snapshots every 5 updates up to 200
    kept = prune_league(updates, current=200, keep_recent=55, keep_every=50)
    assert kept == [0, 50, 100, 145, 150, 155, 160, 165, 170, 175, 180, 185, 190, 195, 200]
    assert 200 - 50 in kept, "the plateau look-back target survives"


def test_done_check():
    plateaued = [(0.52, 0.53), (0.53, 0.52)]
    assert is_done(plateaued, selfplay_meta_winrate=0.46, expected=0.453, band=0.05, threshold=0.55)
    assert not is_done(plateaued, selfplay_meta_winrate=0.60, expected=0.453, band=0.05, threshold=0.55)
    assert not is_done([(0.52, 0.53), (0.58, 0.52)], selfplay_meta_winrate=0.46, expected=0.453, band=0.05, threshold=0.55)
    assert not is_done([(0.52, 0.53)], selfplay_meta_winrate=0.46, expected=0.453, band=0.05, threshold=0.55)


def test_you_bot_takes_the_buggy_seat_in_rocks_training_games():
    mm = LeagueMatchmaker(PLAYERS, league_prob=0.0, rng=random.Random(0), you_prob=1.0)
    games = [mm.next_game(0) for _ in range(4)]
    seats = [dict(zip((g.deck_a, g.deck_b), g.agents)) for g in games]
    assert all(s["buggy_user"] == "you" and s["rocks"] == "rocks" for s in seats)
    assert all(g.mode == "train" for g in games)


def test_no_you_bot_without_you_prob():
    mm = LeagueMatchmaker(PLAYERS, league_prob=0.0, rng=random.Random(0))
    assert not any("you" in mm.next_game(0).agents for _ in range(50))


def test_agents_in_use_lists_games_in_progress():
    policy = make_policy()
    policy.begin_game(0, Matchup(game=7, deck_a="rocks", deck_b="buggy_user", agents=("rocks@5", "buggy_user"), mode="train"))
    policy.begin_game(1, Matchup(game=8, deck_a="buggy_user", deck_b="rocks", agents=("you", "rocks"), mode="train"))
    assert policy.agents_in_use() == {"rocks@5", "buggy_user", "you", "rocks"}


def test_human_moves_feed_the_ai_reveal_tracker():
    """Log lines from Zach's own decisions reach Rocks's tracker: a card it saw him take from the trash stops
    being 'known in his hand' once his move shows it leaving."""
    from optcg_ai.protocol import HumanMove
    policy = make_policy()
    m = Matchup(game=7, deck_a="buggy_user", deck_b="rocks", agents=("human", "rocks"), mode="human", human_seat=0)
    policy.begin_game(0, m)
    took = "RZ1|1|1|OP09-056|6|0|1|0|1|1|0|0|0"    # seat 0: trash -> hand, in public view
    played = "RZ1|2|1|OP09-056|1|0|2|0|1|1|0|0|0"  # seat 0: hand -> characters
    move = dict(game=7, actor=0, state={}, actions=[{"kind": "end_turn"}], chosen=0)
    policy.observe_human(0, HumanMove(step=0, log=[took], **move))
    assert policy._games[0].tracker.known_in_hand(0)["OP09-056"] == 1
    policy.observe_human(0, HumanMove(step=1, log=[played], **move))
    assert policy._games[0].tracker.known_in_hand(0)["OP09-056"] == 0


# --- the tripwire that stops a run when copying Zach is hurting Buggy ---------------------------------------------
from optcg_ai.selfplay import copy_tripwire  # noqa: E402


def test_a_drop_of_more_than_ten_points_below_its_earlier_self_trips():
    reason, _ = copy_tripwire(0.62, (10, 0.73), None, 0, 60, 40, True)
    assert reason.startswith("copying is hurting Buggy (his games): ")
    assert "Buggy@10" in reason and "same decisions" in reason


def test_a_drop_of_nine_points_does_not():
    assert copy_tripwire(0.64, (10, 0.73), None, 0, 60, 40, True)[0] is None


def test_with_no_earlier_buggy_sureness_never_trips():
    assert copy_tripwire(0.1, None, None, 0, 0, 40, True)[0] is None


def test_improve_buggy_is_ignored_before_update_50():
    assert copy_tripwire(0.7, (0, 0.7), 0.2, 1, 40, 40, True)[0] is None


def test_two_low_improve_buggy_evals_in_a_row_trip():
    r1, s = copy_tripwire(0.7, (10, 0.7), 0.35, 0, 60, 40, True)
    assert r1 is None and s == 1
    r2, _ = copy_tripwire(0.7, (20, 0.7), 0.35, s, 70, 40, True)
    assert r2 is not None and r2.startswith("copying is hurting Buggy (his games): ")


def test_one_low_eval_then_a_normal_one_resets_the_streak():
    _, s = copy_tripwire(0.7, (10, 0.7), 0.35, 0, 60, 40, True)
    assert copy_tripwire(0.7, (20, 0.7), 0.5, s, 70, 40, True) == (None, 0)


def test_never_trips_without_copying():
    assert copy_tripwire(0.1, (50, 0.9), 0.0, 5, 100, 40, False)[0] is None


class _PickLast:
    """A stand-in net agent: always picks the last move it is offered, and remembers how many it was offered."""

    def __init__(self):
        self.offered = []

    async def choose(self, enc):
        n = enc.act_kind.shape[0]
        self.offered.append(n)
        return n - 1, -0.5, 0.0


def test_the_ai_is_not_offered_don_on_a_card_that_cannot_attack():
    # Rocks's first turn: its leader can't attack yet, so DON on it is left out of the four legal moves
    fx = json.loads((REPO / "python" / "tests" / "fixtures" / "decisions" / "002_PlayerTurn_Action.json").read_text())
    d = Decision(game=7, step=0, actor=fx["state"]["actor"], state=fx["state"], log=fx["log_so_far"],
                 actions=fx["actions"], last_noop=False)
    agent = _PickLast()
    policy = SelfPlayPolicy(decks(), DB, AgentRegistry({"rocks": agent, "buggy_user": agent}, frozen_loader=None))
    m = Matchup(game=7, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "buggy_user"), mode="train")

    async def go():
        policy.begin_game(0, m)
        return await policy.act(0, d)

    index = asyncio.run(go())
    assert agent.offered == [3]
    assert d.actions[index] == {"kind": "end_turn"}  # the bridge gets its own index back
    policy.end_game(0, GameEnd(game=7, winner=0, turns=1, reason="win", decisions=1, forced=0, noops=0))
    (traj,) = policy.take_trajectories()
    assert traj.steps[0].action == 2  # training sees the move among the ones offered


# The sparring partner (the weak-spot hunter): a fixed Buggy that takes the Buggy seat in a share of Rocks's games

def test_the_sparring_partner_takes_the_buggy_seat_against_the_current_rocks():
    mm = LeagueMatchmaker(PLAYERS, league_prob=0.0, rng=random.Random(0), sparring_prob=1.0)
    games = [mm.next_game(0) for _ in range(4)]
    seats = [dict(zip((g.deck_a, g.deck_b), g.agents)) for g in games]
    assert all(s["buggy_user"] == "sparring" and s["rocks"] == "rocks" for s in seats)
    assert [g.deck_a for g in games] == ["rocks", "buggy_user", "rocks", "buggy_user"]
    assert all(g.mode == "train" for g in games)


def test_the_sparring_share_is_near_sparring_prob():
    mm = LeagueMatchmaker(PLAYERS, league_prob=0.0, rng=random.Random(2), sparring_prob=0.3)
    sparring = sum("sparring" in mm.next_game(0).agents for _ in range(1000))
    assert 240 <= sparring <= 360


def test_no_sparring_partner_without_sparring_prob():
    mm = LeagueMatchmaker(PLAYERS, league_prob=0.0, rng=random.Random(0))
    assert not any("sparring" in mm.next_game(0).agents for _ in range(50))


def test_copy_tripwire_names_who_and_which_pulls():
    reason, _ = copy_tripwire(0.62, (10, 0.73), None, 0, 60, 40, True, who="Rocks", pulls=("ranked games",))
    assert reason.startswith("copying is hurting Rocks (ranked games): ")
    assert "how sure Rocks is" in reason and "Rocks@10" in reason and "Buggy" not in reason
    reason, _ = copy_tripwire(0.62, (10, 0.73), None, 0, 60, 40, True, who="Buggy", pulls=("his games", "ranked games"))
    assert reason.startswith("copying is hurting Buggy (his games and ranked games): ")
    streak = copy_tripwire(0.7, (10, 0.7), 0.35, 1, 60, 40, True, who="Rocks", pulls=("ranked games",),
                         improve_name="improve_meta")[0]
    assert streak.startswith("copying is hurting Rocks (ranked games): improve_meta")


# --- the look-ahead hook ------------------------------------------------------------------------------------------
from types import SimpleNamespace  # noqa: E402

from optcg_ai.encode import encode  # noqa: E402
from optcg_ai.infofilter import build_view  # noqa: E402
from optcg_ai.moves import offered  # noqa: E402
from optcg_ai.protocol import HumanMove  # noqa: E402
from optcg_ai.reveals import RevealTracker  # noqa: E402
from optcg_ai.lookahead.agent import Choice  # noqa: E402


class FakeLookahead:
    """Stands in for a LookaheadAgent: plays the last offered move and records what it was given."""

    def __init__(self):
        self.contexts, self.began, self.ended = [], [], []

    def begin_game(self, worker):
        self.began.append(worker)

    def end_game(self, worker):
        self.ended.append(worker)

    async def choose_decision(self, worker, ctx):
        self.contexts.append((worker, ctx))
        return Choice(index=len(ctx.keep) - 1, logp=-0.25, value=0.5, info={"pick": "last", "n": len(self.contexts)})


class FakeFollower:
    def __init__(self, matchup, decks, events):
        self.matchup, self.decks, self.events = matchup, decks, events
        self.src = object()

    def sync(self, decision):
        self.events.append(("sync", sorted(decision), decision["actor"]))
        return True

    def apply(self, action):
        self.events.append(("apply", action))

    def source(self):
        return self.src


def lookahead_policy():
    policy = make_policy()
    agent = FakeLookahead()
    policy.registry.current["rocks"] = agent
    events, followers = [], []

    def factory(matchup, decks):
        followers.append(FakeFollower(matchup, decks, events))
        return followers[-1]

    policy.follower_factory = factory
    return policy, agent, events, followers


def test_a_lookahead_agent_gets_the_decision_context():
    policy, agent, _, followers = lookahead_policy()
    m = Matchup(game=7, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "buggy_user"), mode="human",
                human_seat=1)
    decisions = [d for d in fixture_decisions() if d.actor == 0][:1]
    play(policy, m, decisions)
    d = decisions[0]
    (worker, ctx), = agent.contexts
    keep = offered(d.state, d.actions, policy._games[0].cuts)
    tracker = RevealTracker()
    tracker.feed(d.log)
    expected = encode(build_view(d.state, 0, tracker, policy._games[0].decks), [d.actions[i] for i in keep], DB)
    assert worker == 0 and agent.began == [0]
    assert ctx.decision is d and ctx.keep == keep and ctx.rocks_seat == 0
    assert ctx.decks is policy._games[0].decks
    assert all(torch.equal(getattr(ctx.enc, f), getattr(expected, f)) for f in expected.__dataclass_fields__)
    assert ctx.source is followers[0].src
    # the choice is used like the net's: index into keep, logp and value bookkept, info stored
    assert policy.last_choice[0] == (-0.25, 0.5)
    assert policy.last_lookahead[0] == {"pick": "last", "n": 1}


def test_a_lookahead_agent_without_a_follower_factory_is_refused():
    policy = make_policy()
    agent = FakeLookahead()
    policy.registry.current["rocks"] = agent
    m = Matchup(game=7, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "buggy_user"), mode="human",
                human_seat=1)
    with pytest.raises(ValueError, match="follower_factory"):
        policy.begin_game(0, m)
    assert 0 not in policy._games and agent.began == []
    # a game without a look-ahead agent needs no follower
    policy.begin_game(0, Matchup(game=8, deck_a="rocks", deck_b="buggy_user", agents=("rocks@0", "buggy_user"),
                                 mode="train"))


def test_broken_following_means_no_source_and_net_moves_clear_stale_info():
    policy, agent, _, followers = lookahead_policy()
    policy.follower_factory = lambda matchup, decks: SimpleNamespace(sync=lambda d: False, apply=lambda a: None,
                                                                     source=lambda: None)
    m = Matchup(game=7, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "buggy_user"), mode="human",
                human_seat=1)
    by_seat = {d.actor: d for d in fixture_decisions()}

    async def go():
        policy.begin_game(0, m)
        await policy.act(0, by_seat[0])
        assert agent.contexts[0][1].source is None and 0 in policy.last_lookahead
        await policy.act(0, by_seat[1])  # buggy_user is a net: the old info must not carry over
        assert 0 not in policy.last_lookahead

    asyncio.run(go())


def test_the_follower_sees_every_move_from_both_seats_in_order():
    policy, agent, events, followers = lookahead_policy()
    m = Matchup(game=7, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "human"), mode="human", human_seat=1)
    by_seat = {d.actor: d for d in fixture_decisions()}
    d0, d1 = by_seat[0], by_seat[1]

    async def go():
        policy.begin_game(0, m)
        assert followers[0].matchup is m and set(followers[0].decks) == {0, 1}
        i = await policy.act(0, d0)
        events.append(("between",))
        policy.observe_human(0, HumanMove(game=7, step=1, actor=1, state=d1.state, log=d1.log, actions=d1.actions,
                                          chosen=0))
        return i

    i = asyncio.run(go())
    keys = ["actions", "actor", "log", "state"]
    assert events == [("sync", keys, 0), ("apply", d0.actions[i]), ("between",), ("sync", keys, 1),
                      ("apply", d1.actions[0])]


def test_abort_game_ends_the_agents_game():
    policy, agent, _, _ = lookahead_policy()
    m = Matchup(game=7, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "buggy_user"), mode="human",
                human_seat=1)
    play(policy, m, [d for d in fixture_decisions() if d.actor == 0][:1])
    assert 0 in policy.last_lookahead
    policy.abort_game(0, 7, "disconnect")
    assert agent.ended == [0] and 0 not in policy.last_lookahead and 0 not in policy._games


def test_end_game_ends_the_agents_game_too():
    policy, agent, _, _ = lookahead_policy()
    m = Matchup(game=7, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "buggy_user"), mode="human",
                human_seat=1)
    play(policy, m, [d for d in fixture_decisions() if d.actor == 0][:1],
         end=GameEnd(game=7, winner=0, turns=0, reason="win", decisions=0, forced=0, noops=0))
    assert agent.ended == [0] and 0 not in policy.last_lookahead


# --- a decision that outlives its game (the window was force-quit mid-think and a new game began) -----------------
class GatedLookahead(FakeLookahead):
    """A FakeLookahead whose decisions wait for `gate` (an asyncio.Event the test makes inside its loop)."""

    gate: asyncio.Event

    async def choose_decision(self, worker, ctx):
        await self.gate.wait()
        return await super().choose_decision(worker, ctx)


def gated_policy():
    policy, _, events, followers = lookahead_policy()
    agent = GatedLookahead()
    policy.registry.current["rocks"] = agent
    return policy, agent, events, followers


def _human_matchup(game):
    return Matchup(game=game, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "human"), mode="human",
                   human_seat=1)


def test_a_decision_that_outlives_its_game_writes_nothing():
    policy, agent, events, followers = gated_policy()
    d = next(d for d in fixture_decisions() if d.actor == 0)
    old, new = _human_matchup(7), _human_matchup(8)

    async def go():
        agent.gate = asyncio.Event()
        policy.begin_game(0, old)
        thinking = asyncio.create_task(policy.act(0, d))
        await asyncio.sleep(0.01)  # the old decision is waiting in the agent
        policy.begin_game(0, new)
        agent.gate.set()
        return await thinking

    index = asyncio.run(go())
    assert 0 <= index < len(d.actions)
    assert 0 not in policy.last_lookahead and 0 not in policy.last_choice
    assert [e for e in events if e[0] == "apply"] == []  # the old game's follower is not moved on either
    assert policy._games[0].matchup is new and policy._games[0].steps == {0: [], 1: []}


def test_an_old_games_end_or_abort_after_the_new_game_began_leaves_the_new_game_alone():
    for finish in ("end", "abort"):
        policy, agent, _, followers = lookahead_policy()
        old, new = _human_matchup(7), _human_matchup(8)
        policy.begin_game(0, old)
        policy.begin_game(0, new)
        if finish == "end":
            policy.end_game(0, GameEnd(game=7, winner=0, turns=3, reason="win", decisions=9, forced=0, noops=0))
        else:
            policy.abort_game(0, 7, "disconnect")
        assert policy._games[0].matchup is new and policy._games[0].follower is followers[1], finish
        assert agent.ended == [] and agent.began == [0, 0], finish


# --- the follower can't end his game (Phase B robustness) ----------------------------------------------------------
class Panic(BaseException):
    """Like pyo3's PanicException: a BaseException, not an Exception."""


class RaisingFollower(FakeFollower):
    def __init__(self, matchup, decks, events, method, error):
        super().__init__(matchup, decks, events)
        self.method, self.error, self.calls = method, error, 0

    def _maybe_raise(self, method):
        self.calls += 1
        if method == self.method:
            self.broke_at = self.calls
            raise self.error

    def sync(self, decision):
        self._maybe_raise("sync")
        return super().sync(decision)

    def apply(self, action):
        self._maybe_raise("apply")
        super().apply(action)

    def source(self):
        self._maybe_raise("source")
        return super().source()


def test_a_follower_that_raises_breaks_following_not_the_game():
    by_seat = {d.actor: d for d in fixture_decisions()}
    for method in ("sync", "source", "apply"):
        for error in (RuntimeError("table mismatch"), Panic("engine panicked")):
            policy, agent, events, _ = lookahead_policy()
            made = []
            policy.follower_factory = lambda matchup, decks: made.append(
                RaisingFollower(matchup, decks, events, method, error)) or made[-1]
            m = Matchup(game=7, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "human"), mode="human",
                        human_seat=1)

            async def go():
                policy.begin_game(0, m)
                first = await policy.act(0, by_seat[0])
                policy.observe_human(0, HumanMove(game=7, step=1, actor=1, state=by_seat[1].state, log=by_seat[1].log,
                                                  actions=by_seat[1].actions, chosen=0))
                second = await policy.act(0, by_seat[0])
                return first, second

            first, second = asyncio.run(go())
            assert 0 <= first < len(by_seat[0].actions) and 0 <= second < len(by_seat[0].actions)
            sources = [ctx.source for _, ctx in agent.contexts]
            assert sources[-1] is None, (method, error)  # broken for the rest of the game
            assert sources[0] is (made[0].src if method == "apply" else None), (method, error)
            assert policy._games[0].follower is None and made[0].calls == made[0].broke_at  # never called again
            assert f"{type(error).__name__}: {error}" in policy.last_lookahead[0]["follow_error"], (method, error)


def test_a_follower_that_raises_on_his_move_breaks_following_not_the_game():
    by_seat = {d.actor: d for d in fixture_decisions()}
    for method in ("sync", "apply"):
        policy, agent, events, _ = lookahead_policy()
        made = []

        class OnHisMove(RaisingFollower):
            def _maybe_raise(self, m):
                self.calls += 1
                if m == self.method and self.calls > 3:  # act's sync, source and apply went through
                    self.broke_at = self.calls
                    raise self.error

        policy.follower_factory = lambda matchup, decks: made.append(
            OnHisMove(matchup, decks, events, method, Panic("engine panicked"))) or made[-1]
        m = Matchup(game=7, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "human"), mode="human",
                    human_seat=1)

        async def go():
            policy.begin_game(0, m)
            await policy.act(0, by_seat[0])
            policy.observe_human(0, HumanMove(game=7, step=1, actor=1, state=by_seat[1].state, log=by_seat[1].log,
                                              actions=by_seat[1].actions, chosen=0))
            await policy.act(0, by_seat[0])

        asyncio.run(go())
        assert [ctx.source for _, ctx in agent.contexts] == [made[0].src, None], method
        assert policy.last_lookahead[0]["follow_error"] == f"{method}: Panic: engine panicked"
        assert made[0].calls == made[0].broke_at


def test_a_follower_error_text_never_reaches_the_log_above_debug(caplog):
    secret = "players[1].hand[0].id (OP17-040)"  # the engine's text can quote Rocks's hidden cards
    by_seat = {d.actor: d for d in fixture_decisions()}
    policy, agent, events, _ = lookahead_policy()
    policy.follower_factory = lambda matchup, decks: RaisingFollower(matchup, decks, events, "apply",
                                                                      RuntimeError(secret))
    m = Matchup(game=7, deck_a="rocks", deck_b="buggy_user", agents=("rocks", "human"), mode="human", human_seat=1)
    with caplog.at_level(logging.DEBUG):
        asyncio.run(_act_once(policy, m, by_seat))
    shown = [r for r in caplog.records if r.levelno >= logging.INFO]
    assert any("RuntimeError" in r.getMessage() for r in shown)  # the break itself is still reported
    assert not any(secret in r.getMessage() or "OP17-040" in r.getMessage() for r in shown)
    assert any(secret in r.getMessage() for r in caplog.records if r.levelno == logging.DEBUG)


async def _act_once(policy, m, by_seat):
    policy.begin_game(0, m)
    return await policy.act(0, by_seat[0])
