import copy
import json
import random
from collections import Counter
from pathlib import Path

import pytest
import torch

from optcg_ai.cards import CardDB, load_deck
from optcg_ai.encode import ACTION_KINDS, ZONES, collate, encode, encode_with_index
import numpy as np
from optcg_ai.infofilter import build_view
from optcg_ai.reveals import RevealTracker
from tests.conftest import REPO

FIXTURES = sorted((Path(__file__).resolve().parent / "fixtures" / "decisions").glob("*.json"))
DB = CardDB.from_dump(REPO / "data" / "cards_dump.jsonl")


def load(path):
    return json.loads(path.read_text())


def encode_fixture(fx, state=None):
    state = state or fx["state"]
    tracker = RevealTracker()
    tracker.feed(fx["log_so_far"])
    decks = {int(s): load_deck(REPO / "decks" / f"{name}.txt") for s, name in fx["decks"].items()}
    seat = state["actor"]
    return encode(build_view(state, seat, tracker, decks), fx["actions"], DB), tracker, decks


def scramble_hidden(fx, tracker, decks, seed):
    """Change everything the actor must not know: unknown opponent hand ids, both decks' order and contents,
    and every face-down life card. Visible cards and counts stay the same."""
    rng = random.Random(seed)
    state = copy.deepcopy(fx["state"])
    actor = state["actor"]
    opp = state["players"][1 - actor]
    pool = list(decks[1 - actor].cards.elements())
    known = tracker.known_in_hand(1 - actor)
    for c in opp["hand"]:
        if known[c["id"]] > 0:
            known[c["id"]] -= 1
            continue
        c["id"] = rng.choice(pool)
    shown = {c["uid"] for c in state["shown"]}
    for seat, p in enumerate(state["players"]):
        hidden_deck = [c for c in p["deck"] if c["uid"] not in shown]
        ids = [c["id"] for c in hidden_deck]
        rng.shuffle(ids)
        for c, new_id in zip(hidden_deck, ids):
            c["id"] = new_id
        for c in p["life"]:
            if not c["face_up"]:
                c["id"] = rng.choice(list(decks[seat].cards.elements()))
    return state


def test_fixtures_have_unknown_opponent_cards():
    """Guards the invariance test: if every opponent hand card were 'known' there would be nothing to scramble."""
    unknown = 0
    for path in FIXTURES:
        fx = load(path)
        _, tracker, _ = encode_fixture(fx)
        opp_hand = [c["id"] for c in fx["state"]["players"][1 - fx["state"]["actor"]]["hand"]]
        unknown += len(opp_hand) - sum((tracker.known_in_hand(1 - fx["state"]["actor"]) & Counter(opp_hand)).values())
    assert unknown > 100


@pytest.mark.parametrize("path", FIXTURES, ids=lambda p: p.stem)
def test_hidden_info_invariance(path):
    fx = load(path)
    base, tracker, decks = encode_fixture(fx)
    for seed in range(3):
        other, _, _ = encode_fixture(fx, scramble_hidden(fx, tracker, decks, seed))
        for name in base.__dataclass_fields__:
            assert torch.equal(getattr(base, name), getattr(other, name)), name


@pytest.mark.parametrize("path", FIXTURES, ids=lambda p: p.stem)
def test_action_pointers_valid(path):
    enc, _, _ = encode_fixture(load(path))
    T = enc.tok_card.shape[0]
    assert enc.act_kind.shape[0] == len(load(path)["actions"])
    for ptr in (enc.act_src, enc.act_tgt):
        assert bool(((ptr == -1) | ((ptr >= 0) & (ptr < T))).all())
    assert int(enc.act_kind.max()) < len(ACTION_KINDS)
    assert int(enc.tok_zone.max()) < len(ZONES)


def test_card_actions_point_at_tokens():
    """Every action naming a visible card points at a token for it, so the network can see what it acts on."""
    for path in FIXTURES:
        fx = load(path)
        enc, _, _ = encode_fixture(fx)
        for i, a in enumerate(fx["actions"]):
            if "card" in a:
                assert int(enc.act_src[i]) >= 0, (path.stem, a)
            if "target" in a:
                assert int(enc.act_tgt[i]) >= 0, (path.stem, a)


def test_collate_pads():
    encs = [encode_fixture(load(p))[0] for p in FIXTURES[:3]]
    batch = collate(encs)
    a_max = max(e.act_kind.shape[0] for e in encs)
    t_max = max(e.tok_card.shape[0] for e in encs)
    assert batch.act_mask.shape == (3, a_max)
    assert batch.tok_mask.shape == (3, t_max)
    assert batch.act_mask.sum(1).tolist() == [e.act_kind.shape[0] for e in encs]


# Battle marks: columns 8-11 of each card token say whether it is attacking, being attacked, the source of the effect
# being resolved, or one of that effect's targets.
# Columns 0-7 of every fixture, frozen when the marks were added. Refrozen 2026-11-08 after the sim's re-recorded
# fixtures gained DON in the turn player's power (the bridge fix); nothing else in them changed. Refrozen again the same
# day when the bridge stopped re-offering an ability the AI had just cancelled: one random game put a DON on a
# different card (fixtures 045-046, game 1 turn 8); the other 63 were identical.
V1_FEAT = Path(__file__).resolve().parent / "fixtures" / "encode_v1_feat.npz"


def view_of(fx, state=None):
    state = state or fx["state"]
    tracker = RevealTracker()
    tracker.feed(fx["log_so_far"])
    decks = {int(s): load_deck(REPO / "decks" / f"{name}.txt") for s, name in fx["decks"].items()}
    return build_view(state, state["actor"], tracker, decks)


def fixture_where_a_character_is_attacked():
    for p in FIXTURES:
        fx = load(p)
        st = fx["state"]
        leaders = {pl["leader"]["uid"] for pl in st["players"] if pl["leader"]}
        if st["defender"] is not None and st["defender"] not in leaders:
            return fx
    raise AssertionError("no fixture with a character being attacked")


def test_attacker_and_defender_are_marked_on_their_cards():
    fx = fixture_where_a_character_is_attacked()
    view = view_of(fx)
    enc, tok = encode_with_index(view, fx["actions"], DB)
    feat = enc.tok_feat
    assert feat[tok[view.attacker.uid]][8] == 1 and feat[tok[view.defender.uid]][9] == 1
    assert feat[tok[view.me.leader.uid]][9] == 0 and feat[tok[view.opp.leader.uid]][9] == 0  # the Linlin case
    assert feat[:, 8].sum() == 1 and feat[:, 9].sum() == 1


def test_effect_source_and_targets_are_marked():
    fx = load(FIXTURES[0])
    st = copy.deepcopy(fx["state"])
    me = st["players"][st["actor"]]
    src, tgt = me["leader"]["uid"], st["players"][1 - st["actor"]]["leader"]["uid"]
    st["effect"] = {"card": src, "step": 0, "targets": [tgt]}
    view = view_of(fx, state=st)
    enc, tok = encode_with_index(view, fx["actions"], DB)
    assert enc.tok_feat[tok[src]][10] == 1 and enc.tok_feat[tok[tgt]][11] == 1
    assert enc.tok_feat[:, 10].sum() == 1 and enc.tok_feat[:, 11].sum() == 1


def test_first_eight_columns_unchanged():
    frozen = np.load(V1_FEAT)
    for p in FIXTURES:
        enc, _, _ = encode_fixture(load(p))
        assert np.array_equal(enc.tok_feat[:, :8].numpy(), frozen[p.stem]), p.stem


# --- version 3 columns: put-back order, and what each deck is known to hold ---------------------------------------

import base64  # noqa: E402

from optcg_ai.encode import F_TOK, F_TOK_V2  # noqa: E402


def _view_and_encoding(fx, state=None, extra_log=()):
    state = state or fx["state"]
    tracker = RevealTracker()
    tracker.feed(fx["log_so_far"])
    tracker.sync(state)
    tracker.feed(list(extra_log))
    decks = {int(s): load_deck(REPO / "decks" / f"{name}.txt") for s, name in fx["decks"].items()}
    view = build_view(state, state["actor"], tracker, decks)
    return view, encode(view, fx["actions"], DB)


def _put_back_line(seat, card, deck_count):
    """Its owner's put-back of one card from the top of its deck to the bottom."""
    sem = f"RZ1|SEM|90001|{seat + 1}|{base64.b64encode(b'Log.TopDeckToBottom').decode()}|"
    return [sem, f"RZ1|90002|{seat + 1}|{card}|0|{deck_count - 1}|0|0|0|0|0|0|0|1"]


def _deck_count(p):
    return p["deck"] if isinstance(p["deck"], int) else len(p["deck"])


def test_shown_cards_carry_their_place_in_the_put_back_and_its_direction():
    fx = next(f for f in map(load, FIXTURES) if len(f["state"]["shown"]) >= 2)
    state = copy.deepcopy(fx["state"])
    state["placed"], state["to_top"] = 1, True
    _, enc = _view_and_encoding(fx, state)
    shown = (enc.tok_zone == ZONES.index("SHOWN")).nonzero().flatten()
    assert enc.tok_feat.shape[1] == F_TOK == F_TOK_V2 + 5
    assert enc.tok_feat[shown[0], 12] == 0.25 and (enc.tok_feat[shown[1:], 12] == 0).all()
    assert (enc.tok_feat[shown, 13] == 1).all()
    assert (enc.tok_feat[enc.tok_zone != ZONES.index("SHOWN")][:, 12:14] == 0).all()


def test_a_card_it_put_on_the_bottom_marks_its_pool_card_with_how_many_and_how_near():
    fx = load(FIXTURES[0])
    seat = fx["state"]["actor"]
    view, _ = _view_and_encoding(fx)
    card = sorted(view.my_pool)[0]
    n = _deck_count(fx["state"]["players"][seat])
    view, enc = _view_and_encoding(fx, extra_log=_put_back_line(seat, card, n))
    assert view.my_deck_known == {card: [n - 1]}
    pool = [i for i in range(len(enc.tok_card)) if enc.tok_zone[i] == ZONES.index("MY_POOL")
            and enc.tok_card[i] == DB.index(card)]
    assert len(pool) == 1
    near = 1 - (n - 1) / 50
    assert enc.tok_feat[pool[0], 14:17].tolist() == pytest.approx([0.25, near, near])
    others = [i for i in range(len(enc.tok_card)) if i != pool[0]]
    assert (enc.tok_feat[others][:, 14:17] == 0).all()


def test_the_opponents_put_back_marks_nothing_it_can_see():
    fx = load(FIXTURES[0])
    seat = fx["state"]["actor"]
    opp = 1 - seat
    view, base = _view_and_encoding(fx)
    card = sorted(view.opp_pool)[0]
    n = _deck_count(fx["state"]["players"][opp])
    view, enc = _view_and_encoding(fx, extra_log=_put_back_line(opp, card, n))
    assert view.opp_deck_known == {}
    assert torch.equal(enc.tok_feat, base.tok_feat)
