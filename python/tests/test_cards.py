from optcg_ai.cards import COLORS, F_CARD, KEYWORDS, TYPES, CardDB, load_deck
from tests.conftest import REPO

DUMP = REPO / "data" / "cards_dump.jsonl"


def db() -> CardDB:
    return CardDB.from_dump(DUMP)


def test_dump_has_full_card_pool():
    assert db().size >= 2900


def test_unknown_card_maps_to_zero():
    assert db().index("NOPE-999") == 0
    assert db().index("OP13-001") > 0


def test_feature_width():
    assert db().features("OP13-001").shape == (F_CARD,)
    assert F_CARD == len(TYPES) + len(COLORS) + 3 + len(KEYWORDS) == 23


def test_rosinante_law_is_a_blocker():
    f = db().features("EB04-038")
    assert f[len(TYPES) + len(COLORS) + 3 + KEYWORDS.index("Blocker")] == 1.0


def test_luffy_leader_is_red_green_leader():
    f = db().features("OP13-001")
    assert f[TYPES.index("Leader")] == 1.0
    colors = f[len(TYPES):len(TYPES) + len(COLORS)]
    assert [COLORS[i] for i, v in enumerate(colors) if v] == ["Red", "Green"]


def test_load_deck_counts_fifty():
    deck = load_deck(REPO / "decks" / "rocks.txt")
    assert deck.leader == "OP17-039"
    assert deck.cards.total() == 50
