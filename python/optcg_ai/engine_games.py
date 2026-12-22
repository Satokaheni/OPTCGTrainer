"""Games between two agents on the Rust engine: records and a results line per game.

An agent is a plain net or a net with the look-ahead (Rocks's). Each decision is made the way `SelfPlayPolicy.act`
makes it in the sim: feed the tracker the decision's log, `offered`, `build_view`, `encode`, then the net's pick or
the look-ahead's `decide`. The loop reads the real game through `full_decision()` (it is the referee); a look-ahead
agent gets only the acting seat's view and `source=SeatOnly(real)`.

    python -m optcg_ai.engine_games --a KIND:CKPT:DECK[:greedy][:passes=N][:k=N][:sampled][:tree] --b ... \
        --games N --seed S --out <abs dir> [--procs 4] [--knobs <abs path to a JSON file of FlatConfig fields>]

The run's whole configuration is written to `<out>/config.json` before the first game; resuming into a directory whose
`config.json` differs is refused.
"""
from __future__ import annotations

import argparse
import gzip
import hashlib
import json
import logging
import multiprocessing as mp
import os
import random
import time
from dataclasses import asdict, dataclass, fields
from pathlib import Path

import torch

from optcg_ai.cards import CardDB, load_deck
from optcg_ai.encode import encode
from optcg_ai import engine_link
from optcg_ai.engine_link import REPO, SeatOnly, deck_text, new_game
from optcg_ai.imitation import HumanGameRecord
from optcg_ai.infofilter import build_view
from optcg_ai.lookahead.agent import DecisionContext, LookaheadAgent, LookaheadConfig
from optcg_ai.lookahead.flat import FlatConfig
from optcg_ai.lookahead.players import forward
from optcg_ai.model import load as load_net
from optcg_ai.moves import cuts_for, offered
from optcg_ai.protocol import Decision
from optcg_ai.reveals import RevealTracker

log = logging.getLogger(__name__)

MAX_DECISIONS = 1500  # like measure_winrate's -optcgMaxDecisions 1500
AI_UPDATE = 600
# The Buggy net that plays the other seat inside the look-ahead's guessed games (the plan's fixed network).
GUESS_CHECKPOINT = REPO / "runs" / "rocks_v3" / "checkpoints" / "buggy_user@600.pt"


@dataclass
class AgentSpec:
    kind: str  # "net" or "lookahead"
    checkpoint: Path
    deck: str
    greedy: bool = False
    passes: int | None = None
    k: int = 4  # FlatConfig.k
    sampled: bool = False  # LookaheadConfig.rocks_sampled
    tree: bool = False  # LookaheadConfig.tree: the search tree in place of the flat search

    def __post_init__(self) -> None:
        if self.kind not in ("net", "lookahead"):
            raise ValueError(f"agent kind must be 'net' or 'lookahead', not {self.kind!r}")


def parse_spec(text: str) -> AgentSpec:
    """KIND:CKPT:DECK[:greedy][:passes=N][:k=N][:sampled][:tree]"""
    parts = text.split(":")
    if len(parts) < 3:
        raise ValueError(f"agent {text!r}: expected KIND:CKPT:DECK[:greedy][:passes=N][:k=N][:sampled][:tree]")
    spec = AgentSpec(parts[0], Path(parts[1]), parts[2])
    for flag in parts[3:]:
        if flag == "greedy":
            spec.greedy = True
        elif flag == "sampled":
            spec.sampled = True
        elif flag == "tree":
            spec.tree = True
        elif flag.startswith("passes="):
            spec.passes = int(flag[len("passes="):])
        elif flag.startswith("k="):
            spec.k = int(flag[len("k="):])
        else:
            raise ValueError(f"agent {text!r}: unknown option {flag!r}")
    return spec


def load_knobs_dict(knobs: dict | None) -> dict:
    """`knobs` as given, if every key is a FlatConfig field; a ValueError names the first that is not."""
    knobs = dict(knobs or {})
    known = {f.name for f in fields(FlatConfig)}
    for name in knobs:
        if name not in known:
            raise ValueError(f"unknown knob {name!r}: the FlatConfig fields are {', '.join(sorted(known))}")
    return knobs


def read_knobs(path: Path) -> dict:
    """The JSON file of `--knobs`: a dict of FlatConfig field names to values."""
    knobs = json.loads(Path(path).read_text())
    if not isinstance(knobs, dict):
        raise ValueError(f"{path}: expected a JSON object of FlatConfig field names to values")
    return load_knobs_dict(knobs)


def flat_config(spec: AgentSpec, knobs: dict | None) -> FlatConfig:
    """The FlatConfig a look-ahead agent of this spec plays with: `k` from the spec, then the knobs on top."""
    return FlatConfig(**{"k": spec.k, **load_knobs_dict(knobs)})


def lookahead_config(spec: AgentSpec, knobs: dict | None) -> LookaheadConfig:
    return LookaheadConfig(passes=spec.passes, flat=flat_config(spec, knobs), rocks_sampled=spec.sampled,
                           tree=spec.tree)


def require_engine() -> None:
    """Refuse to play without the engine wheel: every game would be an error row, which a resume never retries."""
    if not engine_link.available():
        wheels = sorted((REPO / "engine" / "target" / "wheels").glob("optcg_engine-*.whl"))
        wheel = wheels[-1] if wheels else REPO / "engine" / "target" / "wheels" / "optcg_engine-<version>.whl"
        raise RuntimeError(f"the engine wheel (optcg_engine) is not installed; reinstall it with: "
                           f"uv pip install --offline {wheel}")


def run_config(a: AgentSpec, b: AgentSpec, seed: int, guess_checkpoint: Path, knobs: dict | None) -> dict:
    """Everything that makes this run's games what they are, as plain JSON data (saved as `config.json`)."""
    def spec_dict(spec: AgentSpec) -> dict:
        return {**asdict(spec), "checkpoint": str(spec.checkpoint)}

    look = {role: lookahead_config(spec, knobs) if spec.kind == "lookahead" else None
            for role, spec in (("a", a), ("b", b))}
    return json.loads(json.dumps({
        "a": spec_dict(a), "b": spec_dict(b), "seed": seed, "guess_net": str(guess_checkpoint),
        "max_decisions": MAX_DECISIONS, "knobs": load_knobs_dict(knobs),
        "flat": {r: asdict(c.flat) if c else None for r, c in look.items()},
        "lookahead": {r: asdict(c) if c else None for r, c in look.items()}}))


def _differences(old, new, path: str = "") -> list[str]:
    if isinstance(old, dict) and isinstance(new, dict):
        return [d for k in sorted(set(old) | set(new)) for d in _differences(old.get(k), new.get(k), f"{path}{k}.")]
    return [] if old == new else [f"{path[:-1]}: {old!r} in config.json, {new!r} now"]


def write_or_check_config(out_dir: Path, config: dict) -> None:
    """Save `config` as `out_dir/config.json` if there is none; with one, refuse a run whose configuration differs."""
    path = Path(out_dir) / "config.json"
    if path.exists():
        diffs = _differences(json.loads(path.read_text()), config)
        if diffs:
            raise RuntimeError(f"{path} differs from this run's configuration, so it is not resumed: "
                               + "; ".join(diffs))
        return
    tmp = path.with_suffix(".tmp")
    tmp.write_text(json.dumps(config, indent=1))
    os.replace(tmp, path)


def first_player(seed: int, i: int) -> int:
    """Who goes first in game i: stands in for the sim's roll."""
    return random.Random(seed + i).randrange(2)


def game_seed(seed: int, i: int) -> int:
    """The engine game's own seed: a separate rule from `first_player` and from the look-ahead's seed stream."""
    return int.from_bytes(hashlib.sha256(f"engine-game:{seed}:{i}".encode()).digest()[:8], "big") >> 2


class _Runner:
    """What one process holds across its games: the card DB, the nets (loaded once) and the look-ahead agents."""

    def __init__(self, a: AgentSpec, b: AgentSpec, seed: int, out_dir: Path, guess_checkpoint: Path, slot: int = 0,
                 knobs: dict | None = None):
        self.specs = (a, b)
        self.seed, self.out_dir = seed, Path(out_dir)
        self.db = CardDB.from_dump(REPO / "data" / "cards_dump.jsonl")
        self.nets: dict[str, object] = {}
        guess = None
        self.agents: list[LookaheadAgent | None] = []
        for role, spec in zip("ab", self.specs):
            net = self.net(spec.checkpoint)
            if spec.kind == "lookahead":
                guess = guess or self.net(guess_checkpoint)
                cfg = lookahead_config(spec, knobs)
                # its own seed stream, once per process: from the run seed and the slot, never from a game
                stream_seed = random.Random(f"lookahead:{seed}:{slot}:{role}").getrandbits(62)
                self.agents.append(LookaheadAgent(net, guess, self.db, cfg, stream_seed))
            else:
                self.agents.append(None)
        self.decks = {name: load_deck(REPO / "decks" / f"{name}.txt") for name in {a.deck, b.deck}}
        self.texts = {name: deck_text(name) for name in self.decks}

    def net(self, path: Path):
        path = Path(path)
        if path not in self.nets:
            self.nets[path] = load_net(path, self.db.size).eval()
        return self.nets[path]


def _net_pick(net, enc, greedy: bool, gen: torch.Generator) -> tuple[int, float, float]:
    """(index, its log-probability, the value), as NetAgent._infer picks for one decision."""
    logits, values = forward(net, [enc])
    logp = torch.log_softmax(logits, dim=1)[0]
    i = int(logits[0].argmax()) if greedy else int(torch.multinomial(torch.softmax(logits[0], dim=0), 1, generator=gen))
    return i, float(logp[i]), float(values[0])


def play_one(r: _Runner, i: int) -> dict:
    """Play game i; save its record unless it hit the decision cap; return its results line."""
    started = time.monotonic()
    a, b = r.specs
    a_seat = i % 2
    first = first_player(r.seed, i)
    seat_spec = {a_seat: a, 1 - a_seat: b}
    seat_agent = {a_seat: r.agents[0], 1 - a_seat: r.agents[1]}
    decks = {s: r.decks[seat_spec[s].deck] for s in (0, 1)}
    real = new_game(r.texts[seat_spec[0].deck], r.texts[seat_spec[1].deck], first, game_seed(r.seed, i))
    gen = torch.Generator().manual_seed(game_seed(r.seed, i))
    tracker, cuts = RevealTracker(), cuts_for(decks.values())
    moves: list[dict] = []
    fallbacks = 0
    for agent in r.agents:
        if agent is not None:
            agent.begin_game(0)
    try:
        while True:
            d = real.full_decision()
            if d is None:
                break
            step = len(moves)
            if step >= MAX_DECISIONS:
                break
            actor, state, log, all_actions = d["actor"], d["state"], d["log"], d["actions"]
            tracker.feed(log)
            keep = offered(state, all_actions, cuts)
            actions = [all_actions[j] for j in keep]
            enc = encode(build_view(state, actor, tracker, decks), actions, r.db)
            spec, agent = seat_spec[actor], seat_agent[actor]
            move = {"by": "ai" if actor == a_seat else "human", "step": step, "actor": actor, "state": state,
                    "log": log, "actions": all_actions}
            if agent is not None:
                dec = Decision(game=i, step=step, actor=actor, state=state, log=log, actions=all_actions,
                               last_noop=False)
                ctx = DecisionContext(decision=dec, keep=keep, enc=enc, tracker=tracker, decks=decks,
                                      rocks_seat=actor, source=SeatOnly(real))
                picked = agent.decide(0, ctx)
                choice, logp, value = picked.index, picked.logp, picked.value
                move["lookahead"] = picked.info
                if actor == a_seat and picked.info.get("fallback") is not None:
                    fallbacks += 1
            else:
                choice, logp, value = _net_pick(r.net(spec.checkpoint), enc, spec.greedy, gen)
            chosen = keep[choice]
            move["chosen"], move["logp"], move["value"] = chosen, logp, value
            moves.append(move)
            real.apply(chosen)
    finally:
        for agent in r.agents:
            if agent is not None:
                agent.end_game(0)
    winner = real.winner()
    capped = winner is None and len(moves) >= MAX_DECISIONS
    row = {"game": i, "a_seat": a_seat, "first": first, "winner": winner, "fallbacks": fallbacks,
           "seconds": round(time.monotonic() - started, 3),
           "reason": "win" if winner is not None else ("decision_cap" if capped else "no_result")}
    if winner is not None:
        record = HumanGameRecord(game=i, human_seat=1 - a_seat, first=first,
                                 decks={s: seat_spec[s].deck for s in (0, 1)}, winner=winner, reason="win",
                                 moves=moves, ai_update=AI_UPDATE, lookahead=a.kind == "lookahead",
                                 ai_checkpoint=a.checkpoint.name)
        _save_record(r.out_dir / f"{i}.json.gz", record)
    return row


def _save_record(path: Path, record: HumanGameRecord) -> None:
    tmp = path.with_suffix(".tmp")
    with gzip.open(tmp, "wt") as f:
        json.dump(asdict(record), f, allow_nan=False)
    os.replace(tmp, path)


def _row_from_record(path: Path, i: int) -> dict:
    """The results line of a game whose record was saved but whose line was not (the run stopped between)."""
    with gzip.open(path, "rt") as f:
        rec = HumanGameRecord.from_json(json.load(f))
    a_seat = 1 - rec.human_seat
    fallbacks = sum(1 for m in rec.moves if m["actor"] == a_seat and (m.get("lookahead") or {}).get("fallback"))
    return {"game": i, "a_seat": a_seat, "first": rec.first, "winner": rec.winner, "fallbacks": fallbacks,
            "seconds": None, "reason": rec.reason}


def play_safely(r: _Runner, i: int, play=None) -> dict:
    """`play_one`, except that a failure ends only this game: its results line says "error: <type>: <message>" (the
    exception's type and message only, never a table) and the traceback is logged. A pyo3 PanicException is a
    BaseException, which would otherwise lose the task in a pool and hang the run. Ctrl-C and SystemExit pass."""
    started = time.monotonic()
    try:
        return (play or play_one)(r, i)
    except (KeyboardInterrupt, SystemExit):
        raise
    except BaseException as e:
        log.exception("game %d failed", i)
        a_seat = i % 2
        return {"game": i, "a_seat": a_seat, "first": first_player(r.seed, i), "winner": None, "fallbacks": 0,
                "seconds": round(time.monotonic() - started, 3),
                "reason": f"error: {type(e).__name__}: {str(e)[:300]}"}


_RUNNER: _Runner | None = None
_PLAY = None  # a replacement for play_one in this worker (tests)


def _init_worker(a, b, seed, out_dir, guess_checkpoint, play=None, knobs=None) -> None:
    global _RUNNER, _PLAY
    _PLAY = play
    torch.set_num_threads(1)
    ident = mp.current_process()._identity
    _RUNNER = _Runner(a, b, seed, out_dir, guess_checkpoint, slot=ident[0] if ident else 0, knobs=knobs)


def _pool_play(i: int) -> dict:
    return play_safely(_RUNNER, i, _PLAY)


def play_engine_games(a: AgentSpec, b: AgentSpec, games: int, seed: int, out_dir: Path, procs: int = 4,
                      guess_checkpoint: Path = GUESS_CHECKPOINT, _play=None, knobs: dict | None = None) -> list[dict]:
    """Play `games` games of a against b (a takes seat i % 2 in game i) and return every game's results line, those
    already in `out_dir/results.jsonl` included. A game with a results line, or a record file, is not played again.

    `knobs` (FlatConfig field names to values) go on every look-ahead agent, on top of its `k`. Refuses to start
    without the engine wheel, and, in a directory with a `config.json`, when this run's configuration differs from it."""
    require_engine()
    config = run_config(a, b, seed, guess_checkpoint, knobs)  # also refuses an unknown knob
    out_dir = Path(out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    write_or_check_config(out_dir, config)
    results_path = out_dir / "results.jsonl"
    done: dict[int, dict] = {}
    if results_path.exists():
        for line in results_path.read_text().splitlines():
            if line.strip():
                row = json.loads(line)
                done[row["game"]] = row
    todo = []
    with results_path.open("a") as out:
        for i in range(games):
            if i in done:
                continue
            if (out_dir / f"{i}.json.gz").exists():
                done[i] = _row_from_record(out_dir / f"{i}.json.gz", i)
                out.write(json.dumps(done[i]) + "\n")
                out.flush()
            else:
                todo.append(i)

        def finish(row: dict) -> None:
            done[row["game"]] = row
            out.write(json.dumps(row) + "\n")
            out.flush()

        if todo and procs <= 1:
            threads = torch.get_num_threads()
            torch.set_num_threads(1)
            try:
                runner = _Runner(a, b, seed, out_dir, guess_checkpoint, knobs=knobs)
                for i in todo:
                    finish(play_safely(runner, i, _play))
            finally:
                torch.set_num_threads(threads)
        elif todo:
            ctx = mp.get_context("spawn")
            with ctx.Pool(min(procs, len(todo)), _init_worker, (a, b, seed, out_dir, guess_checkpoint, _play, knobs)) as pool:
                for row in pool.imap_unordered(_pool_play, todo):
                    finish(row)
    return [done[i] for i in sorted(done) if i < games]


def summary(rows: list[dict]) -> str:
    finished = [r for r in rows if r["winner"] is not None]
    a_wins = sum(r["winner"] == r["a_seat"] for r in finished)
    capped = sum(r["reason"] == "decision_cap" for r in rows)
    errors = sum(r["reason"].startswith("error") for r in rows)
    return (f"{len(rows)} games: a won {a_wins} of {len(finished)} finished (capped, stalled or failed, excluded: "
            f"{len(rows) - len(finished)}, of them {capped} at the decision cap and {errors} errors); fallbacks {sum(r['fallbacks'] for r in rows)}")


def main(argv: list[str] | None = None) -> int:
    p = argparse.ArgumentParser(prog="optcg_ai.engine_games")
    p.add_argument("--a", required=True, type=parse_spec)
    p.add_argument("--b", required=True, type=parse_spec)
    p.add_argument("--games", required=True, type=int)
    p.add_argument("--seed", required=True, type=int)
    p.add_argument("--out", required=True, type=Path)
    p.add_argument("--procs", type=int, default=4)
    p.add_argument("--guess-net", type=Path, default=GUESS_CHECKPOINT,
                   help="the Buggy net that plays the other seat inside look-ahead guessed games")
    p.add_argument("--knobs", type=Path, default=None,
                   help="absolute path of a JSON file of FlatConfig field names to values, applied to every "
                        "look-ahead agent on top of k")
    args = p.parse_args(argv)
    if not args.out.is_absolute():
        p.error("--out must be an absolute directory")
    knobs = None
    if args.knobs is not None:
        if not args.knobs.is_absolute():
            p.error("--knobs must be an absolute path")
        try:
            knobs = read_knobs(args.knobs)
        except (ValueError, OSError) as e:
            p.error(f"--knobs {args.knobs}: {e}")
    try:
        require_engine()
    except RuntimeError as e:
        raise SystemExit(str(e))
    started = time.monotonic()
    try:
        rows = play_engine_games(args.a, args.b, args.games, args.seed, args.out, args.procs, args.guess_net,
                                 knobs=knobs)
    except RuntimeError as e:  # a refused resume
        raise SystemExit(str(e))
    print(f"{summary(rows)}; {time.monotonic() - started:.0f}s", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
