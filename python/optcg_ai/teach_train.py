"""Teach the net: fine-tune a copy of rocks@600 toward the look-ahead's recorded choices.

Arm A learns the look-ahead's pick (cross-entropy on `pick`). Arm B learns the shifted odds `scores_target` builds from
the net's own logits and the look-ahead's scores, with strength beta (KL to that target). Both add an anchor that keeps
the value head where rocks@600 had it. Training reads the store's training shards from a small rotating pool, so memory
stays flat however big the store is; held-out examples (deals 900-999) are only ever evaluated on."""
from __future__ import annotations

import argparse
import copy
import json
import random
import sys
import time
from collections import deque
from collections.abc import Sequence
from dataclasses import asdict, dataclass
from pathlib import Path

import torch
from torch import Tensor

from optcg_ai.cards import CardDB
from optcg_ai.encode import collate
from optcg_ai.engine_link import REPO
from optcg_ai.imitation import MAX_GRAD_NORM
from optcg_ai.lookahead.guesses import SeedStream
from optcg_ai.model import load, save
from optcg_ai.ranked_examples import load_examples
from optcg_ai.teach import PROTECTED, iter_store, scores_target

START_NET = REPO / "runs/rocks_v3/checkpoints/rocks@600.pt"
POOL_SHARDS = 3  # training shards held at once
ROTATE_EVERY = 100  # steps between swapping the oldest pooled shard for the next one
EVAL_BATCH = 256


@dataclass
class TrainConfig:
    lr: float = 3e-5  # Adam, for a 2.6M-parameter net already trained to 600 updates: small steps
    batch: int = 128
    anchor_weight: float = 1.0  # weight of MSE(value, value0) next to the arm's loss
    eval_every: int = 200  # steps between held-out evaluations
    patience: int = 5  # evals after the best one before stopping
    max_steps: int = 6000
    seed: int = 1
    device: str = "cpu"
    eval_size: int = 2000  # held-out examples in the curve's fixed subset (the final report uses all)


# ---- losses

def kl_loss(logits: Tensor, target: Tensor) -> Tensor:
    """Mean over the batch of sum(target * (log target - log_softmax(logits))), only where target > 0."""
    mask = target > 0
    logp = torch.log_softmax(logits, dim=1)
    t = torch.where(mask, target, torch.ones_like(target))
    lp = torch.where(mask, logp, torch.zeros_like(logp))
    return (torch.where(mask, target * (t.log() - lp), torch.zeros_like(target))).sum(1).mean()


def pick_loss(logits: Tensor, pick: Tensor) -> Tensor:
    return -torch.log_softmax(logits, dim=1).gather(1, pick.unsqueeze(1)).mean()


def batch_targets(rows: list[dict], arm: str, beta: float | None, width: int) -> Tensor:
    out = torch.zeros(len(rows), width)
    for i, r in enumerate(rows):
        if arm == "A":
            out[i, r["pick"]] = 1.0
        else:
            t = scores_target(r["logits0"], r["cand_idx"], r["cand_d"], r["cand_s"], r["dropped"], r["kind"],
                              r["pick"], beta)
            out[i, :len(t)] = t
    return out


def _arm_loss(arm: str, beta: float | None, rows: list[dict], logits: Tensor) -> Tensor:
    if arm == "A":
        return pick_loss(logits, torch.tensor([r["pick"] for r in rows], device=logits.device))
    return kl_loss(logits, batch_targets(rows, "B", beta, logits.shape[1]).to(logits.device))


def stop_step(curve: list[tuple[int, float]], patience: int) -> int | None:
    """The step with the lowest held-out loss, once `patience` evals have passed after it without a new low."""
    if not curve:
        return None
    best = min(range(len(curve)), key=lambda i: (curve[i][1], i))
    return curve[best][0] if len(curve) - 1 - best >= patience else None


# ---- held-out evaluation

@torch.no_grad()
def _evaluate(net, examples: list[dict], arm: str, beta: float | None, device: str = "cpu") -> dict:
    net.eval()
    loss = kl = drift = 0.0
    by_kind = {"scored": [0.0, 0], "forced_win": [0.0, 0]}
    hits = {"overruled": [0, 0], "forced_win_changed": [0, 0], "kept": [0, 0]}
    for start in range(0, len(examples), EVAL_BATCH):
        rows = examples[start:start + EVAL_BATCH]
        logits, value = net(collate([r["enc"] for r in rows]).to(device))
        logits, value = logits.cpu(), value.cpu()
        loss += float(_arm_loss(arm, beta, rows, logits)) * len(rows)
        for kind, acc in by_kind.items():
            idx = [i for i, r in enumerate(rows) if r["kind"] == kind]
            if idx:
                acc[0] += float(_arm_loss(arm, beta, [rows[i] for i in idx], logits[idx])) * len(idx)
                acc[1] += len(idx)
        p0 = torch.full((len(rows), logits.shape[1]), float("-inf"))
        for i, r in enumerate(rows):
            p0[i, :len(r["logits0"])] = r["logits0"]
        kl += float(kl_loss(logits, torch.softmax(p0, 1))) * len(rows)
        drift += float((value - torch.tensor([r["value0"] for r in rows])).abs().sum())
        for i, r in enumerate(rows):
            if r["kind"] == "scored" and r["pick"] != r["net_pick"]:
                key = "overruled"
            elif r["kind"] == "forced_win" and r["pick"] != r["net_pick"]:
                key = "forced_win_changed"
            else:
                key = "kept"
            hits[key][0] += int(logits[i].argmax()) == r["pick"]
            hits[key][1] += 1
    n = len(examples)
    return {"loss": loss / n, **{f"loss_{k}": (t / c if c else None) for k, (t, c) in by_kind.items()},
            "kl_from_start": kl / n,
            **{f"agree_{k}": (h / t if t else None) for k, (h, t) in hits.items()},
            "value_drift": drift / n, "n": n}


def _heldout(store: Path, db: CardDB) -> list[dict]:
    return [e for shard in iter_store(store, db, heldout=True) for e in shard]


def heldout_report(net, store: Path, db: CardDB, arm: str, beta: float | None) -> dict:
    return _evaluate(net, _heldout(store, db), arm, beta)


# ---- training

def _check_out(out: Path) -> None:
    path = Path(out).absolute().resolve()
    for p in PROTECTED:
        if path == p or p in path.parents:
            raise ValueError(f"{out} is inside {p}, which is read-only")
    for p in (path, path.with_suffix(".json")):
        if p.exists():
            raise ValueError(f"{p} already exists; pick a new name")


def fine_tune(arm: str, beta: float | None, store: Path, out: Path, cfg: TrainConfig, steps: int | None) -> dict:
    if arm not in ("A", "B"):
        raise ValueError(f"arm must be A or B, not {arm!r}")
    if arm == "B" and beta is None:
        raise ValueError("arm B needs beta")
    out, store = Path(out), Path(store)
    _check_out(out)
    counts_path = store / "counts.json"
    if not counts_path.exists():
        raise ValueError(f"{store} has no counts.json: the store build did not finish")
    store_counts = json.loads(counts_path.read_text())["all"]
    db = CardDB.from_dump(REPO / "data" / "cards_dump.jsonl")
    net = load(START_NET, db.size).to(cfg.device)
    seeds = SeedStream(cfg.seed)
    held = _heldout(store, db)
    if not held:
        raise ValueError(f"{store} has no held-out examples")
    subset_rng = random.Random(seeds.next())  # same subset for every arm given the same seed
    subset = subset_rng.sample(held, min(cfg.eval_size, len(held)))
    rng = random.Random(seeds.next())
    shards = sorted(store.glob("*/*.pt"))
    if not shards:
        raise ValueError(f"{store} has no shards")
    order: deque[Path] = deque()
    shards_seen: list[str] = []
    drawn: set[tuple[str, int]] = set()

    def next_shard() -> list[dict]:
        empty = 0
        while True:
            if not order:
                fresh = list(shards)
                rng.shuffle(fresh)
                order.extend(fresh)
            path = order.popleft()
            rows = [e for e in load_examples(path, db) if not e["heldout"]]
            if rows:
                name = f"{path.parent.name}/{path.stem}"
                for i, row in enumerate(rows):
                    row["_src"] = (name, i)
                if name not in shards_seen:
                    shards_seen.append(name)
                return rows
            empty += 1
            if empty >= len(shards):
                raise ValueError(f"{store} has no training examples (only held-out ones)")

    pool: deque[list[dict]] = deque(next_shard() for _ in range(min(POOL_SHARDS, len(shards))))
    opt = torch.optim.Adam(net.parameters(), lr=cfg.lr)
    limit = cfg.max_steps if steps is None else steps
    curve: list[tuple[int, float]] = []
    reports: list[dict] = []
    best_state, best_loss, best_step, stopped = None, float("inf"), 0, "steps"
    t0 = time.time()
    step = 0

    def evaluate_at(at: int) -> dict:
        rep = _evaluate(net, subset, arm, beta, cfg.device)
        curve.append((at, rep["loss"]))
        reports.append({"step": at, **rep})
        return rep

    rep0 = evaluate_at(0)  # the start net: lets the stop rule pick step 0 when training never helps
    if steps is None:
        best_loss, best_step = rep0["loss"], 0
        best_state = copy.deepcopy(net.state_dict())
    print(f"step 0: heldout {rep0['loss']:.4f}", flush=True)
    while step < limit:
        if step and step % ROTATE_EVERY == 0 and len(shards) > len(pool):
            pool.popleft()
            pool.append(next_shard())
        flat = [r for shard in pool for r in shard]
        rows = [flat[rng.randrange(len(flat))] for _ in range(cfg.batch)]
        drawn.update(r["_src"] for r in rows)
        del flat
        net.train()
        logits, value = net(collate([r["enc"] for r in rows]).to(cfg.device))
        v0 = torch.tensor([r["value0"] for r in rows], device=cfg.device)
        loss = _arm_loss(arm, beta, rows, logits) + cfg.anchor_weight * torch.mean((value - v0) ** 2)
        opt.zero_grad()
        loss.backward()
        torch.nn.utils.clip_grad_norm_(net.parameters(), MAX_GRAD_NORM)
        opt.step()
        step += 1
        if step % cfg.eval_every == 0:
            rep = evaluate_at(step)
            print(f"step {step}: loss {loss.item():.4f} heldout {rep['loss']:.4f} kl {rep['kl_from_start']:.4f} "
                  f"{time.time() - t0:.0f}s", flush=True)
            if steps is None:
                if rep["loss"] < best_loss:
                    best_loss, best_step = rep["loss"], step
                    best_state = copy.deepcopy(net.state_dict())
                if stop_step(curve, cfg.patience) is not None:
                    stopped = "patience"
                    break
    if steps is None:
        net.load_state_dict(best_state)
        stopped = stopped if stopped == "patience" else "max_steps"
        saved_step = best_step
    else:
        saved_step = step
    out.parent.mkdir(parents=True, exist_ok=True)
    save(net.cpu(), out)
    result = {"arm": arm, "beta": beta, "store": str(store), "out": str(out), "config": asdict(cfg),
              "steps": step, "saved_step": saved_step, "best_step": saved_step, "stopped": stopped,
              "curve": [list(c) for c in curve], "reports": reports,
              "store_counts": store_counts, "shards_seen": shards_seen, "examples_seen": len(drawn),
              "final": _evaluate(net, held, arm, beta), "eval_subset": len(subset)}
    out.with_suffix(".json").write_text(json.dumps(result, indent=1))
    return result


def _main(argv: Sequence[str] | None = None) -> int:
    d = TrainConfig()
    ap = argparse.ArgumentParser(prog="optcg_ai.teach_train")
    ap.add_argument("--arm", choices=("A", "B"), required=True)
    ap.add_argument("--beta", type=float)
    ap.add_argument("--store", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--steps", type=int)
    ap.add_argument("--lr", type=float, default=d.lr)
    ap.add_argument("--batch", type=int, default=d.batch)
    ap.add_argument("--anchor-weight", type=float, default=d.anchor_weight)
    ap.add_argument("--eval-every", type=int, default=d.eval_every)
    ap.add_argument("--patience", type=int, default=d.patience)
    ap.add_argument("--max-steps", type=int, default=d.max_steps)
    ap.add_argument("--seed", type=int, default=d.seed)
    a = ap.parse_args(argv)
    cfg = TrainConfig(lr=a.lr, batch=a.batch, anchor_weight=a.anchor_weight, eval_every=a.eval_every,
                      patience=a.patience, max_steps=a.max_steps, seed=a.seed)
    got = fine_tune(a.arm, a.beta, a.store, a.out, cfg, a.steps)
    print(json.dumps({k: got[k] for k in ("arm", "beta", "steps", "saved_step", "stopped", "final")}))
    return 0


if __name__ == "__main__":
    sys.exit(_main())
