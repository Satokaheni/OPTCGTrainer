import pytest

from optcg_ai.lookahead.guesses import Guess, SeedStream, deal, match_action
from tests.lookahead.toy import ToyGame, ToyTracker, play_fixed


def test_games_that_differ_only_in_hidden_cards_give_the_same_guesses():
    a = ToyGame.position(turn_player=1, life=(0, 1), hands=([2, 1], [1, 1]), decks=([1, 2, 2], [2, 1, 1]), seed=1)
    b = ToyGame.position(turn_player=1, life=(0, 1), hands=([2, 1], [2, 1]), decks=([2, 2, 1], [1, 1, 1]), seed=99)
    # same deck lists and visible state; seat 0 can't see seat 1's hand or either deck's order: guesses match
    for seed in (3, 4, 5):
        assert play_fixed(a.seat_copy(0, seed)) == play_fixed(b.seat_copy(0, seed))


def test_the_live_games_seed_never_changes_the_guesses():
    a = ToyGame.position(turn_player=1, life=(1, 1), hands=([1], [2]), decks=([1, 2], [2, 1]), seed=1)
    b = ToyGame.position(turn_player=1, life=(1, 1), hands=([1], [2]), decks=([1, 2], [2, 1]), seed=2)
    assert play_fixed(a.seat_copy(0, 7)) == play_fixed(b.seat_copy(0, 7))


def test_a_real_hidden_card_shows_up_only_at_decklist_odds():
    g = ToyGame.position(turn_player=1, life=(1, 1), hands=([1], [2]), decks=([1, 1], [1, 1, 1, 2]), seed=1)
    stream = SeedStream(0)
    hits = sum(g.seat_copy(0, stream.next()).hidden_hand(1) == [2] for _ in range(2000))
    # seat 0 has seen none of seat 1's cards: P(hand == [2]) = 2/6 from seat 1's six unseen cards (hand + deck + life)
    p = 2 / 6
    assert abs(hits / 2000 - p) < 3 * (p * (1 - p) / 2000) ** 0.5


def test_a_guess_copies_the_tracker_and_feeds_it_its_own_log():
    live = ToyTracker()
    live.feed(["REVEAL 0 2"])
    g = ToyGame.position(turn_player=0, life=(1, 1), hands=([2], [1]), decks=([1], [1]), seed=1)
    guess = deal(g, 0, [5], live)[0]          # seat 1's unseen cards are all 1s, so its guessed hand is [1]
    guess.apply(match_action(guess.next_decision()["actions"], {"kind": "attack"}))
    guess.apply(match_action(guess.next_decision()["actions"], {"kind": "counter", "value": 1}))
    guess.next_decision()
    assert live.lines == ["REVEAL 0 2"]
    assert guess.tracker.lines == ["REVEAL 0 2", "REVEAL 1 1"]


def test_a_fresh_guess_starts_with_no_log():
    g = ToyGame.position(turn_player=0, life=(1, 1), hands=([2], [1]), decks=([1], [1]), seed=1)
    assert g.seat_copy(0, 1).decision()["log"] == []


def test_match_action_finds_equal_dicts_only():
    acts = [{"kind": "attack"}, {"kind": "end"}]
    assert match_action(acts, {"kind": "end"}) == 1
    assert match_action(acts, {"kind": "attach"}) is None


def test_the_real_game_refuses_plain_decision():
    with pytest.raises(PermissionError):
        ToyGame.position(turn_player=0, life=(1, 1), hands=([1], [1]), decks=([1], [1]), seed=1).decision()
