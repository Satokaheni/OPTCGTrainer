import json
from pathlib import Path

import pytest

from optcg_ai.cards import load_deck
from optcg_ai.infofilter import build_view
from optcg_ai.reveals import RevealTracker
from tests.conftest import REPO

FIXTURES = sorted((Path(__file__).resolve().parent / "fixtures" / "decisions").glob("*.json"))


def views(fx):
    """Build both seats' views of a recorded decision, with the reveal history up to that point."""
    tracker = RevealTracker()
    tracker.feed(fx["log_so_far"])
    decks = {int(seat): load_deck(REPO / "decks" / f"{name}.txt") for seat, name in fx["decks"].items()}
    return tracker, {seat: build_view(fx["state"], seat, tracker, decks) for seat in (0, 1)}


@pytest.fixture(params=FIXTURES, ids=lambda p: p.stem)
def fx(request):
    return json.loads(request.param.read_text())


def test_fixtures_exist():
    assert len(FIXTURES) >= 30


def test_no_opp_hand_uids(fx):
    _, v = views(fx)
    for seat in (0, 1):
        opp_hand = {c["uid"] for c in fx["state"]["players"][1 - seat]["hand"]}
        assert not opp_hand & v[seat].uid_index.keys()


def test_no_deck_or_facedown_life(fx):
    _, v = views(fx)
    state = fx["state"]
    for seat in (0, 1):
        hidden = {c["uid"] for p in state["players"] for c in p["deck"]}
        hidden |= {c["uid"] for p in state["players"] for c in p["life"] if not c["face_up"]}
        if seat == state["actor"]:
            hidden -= {c["uid"] for c in state["shown"]}  # the actor is looking at these right now
        assert not hidden & v[seat].uid_index.keys()


def test_known_opp_hand_never_exceeds_real_hand(fx):
    tracker, v = views(fx)
    for seat in (0, 1):
        real = [c["id"] for c in fx["state"]["players"][1 - seat]["hand"]]
        for card, n in v[seat].opp_known_hand.items():
            assert real.count(card) >= n


def test_pools_count_correctly(fx):
    _, v = views(fx)
    state = fx["state"]
    for seat in (0, 1):
        me = state["players"][seat]
        facedown = sum(1 for c in me["life"] if not c["face_up"])
        assert v[seat].my_pool.total() == len(me["deck"]) + facedown


def test_every_action_card_visible(fx):
    _, v = views(fx)
    actor = fx["state"]["actor"]
    for a in fx["actions"]:
        for key in ("card", "target"):
            if key in a:
                assert a[key] in v[actor].uid_index, (a, fx["state"]["phase"])


def _with_opp_hand():
    """A fixture where the actor's opponent holds cards (so a hidden uid exists to leak)."""
    return next(f for f in (json.loads(p.read_text()) for p in FIXTURES)
                if f["state"]["players"][1 - f["state"]["actor"]]["hand"])


def test_effect_targets_only_include_cards_the_seat_can_see():
    fx = _with_opp_hand()
    st = fx["state"]
    seat = st["actor"]
    src = st["players"][seat]["leader"]["uid"]
    visible = st["players"][1 - seat]["leader"]["uid"]
    hidden = st["players"][1 - seat]["hand"][0]["uid"]
    st["effect"] = {"card": src, "step": 0, "targets": [visible, hidden]}
    _, v = views(fx)
    assert v[seat].effect_source.uid == src
    assert [c.uid for c in v[seat].effect_targets] == [visible]


def test_old_states_without_targets_still_build():
    fx = _with_opp_hand()
    st = fx["state"]
    seat = st["actor"]
    st["effect"] = {"card": st["players"][seat]["leader"]["uid"], "step": 0}
    _, v = views(fx)
    assert v[seat].effect_targets == [] and v[seat].effect_source is not None
    st["effect"] = None
    _, v = views(fx)
    assert v[seat].effect_source is None and v[seat].effect_targets == []
