import asyncio
import json
import random

import pytest
import torch

from optcg_ai.agents import NetAgent
from optcg_ai.cards import load_deck
from optcg_ai.model import PolicyValueNet
from optcg_ai.protocol import Decision, GameEnd
from optcg_ai.selfplay import (
    NOT_PLATEAUED, AgentRegistry, LeagueMatchmaker, SelfPlayPolicy, improvement, is_done, plateau_entry,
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


def test_done_check():
    plateaued = [(0.52, 0.53), (0.53, 0.52)]
    assert is_done(plateaued, selfplay_meta_winrate=0.46, expected=0.453, band=0.05, threshold=0.55)
    assert not is_done(plateaued, selfplay_meta_winrate=0.60, expected=0.453, band=0.05, threshold=0.55)
    assert not is_done([(0.52, 0.53), (0.58, 0.52)], selfplay_meta_winrate=0.46, expected=0.453, band=0.05, threshold=0.55)
    assert not is_done([(0.52, 0.53)], selfplay_meta_winrate=0.46, expected=0.453, band=0.05, threshold=0.55)
