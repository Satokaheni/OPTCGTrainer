"""Ranked-replay examples as training sets: one per player, with one game in ten held back for evaluation."""
from __future__ import annotations

import hashlib
import logging
import random
from dataclasses import dataclass, field
from pathlib import Path

import torch

from optcg_ai.cards import CardDB
from optcg_ai.encode import Encoded, collate
from optcg_ai.ranked_examples import audit_ok, load_examples

log = logging.getLogger(__name__)

LEADERS = {"rocks": "OP17-039", "buggy_user": "OP09-042"}


def held_back(game: str) -> bool:
    """One game in ten, by a stable hash of its id, never trains."""
    return int(hashlib.sha256(game.encode()).hexdigest()[:8], 16) % 10 == 0


@dataclass
class RankedSet:
    copy: list[tuple[Encoded, int]] = field(default_factory=list)
    copy_kind: list[str] = field(default_factory=list)
    value: list[tuple[Encoded, float]] = field(default_factory=list)
    held_copy: list[tuple[Encoded, int]] = field(default_factory=list)
    held_copy_kind: list[str] = field(default_factory=list)
    held_value: list[tuple[Encoded, float]] = field(default_factory=list)
    held_games: set[str] = field(default_factory=set)  # the held-back games this player's leader is in
    held_seats: set[tuple[str, int]] = field(default_factory=set)  # (game, seat) of the leader's held-back seats
    days: list[str] = field(default_factory=list)


def _split(rows: list[dict], players: dict[str, str]) -> dict[str, RankedSet]:
    out = {name: RankedSet() for name in players}
    by_leader = {leader: name for name, leader in players.items()}
    for r in rows:
        name = by_leader.get(r["leader"])
        if name is None:
            continue
        rs, held = out[name], held_back(r["game"])
        if held:
            rs.held_games.add(r["game"])
            rs.held_seats.add((r["game"], r["seat"]))
        if r["enc"].act_kind.shape[0] >= 1:
            (rs.held_value if held else rs.value).append((r["enc"], r["result"]))
        if r["label"] is not None and r["moves"] > 1:
            (rs.held_copy if held else rs.copy).append((r["enc"], r["label"]))
            (rs.held_copy_kind if held else rs.copy_kind).append(r["kind"])
    return out


def load_ranked(examples_dir: Path, db: CardDB, players: dict[str, str] = LEADERS,
                skipped: list[tuple[str, str]] | None = None) -> dict[str, RankedSet]:
    """Every day file that passed its audit as it is now; the others are skipped with a warning (and, if `skipped`
    is given, appended to it as (day, reason))."""
    out = {name: RankedSet() for name in players}
    for pt in sorted(Path(examples_dir).glob("2*.pt")):
        if not audit_ok(pt):
            log.warning("skipping ranked day %s: no clean audit matching the file", pt.stem)
            if skipped is not None:
                skipped.append((pt.stem, "no clean audit matching the file"))
            continue
        for name, got in _split(load_examples(pt, db), players).items():
            rs = out[name]
            for f in ("copy", "copy_kind", "value", "held_copy", "held_copy_kind", "held_value"):
                getattr(rs, f).extend(getattr(got, f))
            rs.held_games |= got.held_games
            rs.held_seats |= got.held_seats
            rs.days.append(pt.stem)
    return out


def agreement(net, copy: list[tuple[Encoded, int]], kinds: list[str], device="cpu",
              chunk: int = 256) -> dict[str, tuple[int, int]]:
    """Per decision kind (and "all"): (how often the favourite move is the ranked move, how many decisions)."""
    hits: dict[str, list[int]] = {"all": [0, 0]}
    was_training = net.training
    net.eval()
    try:
        with torch.no_grad():
            for start in range(0, len(copy), chunk):
                part = copy[start:start + chunk]
                logits, _ = net(collate([e for e, _ in part]).to(device))
                fav = logits.argmax(1).tolist()
                for (_, label), kind, f in zip(part, kinds[start:start + chunk], fav):
                    for key in (kind, "all"):
                        h = hits.setdefault(key, [0, 0])
                        h[0] += int(f == label)
                        h[1] += 1
    finally:
        net.train(was_training)
    return {k: (h[0], h[1]) for k, h in hits.items()}


def winner_rate(net, value: list[tuple[Encoded, float]], device="cpu", chunk: int = 256) -> float | None:
    """Share of decisions where the value has the winner's sign (a value of 0 counts as wrong); None if none."""
    right, n = winner_count(net, value, device, chunk)
    return right / n if n else None


def winner_count(net, value: list[tuple[Encoded, float]], device="cpu", chunk: int = 256) -> tuple[int, int]:
    """(decisions where the value has the winner's sign, decisions)."""
    right = 0
    was_training = net.training
    net.eval()
    try:
        with torch.no_grad():
            for start in range(0, len(value), chunk):
                part = value[start:start + chunk]
                _, v = net(collate([e for e, _ in part]).to(device))
                for x, (_, result) in zip(v.tolist(), part):
                    right += int(x * result > 0)
    finally:
        net.train(was_training)
    return right, len(value)


def measure(net, s: RankedSet, rng: random.Random, device="cpu") -> dict:
    """Agreement and winner rate on the held-back games and on an equal-sized sample of the training examples."""
    def sample(items, n):
        return rng.sample(range(len(items)), min(n, len(items)))

    ci = sample(s.copy, len(s.held_copy))
    vi = sample(s.value, len(s.held_value))
    return {
        "held": {"agree": agreement(net, s.held_copy, s.held_copy_kind, device),
                 "winner": winner_rate(net, s.held_value, device),
                 "winner_count": winner_count(net, s.held_value, device)},
        "train": {"agree": agreement(net, [s.copy[i] for i in ci], [s.copy_kind[i] for i in ci], device),
                  "winner": winner_rate(net, [s.value[i] for i in vi], device),
                  "winner_count": winner_count(net, [s.value[i] for i in vi], device)},
    }
