"""Measurements for the look-ahead: win rates and whether two of them agree, the leaf check (does the stopping-point
score predict the real outcome?), the knob rules read off it, a speed measurement, and a report writer.

`leaf_check` and `speed` play plain net-vs-net games on the engine through `optcg_ai.engine_games` (which, outside this
package, is the referee that reads the real game). They plug a measuring stand-in into that module's agent slot: it is
handed the same `DecisionContext` a look-ahead agent gets (the acting seat's view and a `SeatOnly` source), so this
module only ever sees seat copies.
"""
from __future__ import annotations

import json
import logging
import math
import os
import random
import statistics
import tempfile
import time
from pathlib import Path

import numpy as np
import torch

from optcg_ai import engine_games
from optcg_ai.engine_games import GUESS_CHECKPOINT, REPO, AgentSpec, require_engine
from optcg_ai.lookahead.agent import Choice, DecisionContext
from optcg_ai.lookahead.flat import FlatConfig
from optcg_ai.lookahead.guesses import Guess, SeedStream, deal, match_action
from optcg_ai.lookahead import lethal
from optcg_ai.lookahead.lethal import defensive, offensive
from optcg_ai.lookahead.players import NetPlayers, forward
from optcg_ai.lookahead.playout import PASS_THROUGH, Horizon, playout_many

log = logging.getLogger(__name__)

ROCKS_CHECKPOINT = REPO / "runs" / "rocks_v3" / "checkpoints" / "rocks@600.pt"
HUNTER_CHECKPOINT = REPO / "runs" / "hunter_v2" / "checkpoints" / "buggy_user@150.pt"
TYPES = ("own", "block", "counter")
BINS = 5
WORLD_OPTIONS = (16, 32, 64)
SD_TARGET = 0.05
MARGIN_FLOOR = 0.05
DEFAULT_SLACK = 2
NODE_CAP = 5000


# win rates

def rate(results: list[dict], side: str) -> tuple[float, int, float]:
    """(rate, n, standard error) of `side` ("a" or "b") over the games that have a winner. Capped, no-result and error
    rows (winner None) are left out of both the rate and n."""
    if side not in ("a", "b"):
        raise ValueError(f"side must be 'a' or 'b', not {side!r}")
    finished = [r for r in results if r["winner"] is not None]
    n = len(finished)
    if n == 0:
        return math.nan, 0, math.nan
    wins = sum((r["winner"] == r["a_seat"]) == (side == "a") for r in finished)
    p = wins / n
    return p, n, math.sqrt(p * (1 - p) / n)


def agree(p1: float, n1: int, p2: float, n2: int) -> tuple[float, float, bool]:
    """(p1 - p2, its standard error, whether the two rates agree: |difference| <= 2 standard errors)."""
    diff = p1 - p2
    se = math.sqrt(p1 * (1 - p1) / n1 + p2 * (1 - p2) / n2)
    return diff, se, abs(diff) <= 2 * se


# the report

def write_report(path: Path, title: str, sections: list[tuple[str, str]]) -> None:
    """A Markdown file: the title, then each (heading, body) as a section."""
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    text = f"# {title}\n" + "".join(f"\n## {heading}\n\n{body.strip()}\n" for heading, body in sections)
    tmp = path.with_suffix(path.suffix + ".tmp")
    tmp.write_text(text)
    os.replace(tmp, path)


# decision types

def decision_type(state: dict, rocks_seat: int) -> str | None:
    """`own` on Rocks's turn, `block` and `counter` on Zach's turn (read off the phase: the sim's blocker steps and
    the counter step); None for anything else (the mulligan, a Life trigger on Zach's turn, ...), which is not measured."""
    if state.get("turn") == 0:
        return None
    if state["turn_player"] == rocks_seat:
        return "own"
    phase = state.get("phase", "")
    if "Counter" in phase:
        return "counter"
    if "Blocker" in phase:
        return "block"
    return None


# the plain games the measurements ride on

class _MeasuringAgent:
    """Stands in for a look-ahead agent in engine_games: plays Rocks's greedy net move, and at every `every`-th
    measurable Rocks decision hands the decision to `observe`. Nothing it does changes the move played."""

    def __init__(self, runner, every: int, seed: int):
        self.runner, self.every = runner, every
        self.rocks_net = runner.net(ROCKS_CHECKPOINT)
        self.buggy_net = runner.net(GUESS_CHECKPOINT)
        self.stream = SeedStream(random.Random(f"measure:{seed}").getrandbits(62))  # its own, never the game's seed
        self.seen = 0
        self.errors: list[str] = []
        self.measured = {t: 0 for t in TYPES}

    def begin_game(self, worker: int) -> None:
        self.seen = 0

    def end_game(self, worker: int) -> None:
        pass

    def decide(self, worker: int, ctx: DecisionContext) -> Choice:
        logits, values = forward(self.rocks_net, [ctx.enc])
        probs = torch.softmax(logits[0, :len(ctx.keep)], dim=0).tolist()
        idx = max(range(len(probs)), key=probs.__getitem__)
        kind = decision_type(ctx.decision.state, ctx.rocks_seat)
        if kind is not None and len(ctx.keep) > 1:
            self.seen += 1
            if self.seen % self.every == 0:
                try:
                    self.measured[kind] += 1
                    self.observe(ctx, kind, probs, idx)
                except PASS_THROUGH:
                    raise
                except BaseException as e:  # a failed measurement never changes the game
                    log.exception("measurement failed")
                    self.errors.append(f"{type(e).__name__}: {str(e)[:200]}")
        return Choice(idx, math.log(max(probs[idx], 1e-12)), float(values[0]), {})

    def players(self, ctx: DecisionContext) -> NetPlayers:
        return NetPlayers(self.rocks_net, self.buggy_net, self.runner.db, ctx.decks, ctx.rocks_seat,
                          self.stream.next(), rocks_greedy=True)

    def observe(self, ctx: DecisionContext, kind: str, probs: list[float], idx: int) -> None:
        raise NotImplementedError


def _play_games(agent_factory, games: int, seed: int, out: Path, every: int):
    """Rocks@600 (greedy) against hunter@150 on the engine, `games` games, with the measuring agent in Rocks's slot.
    Returns (results rows, the agent)."""
    require_engine()  # without the wheel every game would be an error row
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    rocks = AgentSpec("net", ROCKS_CHECKPOINT, "rocks", greedy=True)
    hunter = AgentSpec("net", HUNTER_CHECKPOINT, "buggy_user")
    threads = torch.get_num_threads()
    torch.set_num_threads(1)
    try:
        runner = engine_games._Runner(rocks, hunter, seed, out, GUESS_CHECKPOINT)
        agent = agent_factory(runner, every, seed)
        runner.agents[0] = agent
        rows = []
        with (out / "results.jsonl").open("w") as f:
            for i in range(games):
                row = engine_games.play_safely(runner, i)
                rows.append(row)
                f.write(json.dumps(row) + "\n")
    finally:
        torch.set_num_threads(threads)
    return rows, agent


def _play_move(g: Guess, root_actions: list[dict], move: int) -> bool:
    """Play the live move `root_actions[move]` in the guess, found the way the flat search finds it (`match_action`
    on the guess's own decision). False, with nothing played, when the guess has no such move. An engine error is not
    caught here: it ends the measurement of this decision and is counted in `errors`."""
    d = g.next_decision()
    i = None if d is None else match_action(d["actions"], root_actions[move])
    if i is None:
        return False
    g.apply(i)
    return True


def _candidate_batch(world: Guess, root_actions: list[dict], cands: list[int]) -> list[Guess] | None:
    """One copy of the world per candidate with that candidate played, or None if one can't be matched."""
    copies = []
    for c in cands:
        g = world.copy()
        if not _play_move(g, root_actions, c):
            return None
        copies.append(g)
    return copies


# the leaf check

class _LeafAgent(_MeasuringAgent):
    def __init__(self, runner, every: int, seed: int, worlds: int, set_size: int):
        super().__init__(runner, every, seed)
        self.worlds, self.set_size = worlds, set_size
        self.worlds_path = Path(runner.out_dir) / "leaf_worlds.jsonl"
        self.sets_path = Path(runner.out_dir) / "leaf_sets.jsonl"
        self.worlds_path.write_text("")
        self.sets_path.write_text("")
        self.world_rows: list[dict] = []
        self.set_rows: list[dict] = []
        self.unmatched = {t: {"leaf": 0, "candidates": 0} for t in TYPES}  # copies dropped before any play-out

    def observe(self, ctx: DecisionContext, kind: str, probs: list[float], idx: int) -> None:
        """Measure the decision, then append its rows to the files and flush, so a crash keeps what is done."""
        worlds_before, sets_before = len(self.world_rows), len(self.set_rows)
        try:
            self._observe(ctx, kind, probs, idx)
        finally:  # the rows of a decision that failed half-way are kept too: they are all real measurements
            for path, rows in ((self.worlds_path, self.world_rows[worlds_before:]),
                               (self.sets_path, self.set_rows[sets_before:])):
                if rows:
                    with path.open("a") as f:
                        f.write("".join(json.dumps(r) + "\n" for r in rows))
                        f.flush()

    def _observe(self, ctx: DecisionContext, kind: str, probs: list[float], idx: int) -> None:
        d = ctx.decision
        seat = ctx.rocks_seat
        root_turn_player = seat if d.state["turn_player"] == seat else 1 - seat
        tracker = ctx.tracker.redacted(seat)
        players = self.players(ctx)
        where = {"game": d.game, "step": d.step, "type": kind}

        # 1. the leaf: each copy takes the net's own move, is scored at the stopping point, then the SAME copy
        #    is played on to the end
        worlds = deal(ctx.source, seat, [self.stream.next() for _ in range(self.worlds)], tracker)
        matched = [g for g in worlds if _play_move(g, d.actions, ctx.keep[idx])]
        self.unmatched[kind]["leaf"] += len(worlds) - len(matched)  # left out: they never play the net's move
        worlds = matched
        scores = playout_many(worlds, players, seat, root_turn_player=root_turn_player) if worlds else []
        outcomes = playout_many(worlds, players, seat, Horizon.GAME_END) if worlds else []
        for w, (s, o) in enumerate(zip(scores, outcomes)):
            if s is not None and o is not None:
                self.world_rows.append({**where, "world": w, "score": s, "outcome": o})

        # 2. the top-2 candidates on two disjoint sets of worlds
        order = sorted(range(len(probs)), key=lambda j: -probs[j])[:2]
        cands = [ctx.keep[j] for j in order]
        S = self.set_size
        dealt = deal(ctx.source, seat, [self.stream.next() for _ in range(2 * S)], tracker)
        sets = [dealt[:S], dealt[S:]]
        valid: list[list[tuple[float, float]]] = []  # per set: (score of cand 0, score of cand 1) per good world
        for members in sets:
            batch, owners = [], []
            for w, world in enumerate(members):
                copies = _candidate_batch(world, d.actions, cands)
                if copies is None:  # a candidate can't be played in this world: the world is left out for both
                    self.unmatched[kind]["candidates"] += 1
                    continue
                batch.extend(copies)
                owners.append(w)
            got = playout_many(batch, players, seat, root_turn_player=root_turn_player) if batch else []
            pairs = [(got[2 * j], got[2 * j + 1]) for j in range(len(owners))]
            valid.append([(a, b) for a, b in pairs if a is not None and b is not None])
        if not all(valid):
            return
        row = {**where, "var": {}, "best": [], "forced_diffs": [], "forced_unknown": []}
        for v in valid:
            wins = [sum(a > b for a, b in v), sum(b > a for a, b in v)]
            row["best"].append(None if wins[0] == wins[1] else int(wins[1] > wins[0]))
        for c in range(2):
            means = [statistics.fmean(p[c] for p in v) for v in valid]
            row["var"].setdefault(str(S), []).append(statistics.variance(means))
            halves = [part for v in valid if len(v) >= 2 for part in (v[:len(v) // 2], v[len(v) // 2:])]
            if len(halves) == 4:
                row["var"].setdefault(str(S // 2), []).append(
                    statistics.variance([statistics.fmean(p[c] for p in h) for h in halves]))
        if kind != "own":  # Zach's forced wins after each candidate, per set (the lethal check's defensive counts)
            results = [defensive(cands, d.actions, members, seat, NODE_CAP, DEFAULT_SLACK) for members in sets]
            row["forced_diffs"], row["forced_unknown"] = _forced_diffs(results, cands)
        self.set_rows.append(row)


def _forced_diffs(results: list, cands: list[int]) -> tuple[list[int], list[int]]:
    """Per candidate: the difference between the two world sets in Zach's forced-win count, from known results only
    (a search that hit the cap counts for neither), and, beside it, how many of the candidate's searches hit the cap
    over both sets. A difference with unknowns beside it is a lower bound, so the lethal-slack knob read off these
    is biased low by as much as the unknowns say."""
    a, b = results
    diffs = [abs(a.counts[c] - b.counts[c]) for c in cands]
    unknown = [a.unknown_by_option[c] + b.unknown_by_option[c] for c in cands]
    return diffs, unknown


def calibration(pairs: list[tuple[float, float]]) -> list[dict]:
    """Five equal bins over [-1, 1] of the score: how many worlds, their mean score, their mean outcome."""
    out = []
    for b in range(BINS):
        lo, hi = -1 + 2 * b / BINS, -1 + 2 * (b + 1) / BINS
        inside = [(s, o) for s, o in pairs if lo <= s < hi or (b == BINS - 1 and s == hi)]
        cell = {"lo": lo, "hi": hi, "center": (lo + hi) / 2, "n": len(inside), "mean_score": None,
                "mean_outcome": None, "error": None}
        if inside:
            cell["mean_score"] = statistics.fmean(s for s, _ in inside)
            cell["mean_outcome"] = statistics.fmean(o for _, o in inside)
            cell["error"] = abs(cell["mean_score"] - cell["mean_outcome"])
        out.append(cell)
    return out


def _rms(values: list[float]) -> float | None:
    return math.sqrt(statistics.fmean(values)) if values else None


def _summarize(world_rows: list[dict], set_rows: list[dict], set_size: int, decisions: int,
               unmatched: dict[str, int]) -> dict:
    pairs = [(r["score"], r["outcome"]) for r in world_rows]
    var: dict[str, list[float]] = {}
    for r in set_rows:
        for size, vs in r["var"].items():
            var.setdefault(size, []).extend(vs)
    sd = {size: _rms(vs) for size, vs in var.items()}
    if str(set_size) in sd and sd[str(set_size)] is not None:  # not measured: the two sets doubled (SD falls as 1/sqrt n)
        sd[str(2 * set_size)] = sd[str(set_size)] / math.sqrt(2)
    decisive = [b for r in set_rows for b in r["best"] if b is not None]
    both = [r["best"] for r in set_rows if None not in r["best"]]
    return {
        "n_decisions": decisions,
        "n_worlds": len(pairs),
        "n_set_decisions": len(set_rows),
        "unmatched_leaf": unmatched["leaf"],  # leaf copies without the net's move: dropped before the play-out
        "unmatched_candidates": unmatched["candidates"],  # candidate-set worlds where a candidate had no match
        "accuracy": statistics.fmean((s > 0) == (o > 0) for s, o in pairs) if pairs else None,
        "calibration": calibration(pairs),
        "worlds_sd": sd,
        "worlds_sd_extrapolated": [str(2 * set_size)] if str(2 * set_size) in sd else [],
        "majority_best": len(decisive) / (2 * len(set_rows)) if set_rows else None,
        "sets_agree": statistics.fmean(a == b for a, b in both) if both else None,
        "forced_diffs": [x for r in set_rows for x in r["forced_diffs"]],
        "forced_unknown": [x for r in set_rows for x in r["forced_unknown"]],  # beside forced_diffs, same order
    }


def leaf_check(games: int, every: int, worlds: int, seed: int, out: Path, set_size: int = 32) -> dict:
    """Does the stopping-point score predict the real outcome?

    Plays `games` plain engine games, Rocks@600 (greedy) against hunter@150. At every `every`-th measurable Rocks
    decision (own turn, block, counter) it deals `worlds` seat copies from its own SeedStream, plays the net's move in
    each, scores each at the look-ahead's stopping point, then plays that same copy on to the end for the outcome. The
    baseline game goes on with its own move. For the net's top-2 candidates it also scores two disjoint sets of
    `set_size` worlds (32 in the brief).

    `out` is a directory, new or empty (one that already holds files is refused: the run would overwrite its
    `results.jsonl` and game records). It gets `results.jsonl`, the game records, `leaf_worlds.jsonl` and
    `leaf_sets.jsonl` (each decision's rows appended and flushed as it is measured, so a crash keeps them) and, at the
    end, `leaf_check.json`. Returns the summary: `types` holds `own`, `block`, `counter` and `all`, each with accuracy (sign of score
    against outcome), calibration in 5 bins, `worlds_sd` (the SD between world sets of a candidate's mean, by set
    size: the measured sizes are `set_size // 2` and `set_size`; twice that is `set_size` scaled by 1/sqrt 2),
    `majority_best`, `sets_agree` and `forced_diffs` (Zach's forced-win count on known results, set against set; block and counter
    decisions only), with `forced_unknown` beside it (the searches that hit the cap, per candidate)."""
    require_engine()
    out = Path(out)
    if out.exists() and (not out.is_dir() or any(out.iterdir())):
        raise ValueError(f"leaf_check: {out} is not an empty directory; give it a new or empty one (it would overwrite "
                         f"results.jsonl and the game records)")
    rows, agent = _play_games(lambda runner, ev, sd: _LeafAgent(runner, ev, sd, worlds, set_size),
                              games, seed, out, every)
    types = {}
    for t in TYPES:
        types[t] = _summarize([r for r in agent.world_rows if r["type"] == t],
                              [r for r in agent.set_rows if r["type"] == t], set_size, agent.measured[t],
                              agent.unmatched[t])
    types["all"] = _summarize(agent.world_rows, agent.set_rows, set_size, sum(agent.measured.values()),
                              {k: sum(agent.unmatched[t][k] for t in TYPES) for k in ("leaf", "candidates")})
    leaf = {"games": games, "every": every, "worlds": worlds, "set_size": set_size, "seed": seed,
            "errors": len(agent.errors), "error_messages": agent.errors[:10],
            "finished": rate(rows, "a")[1], "types": types}
    (out / "leaf_check.json").write_text(json.dumps(leaf, indent=1, allow_nan=False))
    return leaf


# the knob rules

def knobs_from(leaf: dict) -> dict:
    """The three knob rules, read off the leaf check's pooled (`all`) numbers. Anything the leaf lacks is named in
    `notes`: worlds then falls back to the largest option (64), margin to its floor (0.05), lethal slack to 2."""
    pooled = leaf["types"]["all"]
    notes: list[str] = []

    sd = pooled.get("worlds_sd") or {}
    worlds = None
    for n in WORLD_OPTIONS:
        if sd.get(str(n)) is not None and sd[str(n)] <= SD_TARGET:
            worlds = n
            break
    if worlds is None:
        worlds = WORLD_OPTIONS[-1]
        measured = [n for n in WORLD_OPTIONS if sd.get(str(n)) is not None]
        notes.append(f"worlds: no size reached a between-set SD of {SD_TARGET} "
                     f"({'measured ' + ', '.join(f'{n}: {sd[str(n)]:.3f}' for n in measured) if measured else 'none measured'}); "
                     f"took the largest option, {worlds}")

    errors = [b["error"] for b in pooled.get("calibration") or [] if b.get("n") and b.get("error") is not None
              and abs(b["center"]) < 0.5]
    if errors:
        margin = max(MARGIN_FLOOR, statistics.fmean(errors))
    else:
        margin = MARGIN_FLOOR
        notes.append(f"margin: no calibration bin with |score| < 0.5 had worlds; took the floor, {MARGIN_FLOOR}")

    diffs = pooled.get("forced_diffs") or []
    if diffs:
        slack = math.ceil(round(float(np.percentile(diffs, 95)), 9))
    else:
        slack = DEFAULT_SLACK
        notes.append(f"lethal slack: no forced-win count differences measured; kept the current {DEFAULT_SLACK}")
    return {"worlds": worlds, "margin": margin, "lethal_slack": slack, "notes": notes}


# speed

class _Timer:
    def __init__(self):
        self.engine = 0.0


class _TimedGame:
    """A guessed game that adds the time of each engine call (decision, apply, winner, copy) to a shared timer."""

    def __init__(self, game, timer: _Timer):
        self._game, self._timer = game, timer

    def _timed(self, fn, *args):
        t = time.perf_counter()
        try:
            return fn(*args)
        finally:
            self._timer.engine += time.perf_counter() - t

    def decision(self):
        return self._timed(self._game.decision)

    def apply(self, index: int) -> None:
        self._timed(self._game.apply, index)

    def winner(self):
        return self._timed(self._game.winner)

    def copy(self):
        return _TimedGame(self._timed(self._game.copy), self._timer)


class _TimedSource:
    def __init__(self, source, timer: _Timer):
        self._source, self._timer = source, timer

    def seat_copy(self, seat: int, seed: int):
        t = time.perf_counter()
        try:
            return _TimedGame(self._source.seat_copy(seat, seed), self._timer)
        finally:
            self._timer.engine += time.perf_counter() - t


class _UnknownCount:
    """Counts the searches of `lethal.forced_win` that come back unknown (cap or deadline), while it is entered. The
    lethal check's own functions return only part of that (`offensive` returns an option), so they are counted where
    they end."""

    def __init__(self):
        self.unknown = 0

    def __enter__(self):
        self._real = lethal.forced_win

        def counting(*a, **k):
            result = self._real(*a, **k)
            self.unknown += result is None
            return result

        lethal.forced_win = counting
        return self

    def __exit__(self, *exc):
        lethal.forced_win = self._real


class _SpeedAgent(_MeasuringAgent):
    """At sampled decisions, runs the flat search's play-out passes (deal, a copy per candidate with its move played,
    `playout_many` with the fixed nets) and times them. With `lethal`, it also times the lethal check on the same
    decision, apart from the passes."""

    BLOCK = 8
    K = 4

    def __init__(self, runner, every: int, seed: int, passes: int, lethal_check: bool = False):
        super().__init__(runner, every, seed)
        self.passes_wanted = passes
        self.lethal_check = lethal_check
        # its own seeds: the lethal check never changes which worlds the play-out passes are dealt
        self.lethal_stream = SeedStream(random.Random(f"measure-lethal:{seed}").getrandbits(62))
        self.lethal_rows: list[tuple[str, float, bool]] = []  # (decision type, seconds, any search unknown)
        self.passes = 0
        self.decisions = 0
        self.seconds = 0.0
        self.engine = self.view = self.net = 0.0

    def observe(self, ctx: DecisionContext, kind: str, probs: list[float], idx: int) -> None:
        d, seat = ctx.decision, ctx.rocks_seat
        root_turn_player = seat if d.state["turn_player"] == seat else 1 - seat
        tracker = ctx.tracker.redacted(seat)
        players = self.players(ctx)
        timer = _Timer()
        source = _TimedSource(ctx.source, timer)
        cands = [ctx.keep[j] for j in sorted(range(len(probs)), key=lambda j: -probs[j])[:self.K]]
        todo = -(-self.passes_wanted // len(cands))  # worlds
        passes = 0
        total = 0.0
        while todo > 0:
            size = min(self.BLOCK, todo)
            todo -= size
            started = time.perf_counter()
            batch = []
            for world in deal(source, seat, [self.stream.next() for _ in range(size)], tracker):
                copies = _candidate_batch(world, d.actions, cands)
                if copies:
                    batch.extend(copies)
            if batch:
                playout_many(batch, players, seat, root_turn_player=root_turn_player)
            total += time.perf_counter() - started
            passes += len(batch)
        self.passes += passes
        self.decisions += 1
        self.seconds += total
        self.engine += timer.engine
        self.view += players.timing["view"]
        self.net += players.timing["net"]
        if self.lethal_check:
            self._time_lethal(ctx, kind, probs)

    def _time_lethal(self, ctx: DecisionContext, kind: str, probs: list[float]) -> None:
        """Time `offensive` (own turn) or `defensive` (his) the way `LookaheadAgent._search` calls them: the first
        `lethal_worlds` guesses, the node cap and the slack of the default FlatConfig, no deadline, no cancel. The deal
        is not part of the time (the agent shares those guesses with the search)."""
        cfg = FlatConfig()
        d, seat = ctx.decision, ctx.rocks_seat
        guesses = deal(ctx.source, seat, [self.lethal_stream.next() for _ in range(cfg.lethal_worlds)],
                       ctx.tracker.redacted(seat))
        with _UnknownCount() as counted:
            started = time.perf_counter()
            if kind == "own":
                offensive(ctx.keep, d.actions, guesses, seat, cfg.node_cap, probs, deadline=None)
            else:
                defensive(ctx.keep, d.actions, guesses, seat, cfg.node_cap, cfg.lethal_slack_games, deadline=None)
            seconds = time.perf_counter() - started
        self.lethal_rows.append((kind, seconds, counted.unknown > 0))


def _lethal_stats(rows: list[tuple[str, float, bool]]) -> dict:
    """Per decision type (and `all`): decisions, mean, p95 and max seconds of the lethal check, and the share of
    decisions where at least one search hit the node cap."""
    out = {}
    for name in (*TYPES, "all"):
        sel = [r for r in rows if name == "all" or r[0] == name]
        secs = [r[1] for r in sel]
        out[name] = {"count": len(sel), "mean": statistics.fmean(secs) if secs else None,
                     "p95": float(np.percentile(secs, 95)) if secs else None, "max": max(secs) if secs else None,
                     "unknown_rate": sum(r[2] for r in sel) / len(sel) if sel else None}
    return out


def speed(games: int, passes: int, seed: int, every: int = 10, out: Path | None = None, *,
          lethal: bool = False) -> dict:
    """How fast the flat search's play-out passes run: plays `games` plain engine games (Rocks@600 vs hunter@150) and,
    at every `every`-th measurable Rocks decision, runs `passes` passes (rounded up to whole worlds of the top-4
    candidates) and times deal + copies + `playout_many` with the fixed nets. With `lethal=True` it also times, on
    the same decisions and apart from the passes, the lethal check exactly as the agent calls it (32 guesses, the node
    cap, no deadline): the result's `lethal` holds, for `own`, `block`, `counter` and `all`, the decision `count`,
    `mean`, `p95` and `max` seconds and the `unknown_rate` (the share of decisions with a search that hit the cap);
    it is None without the keyword.

    Returns passes per second and the time shares of the play-out time spent in the engine (decision, apply, copy,
    seat copy), view building (`build_view` + `encode`) and the net forward. The three shares are of the timed
    work and sum to 1; `untimed_share` is the fraction of the wall time outside all three (tracker feeds,
    bookkeeping). The games' records go to `out`, or to a temporary directory that is removed afterwards."""
    with tempfile.TemporaryDirectory() as tmp:
        rows, agent = _play_games(lambda runner, ev, sd: _SpeedAgent(runner, ev, sd, passes, lethal), games, seed,
                                  Path(out) if out is not None else Path(tmp), every)
    timed = agent.engine + agent.view + agent.net
    seconds = agent.seconds
    shares = {"engine": agent.engine / timed, "view": agent.view / timed, "net": agent.net / timed} if timed else \
        {"engine": 0.0, "view": 0.0, "net": 0.0}
    return {"games": games, "decisions": agent.decisions, "passes": agent.passes, "seconds": seconds,
            "passes_per_second": agent.passes / seconds if seconds else 0.0, "shares": shares,
            "engine_seconds": agent.engine, "view_seconds": agent.view, "net_seconds": agent.net,
            "untimed_share": max(0.0, (seconds - timed) / seconds) if seconds else 0.0, "errors": len(agent.errors),
            "lethal": _lethal_stats(agent.lethal_rows) if lethal else None}
