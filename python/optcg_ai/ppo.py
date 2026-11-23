"""Proximal Policy Optimization over self-play trajectories with a single terminal reward."""
from __future__ import annotations

import math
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


def _bc_loss(net, imitation, k: int, device) -> torch.Tensor:
    """Cross-entropy on k sampled imitation examples: the chosen action of each, against the legal ones."""
    idx = torch.randint(len(imitation), (k,)).tolist()
    batch = collate([imitation[i][0] for i in idx]).to(device)
    labels = torch.tensor([imitation[i][1] for i in idx], dtype=torch.long, device=device)
    logits, _ = net(batch)
    return -torch.log_softmax(logits, dim=1).gather(1, labels.unsqueeze(1)).mean()


def _ranked_losses(net, copy, value, k: int, device) -> tuple[torch.Tensor, torch.Tensor]:
    """(cross-entropy on k sampled ranked decisions, mean squared error of the value on k sampled ranked results).

    Each side does its own forward pass; an empty list gives a zero tensor."""
    zero = torch.zeros((), device=device)
    pi, v = zero, zero
    if copy:
        idx = torch.randint(len(copy), (k,)).tolist()
        batch = collate([copy[i][0] for i in idx]).to(device)
        labels = torch.tensor([copy[i][1] for i in idx], dtype=torch.long, device=device)
        logits, _ = net(batch)
        pi = -torch.log_softmax(logits, dim=1).gather(1, labels.unsqueeze(1)).mean()
    if value:
        idx = torch.randint(len(value), (k,)).tolist()
        batch = collate([value[i][0] for i in idx]).to(device)
        results = torch.tensor([value[i][1] for i in idx], dtype=torch.float32, device=device)
        _, val = net(batch)
        v = ((val - results) ** 2).mean()
    return pi, v


def ppo_update(net, opt, trajs: list[Trajectory], cfg: PPOConfig, device,
               imitation: list | None = None, imitation_coef: float = 0.0,
               imitation_passes: float = 1.0,
               ranked_copy: list | None = None, ranked_value: list | None = None, ranked_coef: float = 0.0,
               ranked_passes: float = 0.1, ranked_moves: bool = True) -> dict[str, float]:
    """Run cfg.epochs of clipped-PPO minibatch updates on these trajectories; return mean stats.

    With `imitation` (Zach's decisions as (Encoded, chosen index)) and a positive coefficient, every minibatch also
    adds imitation_coef x cross-entropy on a sample of them, sized so the whole update shows each decision about
    `imitation_passes` times: self-play keeps pulling Buggy toward his play while the update's own games keep it
    playing well. Copying never happens on its own: with no trajectories there is no update at all (copy-only steps
    made Buggy close to random in the first play batch).

    `ranked_copy` (ranked players' decisions as (Encoded, chosen index)) and `ranked_value` (Encoded, game result
    +-1) work the same way with `ranked_coef`: each minibatch adds ranked_coef x cross-entropy on the copy sample and
    ranked_coef x vf_coef x squared error on the value sample, sized so the update shows the copy set about
    `ranked_passes` times (the value sample gets the same count). With `ranked_moves` False only the value side
    trains (the winner guess): no cross-entropy, and the value sample keeps the size the copy set gives it."""
    use_bc = bool(imitation) and imitation_coef > 0
    use_ranked = (bool(ranked_copy) or bool(ranked_value)) and ranked_coef > 0
    steps, advs, rets = [], [], []
    for tr in trajs:
        if not tr.steps:
            continue
        a, r = gae(np.array([s.value for s in tr.steps]), tr.reward, cfg.gamma, cfg.lam)
        steps.extend(tr.steps)
        advs.extend(a)
        rets.extend(r)
    if not steps:
        return {k: 0.0 for k in ("loss_pi", "loss_v", "entropy", "approx_kl", "clip_frac", "loss_bc",
                                      "loss_ranked_pi", "loss_ranked_v")}
    minibatch_steps = cfg.epochs * math.ceil(len(steps) / cfg.minibatch)
    bc_k = max(1, math.ceil(imitation_passes * len(imitation) / minibatch_steps)) if use_bc else 0
    ranked_k = (max(1, math.ceil(ranked_passes * len(ranked_copy or ranked_value) / minibatch_steps))
                if use_ranked else 0)
    adv = torch.tensor(advs, dtype=torch.float32)
    if len(adv) > 1:
        adv = (adv - adv.mean()) / (adv.std() + 1e-8)
    ret = torch.tensor(rets, dtype=torch.float32)
    old_logp = torch.tensor([s.logp for s in steps], dtype=torch.float32)
    actions = torch.tensor([s.action for s in steps], dtype=torch.long)

    net.train()
    totals = {"loss_pi": 0.0, "loss_v": 0.0, "entropy": 0.0, "approx_kl": 0.0, "clip_frac": 0.0, "loss_bc": 0.0,
              "loss_ranked_pi": 0.0, "loss_ranked_v": 0.0}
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
            if use_bc:
                bc = _bc_loss(net, imitation, bc_k, device)
                loss = loss + imitation_coef * bc
                totals["loss_bc"] += bc.item()
            if use_ranked:
                r_pi, r_v = _ranked_losses(net, ranked_copy if ranked_moves else None, ranked_value, ranked_k, device)
                loss = loss + ranked_coef * (r_pi + cfg.vf_coef * r_v)
                totals["loss_ranked_pi"] += r_pi.item()
                totals["loss_ranked_v"] += r_v.item()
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
