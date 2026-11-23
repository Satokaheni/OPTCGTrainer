"""Rebuilding the board from a replay log's RZ1 lines (optcg_ai.logboard), on small made-up logs."""
import base64

from optcg_ai.logboard import LogBoard

DEFS = {
    "L1": {"cardPower": 5000, "cardCost": 0, "cardCounter": 0, "cardType": 0},
    "L2": {"cardPower": 5000, "cardCost": 0, "cardCounter": 0, "cardType": 0},
    "C1": {"cardPower": 3000, "cardCost": 2, "cardCounter": 1000, "cardType": 1},
    "C2": {"cardPower": 6000, "cardCost": 5, "cardCounter": 0, "cardType": 1},
    "Don": {"cardPower": 0, "cardCost": 0, "cardCounter": 0, "cardType": 4},
}


class Log:
    """Writes RZ1 lines with running sequence numbers."""

    def __init__(self):
        self.seq, self.lines = 0, []

    def _n(self):
        self.seq += 1
        return self.seq

    def move(self, owner, card, oz, os, dz, ds, inst, rested=0, pd=0, cd=0, vp=1, ve=1):
        self.lines.append(f"RZ1|{self._n()}|{owner}|{card}|{oz}|{os}|{dz}|{ds}|{vp}|{ve}|{rested}|{pd}|{cd}|{inst}")
        return self

    def chk(self, owner, deck=0, hand=0, chars=0, life=0, don_deck=0, don_area=0, trash=0, stage=0, leader=1, att=0):
        self.lines.append(f"RZ1|CHK|{self.seq}|{owner}|{deck}|{hand}|{chars}|{life}|{don_deck}|{don_area}|{trash}|"
                          f"{stage}|{leader}|{att}")
        return self

    def sem(self, owner, key, s1="", s2="", i1=-999, i2=-999):
        b = lambda s: base64.b64encode(s.encode()).decode()
        self.lines.append(f"RZ1|SEM|{self._n()}|{owner}|{b(key)}|{b(s1)}|{b(s2)}|{i1}|{i2}")
        return self

    def board(self):
        lb = LogBoard(DEFS)
        for line in self.lines:
            lb.feed(line)
        return lb


def _leaders(log):
    return log.move(1, "L1", 8, 0, 8, 0, inst=1).move(2, "L2", 8, 0, 8, 0, inst=2)


def ids(cards):
    return [c["id"] for c in cards]


def test_a_move_takes_the_card_out_first_then_puts_it_in_at_its_slot():
    log = _leaders(Log())
    log.move(1, "C1", 0, 0, 1, 0, inst=10).move(1, "C2", 0, 0, 1, 1, inst=11).move(1, "C1", 0, 0, 1, 0, inst=12)
    log.move(1, "C2", 1, 1, 1, 0, inst=11)  # the second card moves to the front of the hand
    hand = log.board().state()["players"][0]["hand"]
    assert ids(hand) == ["C2", "C1", "C1"]
    assert [c["uid"] for c in hand] == [11, 12, 10]


def test_a_field_update_changes_rested_power_and_cost_in_place():
    log = _leaders(Log())
    log.move(1, "C1", 1, 0, 2, 0, inst=10)
    log.move(1, "C1", 2, 0, 2, 0, inst=10, rested=1, pd=2000, cd=-1)
    [c] = log.board().state()["players"][0]["characters"]
    assert (c["rested"], c["power"], c["cost"]) == (True, 5000, 1)


def test_field_power_counts_attached_don_on_its_owner_s_turn_only():
    log = _leaders(Log())
    log.move(1, "Don", 4, 0, 5, 0, inst=50).move(1, "Don", 5, 0, 9, 9900, inst=50)  # DON onto seat 1's leader
    assert log.board().state()["players"][0]["leader"]["power"] == 6000  # seat 1's turn
    log.sem(1, "Log.EndTurn")
    leader = log.board().state()["players"][0]["leader"]
    assert (leader["power"], leader["don"]) == (5000, 1)


def test_don_attached_to_the_second_character_counts_on_that_card():
    log = _leaders(Log())
    log.move(1, "C1", 1, 0, 2, 0, inst=10).move(1, "C2", 1, 0, 2, 1, inst=11)
    log.move(1, "Don", 4, 0, 5, 0, inst=50).move(1, "Don", 5, 0, 9, 100, inst=50)
    log.move(1, "Don", 4, 0, 5, 0, inst=51).move(1, "Don", 5, 0, 9, 101, inst=51)
    p = log.board().state()["players"][0]
    assert [c["don"] for c in p["characters"]] == [0, 2]
    assert p["characters"][1]["power"] == 8000 and p["leader"]["don"] == 0


def test_a_character_leaving_the_field_takes_no_don_count_with_it():
    log = _leaders(Log())
    log.move(1, "C1", 1, 0, 2, 0, inst=10).move(1, "C2", 1, 0, 2, 1, inst=11)
    log.move(1, "Don", 4, 0, 5, 0, inst=50).move(1, "Don", 5, 0, 9, 101, inst=50)
    log.move(1, "C1", 2, 0, 6, 0, inst=10)  # the first character is K.O.'d; C2 is now index 0
    log.move(1, "Don", 9, 1, 5, 0, inst=50, rested=1)  # its DON comes back to the DON area
    p = log.board().state()["players"][0]
    assert [c["id"] for c in p["characters"]] == ["C2"] and p["characters"][0]["don"] == 0
    assert (p["don_active"], p["don_rested"]) == (0, 1)


def test_don_attached_after_a_character_left_goes_to_the_card_now_at_that_index():
    log = _leaders(Log())
    log.move(1, "C1", 1, 0, 2, 0, inst=10).move(1, "C2", 1, 0, 2, 1, inst=11)
    log.move(1, "C1", 2, 0, 6, 0, inst=10)
    log.move(1, "Don", 4, 0, 5, 0, inst=50).move(1, "Don", 5, 0, 9, 0, inst=50)
    assert log.board().state()["players"][0]["characters"][0]["don"] == 1


def test_a_count_check_that_disagrees_is_recorded_as_a_problem():
    log = _leaders(Log()).chk(1, deck=1, leader=1)
    log.move(1, "C1", 0, 0, 1, 0, inst=10).chk(1, hand=2)
    assert log.board().problems == ["seq 3: seat 1 zone 1 has 1, the sim says 2"]


def test_a_card_first_seen_without_an_id_gets_it_when_a_later_line_names_it():
    log = _leaders(Log())
    log.move(2, "", 0, 0, 1, 0, inst=20, vp=0)
    log.move(2, "C2", 1, 0, 2, 0, inst=20)
    assert ids(log.board().state()["players"][1]["characters"]) == ["C2"]


def test_cards_off_the_field_show_printed_power_and_cost():
    log = _leaders(Log())
    log.move(1, "C1", 1, 0, 2, 0, inst=10, pd=2000, cd=1).move(1, "C1", 2, 0, 6, 0, inst=10)
    [c] = log.board().state()["players"][0]["trash"]
    assert (c["power"], c["cost"]) == (3000, 2)


def test_seat_two_cards_get_negative_uids():
    log = _leaders(Log())
    assert log.board().state()["players"][1]["leader"]["uid"] == -2


def test_unseen_deck_cards_hold_their_place_until_a_line_names_them():
    log = _leaders(Log()).chk(1, deck=3)  # three cards in the deck, none named yet
    log.move(1, "C2", 0, 1, 1, 0, inst=10)  # the middle one is drawn
    deck = log.board().state()["players"][0]["deck"]
    assert len(deck) == 2 and ids(deck) == ["", ""]
    assert ids(log.board().state()["players"][0]["hand"]) == ["C2"]


def test_a_deck_card_named_in_place_takes_the_place_of_its_unseen_card():
    log = _leaders(Log()).chk(1, deck=3)
    log.move(1, "C2", 0, 2, 0, 2, inst=10)  # the top card is revealed where it lies
    deck = log.board().state()["players"][0]["deck"]
    assert ids(deck) == ["", "", "C2"]


def test_it_is_turn_zero_with_seat_one_shown_until_the_first_don_is_drawn():
    s = _leaders(Log()).sem(2, "Log.Mulligan").board().state()
    assert (s["turn"], s["turn_player"]) == (0, 0)


def test_whoever_draws_the_first_don_goes_first_and_turns_count_rounds():
    log = _leaders(Log()).sem(2, "Log.DrawDon")
    seen = [(log.board().state()["turn"], log.board().state()["turn_player"])]
    for owner in (2, 1, 2):
        log.sem(owner, "Log.EndTurn")
        seen.append((log.board().state()["turn"], log.board().state()["turn_player"]))
    assert seen == [(1, 1), (1, 0), (2, 1), (2, 0)]


def test_a_character_is_sick_from_entering_the_field_until_its_owner_s_next_turn():
    log = _leaders(Log()).sem(1, "Log.DrawDon").move(1, "C1", 1, 0, 2, 0, inst=10)
    sick = lambda: log.board().state()["players"][0]["characters"][0]["sick"]
    assert sick()
    log.sem(1, "Log.EndTurn")
    assert sick()  # still sick on the other player's turn
    log.sem(2, "Log.EndTurn")
    assert not sick()


def _named(card_id, name="X"):
    return f'{name} [<mark><link="{card_id}">{card_id}</link></mark>]'


def test_a_silence_marks_the_named_card_on_the_other_player_s_field():
    log = _leaders(Log()).sem(1, "Log.DrawDon")
    log.move(1, "C2", 1, 0, 2, 0, inst=10).move(2, "C2", 1, 0, 2, 0, inst=20)
    log.sem(1, "Log.SilenceCard", _named("C1"), _named("C2"))
    s = log.board().state()
    assert s["players"][1]["characters"][0]["silenced"] and not s["players"][0]["characters"][0]["silenced"]


def test_restore_silence_or_leaving_the_field_ends_a_silence():
    log = _leaders(Log()).sem(1, "Log.DrawDon")
    log.move(2, "C2", 1, 0, 2, 0, inst=20).move(2, "C1", 1, 0, 2, 1, inst=21)
    log.sem(1, "Log.SilenceCard", _named("C1"), _named("C2")).sem(1, "Log.SilenceCard", _named("C1"), _named("C1"))
    log.sem(1, "Log.RestoreSilence", _named("C2"))
    log.move(2, "C1", 2, 1, 6, 0, inst=21).move(2, "C1", 6, 0, 2, 1, inst=21)  # K.O.'d, then played again
    assert [c["silenced"] for c in log.board().state()["players"][1]["characters"]] == [False, False]


def test_rocks_xebec_in_hand_counters_2000_only_while_no_character_of_yours_has_a_counter():
    defs = dict(DEFS, **{"OP17-118": {"cardPower": 10000, "cardCost": 9, "cardCounter": 0, "cardType": 1}})
    log = _leaders(Log()).move(1, "OP17-118", 0, 0, 1, 0, inst=10)
    counter = lambda: next(c["counter"] for c in _fed(log, defs).state()["players"][0]["hand"])
    assert counter() == 0  # no Characters at all: the sim gives no counter
    log.move(1, "C2", 1, 0, 2, 0, inst=11)
    assert counter() == 2000  # C2 has no counter
    log.move(1, "C1", 0, 0, 2, 1, inst=12)  # C1 has a 1000 counter
    assert counter() == 0


def _fed(log, defs):
    lb = LogBoard(defs)
    for line in log.lines:
        lb.feed(line)
    return lb


def test_a_shuffle_line_before_the_deck_s_first_count_is_not_a_problem():
    log = _leaders(Log()).chk(2, deck=0)  # seat 2's deck is loaded after its leader line
    log.move(2, "C1", 0, 29, 0, 0, inst=20).chk(2, deck=3)
    lb = log.board()
    assert lb.problems == []
    assert ids(lb.state()["players"][1]["deck"]) == ["C1", "", ""]


def test_a_smaller_don_deck_set_at_setup_is_not_a_problem():
    log = _leaders(Log()).chk(2, don_deck=10).chk(2, don_deck=6)  # a leader that plays with six DON
    lb = log.board()
    assert lb.problems == [] and lb.state()["players"][1]["don_deck"] == 6


def test_seat_two_s_leader_is_named_by_its_player_line():
    log = Log().move(1, "L1", 8, 0, 8, 0, inst=1)
    log.lines.append("RZ1|PLY|2||")
    log.move(2, "", 8, 0, 8, 0, inst=2)  # the leader's first line, before the sim knows it
    log.lines.append("RZ1|PLY|2|P2|L2")
    leader = log.board().state()["players"][1]["leader"]
    assert (leader["id"], leader["power"]) == ("L2", 5000)


def test_a_granted_or_gained_rush_ends_summoning_sickness():
    log = _leaders(Log()).sem(1, "Log.DrawDon")
    log.move(1, "C1", 1, 0, 2, 0, inst=10).move(1, "C2", 1, 0, 2, 1, inst=11)
    log.sem(1, "Log.GrantRush", _named("L1"), _named("C1")).sem(1, "Log.GainRush", _named("C2"))
    assert [c["sick"] for c in log.board().state()["players"][0]["characters"]] == [False, False]


def test_an_extra_turn_keeps_the_same_player_and_ends_their_characters_sickness():
    log = _leaders(Log()).sem(1, "Log.DrawDon").move(1, "C1", 1, 0, 2, 0, inst=10)
    log.sem(1, "Log.AnotherTurn")
    s = log.board().state()
    assert (s["turn"], s["turn_player"]) == (1, 0)
    assert not s["players"][0]["characters"][0]["sick"]
