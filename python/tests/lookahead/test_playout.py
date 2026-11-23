import pytest

from optcg_ai.lookahead.guesses import deal, match_action
from optcg_ai.lookahead.playout import Cancelled, Horizon, playout_many
from tests.lookahead.toy import RecordingPlayers, ToyGame, ToyPlayers, ToyTracker


def _after_rocks_ends_turn():
    g = deal(ToyGame.start(seed=1, first=0), 0, [1], ToyTracker())[0]
    g.apply(match_action(g.next_decision()["actions"], {"kind": "end"}))
    return g


def test_from_rocks_turn_it_stops_at_rocks_first_decision_after_his_next_turn():
    # Rocks = seat 0, its turn 1 -> his turn -> Rocks's turn 3: stops there, before any Rocks move on turn 3
    g = _after_rocks_ends_turn()
    seen = []
    playout_many([g], RecordingPlayers(seen), rocks_seat=0)
    assert seen[-1] == ("score", 3, 0)  # (call, turn, turn_player)
    assert ("pick", 3, 0) not in seen


def test_from_his_turn_it_stops_when_rocks_next_turn_starts():
    g = deal(ToyGame.start(seed=2, first=1), 0, [1], ToyTracker())[0]
    seen = []
    playout_many([g], RecordingPlayers(seen), rocks_seat=0, root_turn_player=1)
    assert seen[-1] == ("score", 2, 0)
    assert all(turn == 1 for kind, turn, _ in seen[:-1])


def test_root_turn_player_decides_a_stop_on_the_very_first_decision():
    # his turn, no don or attacks left: the candidate's "end" leaves the next decision on Rocks's turn
    pos = ToyGame.position(turn_player=1, life=(2, 2), hands=([1], [1]), decks=([1, 1], [1, 1]), seed=1,
                           don=0, attacks=0)
    g = deal(pos, 0, [3], ToyTracker())[0]
    g.apply(match_action(g.next_decision()["actions"], {"kind": "end"}))
    seen = []
    playout_many([g.copy()], RecordingPlayers(seen), rocks_seat=0, root_turn_player=1)
    assert seen == [("score", 2, 0)]
    # without the root, the first decision is taken as the starting turn player, so it plays on to turn 4
    seen = []
    playout_many([g.copy()], RecordingPlayers(seen), rocks_seat=0)
    assert seen[-1] == ("score", 4, 0)
    assert ("pick", 2, 0) in seen


def test_a_finished_game_scores_plus_or_minus_one():
    win = ToyGame.position(turn_player=0, life=(2, 0), hands=([1], [1]), decks=([1, 1], [1, 1]), seed=1,
                           don=0, attacks=1)
    lose = ToyGame.position(turn_player=1, life=(0, 2), hands=([1], [1]), decks=([1, 1], [1, 1]), seed=1,
                            don=0, attacks=1)
    players = ToyPlayers(value=0.25)
    guesses = [deal(win, 0, [1], ToyTracker())[0], deal(lose, 0, [1], ToyTracker())[0]]
    out = playout_many(guesses, players, rocks_seat=0, root_turn_player=None)
    assert out == [1.0, -1.0]
    assert players.score_calls == 0


def test_game_end_horizon_plays_to_the_end():
    g = _after_rocks_ends_turn()
    players = ToyPlayers(value=0.25)
    (out,) = playout_many([g], players, rocks_seat=0, horizon=Horizon.GAME_END)
    assert out in (1.0, -1.0)
    assert players.score_calls == 0
    assert g.game.winner() is not None


def _finished():
    win = ToyGame.position(turn_player=0, life=(2, 0), hands=([1], [1]), decks=([1, 1], [1, 1]), seed=1,
                           don=0, attacks=1)
    return deal(win, 0, [1], ToyTracker())[0]


def test_a_guess_that_runs_too_long_fails_alone():
    players = ToyPlayers()
    out = playout_many([_finished(), _after_rocks_ends_turn()], players, rocks_seat=0, horizon=Horizon.GAME_END,
                       max_steps=3)
    assert out == [1.0, None]
    assert players.pick_calls == 3


class Panic(BaseException):
    """Like pyo3's PanicException: not an Exception."""


class BreaksAfter:
    """A guessed game whose engine raises `error` on its n-th apply."""

    def __init__(self, game, n, error):
        self.game, self.n, self.error = game, n, error

    def decision(self):
        return self.game.decision()

    def apply(self, index):
        self.n -= 1
        if self.n <= 0:
            raise self.error
        self.game.apply(index)

    def winner(self):
        return self.game.winner()

    def copy(self):
        return BreaksAfter(self.game.copy(), self.n, self.error)


def test_a_guess_whose_game_raises_fails_alone():
    for error in (RuntimeError("illegal move"), Panic("engine panicked")):
        bad = _after_rocks_ends_turn()
        bad.game = BreaksAfter(bad.game, 2, error)
        players = ToyPlayers(value=0.5)
        out = playout_many([_after_rocks_ends_turn(), bad, _after_rocks_ends_turn()], players, rocks_seat=0)
        assert out == [0.5, None, 0.5]
        # one pick call per step still: all three until the bad one's second move, then the two left
        assert players.pick_sizes[:2] == [3, 3] and set(players.pick_sizes[2:]) == {2}


def test_stopping_the_process_still_escapes():
    bad = _after_rocks_ends_turn()
    bad.game = BreaksAfter(bad.game, 1, KeyboardInterrupt())
    with pytest.raises(KeyboardInterrupt):
        playout_many([bad], ToyPlayers(), rocks_seat=0)


def test_an_error_from_the_players_ends_the_whole_call():
    class Raising(ToyPlayers):
        def pick(self, items):
            raise RuntimeError("net failed")

    with pytest.raises(RuntimeError, match="net failed"):
        playout_many([_after_rocks_ends_turn(), _after_rocks_ends_turn()], Raising(), rocks_seat=0)


def test_cancel_stops_it():
    g = _after_rocks_ends_turn()
    players = ToyPlayers()
    with pytest.raises(Cancelled):
        playout_many([g], players, rocks_seat=0, cancel=lambda: True)
    assert players.pick_calls == 0


def test_all_guesses_step_together():
    base = _after_rocks_ends_turn()
    single = ToyPlayers(value=0.5)
    playout_many([base.copy()], single, rocks_seat=0)
    players = ToyPlayers(value=0.5)
    out = playout_many([base.copy() for _ in range(8)], players, rocks_seat=0)
    assert out == [0.5] * 8
    assert players.pick_calls == single.pick_calls            # one pick call per step, however many guesses
    assert set(players.pick_sizes) == {8}
    assert players.score_calls == 1 and players.score_sizes == [8]


def test_results_line_up_with_the_guesses_when_they_stop_at_different_steps():
    quick = _after_rocks_ends_turn()
    win = ToyGame.position(turn_player=0, life=(2, 0), hands=([1], [1]), decks=([1, 1], [1, 1]), seed=1,
                           don=0, attacks=1)
    finished = deal(win, 0, [1], ToyTracker())[0]
    out = playout_many([finished, quick], ToyPlayers(value=0.5), rocks_seat=0)
    assert out == [1.0, 0.5]
