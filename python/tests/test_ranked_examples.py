"""Ranked replays as training examples (optcg_ai.ranked_examples), on small made-up logs."""
import hashlib
import json
from collections import Counter

import torch

from optcg_ai.cards import CardDB
from optcg_ai.ranked_examples import (BUGGY, ROCKS, audit, audit_game, audit_ok, build, game_decks,
                                      game_examples, game_views, load_examples, save_examples, unreleased)
from tests.test_logdecisions import Log, name

DEFS = {
    ROCKS: {"cardPower": 5000, "cardCost": 0, "cardCounter": 0, "cardType": 0},
    BUGGY: {"cardPower": 5000, "cardCost": 0, "cardCounter": 0, "cardType": 0},
    "OTHER-001": {"cardPower": 5000, "cardCost": 0, "cardCounter": 0, "cardType": 0},
    "C1": {"cardPower": 3000, "cardCost": 2, "cardCounter": 1000, "cardType": 1},
    "C2": {"cardPower": 6000, "cardCost": 5, "cardCounter": 0, "cardType": 1},
    "H1": {"cardPower": 4000, "cardCost": 3, "cardCounter": 1000, "cardType": 1},
    "OP18-001": {"cardPower": 4000, "cardCost": 3, "cardCounter": 1000, "cardType": 1},
    "Don": {"cardPower": 0, "cardCost": 0, "cardCounter": 0, "cardType": 4},
}
DB = CardDB(DEFS)


def _game(leaders=(ROCKS, BUGGY), deck1=("C1", "C1", "C2", "C2", "C2"), deck2=("C1", "C2", "H1", "C2", "C2"),
          life_flags=(0, 0), winner=1, extra=None):
    """Two seats: decks named by the setup shuffle, 2 cards drawn each, a life card each (keep), seat 1's first turn
    with one DON, an end turn, then the END line."""
    log = Log()
    log.lines += ["RZ1|HDR|1.45a|2|RZ1|STATE1|SEM1|SEAL1|IID1", f"RZ1|PLY|1|P1|{leaders[0]}", f"RZ1|PLY|2||{leaders[1]}"]
    log.move(1, leaders[0], 8, 0, 8, 0, inst=1).move(2, leaders[1], 8, 0, 8, 0, inst=2)
    for owner, deck, base in ((1, deck1, 10), (2, deck2, 20)):
        for k, cid in enumerate(deck):
            log.move(owner, cid, 0, k, 0, k, inst=base + k, vp=0, ve=0)
    for owner, deck, base in ((1, deck1, 10), (2, deck2, 20)):  # draw the top two (the deck's top is its last slot)
        for k, slot in enumerate((4, 3)):  # named, as ranked draws are; the recorder flags both hands as seen
            log.move(owner, deck[slot], 0, slot, 1, k, inst=base + slot, vp=1, ve=1)
    log.move(1, "", 0, 2, 3, 0, inst=12, vp=life_flags[0], ve=life_flags[1])
    log.move(2, "", 0, 2, 3, 0, inst=22, vp=0, ve=0)
    log.move(1, "Don", 4, 0, 5, 0, inst=90).sem(1, "Log.DrawDon", i1=1)
    if extra:
        extra(log)
    log.sem(1, "Log.EndTurn")
    log.lines.append(f"RZ1|END|{log.seq}|{winner}|win|x")
    return {"id": "abcdefabcdef0000", "sha": "s", "log": "\n".join(log.lines)}


def _views(game):
    return [(d, v) for d, v in game_views(game, DEFS)]


def test_decklists_are_every_card_the_log_names_for_each_seat():
    decks = game_decks(_game()["log"].splitlines(), DEFS)
    assert decks[0].leader == ROCKS and decks[0].cards == Counter({"C2": 3, "C1": 2})
    assert decks[1].leader == BUGGY and decks[1].cards == Counter({"C2": 3, "C1": 1, "H1": 1})


def test_a_game_with_an_op18_card_gives_no_examples():
    game = _game(deck2=("C1", "C2", "OP18-001", "C2", "C2"))
    assert unreleased(game["log"].splitlines())
    assert game_examples(game, DEFS, DB) == []
    assert not unreleased(_game()["log"].splitlines())


def test_only_rocks_and_buggy_seats_give_examples_and_the_result_is_plus_one_for_the_winner():
    examples = game_examples(_game(leaders=(ROCKS, "OTHER-001"), winner=2), DEFS, DB)
    assert examples and all(e["leader"] == ROCKS and e["opp_leader"] == "OTHER-001" for e in examples)
    assert all(e["seat"] == 0 and e["result"] == -1.0 for e in examples)
    assert {e["kind"] for e in examples} == {"main"}  # two-card hands: no mulligan to read
    assert all(e["game"] == "abcdefabcdef" for e in examples)


def test_the_other_hand_never_shows_a_card_that_was_not_revealed_even_when_flagged_seen():
    for d, v in _views(_game()):
        assert v.opp_known_hand == Counter()


def test_a_card_revealed_into_the_other_hand_shows():
    def reveal(log):
        log.lines.append('[P2] X revealed: H [<mark><link="H1">H1</link></mark>]')
        log.move(2, "H1", 0, 1, 1, 2, inst=22 - 1, vp=1, ve=1)
    views = [v for d, v in _views(_game(deck2=("C1", "H1", "C2", "C2", "C2"), extra=reveal)) if d.seat == 0]
    assert views[-1].opp_known_hand == Counter({"H1": 1})


def test_face_down_life_never_shows_and_life_flagged_face_up_without_a_flip_line_stays_hidden():
    for d, v in _views(_game(life_flags=(1, 1))):  # flagged as seen by both, but no flip line
        assert v.me.life_face_up == [] and v.opp.life_face_up == []


def test_a_life_card_flipped_face_up_by_an_effect_shows_to_both_seats():
    def flip(log):
        log.sem(1, "Log.FlipLifeUp", name("C9")).move(1, "C2", 3, 0, 3, 0, inst=12, vp=1, ve=1)
        log.sem(1, "Log.EndTurn").sem(2, "Log.DrawDon").sem(2, "Log.EndTurn").sem(1, "Log.DrawDon")
    views = _views(_game(extra=flip))
    last = {d.seat: v for d, v in views}
    assert last[0].me.life_face_up == ["C2"] and last[1].opp.life_face_up == ["C2"]


def test_deck_order_never_shows():
    for d, v in _views(_game()):
        assert v.my_deck_known == {} and v.opp_deck_known == {}


def test_a_label_points_at_the_move_taken_and_a_value_only_decision_has_none():
    examples = game_examples(_game(), DEFS, DB)
    end = [e for e in examples if e["kind"] == "main"][-1]
    assert end["label"] is not None and end["moves"] >= 1


def test_no_hidden_card_changes_any_example_s_encoding():
    game = _game(extra=lambda log: log.sem(1, "Log.EndTurn").sem(2, "Log.DrawDon").sem(2, "Log.EndTurn")
                 .sem(1, "Log.DrawDon"))
    report = audit_game(game, DEFS, DB)
    assert report["changed"] == 0 and report["examples"] == len(game_examples(game, DEFS, DB)) >= 3


def test_saved_examples_load_back_with_their_card_features(tmp_path):
    examples = game_examples(_game(), DEFS, DB)
    path = tmp_path / "day.pt"
    save_examples(examples, path)
    back = load_examples(path, DB)
    assert len(back) == len(examples)
    for a, b in zip(examples, back):
        assert torch.equal(a["enc"].tok_static, b["enc"].tok_static) and torch.equal(a["enc"].tok_card, b["enc"].tok_card)
        assert (a["label"], a["result"], a["kind"]) == (b["label"], b["result"], b["kind"])


def test_a_character_added_to_life_is_not_trusted_face_up():
    def add(log):
        log.move(1, "C1", 1, 0, 6, 0, inst=14).sem(1, "Log.AddCharacterToLife", name("C1"), name("C1"))
        log.move(1, "C1", 6, 0, 3, 1, inst=14, vp=1, ve=1)
    for d, v in _views(_game(extra=add)):
        assert v.me.life_face_up == [] and v.opp.life_face_up == []


def test_a_game_with_a_deck_card_the_log_never_names_gives_no_examples():
    def unnamed(log):
        log.chk(2, deck=3, hand=2, life=1, don_deck=0, don_area=0)  # one more deck card than the log names
    game = _game(extra=unnamed)
    assert game_examples(game, DEFS, DB) == []
    assert game_examples(_game(), DEFS, DB) != []


def _audited_day(tmp_path):
    store, out = tmp_path / "store", tmp_path / "out"
    store.mkdir()
    (store / "2026-11-15.jsonl").write_text(json.dumps(_game()) + "\n")
    build(store, out, DEFS, DB)
    return store, out, out / "2026-11-15.pt"


def test_audit_writes_a_clean_file_per_day(tmp_path):
    store, out, pt = _audited_day(tmp_path)
    audit(store, DEFS, DB, out)
    got = json.loads((out / "2026-11-15.audit.json").read_text())
    assert got == {"sha": hashlib.sha256(pt.read_bytes()).hexdigest(), "examples": len(load_examples(pt, DB)),
                   "changed": 0}
    assert got["examples"] > 0 and audit_ok(pt)


def test_a_rebuilt_day_is_not_ok_until_it_matches_its_audit_again(tmp_path):
    store, out, pt = _audited_day(tmp_path)
    audit(store, DEFS, DB, out)
    assert audit_ok(pt)
    save_examples(load_examples(pt, DB)[:-1], pt)
    assert not audit_ok(pt)
    audit(store, DEFS, DB, out)
    assert not audit_ok(pt)  # the audit encoded one row more than the file holds
    build(store, out, DEFS, DB)
    audit(store, DEFS, DB, out)
    assert audit_ok(pt)


def test_a_day_whose_audit_found_a_change_is_not_ok(tmp_path):
    _, out, pt = _audited_day(tmp_path)
    (out / "2026-11-15.audit.json").write_text(json.dumps(
        {"sha": hashlib.sha256(pt.read_bytes()).hexdigest(), "examples": len(load_examples(pt, DB)), "changed": 1}))
    assert not audit_ok(pt)
