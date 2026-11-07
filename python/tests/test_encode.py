import copy
import json
import random
from collections import Counter
from pathlib import Path

import pytest
import torch

from optcg_ai.cards import CardDB, load_deck
from optcg_ai.encode import ACTION_KINDS, ZONES, collate, encode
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
