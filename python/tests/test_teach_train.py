import json
import shutil

import pytest
import torch

from optcg_ai.engine_link import REPO
from optcg_ai.model import load as load_net
from optcg_ai.ranked_examples import load_examples, save_examples
from optcg_ai.teach import build_store, iter_store, scores_target
from optcg_ai.teach_train import (TrainConfig, batch_targets, fine_tune, heldout_report, kl_loss, pick_loss,
                                  stop_step)
from tests.test_teach import db, decks, rec0, rocks600  # noqa: F401  (shared module-scoped fixtures)

SMALL = TrainConfig(lr=1e-3, batch=8, anchor_weight=1.0, eval_every=1000, patience=2, max_steps=10, seed=1)


@pytest.fixture
def tiny_store(tmp_path, rec0, db, decks, rocks600):  # noqa: F811
    d = tmp_path / "runs" / "fake_run"
    d.mkdir(parents=True)
    shutil.copy(rec0, d / "0.json.gz")
    shutil.copy(rec0, d / "905.json.gz")
    store = tmp_path / "store"
    build_store(tmp_path / "runs", ["fake_run"], store, db, decks, rocks600)
    return store


def test_kl_loss_is_zero_when_the_net_matches_the_target():
    logits = torch.tensor([[1.0, 0.0, -1.0]])
    assert kl_loss(logits, torch.softmax(logits, 1)).abs() < 1e-6


def test_kl_loss_is_finite_with_padded_actions_and_gradients():
    logits = torch.tensor([[1.0, 0.0, float("-inf")]], requires_grad=True)
    target = torch.tensor([[0.7, 0.3, 0.0]])
    loss = kl_loss(logits, target)
    loss.backward()
    assert torch.isfinite(loss) and torch.isfinite(logits.grad).all()


def test_pick_loss_is_cross_entropy_on_the_pick():
    logits = torch.tensor([[1.0, 0.0, float("-inf")], [0.0, 2.0, 0.0]])
    got = pick_loss(logits, torch.tensor([0, 1]))
    want = -(torch.log_softmax(logits[0], 0)[0] + torch.log_softmax(logits[1], 0)[1]) / 2
    assert torch.allclose(got, want)


def test_batch_targets_pads_and_arms_differ(tiny_store, db):
    rows = [e for s in iter_store(tiny_store, db, heldout=False) for e in s][:6]
    width = max(len(r["logits0"]) for r in rows) + 2
    a = batch_targets(rows, "A", None, width)
    b = batch_targets(rows, "B", 30.0, width)
    assert a.shape == b.shape == (6, width)
    for i, r in enumerate(rows):
        n = len(r["logits0"])
        assert a[i].sum() == 1 and a[i, r["pick"]] == 1
        assert torch.allclose(b[i, :n], scores_target(r["logits0"], r["cand_idx"], r["cand_d"], r["cand_s"],
                                                      r["dropped"], r["kind"], r["pick"], 30.0))
        assert (b[i, n:] == 0).all()


def test_stop_step_waits_for_patience():
    curve = [(100, 1.0), (200, 0.8), (300, 0.85), (400, 0.9)]
    assert stop_step(curve, patience=3) is None
    assert stop_step(curve + [(500, 0.95)], patience=3) == 200


def test_one_step_on_a_shifted_example_raises_that_moves_odds(tiny_store, tmp_path, db, rocks600):  # noqa: F811
    shard = tiny_store / "fake_run" / "0000.pt"
    ex = next(e for e in load_examples(shard, db) if e["kind"] == "scored" and len(e["logits0"]) >= 2)
    rival = int(ex["logits0"].argsort(descending=True)[1])
    ex.update(cand_idx=torch.tensor([rival]), cand_d=torch.tensor([0.2]), cand_s=torch.tensor([0.01]),
              dropped=torch.zeros(0, dtype=torch.long))
    save_examples([ex], shard)
    cfg = TrainConfig(lr=1e-3, batch=1, anchor_weight=1.0, eval_every=1000, patience=2, max_steps=10, seed=1)
    out = tmp_path / "ck" / "b.pt"
    fine_tune("B", 30.0, tiny_store, out, cfg, steps=1)
    from optcg_ai.encode import collate
    net = load_net(out, db.size).eval()
    with torch.no_grad():
        before = torch.softmax(rocks600(collate([ex["enc"]]))[0][0][:len(ex["logits0"])], 0)[rival]
        after = torch.softmax(net(collate([ex["enc"]]))[0][0][:len(ex["logits0"])], 0)[rival]
    assert after > before


def test_fine_tune_writes_json_with_config_and_reports(tiny_store, tmp_path, db):
    out = tmp_path / "ck" / "rocks_B.pt"
    cfg = TrainConfig(lr=1e-4, batch=8, anchor_weight=0.5, eval_every=2, patience=2, max_steps=10, seed=7)
    got = fine_tune("B", 10.0, tiny_store, out, cfg, steps=4)
    on_disk = json.loads(out.with_suffix(".json").read_text())
    assert on_disk == json.loads(json.dumps(got))
    assert on_disk["config"]["anchor_weight"] == 0.5 and on_disk["config"]["seed"] == 7
    assert on_disk["arm"] == "B" and on_disk["beta"] == 10.0 and on_disk["steps"] == 4
    assert [c[0] for c in on_disk["curve"]] == [0, 2, 4]
    assert set(on_disk["final"]) >= {"loss", "kl_from_start", "agree_overruled", "agree_forced_win_changed",
                                     "agree_kept", "value_drift", "n"}


def test_heldout_report_on_the_start_net_has_no_drift(tiny_store, db, rocks600):  # noqa: F811
    for arm, beta in (("A", None), ("B", 30.0)):
        r = heldout_report(rocks600, tiny_store, db, arm, beta)
        assert r["kl_from_start"] < 1e-6 and r["value_drift"] < 1e-5
        assert r["n"] > 0 and r["loss"] > 0


def test_a_saved_net_loads_in_engine_games(tiny_store, db, tmp_path):
    out = tmp_path / "ck" / "rocks_A.pt"
    fine_tune("A", None, tiny_store, out, SMALL, steps=2)
    assert load_net(out, db.size) is not None


def test_fine_tune_stops_by_patience_and_saves_the_best(tiny_store, tmp_path):
    cfg = TrainConfig(lr=1e-3, batch=8, anchor_weight=1.0, eval_every=1, patience=2, max_steps=6, seed=1)
    got = fine_tune("A", None, tiny_store, tmp_path / "ck" / "p.pt", cfg, steps=None)
    assert got["steps"] <= 6 and got["best_step"] in [c[0] for c in got["curve"]]


def test_fine_tune_refuses_protected_or_existing_paths(tiny_store, tmp_path):
    for bad in (REPO / "runs/rocks_v3/checkpoints/x.pt", REPO / "runs/hunter_v2/x.pt", REPO / "runs/lookahead/x.pt"):
        with pytest.raises(ValueError):
            fine_tune("A", None, tiny_store, bad, SMALL, steps=1)
        assert not bad.exists()
    (tmp_path / "exists.pt").write_bytes(b"")
    with pytest.raises(ValueError):
        fine_tune("A", None, tiny_store, tmp_path / "exists.pt", SMALL, steps=1)


# ---- fix wave 1
def test_fine_tune_refuses_a_store_without_counts_json(tiny_store, tmp_path):
    (tiny_store / "counts.json").unlink()
    with pytest.raises(ValueError, match="counts"):
        fine_tune("A", None, tiny_store, tmp_path / "ck" / "x.pt", SMALL, steps=1)
    assert not (tmp_path / "ck").exists()


def test_the_output_json_carries_the_stores_counts(tiny_store, tmp_path):
    got = fine_tune("A", None, tiny_store, tmp_path / "ck" / "c.pt", SMALL, steps=1)
    want = json.loads((tiny_store / "counts.json").read_text())["all"]
    assert got["store_counts"] == want
    assert want["train_examples"] > 0 and want["heldout_examples"] > 0


@pytest.mark.parametrize("arm,beta", [("A", None), ("B", 0.0), ("B", 30.0)])
def test_the_held_out_loss_splits_by_kind(tiny_store, db, rocks600, arm, beta):  # noqa: F811
    from optcg_ai.teach_train import _heldout
    kinds = [e["kind"] for e in _heldout(tiny_store, db)]
    r = heldout_report(rocks600, tiny_store, db, arm, beta)
    parts = [(r[f"loss_{k}"], kinds.count(k)) for k in ("scored", "forced_win")]
    assert kinds.count("scored") > 0
    assert r["loss"] == pytest.approx(sum(v * n for v, n in parts if n) / len(kinds), rel=1e-5)
    for v, n in parts:
        assert (v is None) == (n == 0)


def test_beta_zero_trains_and_is_recorded_as_zero(tiny_store, tmp_path):
    out = tmp_path / "ck" / "b0.pt"
    got = fine_tune("B", 0.0, tiny_store, out, SMALL, steps=2)
    assert got["beta"] == 0.0 and got["steps"] == 2 and out.exists()
    assert json.loads(out.with_suffix(".json").read_text())["beta"] == 0.0


def test_the_curve_starts_at_step_zero_on_the_start_net(tiny_store, tmp_path):
    cfg = TrainConfig(lr=1e-3, batch=8, anchor_weight=1.0, eval_every=2, patience=2, max_steps=10, seed=1)
    got = fine_tune("B", 30.0, tiny_store, tmp_path / "ck" / "z.pt", cfg, steps=4)
    assert got["curve"][0][0] == 0 and got["reports"][0]["step"] == 0
    assert got["reports"][0]["kl_from_start"] < 1e-6


def test_stop_step_can_return_zero_when_training_never_helps():
    assert stop_step([(0, 0.5), (100, 0.6), (200, 0.7)], patience=2) == 0


def test_the_output_json_records_what_training_saw(tiny_store, tmp_path):
    got = fine_tune("A", None, tiny_store, tmp_path / "ck" / "s.pt", SMALL, steps=3)
    assert got["shards_seen"] == ["fake_run/0000"]
    assert 0 < got["examples_seen"] <= 3 * SMALL.batch


def test_a_store_with_only_held_out_examples_is_refused_not_looped(tmp_path, rec0, db, decks, rocks600):  # noqa: F811
    d = tmp_path / "runs" / "fake_run"
    d.mkdir(parents=True)
    shutil.copy(rec0, d / "905.json.gz")
    store = tmp_path / "store"
    build_store(tmp_path / "runs", ["fake_run"], store, db, decks, rocks600)
    with pytest.raises(ValueError, match="training"):
        fine_tune("A", None, store, tmp_path / "ck" / "h.pt", SMALL, steps=1)
