import random
import threading
import time

import pytest

from optcg_engine import FullGame, IllegalMove, bench, step_many


def mid_game(db, deck_text, seed, turn=5):
    """A Rocks vs Buggy game played at random to the given turn."""
    g = FullGame.new(db, deck_text("rocks"), deck_text("buggy_user"), seed % 2, seed)
    rng = random.Random(seed)
    while True:
        d = g.full_decision()
        assert d is not None
        if d["state"]["turn"] >= turn:
            return g
        g.apply(rng.randrange(len(d["actions"])))


def listed_copies(db, deck_text, n):
    """n copies of one guessed game, each with its decision listed so that apply works."""
    base = mid_game(db, deck_text, 3).seat_copy(0, 1)
    games = []
    for _ in range(n):
        g = base.copy()
        g.decision()
        games.append(g)
    return games


class Ticker:
    """A thread that ticks every millisecond while it can get the GIL."""

    def __init__(self):
        self.stamps = []
        self._stop = threading.Event()
        self._t = threading.Thread(target=self._run)

    def _run(self):
        while not self._stop.is_set():
            self.stamps.append(time.perf_counter())
            time.sleep(0.001)

    def __enter__(self):
        self._t.start()
        time.sleep(0.02)
        return self

    def __exit__(self, *exc):
        self._stop.set()
        self._t.join()

    def between(self, start, end):
        return [s for s in self.stamps if start <= s <= end]


def test_step_many_equals_one_apply_each(db, deck_text):
    games = listed_copies(db, deck_text, 6)
    twins = [g.copy() for g in games]
    indices = [min(i, len(g.decision()["actions"]) - 1) for i, g in enumerate(games)]
    step_many(games, indices)
    for t, i in zip(twins, indices):
        t.decision()
        t.apply(i)
    assert [g.decision() for g in games] == [t.decision() for t in twins]


def test_step_many_names_the_bad_game(db, deck_text):
    games = listed_copies(db, deck_text, 3)
    twins = [g.copy() for g in games]
    with pytest.raises(IllegalMove, match=r"game 1\b"):
        step_many(games, [0, 99999, 0])
    twins[0].decision()
    twins[0].apply(0)
    assert games[0].decision() == twins[0].decision()
    assert games[2].decision() == twins[2].decision()
    with pytest.raises(ValueError, match="indices") as e:
        step_many(games, [0])
    assert not isinstance(e.value, IllegalMove)


def test_bench_reports_three_positive_rates(db, deck_text):
    g = mid_game(db, deck_text, 4)
    before = g.full_table()
    r = bench(g, 0, 0.3, 7)
    assert set(r) == {"seat_copies_per_s", "steps_per_s", "decisions_per_s"}
    assert all(isinstance(v, float) and v > 0 for v in r.values())
    # A decision builds the table's dict and a step doesn't. A finished game's final `None`
    # decision returns at once, so counting it would make decisions look faster than steps.
    assert r["decisions_per_s"] < r["steps_per_s"]
    assert g.full_table() == before


def test_long_calls_release_the_gil(db, deck_text):
    g = mid_game(db, deck_text, 5)
    with Ticker() as tick:
        start = time.perf_counter()
        bench(g, 1, 1.0, 2)
        end = time.perf_counter()
        assert len(tick.between(start, end)) > 100

        games = listed_copies(db, deck_text, 3000)
        start = time.perf_counter()
        step_many(games, [0] * len(games))
        end = time.perf_counter()
        stamps = tick.between(start, end)
    took = end - start
    # With the GIL held for the whole call the ticker could not tick inside it.
    assert took > 0.005
    assert len(stamps) >= took / 0.005


def test_step_many_refuses_a_game_listed_twice(db, deck_text):
    g = listed_copies(db, deck_text, 1)[0]
    twin = g.copy()
    with pytest.raises(RuntimeError, match="Already"):
        step_many([g, g], [0, 0])
    twin.decision()
    twin.apply(0)
    g.apply(0)
    assert g.decision() == twin.decision()


def test_bench_refuses_a_finished_game(db, deck_text):
    g = mid_game(db, deck_text, 6)
    rng = random.Random(1)
    while (d := g.full_decision()) is not None:
        g.apply(rng.randrange(len(d["actions"])))
    with pytest.raises(IllegalMove):
        bench(g, 0, 0.1, 1)
