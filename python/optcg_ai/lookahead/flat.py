"""Step 1: the flat look-ahead. A few candidate moves are played out in the same guessed games; the net's pick is
replaced only when another candidate beats it by a margin and by several standard errors."""
from __future__ import annotations

import math
import statistics
import time
from collections.abc import Callable
from dataclasses import dataclass

from optcg_ai.lookahead.clock import Budget
from optcg_ai.lookahead.guesses import Guess, match_action
from optcg_ai.lookahead.players import Players
from optcg_ai.lookahead.playout import PASS_THROUGH, Cancelled, playout_many


@dataclass
class FlatConfig:
    k: int = 4
    block: int = 8
    margin: float = 0.05
    z: float = 2.0
    lethal_slack_games: int = 2
    lethal_worlds: int = 32
    node_cap: int = 5000
    min_override_worlds: int = 8  # no override or drop is decided on fewer paired worlds


@dataclass
class RootInfo:
    actions: list[dict]
    keep: list[int]       # offered() indices into `actions`
    probs: list[float]    # lined up with `keep`
    rocks_seat: int
    own_turn: bool

    @property
    def net_pick(self) -> int:
        return self.keep[max(range(len(self.keep)), key=self.probs.__getitem__)]


@dataclass
class CandidateStat:
    index: int      # bridge index
    mean: float     # mean value over the worlds this candidate was played in
    diff: float     # mean paired difference against the default
    se: float       # standard error of that difference
    passes: int


@dataclass
class SearchResult:
    pick: int
    default: int
    candidates: list[CandidateStat]
    passes: int
    worlds: int             # worlds every candidate was played out in
    worlds_mismatched: int  # dealt worlds where a candidate couldn't be matched
    overrode: bool
    worlds_failed: int = 0  # dealt worlds where a candidate's play-out failed


def _paired(a: dict[int, float], b: dict[int, float]) -> tuple[float, float, int]:
    """Mean and standard error of a - b over the worlds both have, and how many those are. Fewer than 2 worlds: the
    error is infinite."""
    diffs = [a[w] - b[w] for w in a if w in b]
    if not diffs:
        return 0.0, math.inf, 0
    mean = statistics.fmean(diffs)
    if len(diffs) < 2:
        return mean, math.inf, len(diffs)
    return mean, statistics.stdev(diffs) / math.sqrt(len(diffs)), len(diffs)


def _clearly_ahead(diff: float, se: float, n: int, cfg: FlatConfig) -> bool:
    """Whether a paired difference over n worlds is clear enough to act on: by the margin, by z standard errors, and
    over at least min_override_worlds worlds."""
    return n >= cfg.min_override_worlds and diff > cfg.margin and diff > cfg.z * se


def _candidates(root: RootInfo, cfg: FlatConfig, allowed: list[int] | None, must_keep: list[int] | None) -> list[int]:
    prob = dict(zip(root.keep, root.probs))
    base = list(root.keep if allowed is None else allowed)
    if len(base) > cfg.k:
        base = sorted(base, key=lambda i: -prob.get(i, 0.0))[:cfg.k]
    return base + [i for i in dict.fromkeys(must_keep or []) if i not in base]


def flat_search(root: RootInfo, deal_block: Callable[[int], list[Guess]], players: Players, budget: Budget,
                cfg: FlatConfig, allowed: list[int] | None = None, cancel: Callable[[], bool] = lambda: False,
                *, must_keep: list[int] | None = None) -> SearchResult:
    prob = dict(zip(root.keep, root.probs))
    cands = _candidates(root, cfg, allowed, must_keep)
    default = max(cands, key=lambda i: prob.get(i, 0.0))
    root_turn_player = root.rocks_seat if root.own_turn else 1 - root.rocks_seat
    timed = math.isfinite(budget.seconds_left())

    active = list(cands)
    values: dict[int, dict[int, float]] = {c: {} for c in cands}  # candidate -> world id -> value
    n_worlds = 0
    mismatched = 0
    failed = 0
    passes = 0
    world_id = 0
    last_block_seconds = 0.0
    first = True

    while len(active) > 1:
        if cancel():
            raise Cancelled()
        n = len(active)
        size = cfg.block
        if first:
            if not timed and n * size > budget.passes_left():
                size = budget.passes_left() // n
        elif timed:
            if not budget.left() or last_block_seconds > budget.seconds_left():
                break
        elif n * size > budget.passes_left():
            break
        if size < 1:
            break
        first = False

        started = time.monotonic()
        batch: list[Guess] = []
        owners: list[tuple[int, int]] = []  # (candidate, world id)
        for world in deal_block(size):
            copies = []
            try:
                for c in active:
                    g = world.copy()
                    d = g.next_decision()
                    i = None if d is None else match_action(d["actions"], root.actions[c])
                    if i is None:
                        break
                    g.apply(i)
                    copies.append(g)
            except PASS_THROUGH:
                raise
            except BaseException:  # the world's engine refused a candidate: its play-out failed
                failed += 1
                continue
            if len(copies) < len(active):
                mismatched += 1
                continue
            batch.extend(copies)
            owners.extend((c, world_id) for c in active)
            world_id += 1
        if not batch:
            break
        scores = playout_many(batch, players, root.rocks_seat, root_turn_player=root_turn_player, cancel=cancel)
        budget.spend(len(batch))
        passes += len(batch)
        last_block_seconds = time.monotonic() - started
        by_world: dict[int, dict[int, float | None]] = {}
        for (c, w), s in zip(owners, scores):
            by_world.setdefault(w, {})[c] = s
        used = 0
        for w, row in by_world.items():
            if None in row.values():  # a failed play-out: the world is left out for every candidate
                failed += 1
                continue
            for c, s in row.items():
                values[c][w] = s
            used += 1
        if not used:
            break
        n_worlds += used

        means = {c: statistics.fmean(values[c].values()) for c in active}
        leader = max(active, key=means.__getitem__)
        keep = []
        for c in active:
            if c == leader or c == default:
                keep.append(c)
                continue
            diff, se, worlds = _paired(values[leader], values[c])
            if not _clearly_ahead(diff, se, worlds, cfg):
                keep.append(c)
        active = keep

    stats = []
    paired_worlds = {}
    for c in cands:
        v = values[c]
        diff, se, paired_worlds[c] = (0.0, 0.0, len(v)) if c == default else _paired(v, values[default])
        stats.append(CandidateStat(c, statistics.fmean(v.values()) if v else 0.0, diff, se, len(v)))
    pick = default
    rivals = [s for s in stats if s.index != default and s.passes]
    if rivals:
        best = max(rivals, key=lambda s: s.diff)
        if _clearly_ahead(best.diff, best.se, paired_worlds[best.index], cfg):
            pick = best.index
    return SearchResult(pick, default, stats, passes, n_worlds, mismatched, pick != default, failed)
