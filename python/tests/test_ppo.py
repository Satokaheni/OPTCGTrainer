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
    assert set(stats) == {"loss_pi", "loss_v", "entropy", "approx_kl", "clip_frac", "loss_bc", "loss_ranked_pi",
                         "loss_ranked_v"}
    assert all(math.isfinite(v) for v in stats.values())


def test_ppo_update_adds_the_imitation_term():
    torch.manual_seed(0)
    net = PolicyValueNet(DB.size, d=32, layers=1, heads=2)
    opt = torch.optim.Adam(net.parameters(), lr=1e-3)
    enc = _two_action_decision()
    trajs = _batch(net, enc, n=8)
    examples = [(enc, 1)] * 16
    stats = ppo_update(net, opt, trajs, PPOConfig(epochs=2), "cpu", imitation=examples, imitation_coef=1.0)
    assert "loss_bc" in stats and math.isfinite(stats["loss_bc"]) and stats["loss_bc"] > 0
    plain = ppo_update(net, opt, trajs, PPOConfig(epochs=1), "cpu")
    assert plain.get("loss_bc", 0.0) == 0.0


def test_imitation_term_pulls_the_policy_toward_his_choice():
    """With self-play games that teach nothing (each result equals the value estimate), the copy term alone moves
    the policy toward the move he picked."""
    torch.manual_seed(0)
    net = PolicyValueNet(DB.size, d=32, layers=1, heads=2)
    opt = torch.optim.Adam(net.parameters(), lr=1e-3)
    enc = _two_action_decision()
    before = _policy(net, enc)[0][1].exp().item()
    for _ in range(25):
        logp, value = _policy(net, enc)
        neutral = [Trajectory(player="p", steps=[Step(enc=enc, action=i % 2, logp=float(logp[i % 2]), value=value)],
                              reward=value) for i in range(16)]
        ppo_update(net, opt, neutral, PPOConfig(epochs=4), "cpu", imitation=[(enc, 1)] * 8, imitation_coef=1.0,
                   imitation_passes=4.0)
    assert _policy(net, enc)[0][1].exp().item() > before + 0.1


def test_copying_shows_his_decisions_about_once_per_update(monkeypatch):
    from optcg_ai import ppo
    seen = []

    def fake_bc(net, imitation, k, device):
        seen.append(k)
        return torch.zeros((), requires_grad=True)

    monkeypatch.setattr(ppo, "_bc_loss", fake_bc)
    torch.manual_seed(0)
    net = PolicyValueNet(DB.size, d=16, layers=1, heads=2)
    opt = torch.optim.Adam(net.parameters(), lr=1e-3)
    enc = _two_action_decision()
    ppo_update(net, opt, _batch(net, enc, n=5000), PPOConfig(), "cpu", imitation=[(enc, 1)] * 295, imitation_coef=0.1)
    assert 295 <= sum(seen) <= 295 + len(seen)


def test_no_copy_step_without_self_play_games():
    torch.manual_seed(0)
    net = PolicyValueNet(DB.size, d=16, layers=1, heads=2)
    opt = torch.optim.Adam(net.parameters(), lr=1e-3)
    before = [p.detach().clone() for p in net.parameters()]
    stats = ppo_update(net, opt, [], PPOConfig(), "cpu", imitation=[(_two_action_decision(), 1)] * 295,
                       imitation_coef=0.1)
    assert all(torch.equal(a, b) for a, b in zip(before, net.parameters())) and stats["loss_bc"] == 0.0


def test_ranked_pull_shows_a_tenth_of_the_copy_set_per_update(monkeypatch):
    from optcg_ai import ppo
    seen = []

    def fake_ranked(net, copy, value, k, device):
        seen.append(k)
        return torch.zeros((), requires_grad=True), torch.zeros((), requires_grad=True)

    monkeypatch.setattr(ppo, "_ranked_losses", fake_ranked)
    torch.manual_seed(0)
    net = PolicyValueNet(DB.size, d=16, layers=1, heads=2)
    opt = torch.optim.Adam(net.parameters(), lr=1e-3)
    enc = _two_action_decision()
    ppo_update(net, opt, _batch(net, enc, n=5000), PPOConfig(), "cpu", ranked_copy=[(enc, 1)] * 11000,
               ranked_coef=0.1)
    assert 1100 <= sum(seen) <= 1100 + len(seen)


def test_winner_guess_only_copies_no_moves_and_keeps_the_value_sample_the_same_size(monkeypatch):
    from optcg_ai import ppo
    seen = []

    def fake_ranked(net, copy, value, k, device):
        seen.append((copy, value, k))
        return torch.zeros((), requires_grad=True), torch.zeros((), requires_grad=True)

    monkeypatch.setattr(ppo, "_ranked_losses", fake_ranked)
    torch.manual_seed(0)
    net = PolicyValueNet(DB.size, d=16, layers=1, heads=2)
    opt = torch.optim.Adam(net.parameters(), lr=1e-3)
    enc = _two_action_decision()
    results = [(enc, 1.0)] * 13000
    ppo_update(net, opt, _batch(net, enc, n=5000), PPOConfig(), "cpu", ranked_copy=[(enc, 1)] * 11000,
               ranked_value=results, ranked_coef=0.1, ranked_moves=False)
    assert seen and all(not copy and value is results for copy, value, _ in seen)
    assert 1100 <= sum(k for _, _, k in seen) <= 1100 + len(seen)


def _neutral(net, enc, n=16):
    logp, value = _policy(net, enc)
    return [Trajectory(player="p", steps=[Step(enc=enc, action=i % 2, logp=float(logp[i % 2]), value=value)],
                       reward=value) for i in range(n)]


def test_ranked_pull_moves_the_policy_toward_the_ranked_move():
    torch.manual_seed(0)
    net = PolicyValueNet(DB.size, d=32, layers=1, heads=2)
    opt = torch.optim.Adam(net.parameters(), lr=1e-3)
    enc = _two_action_decision()
    before = _policy(net, enc)[0][1].exp().item()
    for _ in range(25):
        ppo_update(net, opt, _neutral(net, enc), PPOConfig(epochs=4), "cpu", ranked_copy=[(enc, 1)] * 8,
                   ranked_coef=1.0, ranked_passes=4.0)
    assert _policy(net, enc)[0][1].exp().item() > before + 0.1


def test_ranked_value_moves_toward_the_result():
    torch.manual_seed(0)
    net = PolicyValueNet(DB.size, d=32, layers=1, heads=2)
    opt = torch.optim.Adam(net.parameters(), lr=1e-3)
    enc = _two_action_decision()
    before = _policy(net, enc)[1]
    for _ in range(25):
        ppo_update(net, opt, _neutral(net, enc), PPOConfig(epochs=4), "cpu", ranked_value=[(enc, 1.0)] * 8,
                   ranked_coef=1.0, ranked_passes=4.0)
    assert _policy(net, enc)[1] > before + 0.1


def test_winner_guess_only_moves_the_value_but_not_the_policy_toward_the_ranked_move():
    torch.manual_seed(0)
    net = PolicyValueNet(DB.size, d=32, layers=1, heads=2)
    opt = torch.optim.Adam(net.parameters(), lr=1e-3)
    enc = _two_action_decision()
    logp, before_v = _policy(net, enc)
    before_p = logp[1].exp().item()
    for _ in range(25):
        stats = ppo_update(net, opt, _neutral(net, enc), PPOConfig(epochs=4), "cpu", ranked_copy=[(enc, 1)] * 8,
                           ranked_value=[(enc, 1.0)] * 8, ranked_coef=1.0, ranked_passes=4.0, ranked_moves=False)
    logp, after_v = _policy(net, enc)
    assert after_v > before_v + 0.1 and stats["loss_ranked_pi"] == 0.0
    assert abs(logp[1].exp().item() - before_p) < 0.1


def test_no_ranked_step_without_self_play_games():
    torch.manual_seed(0)
    net = PolicyValueNet(DB.size, d=16, layers=1, heads=2)
    opt = torch.optim.Adam(net.parameters(), lr=1e-3)
    enc = _two_action_decision()
    before = [p.detach().clone() for p in net.parameters()]
    stats = ppo_update(net, opt, [], PPOConfig(), "cpu", ranked_copy=[(enc, 1)] * 50, ranked_value=[(enc, 1.0)] * 50,
                       ranked_coef=0.1)
    assert all(torch.equal(a, b) for a, b in zip(before, net.parameters()))
    assert stats["loss_ranked_pi"] == 0.0 and stats["loss_ranked_v"] == 0.0
