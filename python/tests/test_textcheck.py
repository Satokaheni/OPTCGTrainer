"""The official text against the sim's own effect data: timing tags, draws, cost limits and power changes."""
import copy
import json
from pathlib import Path

from optcg_ai.cardtext import load_card_text
from optcg_ai.textcheck import check_decks, cross_check

REPO = Path(__file__).resolve().parents[2]
TEXTS = load_card_text(REPO / "data" / "card_text.jsonl")
DEFS = {}
for _line in (REPO / "data" / "cards_dump.jsonl").read_text().splitlines():
    _cid, _, _payload = _line.partition("\t")
    if _payload:
        DEFS[_cid] = json.loads(_payload)["cardDefinition"]


def test_alvida_matches_the_sim():
    assert cross_check(TEXTS["EB05-021"], DEFS["EB05-021"]) == []


def test_a_draw_mismatch_is_reported():
    d = copy.deepcopy(DEFS["EB05-021"])
    d["actionV3s"][0]["steps"][0]["effect"]["DrawCards"] = 3
    assert cross_check(TEXTS["EB05-021"], d) == ["draw: text says 2, sim says 3"]


def test_a_missing_timing_tag_is_reported():
    d = copy.deepcopy(DEFS["EB05-021"])
    d["actionV3s"][1]["proc"]["OnAttack"] = False
    assert "[when attacking]: in the text, not in the sim" in cross_check(TEXTS["EB05-021"], d)


def test_newgates_power_and_once_per_turn_match():
    assert cross_check(TEXTS["OP17-040"], DEFS["OP17-040"]) == []


def test_check_decks_covers_every_distinct_card():
    out = check_decks([REPO / "decks" / "buggy_user.txt", REPO / "decks" / "rocks.txt"])
    assert len(out) == 30 and out["EB05-021"] == []
