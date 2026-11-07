import math

import numpy as np
import torch

from optcg_ai.encode import collate
from optcg_ai.model import PolicyValueNet
from optcg_ai.ppo import PPOConfig, Step, Trajectory, gae, ppo_update
from tests.test_encode import DB, FIXTURES, encode_fixture, load


def test_gae_lambda_one():
    adv, ret = gae(np.array([0.0, 0.5]), reward=1.0, gamma=1.0, lam=1.0)
    np.testing.assert_allclose(adv, [1.0, 0.5])
    np.testing.assert_allclose(ret, [1.0, 1.0])


def test_gae_lambda_095():
    adv, ret = gae(np.array([0.0, 0.5]), reward=1.0, gamma=1.0, lam=0.95)
    np.testing.assert_allclose(adv, [0.975, 0.5])
    np.testing.assert_allclose(ret, adv + np.array([0.0, 0.5]))


def _two_action_decision():
    for path in FIXTURES:
        fx = load(path)
        if len(fx["actions"]) >= 2:
            return encode_fixture(fx)[0]
    raise AssertionError("no fixture with two actions")


def _policy(net, enc):
    with torch.no_grad():
        logits, value = net(collate([enc]))
    return torch.log_softmax(logits[0], dim=0), float(value[0])


def _batch(net, enc, n=64):
    logp, value = _policy(net, enc)
    trajs = []
    for i in range(n):
        a = i % 2
        trajs.append(Trajectory(player="p", steps=[Step(enc=enc, action=a, logp=float(logp[a]), value=value)],
                                reward=1.0 if a == 0 else -1.0))
    return trajs


def test_update_moves_policy_toward_rewarded_action():
    torch.manual_seed(0)
    enc = _two_action_decision()
    net = PolicyValueNet(n_cards=DB.size, d=64)
    opt = torch.optim.Adam(net.parameters(), lr=3e-4)
    cfg = PPOConfig(minibatch=32)
    p0 = math.exp(float(_policy(net, enc)[0][0]))
    for _ in range(20):
        ppo_update(net, opt, _batch(net, enc), cfg, "cpu")
    p_after = math.exp(float(_policy(net, enc)[0][0]))
    assert p_after > p0 + 0.2, (p0, p_after)


def test_update_reports_finite_stats():
    torch.manual_seed(0)
    enc = _two_action_decision()
    net = PolicyValueNet(n_cards=DB.size, d=64)
    opt = torch.optim.Adam(net.parameters(), lr=3e-4)
    stats = ppo_update(net, opt, _batch(net, enc), PPOConfig(minibatch=32), "cpu")
    assert set(stats) == {"loss_pi", "loss_v", "entropy", "approx_kl", "clip_frac"}
    assert all(math.isfinite(v) for v in stats.values())
