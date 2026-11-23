"""Loading the audited ranked example files as per-player training and held-back sets (optcg_ai.ranked_train)."""
import dataclasses
import hashlib
import json
import logging

import pytest

from optcg_ai.ranked_examples import audit, build, load_examples, save_examples
from optcg_ai.ranked_train import LEADERS, held_back, load_ranked
from tests.test_ranked_examples import BUGGY, DB, DEFS, ROCKS, _game


def _id(held: bool) -> str:
    return next(f"{i:012d}" for i in range(1000) if held_back(f"{i:012d}") == held)


def _day(tmp_path, games, name="2026-11-15"):
    store, out = tmp_path / "store", tmp_path / "out"
    store.mkdir(exist_ok=True)
    (store / f"{name}.jsonl").write_text("".join(json.dumps(g) + "\n" for g in games))
    build(store, out, DEFS, DB)
    audit(store, DEFS, DB, out)
    return store, out, out / f"{name}.pt"


def test_held_back_is_one_game_in_ten_and_stable():
    ids = [f"g{i}" for i in range(2000)]
    share = sum(held_back(i) for i in ids) / len(ids)
    assert 0.08 <= share <= 0.12
    assert [held_back(i) for i in ids] == [held_back(i) for i in ids]


def test_examples_go_to_the_player_whose_leader_they_have(tmp_path):
    games = [{**_game(), "id": _id(False)}, {**_game(leaders=(BUGGY, ROCKS)), "id": _id(True)}]
    _, out, pt = _day(tmp_path, games)
    got = load_ranked(out, DB)
    assert set(got) == set(LEADERS) == {"rocks", "buggy_user"}
    leaders = {r["leader"] for r in load_examples(pt, DB)}
    assert leaders == {ROCKS, BUGGY}
    for name, leader in LEADERS.items():
        rs = got[name]
        n = len(rs.value) + len(rs.held_value)
        assert n == sum(r["leader"] == leader and r["enc"].act_kind.shape[0] >= 1 for r in load_examples(pt, DB))
        assert n > 0 and rs.days == ["2026-11-15"]
    # the training lists only hold the non-held game
    assert len(got["rocks"].value) > 0 and got["rocks"].held_value == []
    assert len(got["buggy_user"].held_value) > 0 and got["buggy_user"].value == []
    # the held-back games and seats are counted for the report
    assert got["buggy_user"].held_games == {_id(True)} and len({g for g, _ in got["buggy_user"].held_seats}) == 1
    assert got["rocks"].held_games == set() and got["rocks"].held_seats == set()


@pytest.mark.parametrize("held", [False, True])
def test_a_mirror_game_trains_one_player_from_both_seats_on_one_side_of_the_split(tmp_path, held):
    _, out, pt = _day(tmp_path, [{**_game(leaders=(ROCKS, ROCKS)), "id": _id(held)}])
    rows = load_examples(pt, DB)
    rows += [{**r, "seat": 1} for r in rows]  # the small game only gives seat 0 decisions: add the other seat's
    save_examples(rows, pt)
    pt.with_suffix(".audit.json").write_text(json.dumps(
        {"sha": hashlib.sha256(pt.read_bytes()).hexdigest(), "examples": len(rows), "changed": 0}))
    rs = load_ranked(out, DB)["rocks"]
    want = sum(r["enc"].act_kind.shape[0] >= 1 for r in rows)
    assert want > 0
    assert (rs.held_games, {s for _, s in rs.held_seats}) == (({_id(True)}, {0, 1}) if held else (set(), set()))
    train, other = (rs.value, rs.held_value) if not held else (rs.held_value, rs.value)
    assert len(train) == want and other == []
    assert load_ranked(out, DB)["buggy_user"].value == []


def test_copy_needs_a_label_and_a_real_choice_and_value_needs_a_move(tmp_path):
    _, out, pt = _day(tmp_path, [{**_game(), "id": _id(False)}])
    base = next(r for r in load_examples(pt, DB) if r["leader"] == ROCKS and r["enc"].act_kind.shape[0] >= 1)
    empty = dataclasses.replace(base["enc"], act_kind=base["enc"].act_kind[:0])
    rows = [
        {**base, "label": 0, "moves": 2, "kind": "a", "result": 1.0},          # copy + value
        {**base, "label": None, "moves": 2, "kind": "b", "result": -1.0},      # value only
        {**base, "label": 0, "moves": 1, "kind": "c", "result": 1.0},          # value only
        {**base, "label": 0, "moves": 2, "kind": "d", "enc": empty},           # copy only (no moves to value)
    ]
    save_examples(rows, pt)
    pt.with_suffix(".audit.json").write_text(json.dumps(
        {"sha": hashlib.sha256(pt.read_bytes()).hexdigest(), "examples": len(rows), "changed": 0}))
    rs = load_ranked(out, DB)["rocks"]
    assert rs.copy_kind == ["a", "d"] and [lab for _, lab in rs.copy] == [0, 0]
    assert [v for _, v in rs.value] == [1.0, -1.0, 1.0]
    assert rs.held_copy == [] and rs.held_value == []


def test_a_day_that_fails_its_audit_is_skipped(tmp_path, caplog):
    _, out, pt = _day(tmp_path, [{**_game(), "id": _id(False)}])
    assert load_ranked(out, DB)["rocks"].days == ["2026-11-15"]
    save_examples(load_examples(pt, DB)[:-1], pt)
    with caplog.at_level(logging.WARNING):
        got = load_ranked(out, DB)
    assert all(rs.days == [] and rs.value == [] and rs.copy == [] and rs.held_value == [] for rs in got.values())
    assert any("2026-11-15" in r.getMessage() and r.levelno == logging.WARNING for r in caplog.records)
    skipped = []
    load_ranked(out, DB, skipped=skipped)
    assert [d for d, _ in skipped] == ["2026-11-15"] and "audit" in skipped[0][1]


# --- held-back measures (Task 5) ---------------------------------------------------------------------------------
import random

import torch

from optcg_ai.model import PolicyValueNet
from optcg_ai.ranked_train import RankedSet, agreement, measure, winner_count, winner_rate
from tests.test_ppo import _two_action_decision
from tests.test_encode import DB as ENC_DB


def _tiny():
    return PolicyValueNet(ENC_DB.size, d=16, layers=1, heads=2)


def _fixed(net, logits, values):
    def fwd(batch):
        n = len(values)
        return torch.tensor(logits[:n]), torch.tensor(values[:n])
    net.forward = fwd
    return net


def test_agreement_counts_the_favourite_move_by_kind():
    enc = _two_action_decision()
    net = _fixed(_tiny(), [[2.0, 0.0], [0.0, 2.0], [2.0, 0.0]], [0.0] * 3)
    copy = [(enc, 0), (enc, 0), (enc, 0)]
    got = agreement(net, copy, ["main", "main", "block"], chunk=8)
    assert got == {"main": (1, 2), "block": (1, 1), "all": (2, 3)}


def test_winner_rate_reads_the_value_sign():
    enc = _two_action_decision()
    net = _fixed(_tiny(), [[0.0, 0.0]] * 3, [0.3, -0.2, 0.0])
    assert winner_rate(net, [(enc, 1.0), (enc, 1.0), (enc, -1.0)]) == pytest.approx(1 / 3)
    assert winner_rate(net, []) is None


def test_winner_count_gives_hits_and_decisions():
    enc = _two_action_decision()
    net = _fixed(_tiny(), [[0.0, 0.0]] * 3, [0.3, -0.2, 0.0])
    assert winner_count(net, [(enc, 1.0), (enc, 1.0), (enc, -1.0)]) == (1, 3)
    assert winner_count(net, []) == (0, 0)
    s = RankedSet(held_value=[(enc, 1.0)] * 2, value=[(enc, 1.0)] * 5)
    got = measure(_fixed(_tiny(), [[0.0, 0.0]] * 5, [0.3] * 5), s, random.Random(0))
    assert got["held"]["winner_count"] == (2, 2) and got["train"]["winner_count"] == (2, 2)


def test_training_sample_matches_the_held_back_size():
    enc = _two_action_decision()
    s = RankedSet(copy=[(enc, 0)] * 20, copy_kind=["main"] * 20, value=[(enc, 1.0)] * 20,
                  held_copy=[(enc, 0)] * 3, held_copy_kind=["main"] * 3, held_value=[(enc, 1.0)] * 2)
    net = _tiny()
    a = measure(net, s, random.Random(0))
    assert a["train"]["agree"]["all"][1] == a["held"]["agree"]["all"][1] == 3
    assert measure(net, s, random.Random(0)) == a
    assert net.training
