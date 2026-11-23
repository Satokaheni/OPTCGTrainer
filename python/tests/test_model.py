import torch

from optcg_ai.encode import collate
from optcg_ai.model import PolicyValueNet, load, save
from tests.test_encode import DB, FIXTURES, encode_fixture, load as load_fixture


def batch(n=4):
    return collate([encode_fixture(load_fixture(p))[0] for p in FIXTURES[:n]])


def net():
    torch.manual_seed(0)
    return PolicyValueNet(n_cards=DB.size, d=64, layers=2, heads=4).eval()


def test_padded_actions_are_neg_inf_and_valid_ones_sum_to_one():
    b = batch()
    logits, _ = net()(b)
    assert logits.shape == b.act_mask.shape
    assert torch.isinf(logits[~b.act_mask]).all() and (logits[~b.act_mask] < 0).all()
    probs = torch.softmax(logits, dim=1)
    assert torch.allclose(probs.sum(1), torch.ones(len(probs)))
    assert torch.isfinite(logits[b.act_mask]).all()


def test_value_in_range():
    _, value = net()(batch())
    assert value.shape == (4,)
    assert bool(((value >= -1) & (value <= 1)).all())


def test_eval_forward_is_deterministic():
    m, b = net(), batch()
    l1, v1 = m(b)
    l2, v2 = m(b)
    assert torch.equal(l1, l2) and torch.equal(v1, v2)


def test_save_load_round_trip(tmp_path):
    m, b = net(), batch()
    path = tmp_path / "net.pt"
    save(m, path)
    m2 = load(path, n_cards=DB.size).eval()
    l1, v1 = m(b)
    l2, v2 = m2(b)
    assert torch.equal(l1, l2) and torch.equal(v1, v2)


# --- the text-reading network (inputs=2) and old rocks_v1 checkpoints (inputs=1) ---------------------------------
from functools import lru_cache  # noqa: E402

from optcg_ai.cardtext import load_text_table  # noqa: E402
from optcg_ai.model import text_net as build_text_net  # noqa: E402
from tests.conftest import REPO  # noqa: E402
from tests.test_encode import scramble_hidden  # noqa: E402


@lru_cache(maxsize=1)
def _table():
    return load_text_table(DB)


def text_net(inputs=3):
    torch.manual_seed(0)
    return build_text_net(DB, _table(), d=64, layers=2, inputs=inputs).eval()


def test_v1_checkpoint_gives_the_same_logits(tmp_path):
    torch.manual_seed(0)
    old = PolicyValueNet(DB.size, d=64, inputs=1).eval()
    save(old, tmp_path / "v1.pt")
    blob = torch.load(tmp_path / "v1.pt")
    for key in ("inputs", "vocab", "text_len"):
        blob["config"].pop(key)  # as rocks_v1's checkpoints were saved
    torch.save(blob, tmp_path / "v1.pt")
    again = load(tmp_path / "v1.pt", DB.size).eval()
    b = batch(8)  # 12 feature columns now
    assert again.config["inputs"] == 1
    assert torch.allclose(again(b)[0][b.act_mask], old(b)[0][b.act_mask])
    real = REPO / "runs" / "rocks_v1" / "checkpoints" / "rocks@127.pt"
    if real.exists():
        logits, _ = load(real, DB.size).eval()(b)
        assert torch.isfinite(logits[b.act_mask]).all()


def test_text_changes_a_cards_vector():
    net = text_net()
    alv = DB.index("EB05-021")
    enc = next(e for e in (encode_fixture(load_fixture(p))[0] for p in FIXTURES) if alv in e.tok_card.tolist())
    b = collate([enc])
    with torch.no_grad():
        before = net(b)[0].clone()
    erased = _table()
    erased = type(erased)(erased.words.clone(), erased.values.clone(), erased.segments.clone(), erased.vocab_size)
    erased.words[alv] = 0  # Alvida without her text
    net.set_text(erased)
    with torch.no_grad():
        after = net(b)[0]
    assert not torch.allclose(after, before)


def test_reader_runs_once_per_distinct_card(monkeypatch):
    net = text_net()
    rows = []
    real = net.reader.forward
    monkeypatch.setattr(net.reader, "forward", lambda w, v, s: rows.append(w.shape[0]) or real(w, v, s))
    b = batch(4)
    net(b)
    assert rows == [b.tok_card.unique().numel()]


def test_hidden_cards_get_no_text_and_change_nothing():
    net = text_net()
    for p in FIXTURES[:10]:
        fx = load_fixture(p)
        enc, tracker, decks = encode_fixture(fx)
        for seed in range(3):
            scrambled, _, _ = encode_fixture(fx, state=scramble_hidden(fx, tracker, decks, seed))
            with torch.no_grad():
                assert torch.allclose(net(collate([enc]))[0], net(collate([scrambled]))[0], atol=1e-6), p.stem


def test_checkpoint_round_trip_keeps_the_text(tmp_path):
    net = text_net()
    save(net, tmp_path / "v2.pt")
    again = load(tmp_path / "v2.pt", DB.size)
    assert again.config["inputs"] == net.config["inputs"] == 3 and torch.equal(again.text_words, net.text_words)
    assert torch.equal(again.text_values, net.text_values) and torch.equal(again.text_segments, net.text_segments)


def test_inference_cache_gives_the_same_logits():
    net = text_net()
    b = batch(4)
    plain = net(b)[0].detach()                  # gradients on: no cache
    with torch.no_grad():
        first, second = net(b)[0], net(b)[0]    # fills the cache, then reads it
    assert torch.allclose(first, plain, atol=1e-6) and torch.allclose(second, plain, atol=1e-6)


def test_cache_is_dropped_when_weights_change():
    net, other = text_net(), text_net()
    torch.manual_seed(1)
    for p in other.parameters():
        p.data.normal_(0, 0.1)
    b = batch(4)
    with torch.no_grad():
        net(b)
        net.load_state_dict(other.state_dict())
        assert torch.allclose(net(b)[0], other(b)[0], atol=1e-6)
        net.train(); net.eval()
        assert torch.allclose(net(b)[0], other(b)[0], atol=1e-6)


def test_inference_reads_each_cards_text_only_once(monkeypatch):
    net = text_net()
    rows = []
    real = net.reader.forward
    monkeypatch.setattr(net.reader, "forward", lambda w, v, s: rows.append(w.shape[0]) or real(w, v, s))
    b = batch(4)
    with torch.no_grad():
        net(b)
        net(b)
    assert rows == [b.tok_card.unique().numel()], "the second pass reads no card again"


def test_playing_through_netagent_reads_each_cards_text_once(monkeypatch):
    """The path every self-play move takes: NetAgent._infer calls net.eval() before each batch, which must not
    throw the cache away; a weight sync (load_state_dict, as _sync_inference does) must."""
    from optcg_ai.agents import NetAgent
    net = text_net()
    agent = NetAgent(net, "cpu")
    rows = []
    real = net.reader.forward
    monkeypatch.setattr(net.reader, "forward", lambda w, v, s: rows.append(w.shape[0]) or real(w, v, s))
    encs = [encode_fixture(load_fixture(FIXTURES[0]))[0]]
    agent._infer(encs)
    agent._infer(encs)
    assert len(rows) == 1, "the second move reads no card's text again"
    net.load_state_dict(net.state_dict())
    agent._infer(encs)
    assert len(rows) == 2, "new weights: read again"


# --- version 3: five more token columns, and widening a version 2 checkpoint --------------------------------------

from optcg_ai.model import from_config, widen_to_v3  # noqa: E402


def _batch_with_new_columns():
    b = batch(6)
    torch.manual_seed(1)
    b.tok_feat[..., 12:] = torch.rand_like(b.tok_feat[..., 12:]) * b.tok_mask.unsqueeze(-1)
    return b


def test_new_runs_read_the_version_3_columns():
    assert text_net().config["inputs"] == 3


def test_a_version_2_net_never_reads_the_new_columns():
    v2 = text_net(inputs=2)
    b = _batch_with_new_columns()
    plain = batch(6)
    with torch.no_grad():
        assert torch.allclose(v2(b)[0], v2(plain)[0], equal_nan=True)


def test_widening_a_version_2_checkpoint_changes_no_output_and_keeps_training():
    v2 = text_net(inputs=2).train()
    opt = torch.optim.Adam(v2.parameters(), lr=1e-3)
    logits, value = v2(batch(4))
    (logits.masked_fill(torch.isinf(logits), 0).sum() + value.sum()).backward()
    opt.step()
    v2.eval()
    blob = {"config": v2.config, "state_dict": v2.state_dict(), "optimizer": opt.state_dict(), "update": 7}
    wide = widen_to_v3(blob)
    assert wide["config"]["inputs"] == 3 and wide["update"] == 7
    v3 = from_config(wide["config"])
    v3.load_state_dict(wide["state_dict"])
    v3.eval()
    assert (v3.feat_proj.weight[:, 12:] == 0).all()
    b = _batch_with_new_columns()
    with torch.no_grad():
        l2, val2 = v2(b)
        l3, val3 = v3(b)
    assert torch.allclose(l2, l3, atol=1e-5, equal_nan=True) and torch.allclose(val2, val3, atol=1e-5)
    opt3 = torch.optim.Adam(v3.parameters(), lr=1e-3)
    opt3.load_state_dict(wide["optimizer"])
    v3.train()
    logits, value = v3(b)
    (logits.masked_fill(torch.isinf(logits), 0).sum() + value.sum()).backward()
    opt3.step()
    assert not (v3.feat_proj.weight[:, 12:] == 0).all()  # the new columns can now learn


def test_widening_a_run_upgrades_its_resume_files_and_keeps_a_copy(tmp_path):
    from optcg_ai.widen import widen_run
    ck = tmp_path / "runs" / "r" / "checkpoints"
    ck.mkdir(parents=True)
    v2 = text_net(inputs=2)
    opt = torch.optim.Adam(v2.parameters())
    for name in ("rocks", "buggy_user"):
        torch.save({"config": v2.config, "state_dict": v2.state_dict(), "optimizer": opt.state_dict(), "update": 500},
                   ck / f"{name}@latest.pt")
    torch.save({"config": v2.config, "state_dict": v2.state_dict(), "update": 450}, ck / "rocks@450.pt")
    assert sorted(widen_run(tmp_path / "runs" / "r")) == ["buggy_user", "rocks"]
    for name in ("rocks", "buggy_user"):
        blob = torch.load(ck / f"{name}@latest.pt", weights_only=True)
        assert blob["config"]["inputs"] == 3 and blob["update"] == 500
        assert torch.load(ck / f"{name}@latest.v2.pt", weights_only=True)["config"]["inputs"] == 2
    assert torch.load(ck / "rocks@450.pt", weights_only=True)["config"]["inputs"] == 2  # league snapshots stay
    assert widen_run(tmp_path / "runs" / "r") == []  # already widened: nothing to do


def test_a_version_2_snapshot_restores_into_a_version_3_network():
    from optcg_ai.model import fit_state
    v2, v3 = text_net(inputs=2), text_net(inputs=3)
    v3.load_state_dict(fit_state(v3, {"config": v2.config, "state_dict": v2.state_dict()}))
    b = batch(4)
    with torch.no_grad():
        assert torch.allclose(v2(b)[0], v3(b)[0], atol=1e-5, equal_nan=True)
    assert fit_state(v3, {"config": v3.config, "state_dict": v3.state_dict()}) is not None
