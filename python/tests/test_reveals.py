from collections import Counter
from pathlib import Path

from optcg_ai.reveals import RevealTracker

FIXTURES = Path(__file__).resolve().parent / "fixtures" / "rz1"


def move(owner, card, oz, dz, vp=0, ve=0, seq=1):
    return f"RZ1|{seq}|{owner}|{card}|{oz}|0|{dz}|0|{vp}|{ve}|0|0|0"


def test_public_zone_to_hand_is_known():
    t = RevealTracker()
    t.feed([move(2, "OP16-056", oz=2, dz=1), move(2, "ST25-003", oz=6, dz=1)])
    assert t.known_in_hand(1) == Counter({"OP16-056": 1, "ST25-003": 1})
    assert t.known_in_hand(0) == Counter()


def test_hidden_draw_is_not_known():
    t = RevealTracker()
    t.feed([move(1, "OP17-045", oz=0, dz=1, vp=1, ve=0)])
    assert t.known_in_hand(0) == Counter()


def test_draw_visible_to_other_seat_is_known_when_flags_trusted():
    # Real multiplayer logs: the visibility flags are accurate.
    t = RevealTracker(trust_visibility_flags=True)
    t.feed([move(1, "OP17-045", oz=0, dz=1, vp=1, ve=1), move(2, "OP09-056", oz=3, dz=1, vp=1, ve=1)])
    assert t.known_in_hand(0) == Counter({"OP17-045": 1})
    assert t.known_in_hand(1) == Counter({"OP09-056": 1})


def test_visibility_flags_ignored_by_default():
    # Solo mode (training) shows both hands face up, so every draw is flagged visible to both seats.
    t = RevealTracker()
    t.feed([move(1, "OP17-045", oz=0, dz=1, vp=1, ve=1), move(2, "OP09-056", oz=3, dz=1, vp=1, ve=1)])
    assert t.known_in_hand(0) == Counter() and t.known_in_hand(1) == Counter()


def test_reveal_text_marks_next_hand_move_known():
    t = RevealTracker()
    t.feed([
        'Mr. 3 (Galdino) [<mark><link="OP09-056">OP09-056</link></mark>]: <b>Reveal and Draw Crocodile & Mihawk '
        '[<mark><link="ST25-003">ST25-003</link></mark>]</b>',
        move(2, "ST25-003", oz=0, dz=1, vp=0, ve=1),
    ])
    assert t.known_in_hand(1) == Counter({"ST25-003": 1})
    t.feed([move(2, "ST25-003", oz=0, dz=1, vp=0, ve=0)])
    assert t.known_in_hand(1) == Counter({"ST25-003": 1}), "reveal applies only to the next move"


def test_reveal_text_uses_the_revealed_card_not_the_source():
    t = RevealTracker()
    t.feed(['Mr. 3 (Galdino) [<mark><link="OP09-056">OP09-056</link></mark>]: <b>Reveal and Draw Crocodile & Mihawk '
            '[<mark><link="ST25-003">ST25-003</link></mark>]</b>',
            move(1, "OP09-056", oz=0, dz=1)])
    assert t.known_in_hand(0) == Counter()


ROCKS_REVEAL = ('[You] Rocks D. Xebec [<mark><link="OP17-039">OP17-039</link></mark>] revealed: Kyo '
                '[<mark><link="OP17-045">OP17-045</link></mark>]')
BUGGY_REVEAL = ('[Opponent] Cross Guild [<mark><link="OP09-057">OP09-057</link></mark>]: <b>Reveal and Draw Mr. 3 '
                '(Galdino) [<mark><link="OP09-056">OP09-056</link></mark>]</b>')


def test_lowercase_revealed_line_marks_next_draw_known():
    # Rocks D. Xebec's leader logs "revealed: X", then draws X.
    t = RevealTracker()
    t.feed([ROCKS_REVEAL, move(1, "OP17-045", oz=0, dz=1)])
    assert t.known_in_hand(0) == Counter({"OP17-045": 1})


def test_reveal_text_after_the_draw_marks_it_known():
    # Cross Guild's search logs the draw first, then "Reveal and Draw X".
    t = RevealTracker()
    t.feed([move(2, "OP09-056", oz=0, dz=1, seq=446), BUGGY_REVEAL])
    assert t.known_in_hand(1) == Counter({"OP09-056": 1})


def test_reveal_does_not_attach_to_a_later_unrelated_draw():
    t = RevealTracker()
    t.feed([ROCKS_REVEAL])
    t.feed([move(1, "OP17-049", oz=0, dz=1, seq=s) for s in range(2, 6)])  # the revealed card never comes
    t.feed([move(1, "OP17-045", oz=0, dz=1, seq=9)])  # a later secret draw of the same card
    assert t.known_in_hand(0) == Counter()


def test_reveal_after_draw_ignores_older_draws():
    t = RevealTracker()
    t.feed([move(2, "OP09-056", oz=0, dz=1, seq=1)])
    t.feed([move(2, "OP09-048", oz=0, dz=1, seq=s) for s in range(2, 6)])
    t.feed([BUGGY_REVEAL])
    assert t.known_in_hand(1) == Counter(), "an old secret draw is not the revealed card"


def test_leaving_hand_forgets_one_copy_with_floor_zero():
    t = RevealTracker()
    t.feed([move(2, "OP16-056", oz=2, dz=1), move(2, "OP16-056", oz=1, dz=6), move(2, "OP16-056", oz=1, dz=6)])
    assert t.known_in_hand(1) == Counter()


def test_non_move_lines_are_ignored():
    t = RevealTracker()
    t.feed(["RZ1|HDR|1.44a|2|RZ1", "RZ1|PLY|1|You|OP17-039", "RZ1|CHK|4|2|50|0|0|0|10|0|0|0|1|0", "plain text"])
    assert t.known_in_hand(0) == Counter() and t.known_in_hand(1) == Counter()


def test_real_log_snippet_has_no_negative_counts():
    for path in sorted(FIXTURES.glob("*.txt")):
        t = RevealTracker()
        for line in path.read_text().splitlines():
            t.feed([line])
            for seat in (0, 1):
                assert all(v > 0 for v in t.known_in_hand(seat).values()), path.name


# --- redacted(viewer): only what that seat can know (the look-ahead deals its guessed games from it) -------------
import json  # noqa: E402

from optcg_ai.cards import load_deck  # noqa: E402
from optcg_ai.infofilter import build_view  # noqa: E402
from tests.conftest import REPO  # noqa: E402
from tests.test_decks_known import move as deck_move, sem  # noqa: E402

DECISIONS = sorted((Path(__file__).resolve().parent / "fixtures" / "decisions").glob("*.json"))
ROCKS, ZACH = 0, 1  # in the fixtures with rocks in seat 0


def _rocks_vs_buggy():
    fx = next(f for f in (json.loads(p.read_text()) for p in DECISIONS) if f["decks"] == {"0": "rocks", "1": "buggy_user"})
    return fx, {0: load_deck(REPO / "decks" / "rocks.txt"), 1: load_deck(REPO / "decks" / "buggy_user.txt")}


def _live(fx):
    t = RevealTracker()
    t.feed(fx["log_so_far"])
    t.sync(fx["state"])
    return t


def _put_back(owner_seat, cards, deck_size):
    """The owner looks at the top cards and puts them on the bottom, in this order."""
    return [sem(owner_seat + 1, "Log.TopDeckToBottom")] + [deck_move(owner_seat + 1, c, 0, deck_size - 1, 0, 0)
                                                            for c in cards]


def test_his_put_backs_are_redacted_away_for_rocks():
    fx, decks = _rocks_vs_buggy()
    state = fx["state"]
    n = len(state["players"][ZACH]["deck"])
    pool = sorted(build_view(state, ZACH, _live(fx), decks).my_pool)  # cards he could really have put back
    trackers = []
    for cards in (pool[:2], pool[2:4]):  # two real games that differ only in which cards he put back
        t = _live(fx)
        t.feed(_put_back(ZACH, cards, n))
        trackers.append(t)
    assert trackers[0].decks.known(ZACH, ZACH) != trackers[1].decks.known(ZACH, ZACH)
    assert (build_view(state, ZACH, trackers[0], decks).my_deck_known
            != build_view(state, ZACH, trackers[1], decks).my_deck_known)
    red = [t.redacted(ROCKS) for t in trackers]
    for owner in (0, 1):
        for viewer in (0, 1):
            assert red[0].decks.known(owner, viewer) == red[1].decks.known(owner, viewer)
    for seat in (0, 1):
        assert build_view(state, seat, red[0], decks) == build_view(state, seat, red[1], decks)
    assert trackers[0].decks.known(ZACH, ZACH)  # the live tracker itself is left as it was


def test_rocks_keeps_its_own_put_backs_and_what_both_seats_saw():
    fx, decks = _rocks_vs_buggy()
    state = fx["state"]
    t = _live(fx)
    t.feed(_put_back(ROCKS, ["OP17-045", "OP17-049"], len(state["players"][ROCKS]["deck"])))
    t.feed([deck_move(ZACH + 1, "MOHJI", 2, 0, 0, 0)])  # his Character to the bottom of his deck, face up
    red = t.redacted(ROCKS)
    assert red.decks.known(ROCKS, ROCKS) == t.decks.known(ROCKS, ROCKS) != []
    assert red.decks.known(ZACH, ROCKS) == t.decks.known(ZACH, ROCKS) == [("MOHJI", len(state["players"][ZACH]["deck"]))]
    assert red.decks.known(ZACH, ZACH) == [("MOHJI", len(state["players"][ZACH]["deck"]))]


def test_a_reveal_is_never_tied_to_a_draw_rocks_did_not_see():
    seen = []
    for drawn in ("OP09-056", "OP09-048"):  # two real games: his hidden draw was the revealed card, or not
        t = RevealTracker()
        t.feed([move(2, drawn, oz=0, dz=1, seq=446)])
        red = t.redacted(ROCKS)
        red.feed([BUGGY_REVEAL])  # a guessed game reveals OP09-056 right after
        seen.append(red.known_in_hand(ZACH))
    assert seen[0] == seen[1] == Counter()


def test_rocks_own_unseen_draws_still_match_a_reveal():
    t = RevealTracker()
    t.feed([move(1, "OP17-045", oz=0, dz=1)])
    red = t.redacted(ROCKS)
    red.feed([ROCKS_REVEAL])
    assert red.known_in_hand(ROCKS) == Counter({"OP17-045": 1})


# --- a face-down leave must not depend on the card that left (ruling R30) ----------------------------------------
import pytest  # noqa: E402

A, B, C = "EB05-021", "ST25-001", "OP17-045"


def _known_a2_b1_plus_unknown_c(**kw):
    t = RevealTracker(**kw)
    t.feed([move(2, A, oz=2, dz=1), move(2, A, oz=6, dz=1), move(2, B, oz=6, dz=1), move(2, C, oz=0, dz=1)])
    return t


@pytest.mark.parametrize("dz", [0, 3])
def test_a_face_down_leave_forgets_one_copy_of_every_known_card(dz):
    t = _known_a2_b1_plus_unknown_c()
    assert t.known_in_hand(1) == Counter({A: 2, B: 1})
    t.feed([move(2, C, oz=1, dz=dz)])
    assert t.known_in_hand(1) == Counter({A: 1})


def test_a_face_down_leave_does_not_depend_on_which_card_left():
    results, redacted = [], []
    for left in (A, B, C):
        t = _known_a2_b1_plus_unknown_c()
        t.feed([move(2, left, oz=1, dz=0)])
        results.append(t.known_in_hand(1))
        redacted.append(t.redacted(0).known_in_hand(1))
    assert results[0] == results[1] == results[2]
    assert redacted[0] == redacted[1] == redacted[2]


def test_a_public_leave_still_forgets_only_that_card():
    t = RevealTracker()
    t.feed([move(2, A, oz=2, dz=1), move(2, B, oz=6, dz=1), move(2, A, oz=1, dz=2)])
    assert t.known_in_hand(1) == Counter({B: 1})


def test_a_trusted_seen_leave_forgets_only_that_card():
    def run(vp, ve):
        t = RevealTracker(trust_visibility_flags=True)
        t.feed([move(2, A, oz=2, dz=1), move(2, B, oz=6, dz=1), move(2, A, oz=1, dz=0, vp=vp, ve=ve)])
        return t.known_in_hand(1)
    assert run(vp=1, ve=0) == Counter({B: 1})
    assert run(vp=0, ve=1) == Counter()


def test_known_hand_stays_inside_the_real_hand_on_saved_decisions():
    paths = sorted((Path(__file__).resolve().parent / "fixtures" / "decisions").glob("*.json"))
    assert paths
    for path in paths:
        d = json.loads(path.read_text())
        t = RevealTracker()
        t.feed(d["log_so_far"])
        for seat in (0, 1):
            real = Counter(c["id"] for c in d["state"]["players"][seat]["hand"])
            assert not (t.known_in_hand(seat) - real), (path.name, seat)
