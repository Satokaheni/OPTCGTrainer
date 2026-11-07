"""Proximal Policy Optimization over self-play trajectories with a single terminal reward."""
from __future__ import annotations

from dataclasses import dataclass

import numpy as np
import torch

from optcg_ai.encode import Encoded, collate


@dataclass
class Step:
    enc: Encoded
    action: int
    logp: float   # log-probability of `action` under the policy that chose it
    value: float  # that policy's value estimate


@dataclass
class Trajectory:
    player: str
    steps: list[Step]
    reward: float  # +1 win, -1 loss, from this player's side


@dataclass
class PPOConfig:
    lr: float = 3e-4
    clip: float = 0.2
    epochs: int = 4
    minibatch: int = 1024
    ent_coef: float = 0.01
    vf_coef: float = 0.5
    max_grad_norm: float = 0.5
    gamma: float = 1.0
    lam: float = 0.95


def all_finite(stats: dict[str, float]) -> bool:
    """False if any PPO statistic is NaN or infinite (the update diverged)."""
    return all(np.isfinite(v) for v in stats.values())


def gae(values: np.ndarray, reward: float, gamma: float, lam: float) -> tuple[np.ndarray, np.ndarray]:
    """Advantages and returns for one trajectory whose only reward arrives after its last step."""
    n = len(values)
    adv = np.zeros(n, dtype=np.float64)
    running = 0.0
    for t in reversed(range(n)):
        next_value = values[t + 1] if t + 1 < n else 0.0
        r = reward if t == n - 1 else 0.0
        delta = r + gamma * next_value - values[t]
        running = delta + gamma * lam * running
        adv[t] = running
    return adv, adv + values


def ppo_update(net, opt, trajs: list[Trajectory], cfg: PPOConfig, device) -> dict[str, float]:
    """Run cfg.epochs of clipped-PPO minibatch updates on these trajectories; return mean stats."""
    steps, advs, rets = [], [], []
    for tr in trajs:
        if not tr.steps:
            continue
        a, r = gae(np.array([s.value for s in tr.steps]), tr.reward, cfg.gamma, cfg.lam)
        steps.extend(tr.steps)
        advs.extend(a)
        rets.extend(r)
    if not steps:
        return {k: 0.0 for k in ("loss_pi", "loss_v", "entropy", "approx_kl", "clip_frac")}
    adv = torch.tensor(advs, dtype=torch.float32)
    adv = (adv - adv.mean()) / (adv.std() + 1e-8) if len(adv) > 1 else adv
    ret = torch.tensor(rets, dtype=torch.float32)
    old_logp = torch.tensor([s.logp for s in steps], dtype=torch.float32)
    actions = torch.tensor([s.action for s in steps], dtype=torch.long)

    net.train()
    totals = {"loss_pi": 0.0, "loss_v": 0.0, "entropy": 0.0, "approx_kl": 0.0, "clip_frac": 0.0}
    batches = 0
    n = len(steps)
    for _ in range(cfg.epochs):
        order = torch.randperm(n)
        for start in range(0, n, cfg.minibatch):
            idx = order[start:start + cfg.minibatch]
            batch = collate([steps[i].enc for i in idx.tolist()]).to(device)
            logits, value = net(batch)
            logp_all = torch.log_softmax(logits, dim=1)
            logp = logp_all.gather(1, actions[idx].to(device).unsqueeze(1)).squeeze(1)
            probs = logp_all.exp()
            entropy = -(probs * logp_all.masked_fill(~batch.act_mask, 0.0)).sum(1).mean()
            ratio = torch.exp(logp - old_logp[idx].to(device))
            a = adv[idx].to(device)
            loss_pi = -torch.min(ratio * a, ratio.clamp(1 - cfg.clip, 1 + cfg.clip) * a).mean()
            loss_v = ((value - ret[idx].to(device)) ** 2).mean()
            loss = loss_pi + cfg.vf_coef * loss_v - cfg.ent_coef * entropy
            opt.zero_grad()
            loss.backward()
            torch.nn.utils.clip_grad_norm_(net.parameters(), cfg.max_grad_norm)
            opt.step()
            with torch.no_grad():
                totals["loss_pi"] += float(loss_pi)
                totals["loss_v"] += float(loss_v)
                totals["entropy"] += float(entropy)
                totals["approx_kl"] += float((old_logp[idx].to(device) - logp).mean())
                totals["clip_frac"] += float(((ratio - 1).abs() > cfg.clip).float().mean())
            batches += 1
    net.eval()
    return {k: v / max(batches, 1) for k, v in totals.items()}
