import copy

import torch

import optcg_ai.lookahead.players as players_mod
from optcg_ai.encode import collate, encode
from optcg_ai.infofilter import build_view
from optcg_ai.lookahead.guesses import Guess
from optcg_ai.lookahead.players import NetPlayers
from optcg_ai.moves import cuts_for, offered
from optcg_ai.reveals import RevealTracker
from tests.lookahead.toy import RecordedGuess


def _items(record, limit, by):
    """(Guess, decision) for `by`'s moves in order; each Guess holds the tracker as it stood at that move."""
    tracker, out = RevealTracker(), []
    for i, m in enumerate(record.moves):
        tracker.feed(m["log"])
        if m["by"] == by and len(out) < limit:
            d = {"state": m["state"], "actions": m["actions"], "actor": m["actor"], "log": m["log"]}
            out.append((Guess(RecordedGuess(record, i), copy.deepcopy(tracker)), d))
    return out


def rocks_items(record, limit):
    return _items(record, limit, "ai")


def his_items(record, limit):
    return _items(record, limit, "human")


@torch.no_grad()
def live_greedy_pick(net, d, tracker, decks, db):
    """What NetAgent(greedy=True) picks through SelfPlayPolicy.act's view/offered/encode chain."""
    keep = offered(d["state"], d["actions"], cuts_for(decks.values()))
    enc = encode(build_view(d["state"], d["actor"], tracker, decks), [d["actions"][i] for i in keep], db)
    logits, _ = net(collate([enc]))
    return keep[int(logits.argmax(1))]


def make(rocks600, buggy600, db, decks, record, seed=0):
    return NetPlayers(rocks600, buggy600, db, decks, rocks_seat=1 - record.human_seat, seed=seed)


def test_rocks_picks_what_the_live_net_agent_picks(rocks600, buggy600, db, decks, record):
    players = make(rocks600, buggy600, db, decks, record)
    items = rocks_items(record, limit=40)
    live = [live_greedy_pick(rocks600, d, g.tracker, decks, db) for g, d in items]
    assert players.pick(items) == live


def test_buggy_samples_and_repeats_for_the_same_seed(rocks600, buggy600, db, decks, record):
    items = his_items(record, limit=40)
    a = make(rocks600, buggy600, db, decks, record, seed=3).pick(items)
    b = make(rocks600, buggy600, db, decks, record, seed=3).pick(items)
    c = make(rocks600, buggy600, db, decks, record, seed=4).pick(items)
    assert a == b and a != c


def test_each_seat_sees_only_its_own_view(monkeypatch, rocks600, buggy600, db, decks, record):
    seen = []
    monkeypatch.setattr(players_mod, "build_view",
                        lambda st, seat, tr, dk: seen.append(seat) or build_view(st, seat, tr, dk))
    items = rocks_items(record, 5) + his_items(record, 5)
    make(rocks600, buggy600, db, decks, record).pick(items)
    cuts = cuts_for(decks.values())
    assert seen == [d["actor"] for _, d in items if len(offered(d["state"], d["actions"], cuts)) > 1]


def test_score_is_rocks_value_in_range(rocks600, buggy600, db, decks, record):
    items = rocks_items(record, 5) + his_items(record, 5)
    vals = make(rocks600, buggy600, db, decks, record).score(items)
    assert len(vals) == 10 and all(-1.0 <= v <= 1.0 for v in vals)


def test_score_of_a_decision_on_his_turn_uses_rocks_view_without_his_actions(
        monkeypatch, rocks600, buggy600, db, decks, record):
    seen = []
    monkeypatch.setattr(players_mod, "build_view",
                        lambda st, seat, tr, dk: seen.append(seat) or build_view(st, seat, tr, dk))
    items = his_items(record, 3)
    make(rocks600, buggy600, db, decks, record).score(items)
    assert seen == [1 - record.human_seat] * 3


def test_evaluate_gives_probabilities_over_the_offered_moves(rocks600, buggy600, db, decks, record):
    items = rocks_items(record, 5) + his_items(record, 5)
    evals = make(rocks600, buggy600, db, decks, record).evaluate(items)
    cuts = cuts_for(decks.values())
    for (_, d), e in zip(items, evals):
        assert e.keep == offered(d["state"], d["actions"], cuts)
        assert len(e.probs) == len(e.keep) and abs(sum(e.probs) - 1.0) < 1e-4
        assert -1.0 <= e.value <= 1.0


def test_a_single_option_makes_no_net_call(rocks600, buggy600, db, decks, record):
    cuts = cuts_for(decks.values())
    pool = rocks_items(record, 10_000) + his_items(record, 10_000)
    single = [(g, d) for g, d in pool if len(offered(d["state"], d["actions"], cuts)) == 1]
    assert single, "the saved game has no one-move decision"
    players = make(rocks600, buggy600, db, decks, record)
    picks = players.pick(single[:5])
    assert players.timing["net"] == 0.0
    assert picks == [offered(d["state"], d["actions"], cuts)[0] for _, d in single[:5]]
