from optcg_ai.lookahead.guesses import deal
from optcg_ai.lookahead.lethal import attacker_moves, defensive, forced_win, offensive
from tests.lookahead.toy import ToyGame, ToyTracker


def pos(hand1, **kw):
    return ToyGame.position(turn_player=0, life=(2, 0), hands=([], hand1), decks=([1], [1]), seed=1, don=0, **kw)


def test_a_lethal_that_exists_is_found():
    assert forced_win(pos([1]).seat_copy(1, 1), attacker=0, node_cap=5000) is True


def test_two_blocks_mean_no_lethal():
    assert forced_win(pos([2, 2]).seat_copy(1, 1), attacker=0, node_cap=5000) is False


def test_the_defender_must_try_every_counter():
    assert forced_win(pos([2]).seat_copy(1, 1), attacker=0, node_cap=5000) is True


def test_a_cap_hit_is_unknown_and_vetoes_nothing():
    assert forced_win(pos([2, 2]).seat_copy(1, 1), attacker=0, node_cap=2) is None


def _defensive_live():
    live = ToyGame.position(turn_player=0, life=(2, 0), hands=([1], [2, 2]), decks=([1, 2], [1]), seed=1, don=0,
                            pending_attack=True)
    return live, live.full_decision()


def test_defensive_drops_passing_when_a_counter_saves_it():
    live, d = _defensive_live()
    opts = list(range(len(d["actions"])))
    res = defensive(opts, d["actions"], deal(live, 1, [1, 2, 3, 4], ToyTracker()), rocks_seat=1, node_cap=5000,
                    slack_games=0)
    assert [d["actions"][i]["kind"] for i in res.kept] == ["counter"]
    assert [d["actions"][i]["kind"] for i in res.dropped] == ["done"]


def test_defensive_unknown_counts_cap_hits_and_they_veto_nothing():
    live, d = _defensive_live()
    opts = list(range(len(d["actions"])))
    guesses = deal(live, 1, [1, 2, 3, 4], ToyTracker())
    res = defensive(opts, d["actions"], guesses, rocks_seat=1, node_cap=1, slack_games=0)
    # passing ends the game at once (4 known Zach wins); the counter line hits the cap in every guess (0 known, 4
    # unknown). The unknowns could all be wins, so passing is not beaten by more than the slack: nothing is dropped.
    kinds = [a["kind"] for a in d["actions"]]
    counter, done = kinds.index("counter"), kinds.index("done")
    assert res.unknown == len(guesses)
    assert res.unknown_by_option == {counter: len(guesses), done: 0}
    assert res.counts[counter] == 0 and res.counts[done] == len(guesses)
    assert res.kept == opts and res.dropped == []


def test_defensive_an_option_whose_searches_all_hit_the_cap_vetoes_nothing(monkeypatch):
    # scripted forced_win results through the real `defensive`: option 0 is a Zach win in 3 of 32 guesses and safe in
    # the other 29; option 1 hits the cap in all 32. Option 1 must not set the baseline that drops option 0.
    from optcg_ai.lookahead import lethal
    monkeypatch.setattr(lethal, "_after", lambda guess, live, option: (guess, option))
    monkeypatch.setattr(lethal, "forced_win",
                        lambda game, attacker, cap, cancel=None, deadline=None, **k:
                        game[0] < 3 if game[1] == 0 else None)
    res = lethal.defensive([0, 1], [{}, {}], list(range(32)), rocks_seat=1, node_cap=5000, slack_games=2)
    assert res.counts == {0: 3, 1: 0}
    assert res.unknown == 32 and res.unknown_by_option == {0: 0, 1: 32}
    assert res.kept == [0, 1] and res.dropped == []


def test_defensive_known_losses_beyond_every_worst_case_still_drop():
    from optcg_ai.lookahead import lethal
    # option 0: 10 known wins; option 1: 0 known, 3 unknown (worst case 3); slack 2 -> limit 5 -> 0 is dropped
    wins = {0: lambda g: g < 10, 1: lambda g: None if g < 3 else False}
    import pytest
    mp = pytest.MonkeyPatch()
    try:
        mp.setattr(lethal, "_after", lambda guess, live, option: (guess, option))
        mp.setattr(lethal, "forced_win", lambda game, attacker, cap, cancel=None, deadline=None, **k: wins[game[1]](game[0]))
        res = lethal.defensive([0, 1], [{}, {}], list(range(32)), rocks_seat=1, node_cap=5000, slack_games=2)
    finally:
        mp.undo()
    assert res.kept == [1] and res.dropped == [0]


def test_defensive_an_option_no_guess_can_play_is_never_preferred():
    live, d = _defensive_live()
    actions = d["actions"] + [{"kind": "bogus"}]
    opts = list(range(len(actions)))
    guesses = deal(live, 1, [1, 2, 3, 4], ToyTracker())
    res = defensive(opts, actions, guesses, rocks_seat=1, node_cap=5000, slack_games=0)
    assert res.counts == {0: 0, 1: 4, 2: 4}
    assert res.kept == [0]
    assert res.dropped == [1, 2]
    assert res.unknown == 0
    assert res.unmatched == 1  # 'bogus' was dropped only because no guess could play it; 'done' really loses


def _offensive(zach_hand, zach_deck):
    live = ToyGame.position(turn_player=0, life=(2, 0), hands=([], zach_hand), decks=([1], zach_deck), seed=1, don=0)
    d = live.full_decision()
    attack = [a["kind"] for a in d["actions"]].index("attack")
    guesses = deal(live, 0, list(range(1, 21)), ToyTracker())
    return attack, offensive([attack], d["actions"], guesses, rocks_seat=0, node_cap=5000, probs=[1.0])


def test_offensive_needs_a_win_in_every_guess():
    # his unseen cards are all 1s: every guess is a forced win
    attack, choice = _offensive([1, 1], [1, 1])
    assert choice == attack
    # his unseen cards [2, 2, 1, 1]: some guesses deal him [2, 2] and he survives
    _, choice = _offensive([2, 2], [1, 1])
    assert choice is None


def test_attacker_moves_leave_out_ending_the_turn_unless_it_is_alone():
    acts = [{"kind": "attack"}, {"kind": "end_turn"}, {"kind": "attach"}, {"kind": "end"}]
    assert attacker_moves({"actions": acts}) == [0, 2]
    assert attacker_moves({"actions": [{"kind": "end_turn"}]}) == [0]
    assert attacker_moves({"actions": [{"kind": "end"}]}) == [0]


def test_a_cancelled_lethal_check_raises():
    import pytest

    from optcg_ai.lookahead.playout import Cancelled
    live, d = _defensive_live()
    guesses = deal(live, 0, [1, 2], ToyTracker())
    with pytest.raises(Cancelled):
        forced_win(pos([1]).seat_copy(1, 1), attacker=0, node_cap=5000, cancel=lambda: True)
    with pytest.raises(Cancelled):
        defensive([0, 1], d["actions"], guesses, 0, 5000, 2, cancel=lambda: True)
    with pytest.raises(Cancelled):
        offensive([0, 1], d["actions"], guesses, 0, 5000, [0.5, 0.5], cancel=lambda: True)


def test_past_the_deadline_the_lethal_check_is_unknown_and_vetoes_nothing():
    import time
    past = time.monotonic() - 1.0
    assert forced_win(pos([1]).seat_copy(1, 1), attacker=0, node_cap=5000, deadline=past) is None
    live, d = _defensive_live()
    opts = list(range(len(d["actions"])))
    res = defensive(opts, d["actions"], deal(live, 1, [1, 2, 3, 4], ToyTracker()), rocks_seat=1, node_cap=5000,
                    slack_games=0, deadline=past)
    assert res.dropped == [] and res.unknown == len(opts) * 4
    live = ToyGame.position(turn_player=0, life=(2, 0), hands=([], [1, 1]), decks=([1], [1, 1]), seed=1, don=0)
    d = live.full_decision()
    attack = [a["kind"] for a in d["actions"]].index("attack")
    guesses = deal(live, 0, [1, 2, 3], ToyTracker())
    assert offensive([attack], d["actions"], guesses, rocks_seat=0, node_cap=5000, probs=[1.0]) == attack
    assert offensive([attack], d["actions"], guesses, rocks_seat=0, node_cap=5000, probs=[1.0], deadline=past) is None


def test_options_are_always_compared_on_the_same_guesses_when_time_runs_out(monkeypatch):
    """Wherever the deadline falls, an option is never judged on guesses another option was not searched in."""
    from optcg_ai.lookahead import lethal

    live, d = _defensive_live()
    opts = list(range(len(d["actions"])))
    done = [a["kind"] for a in d["actions"]].index("done")
    for cut in range(1, 200):
        ticks = iter(range(10_000))
        monkeypatch.setattr(lethal, "monotonic", lambda: next(ticks))
        res = defensive(opts, d["actions"], deal(live, 1, [1, 2, 3, 4], ToyTracker()), rocks_seat=1, node_cap=5000,
                        slack_games=0, deadline=cut)
        assert res.unknown % len(opts) == 0, cut
        searched = 4 - res.unknown // len(opts)
        assert res.counts == {o: (searched if o == done else 0) for o in opts}, cut
        # every option has the same unknown tail, so 'done' (a known loss per searched guess) is dropped only once its
        # known losses beat the other option's worst case (all the unknown tail as wins)
        assert res.dropped == ([done] if searched > 4 - searched else []), cut


class CountingTracker(ToyTracker):
    copies = 0

    def __deepcopy__(self, memo):
        CountingTracker.copies += 1
        return CountingTracker()


def test_the_lethal_check_never_copies_the_trackers():
    live, d = _defensive_live()
    guesses = deal(live, 1, [1, 2], CountingTracker())
    CountingTracker.copies = 0
    defensive(list(range(len(d["actions"]))), d["actions"], guesses, rocks_seat=1, node_cap=5000, slack_games=0)
    offensive(list(range(len(d["actions"]))), d["actions"], guesses, rocks_seat=1, node_cap=5000, probs=[0.5, 0.5])
    assert CountingTracker.copies == 0
