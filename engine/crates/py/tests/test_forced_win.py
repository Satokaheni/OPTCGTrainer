import math
import threading
import time

import pytest

from conftest import read_deck, saved_games
from optcg_engine import Follower

END_KINDS = ("end", "end_turn")


def attacker_moves(d):
    actions = d["actions"]
    moves = [i for i, a in enumerate(actions) if a["kind"] not in END_KINDS]
    return moves or list(range(len(actions)))


class CapHit(Exception):
    pass


def python_forced_win(game, attacker, node_cap):
    """The training session's search, `lookahead/lethal.py` with the prune off."""
    visited = 0

    def search(g):
        nonlocal visited
        visited += 1
        if visited > node_cap:
            raise CapHit
        d = g.decision()
        if d is None:
            return g.winner() == attacker
        if d["state"]["turn_player"] != attacker:
            return False
        if d["actor"] == attacker:
            for i in attacker_moves(d):
                child = g.copy()
                child.apply(i)
                if search(child):
                    return True
            return False
        for i in range(len(d["actions"])):
            child = g.copy()
            child.apply(i)
            if not search(child):
                return False
        return True

    try:
        return search(game.copy())
    except CapHit:
        return None


def decision(move):
    return {k: v for k, v in move.items() if k != "chosen"}


def seat_copies(db, stride=60, last=3, from_turn=4):
    """Seat copies of the saved games at decisions inside a turn: every `stride`-th decision from
    `from_turn` on, and the last `last` decisions of each game."""
    out = []
    for rec in saved_games():
        d0, d1 = (read_deck(rec["decks"][s]) for s in "01")
        f = Follower(db, d0, d1, rec["first"], decision(rec["moves"][0]), human_seat=rec["human_seat"])
        moves = rec["moves"]
        for k, m in enumerate(moves):
            if k > 0:
                assert f.sync(decision(m)).ok
            near_end = k >= len(moves) - last
            if k > 0 and (near_end or (m["state"]["turn"] >= from_turn and k % stride == 0)):
                out.append(f.seat_copy(m["actor"], 7000 + k))
            f.apply(m["actions"][m["chosen"]])
    return out


@pytest.fixture(scope="module")
def copies(db):
    return seat_copies(db)


def test_forced_win_agrees_with_a_python_search(copies):
    seen = set()
    for n, g in enumerate(copies):
        for attacker in (0, 1):
            for cap in (50, 2000):
                want = python_forced_win(g, attacker, cap)
                got = g.forced_win(attacker, cap)
                assert got is want, f"copy {n}, attacker {attacker}, cap {cap}: {got} vs {want}"
                seen.add(got)
    assert seen == {True, False, None}


def test_forced_win_leaves_the_game_unchanged(copies):
    for g in copies[::7]:
        twin = g.copy()
        for attacker in (0, 1):
            g.forced_win(attacker, 300)
        assert g.decision() == twin.decision()


def test_forced_win_refuses_bad_arguments(copies):
    g = copies[0]
    with pytest.raises(ValueError):
        g.forced_win(2, 10)
    with pytest.raises(ValueError):
        g.forced_win(0, -1)
    for bad in (math.nan, math.inf, -math.inf):
        with pytest.raises(ValueError):
            g.forced_win(0, 10, bad)
    assert g.forced_win(0, 0) is None
    assert g.forced_win(0, 1_000_000, 0) is None
    assert g.forced_win(0, 1_000_000, -1.0) is None
    assert g.forced_win(0, 0, None) is None


def test_forced_win_releases_the_gil(copies):
    stamps = []
    stop = threading.Event()

    def tick():
        while not stop.is_set():
            stamps.append(time.perf_counter())
            time.sleep(0.001)

    ticker = threading.Thread(target=tick)
    ticker.start()
    time.sleep(0.02)
    try:
        start = time.perf_counter()
        for g in copies[::3]:
            for attacker in (0, 1):
                g.forced_win(attacker, 20_000)
        end = time.perf_counter()
    finally:
        stop.set()
        ticker.join()
    inside = [s for s in stamps if start <= s <= end]
    took = end - start
    # With the GIL held for the whole call the ticker could not tick inside it.
    assert took > 0.05
    assert len(inside) >= took / 0.01
