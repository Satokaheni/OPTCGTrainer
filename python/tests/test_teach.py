import math

import pytest
import torch

from optcg_ai.teach import decision_kind, pick_target, scores_target, shrunk


def test_shrunk_cases():
    assert shrunk(0.0, 0.0) == 0.0
    assert shrunk(0.05, 0.0) == 0.05
    assert shrunk(0.05, math.inf) == 0.0
    assert shrunk(0.05, 0.05) == pytest.approx(0.025)
    assert shrunk(-0.05, 0.05) == pytest.approx(-0.025)


def test_decision_kind_order():
    base = {"fallback": None, "forced": False, "lethal": {"forced": None, "dropped": []}, "candidates": []}
    assert decision_kind({**base, "fallback": "x", "forced": True}) == "fallback"
    assert decision_kind({**base, "forced": True}) == "one_move"
    assert decision_kind({**base, "lethal": {"forced": 2, "dropped": []}}) == "forced_win"
    assert decision_kind({**base, "candidates": [{"index": 0}]}) == "scored"
    assert decision_kind(base) == "none"


def test_no_shift_gives_the_nets_own_odds():
    z = torch.tensor([1.0, 0.0, -1.0])
    t = scores_target(z, torch.tensor([0, 1]), torch.tensor([0.0, 0.0]), torch.tensor([0.0, 0.01]),
                      torch.tensor([], dtype=torch.long), "scored", 0, 30.0)
    assert torch.allclose(t, torch.softmax(z, 0))


def test_a_better_scored_rival_is_shifted_by_beta_times_shrunk_diff():
    z = torch.zeros(3)
    t = scores_target(z, torch.tensor([0, 2]), torch.tensor([0.0, 0.05]), torch.tensor([0.0, 0.05]),
                      torch.tensor([], dtype=torch.long), "scored", 0, 30.0)
    assert torch.allclose(t, torch.softmax(torch.tensor([0.0, 0.0, 30 * 0.025]), 0))


def test_dropped_moves_get_zero_and_the_rest_renormalise():
    t = scores_target(torch.zeros(3), torch.tensor([0]), torch.tensor([0.0]), torch.tensor([0.0]),
                      torch.tensor([1]), "scored", 0, 30.0)
    assert t[1] == 0 and torch.allclose(t.sum(), torch.tensor(1.0)) and torch.allclose(t[0], t[2])


def test_forced_win_is_one_hot_on_the_pick():
    t = scores_target(torch.zeros(4), torch.tensor([], dtype=torch.long), torch.tensor([]), torch.tensor([]),
                      torch.tensor([], dtype=torch.long), "forced_win", 2, 30.0)
    assert t.tolist() == [0.0, 0.0, 1.0, 0.0]


def test_beta_zero_keeps_the_nets_odds_minus_dropped_moves():
    z = torch.tensor([1.0, 0.0, -1.0, 0.5])
    t = scores_target(z, torch.tensor([0, 2]), torch.tensor([0.0, 0.05]), torch.tensor([0.0, 0.0]),
                      torch.tensor([3]), "scored", 0, 0.0)
    assert torch.allclose(t, torch.softmax(torch.tensor([1.0, 0.0, -1.0, -math.inf]), 0))
    f = scores_target(z, torch.tensor([], dtype=torch.long), torch.tensor([]), torch.tensor([]),
                      torch.tensor([], dtype=torch.long), "forced_win", 1, 0.0)
    assert f.tolist() == [0.0, 1.0, 0.0, 0.0]


def test_pick_target_returns_the_pick():
    assert pick_target("scored", 3) == 3
    assert pick_target("forced_win", 0) == 0


# ---- Task 2: examples from one record, and the leak audit
import copy
import gzip
import json

from optcg_ai.cards import CardDB, load_deck
from optcg_ai.model import load as load_net
from optcg_ai.teach import NetPickMismatch, audit_record, record_examples
from tests.conftest import REPO

RECORD = REPO / "runs/lookahead/engine/flat_hunter_main/0.json.gz"


@pytest.fixture(scope="module")
def rec0():
    return RECORD


@pytest.fixture(scope="module")
def db():
    return CardDB.from_dump(REPO / "data" / "cards_dump.jsonl")


@pytest.fixture(scope="module")
def decks():
    return {n: load_deck(REPO / "decks" / f"{n}.txt") for n in ("rocks", "buggy_user")}


@pytest.fixture(scope="module")
def rocks600(db):
    return load_net(REPO / "runs/rocks_v3/checkpoints/rocks@600.pt", db.size).eval()


def _json(path):
    return json.load(gzip.open(path, "rt"))


def _ai_decisions(data):
    ai = 1 - data["human_seat"]
    out = []
    for m in sorted(data["moves"], key=lambda mv: mv["step"]):
        la = m.get("lookahead")
        if m["by"] == "ai" and la and decision_kind(la) in ("forced_win", "scored"):
            out.append(m)
    return out


def want(path):
    return len(_ai_decisions(_json(path)))


def _save(tmp_path, data):
    p = tmp_path / "0.json.gz"
    with gzip.open(p, "wt") as f:
        json.dump(data, f)
    return p


def test_one_record_gives_one_example_per_scored_or_forced_win_decision(rec0, db, decks, rocks600):
    ex, counts = record_examples(rec0, "flat_hunter_main", db, decks, rocks600)
    assert len(ex) == want(rec0) and counts["skipped_unoffered"] == 0
    assert all(e["deal"] == 0 and e["heldout"] is False for e in ex)
    assert all(e["logits0"].shape[0] == e["enc"].act_kind.shape[0] for e in ex)


def test_the_net_pick_check_passes_on_the_real_record(rec0, db, decks, rocks600):
    ex, _ = record_examples(rec0, "flat_hunter_main", db, decks, rocks600)
    for e in ex:
        assert e["logits0"].argmax().item() == e["net_pick"] or \
               e["logits0"].max() - e["logits0"][e["net_pick"]] <= 1e-4


def test_a_doctored_net_pick_raises(tmp_path, rec0, db, decks, rocks600):
    ex, _ = record_examples(rec0, "flat_hunter_main", db, decks, rocks600)
    first = next(i for i, x in enumerate(ex) if x["kind"] == "scored")  # examples come in step order
    data = _json(rec0)
    m = _ai_decisions(data)[first]
    z = ex[first]["logits0"]
    far = next(i for i in range(len(z)) if z.max() - z[i] > 1e-4)
    m["lookahead"]["net_pick"] = _offered_for(m, data, decks)[far]
    with pytest.raises(NetPickMismatch):
        record_examples(_save(tmp_path, data), "flat_hunter_main", db, decks, rocks600)


def _offered_for(m, data, decks):
    from optcg_ai.moves import cuts_for, offered
    seat_decks = {int(s): decks[n] for s, n in data["decks"].items()}
    return offered(m["state"], m["actions"], cuts_for(seat_decks.values()))


def test_an_unoffered_candidate_skips_the_decision(tmp_path, rec0, db, decks, rocks600):
    data = _json(rec0)
    m = next(m for m in _ai_decisions(data) if decision_kind(m["lookahead"]) == "scored")
    m["lookahead"]["candidates"][0]["index"] = len(m["actions"]) + 5
    ex, counts = record_examples(_save(tmp_path, data), "flat_hunter_main", db, decks, rocks600)
    assert counts["skipped_unoffered"] == 1 and len(ex) == want(rec0) - 1


def test_all_offered_moves_dropped_skips_the_decision(tmp_path, rec0, db, decks, rocks600):
    data = _json(rec0)
    m = next(m for m in _ai_decisions(data) if decision_kind(m["lookahead"]) == "scored")
    m["lookahead"]["lethal"]["dropped"] = _offered_for(m, data, decks)
    ex, counts = record_examples(_save(tmp_path, data), "flat_hunter_main", db, decks, rocks600)
    assert counts["all_dropped"] == 1 and len(ex) == want(rec0) - 1


def test_the_leak_audit_finds_no_change(rec0, db, decks):
    assert audit_record(rec0, db, decks) == {"examples": want(rec0), "changed": 0}


# ---- Task 3: the example store
import shutil

from optcg_ai import ranked_examples, teach
from optcg_ai.teach import RUNS, audit_store, build_store, iter_store


@pytest.fixture
def runs_dir(tmp_path, rec0):
    d = tmp_path / "runs" / "fake_run"
    d.mkdir(parents=True)
    shutil.copy(rec0, d / "0.json.gz")
    shutil.copy(rec0, d / "905.json.gz")
    (d / "config.json").write_text("{}")
    (d / "results.jsonl").write_text("")
    return tmp_path / "runs"


def test_runs_are_the_six_training_runs():
    assert RUNS == ("flat_hunter_main", "flat_buggy_main", "flat_hunter_sampled", "flat_hunter_k8",
                    "flat_hunter_clock", "tree_hunter_main")


def test_a_built_store_loads_back_with_equal_encodings(tmp_path, runs_dir, rec0, db, decks, rocks600):
    counts = build_store(runs_dir, ["fake_run"], tmp_path / "store", db, decks, rocks600, shard_games=100)
    train = [e for s in iter_store(tmp_path / "store", db, heldout=False) for e in s]
    held = [e for s in iter_store(tmp_path / "store", db, heldout=True) for e in s]
    assert len(train) == len(held) == want(rec0)
    direct, _ = record_examples(runs_dir / "fake_run/0.json.gz", "fake_run", db, decks, rocks600)
    assert all(ranked_examples._same(a["enc"], b["enc"]) for a, b in zip(direct, train))
    saved = json.loads((tmp_path / "store/counts.json").read_text())
    assert saved["all"]["scored"] == counts["all"]["scored"]
    assert saved["all"]["train_examples"] == len(train) and saved["all"]["heldout_examples"] == len(held)
    assert saved["fake_run"]["train_examples"] == len(train)


def test_heldout_is_by_deal_in_every_run(tmp_path, runs_dir, db, decks, rocks600):
    build_store(runs_dir, ["fake_run"], tmp_path / "store", db, decks, rocks600, shard_games=100)
    assert sorted(p.name for p in (tmp_path / "store/fake_run").glob("*.pt")) == ["0000.pt", "0900.pt"]
    late = ranked_examples.load_examples(tmp_path / "store/fake_run/0900.pt", db)
    early = ranked_examples.load_examples(tmp_path / "store/fake_run/0000.pt", db)
    assert late and all(e["deal"] == 905 and e["heldout"] is True for e in late)
    assert early and all(e["deal"] == 0 and e["heldout"] is False for e in early)


def test_a_second_build_skips_existing_shards(tmp_path, runs_dir, db, decks, rocks600, monkeypatch):
    first = build_store(runs_dir, ["fake_run"], tmp_path / "store", db, decks, rocks600)

    def boom(*a, **k):
        raise AssertionError("record_examples called again")
    monkeypatch.setattr(teach, "record_examples", boom)
    second = build_store(runs_dir, ["fake_run"], tmp_path / "store", db, decks, rocks600)
    assert second["all"]["train_examples"] == first["all"]["train_examples"]
    assert second["all"]["scored"] == first["all"]["scored"]


def test_audit_store_sums_over_games(runs_dir, rec0, db, decks):
    assert audit_store(runs_dir, ["fake_run"], db, decks) == {"examples": 2 * want(rec0), "changed": 0}


# ---- fix wave 1
BUGGY696 = REPO / "runs/lookahead/engine/flat_buggy_main/696.json.gz"


def test_rebuilt_value_equals_the_recorded_value_at_every_decision(db, decks, rocks600):
    """Fix 1: the tracker is synced at every decision, as live play does (step 146 flipped before)."""
    ex, counts = record_examples(BUGGY696, "flat_buggy_main", db, decks, rocks600)
    moves = _ai_decisions(_json(BUGGY696))
    assert counts["skipped_unoffered"] == 0 and counts["all_dropped"] == 0 and len(ex) == len(moves)
    for e, m in zip(ex, moves):
        assert abs(e["value0"] - m["value"]) < 1e-5, m["step"]


def test_a_changed_recorded_value_raises_encoding_mismatch(tmp_path, rec0, db, decks, rocks600):
    from optcg_ai.teach import EncodingMismatch
    data = _json(rec0)
    _ai_decisions(data)[2]["value"] += 0.01
    with pytest.raises(EncodingMismatch):
        record_examples(_save(tmp_path, data), "flat_hunter_main", db, decks, rocks600)


def test_a_changed_recorded_logp_raises_encoding_mismatch(tmp_path, rec0, db, decks, rocks600):
    from optcg_ai.teach import EncodingMismatch
    data = _json(rec0)
    _ai_decisions(data)[2]["logp"] += 0.01
    with pytest.raises(EncodingMismatch):
        record_examples(_save(tmp_path, data), "flat_hunter_main", db, decks, rocks600)


def test_a_dropped_index_outside_the_offered_list_skips_the_decision(tmp_path, rec0, db, decks, rocks600):
    data = _json(rec0)
    m = next(m for m in _ai_decisions(data) if decision_kind(m["lookahead"]) == "scored")
    m["lookahead"]["lethal"]["dropped"] = [len(m["actions"]) + 5]
    ex, counts = record_examples(_save(tmp_path, data), "flat_hunter_main", db, decks, rocks600)
    assert counts["skipped_unoffered"] == 1 and len(ex) == want(rec0) - 1


def test_a_null_se_is_infinite(tmp_path, rec0, db, decks, rocks600):
    data = _json(rec0)
    m = next(m for m in _ai_decisions(data) if decision_kind(m["lookahead"]) == "scored"
             and len(m["lookahead"]["candidates"]) > 1)
    m["lookahead"]["candidates"][1]["se"] = None
    first = _ai_decisions(data).index(m)
    ex, _ = record_examples(_save(tmp_path, data), "flat_hunter_main", db, decks, rocks600)
    assert math.isinf(float(ex[first]["cand_s"][1]))


def test_build_store_refuses_a_protected_output_folder(tmp_path, db, decks, rocks600, monkeypatch):
    # the guard is tested on a stand-in folder so a failing guard can never write under the real runs/
    assert {p.name for p in teach.PROTECTED} == {"rocks_v3", "hunter_v2", "lookahead"}
    protected = (tmp_path / "prot").resolve()
    monkeypatch.setattr(teach, "PROTECTED", (protected,))
    for bad in (protected / "store", protected):
        with pytest.raises(ValueError):
            build_store(tmp_path, [], bad, db, decks, rocks600)
        assert not bad.exists()
