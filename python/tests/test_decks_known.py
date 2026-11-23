import base64

from optcg_ai.decks_known import DeckTracker

_seq = iter(range(1000, 100000))


def move(owner, card, oz, os_, dz, ds):
    """An RZ1 move record: owner 1 = seat 0, owner 2 = seat 1; zone 0 = deck (slot 0 its bottom)."""
    return f"RZ1|{next(_seq)}|{owner}|{card}|{oz}|{os_}|{dz}|{ds}|0|0|0|0|0|1"


def sem(owner, name):
    return f"RZ1|SEM|{next(_seq)}|{owner}|{base64.b64encode(name.encode()).decode()}|"


def state(deck0, deck1):
    return {"players": [{"deck": deck0}, {"deck": deck1}]}


def tracker(deck0=10, deck1=10):
    t = DeckTracker()
    t.sync(state(deck0, deck1))
    return t


def test_his_bottom_put_back_is_known_to_him_in_the_order_moved_and_not_to_the_other_seat():
    t = tracker()
    t.feed([move(1, "TAKEN", 0, 9, 1, 0),  # Mr.3 takes one of the 4 to hand (deck 10 -> 9)
            sem(1, "Log.TopDeckToBottom"), "[You] Placing Cards on Bottom of Deck"])
    t.feed([move(1, "A", 0, 8, 0, 0), move(1, "B", 0, 8, 0, 0), move(1, "C", 0, 8, 0, 0)])  # after his Finalize
    assert t.known(0, viewer=0) == [("A", 6), ("B", 7), ("C", 8)]  # the first one moved is reached first
    assert t.known(0, viewer=1) == []
    t.sync(state(9, 10))
    assert t.known(0, viewer=0) == [("A", 6), ("B", 7), ("C", 8)]


def test_a_top_put_back_puts_the_last_one_moved_on_top_and_drawing_it_forgets_it():
    t = tracker()
    t.feed([sem(2, "Log.TopDeckToTop"), move(2, "X", 0, 8, 0, 9), move(2, "Y", 0, 8, 0, 9)])
    assert t.known(1, viewer=1) == [("Y", 0), ("X", 1)]
    t.feed([move(2, "Y", 0, 9, 1, 3)])  # Streusen's draw 1
    assert t.known(1, viewer=1) == [("X", 0)]
    assert t.known(1, viewer=0) == []


def test_bottom_cards_climb_as_the_top_is_drawn_and_leave_when_reached():
    t = tracker(deck0=4)
    t.feed([sem(1, "Log.TopDeckToBottom"), move(1, "A", 0, 3, 0, 0)])
    assert t.known(0, viewer=0) == [("A", 3)]
    t.feed([move(1, "D1", 0, 3, 1, 0), move(1, "D2", 0, 2, 1, 1)])
    assert t.known(0, viewer=0) == [("A", 1)]
    t.feed([move(1, "D3", 0, 1, 1, 2), move(1, "A", 0, 0, 1, 3)])
    assert t.known(0, viewer=0) == []


def test_a_character_sent_to_the_bottom_of_its_owners_deck_is_known_to_both():
    t = tracker()
    t.feed([move(1, "MOHJI", 2, 0, 0, 0)])  # Gloriosa: his Character to the bottom of his deck
    assert t.known(0, viewer=0) == [("MOHJI", 10)]
    assert t.known(0, viewer=1) == [("MOHJI", 10)]


def test_a_later_put_back_at_the_bottom_pushes_the_earlier_ones_up():
    t = tracker()
    t.feed([sem(1, "Log.TopDeckToBottom"), move(1, "A", 0, 9, 0, 0)])
    t.feed([move(1, "DRAW", 0, 9, 1, 0)])
    t.feed([sem(1, "Log.TopDeckToBottom"), move(1, "B", 0, 8, 0, 0)])
    assert t.known(0, viewer=0) == [("A", 7), ("B", 8)]  # B went in below A


def test_a_shuffle_clears_what_was_known():
    t = tracker()
    t.feed([sem(1, "Log.TopDeckToBottom"), move(1, "A", 0, 9, 0, 0), move(1, "DRAW", 0, 9, 1, 0)])
    t.feed([move(1, "Q", 0, 4, 0, 7), move(1, "R", 0, 2, 0, 5)])  # deck-to-deck moves outside a put-back
    assert t.known(0, viewer=0) == []


def test_the_opponents_put_back_never_shows_its_cards_to_the_viewer():
    t = tracker()
    t.feed([sem(2, "Log.TopDeckToBottom"), move(2, "SECRET1", 0, 9, 0, 0), move(2, "SECRET2", 0, 9, 0, 0)])
    assert t.known(1, viewer=0) == []
    assert all(card.startswith("SECRET") for card, _ in t.known(1, viewer=1))


def test_a_count_that_disagrees_with_the_board_starts_that_deck_over():
    t = tracker()
    t.feed([move(1, "MOHJI", 2, 0, 0, 0)])
    t.sync(state(7, 10))  # a deck change the log never showed: trust nothing about this deck
    assert t.known(0, viewer=0) == []
    t.feed([move(1, "X", 0, 6, 1, 0)])
    t.sync(state(6, 10))


def test_lines_before_the_first_board_are_ignored():
    t = DeckTracker()
    t.feed([move(1, "A", 0, 3, 1, 0), "RZ1|CHK|5|1|2|3"])
    t.sync(state(40, 40))
    assert t.known(0, viewer=0) == []
