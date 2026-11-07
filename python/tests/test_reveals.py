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
