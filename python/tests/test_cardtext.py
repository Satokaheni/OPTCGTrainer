"""Card text as words the network reads: timing tags, exact numbers, and types and names shared with the cards."""
from pathlib import Path

import pytest

from optcg_ai.cards import CardDB
from optcg_ai.cardtext import (
    SEG_EFFECT, SEG_NAME, SEG_TYPES, CardText, TextTable, Vocab, load_card_text, tokenize,
)

REPO = Path(__file__).resolve().parents[2]
DB = CardDB.from_dump(REPO / "data" / "cards_dump.jsonl")
TEXTS = load_card_text(REPO / "data" / "card_text.jsonl")
NAMES = {t.name for t in TEXTS.values()}
VOCAB = Vocab.build(TEXTS)
MISSING_ID = "OP18-001"  # in the sim's database, not on the official list (Task 1's fetch output)

ALV = CardText("EB05-021", "Alvida", ["Cross Guild"], "[On Play] Draw 2 cards and play up to 1 {Cross Guild} type Character card with a cost of 8 or less from your hand. Then, you cannot play Character cards during this turn.[When Attacking] Negate the effect of up to 1 of your opponent's Characters during this turn.", "")


def test_timing_tags_are_single_words():
    words = [w for w, _, _ in tokenize(ALV, NAMES)]
    assert "[on play]" in words and "[when attacking]" in words


def test_numbers_keep_exact_values():
    toks = tokenize(ALV, NAMES)
    assert ("<num>", pytest.approx(0.8), SEG_EFFECT) in toks   # "cost of 8 or less"
    assert ("<num>", pytest.approx(0.2), SEG_EFFECT) in toks   # "Draw 2"
    newgate = TEXTS["OP17-040"]
    assert ("<num>", pytest.approx(0.3), SEG_EFFECT) in tokenize(newgate, NAMES)  # "+3000"


def test_types_in_text_match_card_types():
    alv = {w for w, _, s in tokenize(ALV, NAMES) if s == SEG_EFFECT}
    croc = {w for w, _, s in tokenize(TEXTS["ST25-003"], NAMES) if s == SEG_TYPES}
    assert "type:cross guild" in alv and "type:cross guild" in croc


def test_card_names_in_text_match_card_names():
    alvida_st = {w for w, _, s in tokenize(TEXTS["ST25-001"], NAMES) if s == SEG_EFFECT}  # "your Leader is [Buggy]"
    buggy = {w for w, _, s in tokenize(TEXTS["OP09-042"], NAMES) if s == SEG_NAME}
    assert "name:buggy" in alvida_st and "name:buggy" in buggy


def test_missing_and_reprint_and_vanilla_cards():
    table = TextTable.build(DB, TEXTS, VOCAB)
    assert DB.index(MISSING_ID) > 0 and MISSING_ID not in TEXTS
    assert (table.words[0] == 0).all()                       # unknown card: no text
    assert (table.words[DB.index(MISSING_ID)] == 0).all()     # a sim card the site lacks
    vanilla = next(t for t in TEXTS.values() if t.effect == "" and DB.index(t.id) > 0)
    assert VOCAB.id("<no effect>") in table.words[DB.index(vanilla.id)].tolist()
    # a reprint-style id (none in today's sim database, but the site uses them) reads its base card's text
    db2 = CardDB({"EB05-021": {}, "EB05-021_p1": {}})
    t2 = TextTable.build(db2, TEXTS, VOCAB)
    assert (t2.words[db2.index("EB05-021_p1")] == t2.words[db2.index("EB05-021")]).all()
    n = t2.words.shape[1]  # db2's table is only as wide as its longest card
    assert (t2.words[db2.index("EB05-021")] == table.words[DB.index("EB05-021")][:n]).all()
    assert (table.words[DB.index("EB05-021")][n:] == 0).all()
