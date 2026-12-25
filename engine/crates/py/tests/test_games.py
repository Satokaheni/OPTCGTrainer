import asyncio
import copy
import math
import threading

import pytest

import optcg_engine as eng
from optcg_engine import (CardDb, DeckRefused, FullGame, IllegalMove,
                          TableRefused, seat_view)

CAP = 4000


def fresh(db, deck_text, seed=1, first=0):
    return FullGame.new(db, deck_text("rocks"), deck_text("buggy_user"), first, seed)


def from_table(db, recorded, table=None):
    d0, d1 = recorded["decks"]
    return FullGame.from_sim_table(db, d0, d1, table or recorded["table"],
                                   recorded["first"], 11)


def play_out(game, pick=lambda decision, n: 0):
    """Decisions of a guessed game played to its end."""
    out = []
    while len(out) < CAP:
        d = game.decision()
        if d is None:
            return out
        out.append(d)
        game.apply(pick(d, len(out)))
    raise AssertionError("the game did not end")


def swapped_hand_table(table):
    """The table with one of seat 1's hand cards traded for a deck card of another id."""
    t = copy.deepcopy(table)
    hand, deck = t["players"][1]["hand"], t["players"][1]["deck"]
    for i, h in enumerate(hand):
        for j, c in enumerate(deck):
            if c["id"] != h["id"]:
                hand[i], deck[j] = c, h
                return t
    raise AssertionError("no card to swap")


def test_a_full_game_offers_no_plain_decision(db, deck_text):
    g = fresh(db, deck_text)
    assert not hasattr(g, "decision")
    assert not hasattr(g, "copy")


def test_a_guessed_game_offers_no_full_names(db, deck_text):
    gg = fresh(db, deck_text).seat_copy(0, 3)
    assert [n for n in dir(gg) if n.startswith("full_")] == []
    assert [n for n in dir(gg) if "table" in n] == []


def test_a_fresh_seat_copy_has_no_log(db, recorded):
    g = from_table(db, recorded)
    g.full_decision()
    g.apply(0)
    assert g.seat_copy(0, 3).decision()["log"] == []
    assert g.full_decision()["log"] != []


def test_copy_is_exact(db, recorded):
    gg = from_table(db, recorded).seat_copy(1, 9)
    gg.decision()
    gg.apply(0)
    twin = gg.copy()
    assert play_out(gg) == play_out(twin)
    g = from_table(db, recorded)
    twin = g.full_copy()
    assert g.full_table() == twin.full_table()
    assert g.full_decision() == twin.full_decision()


def test_seat_copy_ignores_the_game_seed(db, deck_text, recorded):
    d0, d1 = recorded["decks"]
    runs = []
    for seed in (1, 2):
        g = FullGame.from_sim_table(db, d0, d1, recorded["table"], recorded["first"], seed)
        runs.append(play_out(g.seat_copy(0, 5)))
    assert runs[0] == runs[1]
    # Fresh games deal seat 0 different hands, so only seat 1's half is the same.
    sides = []
    for seed in (1, 2):
        g = fresh(db, deck_text, seed=seed)
        g.full_decision()
        sides.append(g.seat_copy(0, 5).decision()["state"]["players"][1])
    assert sides[0] == sides[1]


def test_same_view_games_give_equal_seat_copies(db, recorded):
    other = swapped_hand_table(recorded["table"])
    assert other != recorded["table"]
    a = from_table(db, recorded).seat_copy(0, 7)
    b = from_table(db, recorded, other).seat_copy(0, 7)
    for step in range(CAP):
        da, db_ = a.decision(), b.decision()
        assert da == db_, f"differ at step {step}"
        if da is None:
            return
        a.apply(0)
        b.apply(0)
    raise AssertionError("the game did not end")


def test_a_copys_view_matches_the_games_view(db, recorded):
    g = from_table(db, recorded)
    for s in range(5):
        assert seat_view(g.seat_copy(0, s), 0) == seat_view(g, 0)
        assert seat_view(g.seat_copy(1, s), 1) == seat_view(g, 1)


def test_hidden_cards_follow_decklist_odds(db, recorded):
    g = from_table(db, recorded)
    view = seat_view(g, 0)
    known = view["opp_known_hand"]
    pool = view["opp_pool"]
    unseen_hand = view["opp"]["hand_count"] - sum(known.values())
    n = sum(pool.values())
    assert unseen_hand > 0
    seeds = 2000
    for card, k in sorted(pool.items(), key=lambda kv: -kv[1])[:3]:
        total = 0
        for s in range(seeds):
            hand = g.seat_copy(0, s).decision()["state"]["players"][1]["hand"]
            total += sum(1 for c in hand if c["id"] == card) - known.get(card, 0)
        p = k / n
        mean = unseen_hand * p
        var = unseen_hand * p * (1 - p) * (n - unseen_hand) / (n - 1)
        assert abs(total / seeds - mean) <= 3 * math.sqrt(var / seeds), card


def test_deck_refused_names_the_cards(db, deck_text):
    lines = deck_text("rocks").splitlines()
    bad = "OP01-006"
    assert bad not in deck_text("rocks")
    lines[1] = lines[1].split("x", 1)[0] + "x" + bad
    text = "\n".join(lines) + "\n"
    with pytest.raises(DeckRefused) as e:
        FullGame.new(db, text, deck_text("buggy_user"), 0, 1)
    assert isinstance(e.value, ValueError)
    assert list(e.value.cards) == [bad]
    # OP01-006 has an older-format ability the translator doesn't cover: that is the reason named, not the tested list.
    assert e.value.cards[bad] == ["legacy.cardActions"]
    assert bad in str(e.value)


def test_a_table_card_outside_the_decks_is_refused(db, recorded):
    t = copy.deepcopy(recorded["table"])
    outside = next(c["id"] for c in t["players"][0]["hand"]
                   if c["id"] not in {x["id"] for p in t["players"][1:] for z in ("hand", "deck", "life", "trash", "characters") for x in p[z]})
    t["players"][1]["hand"][0]["id"] = outside
    with pytest.raises(TableRefused):
        from_table(db, recorded, t)


def test_a_mid_effect_table_is_refused(db, recorded, mid_effect_table):
    with pytest.raises(TableRefused, match="an effect is resolving"):
        from_table(db, recorded, mid_effect_table)


def test_bad_indices_and_finished_games_raise_illegal_move(db, deck_text):
    g = fresh(db, deck_text)
    d = g.full_decision()
    for bad in (-1, len(d["actions"])):
        with pytest.raises(IllegalMove):
            g.apply(bad)
    assert issubclass(IllegalMove, ValueError)
    gg = g.seat_copy(0, 4)
    play_out(gg)
    assert gg.decision() is None
    with pytest.raises(IllegalMove):
        gg.apply(0)
    assert gg.winner() in (0, 1, None)


def test_games_work_from_a_worker_thread(db, recorded):
    g = from_table(db, recorded)

    async def go():
        def work():
            gg = g.seat_copy(0, 3)
            d = gg.decision()
            twin = gg.copy()
            gg.apply(0)
            twin.apply(0)
            return d, gg.decision() == twin.decision()
        return await asyncio.to_thread(work)

    d, same = asyncio.run(go())
    assert d["actions"] and same


def test_load_from_an_explicit_data_folder_gives_the_default_cards(db, deck_text, data_dir):
    explicit = CardDb.load(data_dir)
    a, b = (FullGame.new(d, deck_text("rocks"), deck_text("buggy_user"), 0, 5) for d in (db, explicit))
    assert a.full_table() == b.full_table()
    assert a.full_decision() == b.full_decision()
    with pytest.raises(ValueError):
        CardDb.load(data_dir + "-missing")


def test_a_conflicting_borrow_is_a_runtime_error_not_a_panic(db, deck_text):
    gg = fresh(db, deck_text).seat_copy(0, 3)
    steps = {"worker": 0}
    failures = []

    def play():
        while True:
            try:
                if gg.decision() is None:
                    return
                gg.apply(0)
                steps["worker"] += 1
            except RuntimeError as e:
                if "Already" not in str(e):
                    failures.append(e)
                    return

    worker = threading.Thread(target=play)
    worker.start()
    try:
        for _ in range(300):
            if not worker.is_alive():
                break
            try:
                assert seat_view(gg, 0)["seat"] == 0
            except RuntimeError as e:
                assert "Already" in str(e)
    finally:
        worker.join()
    assert failures == []
    assert gg.decision() is None and gg.winner() in (0, 1)
    assert steps["worker"] > 0
    assert seat_view(gg, 0)["seat"] == 0
