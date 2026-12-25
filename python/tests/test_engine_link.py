"""Contract tests for the engine link: what a look-ahead may see of the real engine."""
from __future__ import annotations

import asyncio
import copy
import random
import threading
import time
from collections import Counter

import pytest

optcg_engine = pytest.importorskip("optcg_engine", exc_type=ImportError)  # the whole module skips without the wheel

from optcg_ai.cards import load_deck
from optcg_ai.engine_link import (
    REPO, DeckRefused, SeatOnly, TableRefused, available, check_decks, deck_text, follower, from_sim_table,
    new_game,
)
from optcg_ai.infofilter import build_view
from optcg_ai.reveals import RevealTracker

ROCKS, BUGGY = deck_text("rocks"), deck_text("buggy_user")


def full(seed: int = 1, first: int = 0):
    return new_game(ROCKS, BUGGY, first, seed)


def to_main(g, seat: int | None = None):
    """Play the first action until a main-phase decision (for `seat`, when given)."""
    while True:
        d = g.full_decision()
        if d["state"]["phase"] == "PlayerTurn_Action" and (seat is None or d["actor"] == seat):
            return d
        g.apply(0)


def play_first_action(c, steps: int = 400):
    """Yield each decision of a guessed game played by the rule 'always the first action'."""
    for _ in range(steps):
        d = c.decision()
        if d is None:
            return
        yield d
        c.apply(0)


def swapped_table(table: dict, n: int = 3) -> dict:
    """The same table with n cards of seat 1's hand traded for n of seat 1's deck (its cards stay its deck)."""
    out = copy.deepcopy(table)
    p = out["players"][1]
    for i in range(n):
        h, d = p["hand"][i], p["deck"][i]
        p["hand"][i], p["deck"][i] = d, h
        p["hand"][i]["face_up"], p["deck"][i]["face_up"] = h["face_up"], d["face_up"]
    return out


def test_the_engine_is_available():
    assert available()


def test_a_full_game_offers_no_plain_decision():
    assert not hasattr(full(), "decision")


def test_a_guessed_game_offers_no_full_names():
    g = full().seat_copy(0, 5)
    assert not [n for n in dir(g) if n.startswith("full_")]


def test_a_fresh_seat_copy_has_no_log():
    d = full().seat_copy(0, 5).decision()
    assert d["log"] == []


def test_copy_is_exact():
    c = full().seat_copy(0, 5)
    c.decision()
    twin = c.copy()
    a = [d for d in play_first_action(c)]
    b = [d for d in play_first_action(twin)]
    assert len(a) > 50 and a == b
    assert c.winner() == twin.winner()


def test_seat_copy_ignores_the_game_seed():
    table = full(1).full_table()  # one visible start, imported under two game seeds
    c1 = from_sim_table(ROCKS, BUGGY, table, 0, 1).seat_copy(0, 7)
    c2 = from_sim_table(ROCKS, BUGGY, table, 0, 2).seat_copy(0, 7)
    n = 0
    while True:
        a, b = c1.decision(), c2.decision()
        assert a == b
        if a is None:
            break
        c1.apply(0)
        c2.apply(0)
        n += 1
    assert n > 50  # long enough for shuffles and draws
    assert c1.winner() == c2.winner() is not None


def test_same_view_games_give_equal_seat_copies():
    table = to_main(g := full(3)) and g.full_table()
    other = swapped_table(table)
    h0 = [c["id"] for c in table["players"][1]["hand"]]
    h1 = [c["id"] for c in other["players"][1]["hand"]]
    assert h0 != h1  # the two real tables differ in seat 1's hand
    ca = from_sim_table(ROCKS, BUGGY, table, 0, 1).seat_copy(0, 9)
    cb = from_sim_table(ROCKS, BUGGY, other, 0, 1).seat_copy(0, 9)
    n = 0
    for a, b in zip(play_first_action(ca), play_first_action(cb)):
        assert a == b
        n += 1
    assert n > 30


def test_seat_copy_decisions_compare_whole():
    """The leak pair is compared as whole decision dicts (state, actions, actor and log), not action lists."""
    table = to_main(g := full(4)) and g.full_table()
    other = swapped_table(table, 5)
    ca = from_sim_table(ROCKS, BUGGY, table, 0, 1).seat_copy(0, 11)
    cb = from_sim_table(ROCKS, BUGGY, other, 0, 1).seat_copy(0, 11)
    a, b = ca.decision(), cb.decision()
    assert set(a) == {"state", "actions", "actor", "log"}
    assert a == b
    # the whole-dict comparison does see a difference when the seat's own view differs
    third = copy.deepcopy(table)
    third["players"][0]["hand"].reverse()
    cc = from_sim_table(ROCKS, BUGGY, third, 0, 1).seat_copy(0, 11)
    assert cc.decision() != a


def test_a_copys_view_matches_the_games_view():
    decks = {0: load_deck(REPO / "decks" / "rocks.txt"), 1: load_deck(REPO / "decks" / "buggy_user.txt")}
    g = full(5)
    tracker = RevealTracker()
    rng = random.Random(5)
    checked = 0
    for step in range(120):
        d = g.full_decision()
        if d is None:
            break
        tracker.feed(d["log"])
        if step % 3 == 0:
            for seat in (0, 1):
                c = g.seat_copy(seat, 100 + step)
                real = build_view(d["state"], seat, copy.deepcopy(tracker), decks)
                guess = build_view(c.decision()["state"], seat, copy.deepcopy(tracker), decks)
                assert guess == real
                checked += 1
        g.apply(rng.randrange(len(d["actions"])))
    assert checked > 30


def test_hidden_cards_follow_decklist_odds():
    """Seat 1's cards seat 0 can't see: the count of one card in seat 1's guessed hand matches the hypergeometric
    mean over 2,000 seeds, within 3 standard errors."""
    g = full(6)
    d = to_main(g)
    assert d["actor"] == 0
    n_seeds = 2000
    hands = []
    for s in range(n_seeds):
        p = g.seat_copy(0, s).decision()["state"]["players"][1]
        hands.append((Counter(c["id"] for c in p["hand"]), len(p["hand"]), len(p["deck"]) + len(p["life"]) + len(p["hand"])))
    h, total = hands[0][1], hands[0][2]
    deck = load_deck(REPO / "decks" / "buggy_user.txt").cards
    assert total == sum(deck.values()) and all(x[1] == h and x[2] == total for x in hands)
    checked = 0
    for card, k in deck.items():
        p = k / total
        mean = h * p
        var = h * p * (1 - p) * (total - h) / (total - 1)
        xs = [x[0][card] for x in hands]
        se = (var / n_seeds) ** 0.5
        assert abs(sum(xs) / n_seeds - mean) <= 3 * se, card
        checked += 1
    assert checked >= 8


def test_check_decks_names_the_refused_cards():
    check_decks(ROCKS, BUGGY)  # no refusal for decks the engine plays
    with pytest.raises(DeckRefused) as e:
        check_decks(deck_text("luffy_rg"), ROCKS)
    assert "EB01-013" in e.value.cards
    assert "not text-checked" in e.value.cards["EB01-013"]
    assert all(isinstance(v, list) and v for v in e.value.cards.values())


def test_a_mid_effect_table_is_refused():
    g = full(1)
    rng = random.Random(1)
    for _ in range(300):
        d = g.full_decision()
        if d["state"]["effect"]:
            break
        g.apply(rng.randrange(len(d["actions"])))
    table = g.full_table()
    assert table["effect"]
    with pytest.raises(TableRefused):
        from_sim_table(ROCKS, BUGGY, table, 0, 1)


def test_seat_only_hides_everything_but_seat_copy():
    with pytest.raises(AttributeError):
        SeatOnly(full()).full_decision
    s = SeatOnly(full())
    for name in ("full_table", "apply", "winner", "decision", "full_copy", "from_sim_table"):
        assert not hasattr(s, name)
    assert s.seat_copy(0, 1).decision()["actor"] in (0, 1)


def test_seat_only_wraps_a_follower():
    g = full()
    f = SeatOnly(follower(ROCKS, BUGGY, 0, g.full_decision(), human_seat=1))
    assert f.seat_copy(0, 3).decision() == g.seat_copy(0, 3).decision()
    with pytest.raises(AttributeError):
        f.full_table


def test_seat_copies_work_from_a_worker_thread():
    g = full()
    f = follower(ROCKS, BUGGY, 0, g.full_decision(), human_seat=1)  # made on this thread

    def work():
        c = f.seat_copy(0, 4)
        d = c.decision()
        twin = c.copy()
        c.apply(0)
        return d["actor"], c.decision()["actor"], twin.decision() == d

    async def go():
        return await asyncio.to_thread(work)

    a, b, same = asyncio.run(go())  # the main thread leaves the follower alone meanwhile
    assert a in (0, 1) and b in (0, 1) and same
    assert f.status().ok


def test_long_engine_calls_release_the_gil():
    g = full()
    to_main(g)
    ticks = 0
    stop = threading.Event()

    def ticker():
        nonlocal ticks
        while not stop.is_set():
            time.sleep(0.005)
            ticks += 1

    t = threading.Thread(target=ticker)
    t.start()
    try:
        time.sleep(0.05)
        before = ticks
        t0 = time.monotonic()
        optcg_engine.bench(g, 0, 0.6, 1)
        took = time.monotonic() - t0
        gained = ticks - before
    finally:
        stop.set()
        t.join()
    assert took >= 0.5
    assert gained >= 0.3 * took / 0.005 * 0.5  # a held GIL would leave about none


def test_decision_log_is_only_the_lines_since_the_last_call():
    """A second decision() without an apply in between returns an empty log; the lines come once, after an apply."""
    c = to_main(g := full(2)) and g.seat_copy(0, 3)
    c.decision()
    c.apply(0)
    first = c.decision()
    second = c.decision()
    assert first["log"]  # an action logs something
    assert second["log"] == []
    assert second["state"] == first["state"] and second["actions"] == first["actions"]
    c.apply(0)
    c.decision()
    assert c.decision()["log"] == []


def test_a_seat_copy_keeps_rocks_own_known_cards():
    """No game of Rocks's deck here reaches a log with its own put-back (random play never logs one), so this tests
    what Rocks's seat really knows: its own hand and its own face-up cards stay identical across copy seeds, and
    only cards it can't know (its deck order, face-down life) change."""
    g = full(7)
    rng = random.Random(7)
    for _ in range(80):
        d = g.full_decision()
        if d is None:
            break
        if d["actor"] == 0 and d["state"]["phase"] == "PlayerTurn_Action":
            a = g.seat_copy(0, 1).decision()["state"]["players"][0]
            b = g.seat_copy(0, 2).decision()["state"]["players"][0]
            for zone in ("hand", "characters", "stage", "trash", "leader"):
                assert a[zone] == b[zone], zone
            assert a["hand"] == d["state"]["players"][0]["hand"]
            assert [c["id"] for c in a["life"] if c["face_up"]] == [c["id"] for c in b["life"] if c["face_up"]]
        g.apply(rng.randrange(len(d["actions"])))
