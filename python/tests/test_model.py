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
