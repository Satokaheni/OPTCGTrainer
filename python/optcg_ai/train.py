"""Self-play training loop: python -m optcg_ai.train --run rocks_v1 [--resume] ...

Plays games through headless sim workers, runs PPO per player, checkpoints, evaluates, and reports when
the matchup is done (both players plateaued and the meta deck's self-play win rate is near the expected
human matchup rate).
"""
from __future__ import annotations

import argparse
import asyncio
import csv
import hashlib
import json
import logging
import os
import random
import signal
import subprocess
import time
import uuid
from collections import deque
from dataclasses import asdict, dataclass, field
from pathlib import Path

import torch
from torch.utils.tensorboard import SummaryWriter

from optcg_ai.agents import NetAgent
from optcg_ai.cards import CardDB, load_deck
from optcg_ai.imitation import HumanGameStore, human_trajectories, imitation_examples
from optcg_ai.cardtext import load_text_table
from optcg_ai.model import PolicyValueNet, fit_state, from_config, mean_top_prob, text_net
from optcg_ai.ppo import PPOConfig, all_finite, ppo_update
from optcg_ai.ranked_train import RankedSet, load_ranked, measure
from optcg_ai.selfplay import (
    NOT_PLATEAUED, SPARRING, AgentRegistry, LeagueMatchmaker, SelfPlayPolicy, copy_tripwire, is_done, meta_won, plateau_entry,
    prune_league, too_many_aborts,
)
from optcg_ai.server import BridgeServer
from optcg_ai.workers import SIM_DATA_DIR, RestartBudget, WorkerPool, install_decks

REPO = Path(__file__).resolve().parents[2]
log = logging.getLogger("optcg.train")

METRIC_FIELDS = ["update", "games", "hours", "games_per_hour", "selfplay_meta_winrate",
                 "eval_meta_vs_random", "eval_buggy_vs_random", "eval_old_meta_vs_buggy", "eval_meta_vs_old_buggy",
                 "improve_meta", "improve_buggy", "done", "decisions", "noops", "stalls", "aborts", "disconnects",
                 "errors", "timeouts", "probe_fails", "buggy_sureness", "buggy_sureness_lookback", "ranked_meta_pi", "ranked_meta_v",
                 "ranked_buggy_pi", "ranked_buggy_v", "meta_sureness", "meta_sureness_lookback"] + [
    f"ranked_{p}_{w}_{part}" for p in ("meta", "buggy") for w in ("agree", "winner") for part in ("held", "train")]
SURENESS_SAMPLE = 512  # Buggy decisions (with a real choice) sampled each update to measure how sure it is


@dataclass
class TrainConfig:
    run: str
    players: dict[str, str] = field(default_factory=lambda: {"rocks": "decks/rocks.txt", "buggy_user": "decks/buggy_user.txt"})
    meta: str = "rocks"
    expected_meta_winrate: float = 0.453
    workers: int = 4
    games_per_update: int = 64
    ppo: PPOConfig = field(default_factory=PPOConfig)
    league_prob: float = 0.2
    checkpoint_every: int = 5
    eval_every: int = 10
    eval_games: int = 40
    plateau_lookback: int = 50
    plateau_threshold: float = 0.55
    band: float = 0.05
    device: str = "cpu"
    seed: int = 0
    stop_when_done: bool = False
    max_hours: float | None = None
    max_updates: int | None = None
    max_games: int | None = None  # stop once this many training games have been played (the first rocks_v2 run: 12,400)
    worker_timeout: float = 600.0  # seconds a worker may stay silent mid-game before it is killed
    worker_recycle_games: int = 250  # relaunch each sim copy after this many games (fresh log and memory)
    league_keep_every: int = 50  # beyond the look-back window, keep one league snapshot per this many updates
    max_decisions: int = 1500  # the bridge ends a game after this many decisions; the staller takes the loss
    # Stop the run when more than this share of the last 200 games were cut off or aborted: every one so far
    # was a bridge bug (a dead button the policy learned to press), and training on them only does harm.
    max_abort_rate: float = 0.05
    warm_start: dict[str, str] = field(default_factory=dict)
    runs_dir: str = str(REPO / "runs")
    d_model: int = 128
    layers: int = 2
    resume: bool = False
    # Rewind to a snapshot ("clean" = the last checkpoint with no cut-off games since the one before) and
    # continue from there with a fresh optimizer, dropping everything after it.
    restore_to: str | None = None
    # A run that stopped itself restarts only once the code it ran has changed (the fix); this skips that check
    # for a halt that needed none (e.g. sim copies crashing because the Mac ran out of memory).
    retry_unchanged: bool = False
    # Zach's games against the AI (Task 6 records; default runs/<run>/human_games when it exists). With them, Buggy's
    # updates add imitation_coef x cross-entropy on his decisions, and you_prob of Rocks's training games are against
    # the "you" bot (checkpoints/you@latest.pt), trained only to copy him.
    human_games: str | None = None
    human_reuse_updates: int = 10  # Rocks trains on each of his games for this many updates after it was played
    imitation_coef: float = 0.1  # the pull toward his decisions, inside PPO updates only
    imitation_passes: float = 1.0  # times each of his decisions is shown per update
    you_prob: float = 0.2
    # Players that only play: no PPO updates and none of his games, and they take their favourite move, as Rocks
    # does against Zach. The weak-spot hunter run freezes Rocks so Buggy learns to beat that exact Rocks.
    frozen: list[str] = field(default_factory=list)
    # A fixed Buggy (the weak-spot hunter: runs/hunter_v1) in this share of Rocks's training games, so Rocks meets the
    # spots Zach punishes. A checkpoint path; none by default.
    sparring: str | None = None
    sparring_prob: float = 0.3
    # Ranked-replay examples (Task 2's directory): each trained player's PPO updates add ranked_coef x cross-entropy
    # on its leader's ranked decisions and the matching value loss, a small pull of ranked_passes per update.
    ranked: str | None = None
    ranked_coef: float = 0.1
    ranked_passes: float = 0.1
    # Train only the winner guess (value) on ranked games, copying none of their moves.
    ranked_value_only: bool = False

    @property
    def run_dir(self) -> Path:
        return Path(self.runs_dir) / self.run

    @property
    def buggy(self) -> str:
        return next(p for p in self.players if p != self.meta)


def worker_args(cfg: TrainConfig) -> list[str]:
    """Bridge flags every sim copy is launched with."""
    return ["-optcgMaxDecisions", str(cfg.max_decisions)]


def parse_args(argv: list[str]) -> TrainConfig:
    p = argparse.ArgumentParser(prog="optcg_ai.train")
    p.add_argument("--run", required=True)
    p.add_argument("--players", type=json.loads, help='JSON {"name": "decks/x.txt", ...}')
    p.add_argument("--warm-start", type=json.loads, help='JSON {"player": "path/to/checkpoint.pt"}')
    defaults = TrainConfig(run="")
    for name in ("meta", "expected_meta_winrate", "workers", "games_per_update", "league_prob", "checkpoint_every",
                 "eval_every", "eval_games", "plateau_lookback", "plateau_threshold", "band", "device", "seed",
                 "max_hours", "max_updates", "max_games", "runs_dir", "d_model", "layers", "worker_timeout",
                 "worker_recycle_games", "league_keep_every", "max_decisions", "max_abort_rate", "imitation_coef",
                 "imitation_passes", "human_reuse_updates", "ranked_coef", "ranked_passes",
                 "you_prob", "sparring_prob"):
        value = getattr(defaults, name)
        kind = type(value) if value is not None else (float if name == "max_hours" else int)
        p.add_argument("--" + name.replace("_", "-"), type=kind, default=value)
    p.add_argument("--stop-when-done", action="store_true")
    p.add_argument("--resume", action="store_true")
    p.add_argument("--restore-to", help='"clean" (the last clean checkpoint) or an update number')
    p.add_argument("--retry-unchanged", action="store_true", help="restart a halted run though no code changed")
    p.add_argument("--human-games", help="directory of Zach's game records (default runs/<run>/human_games)")
    p.add_argument("--ranked", help="directory of ranked-replay examples: a small pull toward them in each trained player's updates")
    p.add_argument("--ranked-value-only", action="store_true",
                   help="with --ranked: train only the winner guess on ranked games, copying none of their moves")
    p.add_argument("--frozen", action="append", default=[], help="a player that plays but never trains (repeatable)")
    p.add_argument("--sparring", help="checkpoint of a fixed Buggy that plays a share (--sparring-prob) of Rocks's games")
    a = vars(p.parse_args(argv))
    players = a.pop("players") or defaults.players
    warm = a.pop("warm_start") or {}
    unknown = [f for f in a["frozen"] if f not in players]
    if unknown:
        raise SystemExit(f"--frozen {', '.join(unknown)}: not a player in this run ({', '.join(players)})")
    return TrainConfig(players=players, warm_start=warm, **a)


def fingerprinted_files() -> list[Path]:
    """The code a halt is blamed on: the patched game and the bridge inside the sim copy, and the trainer."""
    managed = REPO / "sim" / "OPTCGSim.app" / "Contents" / "Resources" / "Data" / "Managed"
    return [managed / "Assembly-CSharp.dll", managed / "OptcgBridge.dll",
            *sorted((REPO / "python" / "optcg_ai").glob("*.py"))]


def code_fingerprint() -> dict[str, str]:
    return {str(p): hashlib.sha256(p.read_bytes()).hexdigest() if p.exists() else "" for p in fingerprinted_files()}


def open_metrics(path: Path):
    """metrics.csv for appending, with the current METRIC_FIELDS header. A file written with an older header (a
    column added since) is rewritten first with the new header, its rows kept and new columns left blank."""
    path = Path(path)
    if path.exists():
        with path.open(newline="") as f:
            reader = csv.DictReader(f)
            header, rows = reader.fieldnames or [], list(reader)
        if header != METRIC_FIELDS:
            tmp = path.with_suffix(".tmp")
            with tmp.open("w", newline="") as f:
                w = csv.DictWriter(f, fieldnames=METRIC_FIELDS, extrasaction="ignore")
                w.writeheader()
                w.writerows({k: r.get(k, "") for k in METRIC_FIELDS} for r in rows)
            os.replace(tmp, path)
    new_file = not path.exists()
    f = path.open("a", newline="")
    writer = csv.DictWriter(f, fieldnames=METRIC_FIELDS)
    if new_file:
        writer.writeheader()
    return f, writer


def write_halt(run_dir: Path, update: int, reason: str, exit_code: int) -> None:
    """Record why a run stopped itself and the code it ran (halt.json), so it isn't restarted unchanged."""
    _atomic_json({"halted_at": update, "reason": reason, "exit_code": exit_code, "code": code_fingerprint()},
                 Path(run_dir) / "halt.json")


def check_halt(run_dir: Path, run: str, retry_unchanged: bool = False) -> tuple[dict | None, list[str]]:
    """The pending halt record and the fingerprinted files changed since; refuse when a halted run's code is
    unchanged, since the same code would only break the same way."""
    path = Path(run_dir) / "halt.json"
    if not path.exists():
        return None, []
    halt = json.loads(path.read_text())
    now = code_fingerprint()
    changed = sorted(p for p in set(now) | set(halt["code"]) if now.get(p) != halt["code"].get(p))
    if not changed and not retry_unchanged:
        raise SystemExit(
            f"{run} stopped itself at update {halt['halted_at']} ({halt['reason']}) and nothing has changed "
            "in the sim copy, the bridge or the trainer since. Fix the cause first (then rebuild with "
            "scripts/make_sim_copy.sh if it was in bridge/), or pass --retry-unchanged for a halt that needed no fix.")
    return halt, changed


def _atomic_save(obj, path: Path) -> None:
    tmp = path.with_suffix(path.suffix + ".tmp")
    torch.save(obj, tmp)
    os.replace(tmp, path)


def _atomic_json(obj, path: Path) -> None:
    tmp = path.with_suffix(".tmp")
    tmp.write_text(json.dumps(obj, indent=1))
    os.replace(tmp, path)


class Trainer:
    def __init__(self, cfg: TrainConfig):
        self.cfg = cfg
        if cfg.sparring and not Path(cfg.sparring).exists():
            raise SystemExit(f"--sparring {cfg.sparring}: no such checkpoint")
        self.dir = cfg.run_dir
        (self.dir / "checkpoints").mkdir(parents=True, exist_ok=True)
        self.db = CardDB.from_dump(REPO / "data" / "cards_dump.jsonl")
        self.decks = {name: load_deck(REPO / path) for name, path in cfg.players.items()}
        random.seed(cfg.seed)
        torch.manual_seed(cfg.seed)
        self.update = 0
        self.games = 0
        self.hours = 0.0
        self.selfplay = deque(maxlen=500)  # 1 if the meta deck won a current-vs-current training game
        self.improvements: list[tuple[float, float]] = []
        self.league = {p: [] for p in cfg.players}
        self.clean: list[int] = []  # checkpoints with no cut-off game since the one before: safe to restore to
        self._policy = None  # set in run(); _checkpoint reads its bad_games
        self._bad_at_checkpoint = 0
        self._registry = None  # set in run(); _checkpoint uses it to drop pruned snapshots from the cache
        self._text = None  # the card text table, loaded once for new networks
        # The copy tripwire: Buggy's last sampled decisions and its sureness on them (the look-back Buggy is measured
        # on the same ones at each eval), and the streak of low evals (kept in state.json, so a resume keeps it).
        self.last_sureness: float | None = None
        self.last_choices: list = []
        self.improve_buggy_low: int = 0
        # Rocks's equivalents, kept only while a ranked pull is on it.
        self.meta_sureness: float | None = None
        self.meta_choices: list = []
        self.improve_meta_low: int = 0
        # The first update trained with a ranked pull (saved: a resume without --ranked still knows the run's
        # weights carry it; a restore to before it clears it).
        self.ranked_from: int | None = None
        # Which line of training this is: a restore throws later updates away and starts a new lineage, so Zach's
        # games against the discarded Rocks (whose update numbers come round again) are never reused.
        self.lineage: str = uuid.uuid4().hex[:12]
        self.nets = {p: self._new_net(p).to(cfg.device) for p in cfg.players}
        self.opts = {p: torch.optim.Adam(self.nets[p].parameters(), lr=cfg.ppo.lr) for p in cfg.players}
        human_dir = Path(cfg.human_games) if cfg.human_games else self.dir / "human_games"
        self.human_dir = human_dir
        self.human_store = HumanGameStore(human_dir)  # keeps parsed games between updates
        # only decisions with a real choice: a forced move teaches nothing and dilutes the pull
        self.human_examples = [(enc, label) for enc, label in
                               imitation_examples(HumanGameStore(human_dir).load_all(), self.db, self.decks)
                               if enc.act_kind.shape[0] > 1]
        if self.human_examples:
            log.info("imitating %d of Zach's decisions from %s", len(self.human_examples), human_dir)
        self.ranked: dict[str, RankedSet] = {}
        if cfg.ranked:
            if not Path(cfg.ranked).is_dir():
                raise SystemExit(f"--ranked {cfg.ranked}: no such folder (train.sh runs from python/: use an absolute path)")
            skipped: list[tuple[str, str]] = []
            self.ranked = load_ranked(Path(cfg.ranked), self.db, skipped=skipped)
            if not any(self.ranked.get(p) is not None and (self.ranked[p].copy or self.ranked[p].value)
                       for p in cfg.players if p not in cfg.frozen):
                why = ("; skipped days: " + ", ".join(f"{d} ({r})" for d, r in skipped)) if skipped else "; no day files found"
                raise SystemExit(f"--ranked {cfg.ranked}: no ranked examples for any trained player "
                                 f"({', '.join(p for p in cfg.players if p not in cfg.frozen)}){why}")
            for name, rs in self.ranked.items():
                log.info("ranked pull for %s: %d decisions, %d results (days %s)%s", name, len(rs.copy), len(rs.value),
                         ", ".join(rs.days) or "none", "; winner guess only" if cfg.ranked_value_only else "")
        for player, path in cfg.warm_start.items():
            self.nets[player].load_state_dict(fit_state(self.nets[player], torch.load(path, map_location=cfg.device,
                                                                                      weights_only=True)))
            log.info("warm start %s from %s", player, path)
        halt, changed = self._check_halt()
        if cfg.restore_to is not None:
            self._restore(cfg.restore_to)
        elif cfg.resume:
            self._load()
        else:
            self._checkpoint()  # update 0: the untrained (or warm-started) players, the first look-back targets
        if halt is not None:
            with (self.dir / "halts.jsonl").open("a") as f:
                f.write(json.dumps({"halted_at": halt["halted_at"], "reason": halt["reason"], "exit_code": halt["exit_code"],
                                    "restarted_from": self.update, "changed": changed,
                                    "retry_unchanged": cfg.retry_unchanged}) + "\n")
            (self.dir / "halt.json").unlink()
            log.warning("restarting after the halt at update %d (%s); changed since: %s", halt["halted_at"],
                        halt["reason"], changed or "nothing (--retry-unchanged)")
        # Inference copies on CPU, always separate from the training nets: PPO updates run in a background
        # thread while the sims keep playing with these, and the trained weights are copied over after.
        self.infer = {p: self._cpu_copy(self.nets[p]) for p in cfg.players}
        self.exit_code = 0
        self.halt_reason = ""  # why the run stopped itself, for the log and the notification
        self.broken = False  # a diverged update: never checkpoint those weights
        # Set by SIGTERM/SIGINT. The loop stops at its next wait instead of being cancelled mid-update, so the
        # final checkpoint never catches the training nets halfway through a PPO step.
        self.stop_requested = False
        self._last_checkpoint = self.update

    def _new_net(self, player: str) -> PolicyValueNet:
        """A run keeps its network version: resuming or rewinding rebuilds the saved network (rocks_v1's read no card
        text); a new run reads every card's official text."""
        latest = self.dir / "checkpoints" / f"{player}@latest.pt"
        if (self.cfg.resume or self.cfg.restore_to is not None) and latest.exists():
            return from_config(torch.load(latest, map_location="cpu", weights_only=True)["config"])
        if self._text is None:
            self._text = load_text_table(self.db)
        return text_net(self.db, self._text, d=self.cfg.d_model, layers=self.cfg.layers)

    def _should_stop(self) -> bool:
        """The run's limits: updates, hours, training games."""
        cfg = self.cfg
        return ((cfg.max_updates is not None and self.update >= cfg.max_updates)
                or (cfg.max_hours is not None and self.hours >= cfg.max_hours)
                or (cfg.max_games is not None and self.games >= cfg.max_games))

    def _cpu_copy(self, net: PolicyValueNet) -> PolicyValueNet:
        copy = PolicyValueNet(**net.config)
        copy.load_state_dict({k: v.detach().cpu().clone() for k, v in net.state_dict().items()})
        return copy.eval()

    def _sync_inference(self, player: str) -> None:
        self.infer[player].load_state_dict({k: v.detach().cpu() for k, v in self.nets[player].state_dict().items()})

    def _ckpt_path(self, player: str, update: int) -> Path:
        return self.dir / "checkpoints" / f"{player}@{update}.pt"

    def _checkpoint(self) -> None:
        """Save a weights-only league snapshot <player>@<update>.pt and the resume file <player>@latest.pt
        (with optimizer), then prune snapshots the league and look-back no longer need. The snapshot is marked
        clean when no game was cut off since the previous checkpoint; the latest clean one is never pruned."""
        bad = self._policy.bad_games if self._policy is not None else 0
        if bad == self._bad_at_checkpoint and self.update not in self.clean:
            self.clean.append(self.update)
        self._bad_at_checkpoint = bad
        latest_clean = {max(self.clean)} if self.clean else set()
        in_use = getattr(self._policy, "agents_in_use", lambda: set())() if self._policy is not None else set()
        for p, net in self.nets.items():
            # A snapshot a game is still playing against must survive until that game ends.
            busy = {int(a.split("@")[1]) for a in in_use if a.startswith(p + "@") and a.split("@")[1].isdigit()}
            _atomic_save({"config": net.config, "state_dict": net.state_dict(), "update": self.update,
                          "games": self.games, "hours": self.hours}, self._ckpt_path(p, self.update))
            _atomic_save({"config": net.config, "state_dict": net.state_dict(), "optimizer": self.opts[p].state_dict(),
                          "update": self.update}, self.dir / "checkpoints" / f"{p}@latest.pt")
            if self.update not in self.league[p]:
                self.league[p].append(self.update)
            keep = prune_league(self.league[p], self.update, keep_recent=self.cfg.plateau_lookback + self.cfg.checkpoint_every,
                                keep_every=self.cfg.league_keep_every, protect=latest_clean | busy)
            for u in set(self.league[p]) - set(keep):
                self._ckpt_path(p, u).unlink(missing_ok=True)
                if self._registry is not None:
                    self._registry.forget(f"{p}@{u}")
            self.league[p][:] = keep  # in place: the matchmaker holds the same lists
        self._last_checkpoint = self.update
        self.clean = [u for u in self.clean if any(u in self.league[p] for p in self.league)]  # drop pruned ones
        _atomic_json({"update": self.update, "games": self.games, "hours": self.hours, "league": self.league,
                      "clean": self.clean, "selfplay": list(self.selfplay), "improvements": self.improvements,
                      "improve_buggy_low": self.improve_buggy_low, "improve_meta_low": self.improve_meta_low,
                      "ranked_from": self.ranked_from,
                      "lineage": self.lineage,
                      "config": {k: v for k, v in asdict(self.cfg).items() if k != "ppo"}}, self.dir / "state.json")

    def _load(self) -> None:
        state = json.loads((self.dir / "state.json").read_text())
        self.update, self.games, self.hours = state["update"], state["games"], state["hours"]
        self.league = {p: list(v) for p, v in state["league"].items()}
        self.clean = list(state.get("clean", []))
        self.selfplay.extend(state["selfplay"])
        self.improvements = [tuple(x) for x in state["improvements"]]
        self.improve_buggy_low = state.get("improve_buggy_low", 0)
        self.improve_meta_low = state.get("improve_meta_low", 0)
        self.ranked_from = state.get("ranked_from")
        self.lineage = state.get("lineage") or self.lineage
        for p, net in self.nets.items():
            latest = self.dir / "checkpoints" / f"{p}@latest.pt"
            # Runs saved before weights-only snapshots kept the optimizer in <player>@<update>.pt.
            path = latest if latest.exists() else self._ckpt_path(p, self.update)
            blob = torch.load(path, map_location=self.cfg.device, weights_only=True)
            net.load_state_dict(blob["state_dict"])
            self.opts[p].load_state_dict(blob["optimizer"])
        log.info("resumed %s at update %d (%d games, %.2f h)", self.cfg.run, self.update, self.games, self.hours)

    def record_halt(self) -> None:
        """Note why the run stopped itself and the code it ran, so it is not restarted until that code changes."""
        write_halt(self.dir, self.update, self.halt_reason, self.exit_code)

    def _check_halt(self) -> tuple[dict | None, list[str]]:
        return check_halt(self.dir, self.cfg.run, self.cfg.retry_unchanged)

    def _restore(self, target: str) -> None:
        """Rewind the run to a snapshot: its weights (fresh optimizers), its league and its metric rows. Later
        snapshots are deleted and later rows move to metrics.rolled_back.csv; the self-play window and plateau
        history start over, since they were measured on the weights being dropped."""
        state = json.loads((self.dir / "state.json").read_text())
        clean = list(state.get("clean", []))
        if target == "clean":
            if not clean:
                raise SystemExit(f"{self.cfg.run} has no clean checkpoint to restore to")
            update = max(clean)
        else:
            update = int(target)
        if not all(self._ckpt_path(p, update).exists() for p in self.nets):
            raise SystemExit(f"{self.cfg.run}: no snapshot for update {update}")
        kept = (state["games"], state["hours"])  # snapshots from before 2026-11-08 don't record them
        for p, net in self.nets.items():
            blob = torch.load(self._ckpt_path(p, update), map_location=self.cfg.device, weights_only=True)
            net.load_state_dict(fit_state(net, blob))
            if "games" in blob:
                kept = (blob["games"], blob["hours"])
            for path in (self.dir / "checkpoints").glob(f"{p}@*.pt"):
                stem = path.stem.split("@")[1]
                if stem.isdigit() and int(stem) > update:
                    path.unlink()
            self.league[p] = [u for u in state["league"].get(p, []) if u <= update]
        # the budget (--max-games, --max-hours) counts only the training these weights kept
        self.update, (self.games, self.hours) = update, kept
        self.clean = [u for u in clean if u <= update]
        self._rollback_metrics(update)
        self.improve_buggy_low = 0  # no streak of low evals carried over from the dropped updates
        self.improve_meta_low = 0
        self.ranked_from = state.get("ranked_from")
        if self.ranked_from is not None and update <= self.ranked_from:
            self.ranked_from = None  # the weights kept never saw a ranked pull
        old_lineage, self.lineage = state.get("lineage"), uuid.uuid4().hex[:12]
        log.warning("restored %s to update %d (it was at %d): fresh optimizers, self-play window and plateau history; "
                    "new lineage %s (was %s): Zach's games against the discarded Rocks are no longer reused by Rocks "
                    "(Buggy and the you bot still copy his decisions from human_games/)", self.cfg.run, update,
                    state["update"], self.lineage, old_lineage)
        self._checkpoint()  # so @latest and state.json match: a later --resume continues from here

    def _rollback_metrics(self, update: int) -> None:
        path = self.dir / "metrics.csv"
        if not path.exists():
            return
        header, *rows = path.read_text().splitlines(keepends=True)
        later = [r for r in rows if int(r.split(",", 1)[0]) > update]
        if not later:
            return
        with (self.dir / "metrics.rolled_back.csv").open("a") as f:
            if f.tell() == 0:
                f.write(header)
            f.writelines(later)
        tmp = path.with_suffix(".tmp")
        tmp.write_text(header + "".join(r for r in rows if int(r.split(",", 1)[0]) <= update))
        os.replace(tmp, path)

    def _frozen(self, name: str) -> NetAgent:
        if name == "you":
            path = self.dir / "checkpoints" / "you@latest.pt"
        elif name == SPARRING:
            path = Path(self.cfg.sparring)
        else:
            player, update = name.split("@")
            path = self._ckpt_path(player, int(update))
        blob = torch.load(path, map_location="cpu", weights_only=True)
        net = from_config(blob["config"])
        net.load_state_dict(blob["state_dict"])
        return NetAgent(net.eval(), "cpu")

    def _lookback(self, player: str) -> int:
        target = self.update - self.cfg.plateau_lookback
        past = [u for u in self.league[player] if u <= max(target, 0)]
        return max(past) if past else min(self.league[player])

    def train_step(self, trajectories) -> dict[str, dict[str, float]]:
        """One PPO update per player on its trajectories; Buggy's also imitates Zach's decisions. Frozen players
        are skipped (no stats for them)."""
        stats = {}
        # Rocks's side of his recent games joins its self-play games (read once per update; old ones retire)
        his = human_trajectories(self.human_store.load_all(), self.db, self.decks, self.update,
                                 self.cfg.human_reuse_updates, lineage=self.lineage)
        for p in self.cfg.players:
            if p in self.cfg.frozen:
                continue
            mine = [t for t in trajectories if t.player == p]
            if p == self.cfg.meta:
                mine += [t for t in his if t.player == p]
            imitation = self.human_examples if p == self.cfg.buggy and self.human_examples else None
            rs = self.ranked.get(p)
            pulled = self._ranked_pull(p)
            ranked_kw = ({"ranked_copy": rs.copy, "ranked_value": rs.value, "ranked_coef": self.cfg.ranked_coef,
                          "ranked_passes": self.cfg.ranked_passes, "ranked_moves": not self.cfg.ranked_value_only}
                         if pulled
                         else {"ranked_copy": None, "ranked_value": None, "ranked_coef": 0.0})
            if pulled and self.ranked_from is None:
                self.ranked_from = self.update
            stats[p] = ppo_update(self.nets[p], self.opts[p], mine, self.cfg.ppo, self.cfg.device, imitation=imitation,
                                  imitation_coef=self.cfg.imitation_coef if imitation else 0.0,
                                  imitation_passes=self.cfg.imitation_passes, **ranked_kw)
            if p == self.cfg.buggy or (p == self.cfg.meta and pulled):
                choices = [st.enc for t in mine for st in t.steps if st.enc.act_kind.shape[0] > 1]
                if len(choices) > SURENESS_SAMPLE:
                    choices = random.sample(choices, SURENESS_SAMPLE)
                measured = mean_top_prob(self.nets[p], choices, self.cfg.device)
                if measured is not None and p == self.cfg.buggy:
                    self.last_sureness, self.last_choices = measured, choices
                elif measured is not None:
                    self.meta_sureness, self.meta_choices = measured, choices
        return stats

    def _you_prob(self) -> float:
        """The you bot plays in Rocks's training only once a play session has admitted it: it won against Rocks at
        least as often as the Buggy AI (checkpoints/you_admission.json)."""
        ckpts = self.dir / "checkpoints"
        if not (self.human_examples and (ckpts / "you@latest.pt").exists() and (ckpts / "you_admission.json").exists()):
            return 0.0
        return self.cfg.you_prob if json.loads((ckpts / "you_admission.json").read_text()).get("admitted") else 0.0

    def _current_agents(self) -> dict[str, NetAgent]:
        """Each player's current net as it plays: frozen players take their favourite move, the rest sample."""
        return {p: NetAgent(self.infer[p], "cpu", greedy=p in self.cfg.frozen) for p in self.cfg.players}

    def _sparring_prob(self) -> float:
        return self.cfg.sparring_prob if self.cfg.sparring else 0.0

    async def run(self) -> int:
        cfg = self.cfg
        install_decks({name: REPO / path for name, path in cfg.players.items()}, SIM_DATA_DIR)
        registry = AgentRegistry(self._current_agents(), self._frozen, seed=cfg.seed)
        self._registry = registry
        policy = SelfPlayPolicy(self.decks, self.db, registry)
        mm = LeagueMatchmaker((cfg.meta, cfg.buggy), cfg.league_prob, random.Random(cfg.seed + self.update),
                              start_game=self.games * 10, you_prob=self._you_prob(),
                              sparring_prob=self._sparring_prob())
        mm.league = self.league
        server = BridgeServer(policy, mm, idle_timeout=cfg.worker_timeout, games_per_worker=cfg.worker_recycle_games)
        port = await server.start()
        pool = WorkerPool(REPO / "sim" / "OPTCGSim.app", port, self.dir / "sim_logs", cfg.workers,
                          extra_args=worker_args(cfg))
        pool.start()
        self._server, self._pool, self._policy = server, pool, policy
        loop = asyncio.get_running_loop()
        for sig in (signal.SIGINT, signal.SIGTERM):
            loop.add_signal_handler(sig, self.request_stop, sig)
        self._budget = RestartBudget(limit=2 * cfg.workers)
        self._results_checked = 0
        tb = SummaryWriter(str(self.dir / "tb"))
        metrics_file, writer = open_metrics(self.dir / "metrics.csv")
        start = time.time()
        hours_at_start = self.hours
        results_seen = 0
        log.info("training %s: %s vs %s on %d workers (port %d)%s", cfg.run, cfg.meta, cfg.buggy, cfg.workers, port,
                 (f"; frozen: {', '.join(cfg.frozen)}" if cfg.frozen else "")
                 + (f"; sparring partner {cfg.sparring} in {self._sparring_prob():.0%} of games" if cfg.sparring else ""))
        try:
            while True:
                while policy.pending_train_games < cfg.games_per_update and not self._unhealthy():
                    await asyncio.sleep(0.2)
                if self.exit_code or self.stop_requested:
                    break
                results_seen = self._count_results(policy, results_seen)
                trajectories = policy.take_trajectories()
                # In a thread, so the sims keep playing (with the inference copies) during the update.
                stats = await asyncio.to_thread(self.train_step, trajectories)
                for p in stats:
                    if not all_finite(stats[p]):
                        self.halt_reason = f"PPO update for {p} diverged; stopped without saving those weights"
                        log.error("%s: %s", self.halt_reason, stats[p])
                        self.broken, self.exit_code = True, 4
                        break
                    self._sync_inference(p)
                if self.exit_code:
                    break
                self.update += 1
                self.hours = hours_at_start + (time.time() - start) / 3600
                row = {k: "" for k in METRIC_FIELDS}

                if self.update % cfg.eval_every == 0:
                    results_seen = await self._evaluate(policy, mm, pool, row, results_seen)
                    if self.exit_code or self.stop_requested:
                        break

                if self.update % cfg.checkpoint_every == 0:
                    self._checkpoint()

                self._fill_row(row, server.stats, stats, tb)
                writer.writerow(row)
                metrics_file.flush()
                if row["done"] == "1":
                    log.info("DONE criteria met at update %d", self.update)
                    _atomic_json({"update": self.update, "games": self.games, "hours": self.hours,
                                  "selfplay_meta_winrate": row["selfplay_meta_winrate"],
                                  "improvements": self.improvements[-2:]}, self.dir / "DONE.json")
                    if cfg.stop_when_done:
                        break
                if self._should_stop():
                    break
        finally:
            for sig in (signal.SIGINT, signal.SIGTERM):
                loop.remove_signal_handler(sig)
            if not self.broken and self.update != self._last_checkpoint:
                self._checkpoint()
            metrics_file.close()
            tb.close()
            pool.stop()
            await server.stop()
        return self.exit_code

    def request_stop(self, sig: signal.Signals) -> None:
        log.info("got %s; stopping after a checkpoint", sig.name)
        self.stop_requested = True

    def _unhealthy(self) -> bool:
        """Relaunch dead workers; stop the run (exit_code, halt_reason) on a changed sim, a relaunch loop or
        too many aborted games, or on request."""
        if self.stop_requested:
            return True  # and relaunch nothing: Ctrl-C reaches the sim copies too
        if self.exit_code:
            return True
        restarted = self._pool.restart_dead()
        for w in restarted:
            log.warning("restarted sim worker %d", w)
        self._budget.restarted(len(restarted))
        if len(self._policy.results) > self._results_checked:
            self._results_checked = len(self._policy.results)
            self._budget.game_finished()
        outcomes = self._policy.outcomes
        if self._server.fatal:
            self.halt_reason = f"the sim no longer matches the bridge; rebuild with scripts/make_sim_copy.sh: {self._server.fatal}"
            self.exit_code = 3
        elif self._budget.tripped:
            self.halt_reason = f"sim workers keep dying with no game finishing (see {self.dir / 'sim_logs'})"
            self.exit_code = 2
        elif too_many_aborts(outcomes, self.cfg.max_abort_rate):
            self.halt_reason = (f"{list(outcomes).count(False)} of the last {len(outcomes)} games were cut off or aborted "
                                f"(limit {self.cfg.max_abort_rate:.0%}); last clean checkpoint: "
                                f"{max(self.clean) if self.clean else 'none'}; latest: {self._policy.last_cap or 'no decision cap'}")
            self.exit_code = 5
        if self.exit_code:
            log.error("stopping: %s", self.halt_reason)
        return bool(self.exit_code)

    def _count_results(self, policy: SelfPlayPolicy, seen: int) -> int:
        """Fold newly finished training games into the counters; return how many results are consumed."""
        for m, winner in policy.results[seen:]:
            if m.mode != "train":
                continue
            self.games += 1
            if m.agents == (m.deck_a, m.deck_b):  # current vs current
                self.selfplay.append(1 if meta_won(m, winner, self.cfg.meta) else 0)
        return len(policy.results)

    async def _evaluate(self, policy, mm, pool, row: dict, seen: int) -> int:
        cfg = self.cfg
        lookback = {p: self._lookback(p) for p in cfg.players}
        ids = set(mm.queue_eval(cfg.eval_games, lookback))
        deadline = time.time() + 1800
        while time.time() < deadline:
            seen = self._count_results(policy, seen)
            finished = {m.game for m, _ in policy.results if m.game in ids} | (policy.aborted & ids)
            if len(finished) >= len(ids) or self._unhealthy():
                break
            await asyncio.sleep(0.5)
        if self.stop_requested:
            return seen  # a half-played eval would count as a real one
        evals = [(m, w) for m, w in policy.results if m.game in ids]

        def rate(meta_agent_pred, buggy_agent_pred) -> float | None:
            games = [(m, w) for m, w in evals
                     if meta_agent_pred(m.agents[0 if m.deck_a == cfg.meta else 1])
                     and buggy_agent_pred(m.agents[0 if m.deck_a == cfg.buggy else 1])]
            if not games:
                return None
            return sum(meta_won(m, w, cfg.meta) for m, w in games) / len(games)

        meta, buggy = cfg.meta, cfg.buggy
        meta_vs_random = rate(lambda a: a == meta, lambda a: a == "random")
        random_vs_buggy = rate(lambda a: a == "random", lambda a: a == buggy)
        old_meta = rate(lambda a: a == f"{meta}@{lookback[meta]}", lambda a: a == buggy)
        vs_old_buggy = rate(lambda a: a == meta, lambda a: a == f"{buggy}@{lookback[buggy]}")
        current = sum(self.selfplay) / len(self.selfplay) if self.selfplay else 0.5
        row["eval_meta_vs_random"] = meta_vs_random
        row["eval_buggy_vs_random"] = None if random_vs_buggy is None else 1 - random_vs_buggy
        row["eval_old_meta_vs_buggy"] = old_meta
        row["eval_meta_vs_old_buggy"] = vs_old_buggy
        # One entry per eval; NOT_PLATEAUED until the look-back is a full plateau_lookback old or if a pairing
        # produced nothing, so "two consecutive evals" in is_done means exactly that.
        entry = plateau_entry(self.update, lookback, cfg.plateau_lookback, current, old_meta, vs_old_buggy)
        self.improvements.append(entry)
        if entry != NOT_PLATEAUED:
            row["improve_meta"], row["improve_buggy"] = entry
        row["done"] = "1" if is_done(self.improvements, current, cfg.expected_meta_winrate, cfg.band,
                                     cfg.plateau_threshold) else "0"
        log.info("eval @%d: meta vs random %s, buggy vs random %s, improvements %s, self-play %.3f",
                 self.update, meta_vs_random, row["eval_buggy_vs_random"], self.improvements[-1:], current)
        self._measure_ranked(row)
        self._check_copying(row)
        return seen

    def _measure_ranked(self, row: dict) -> None:
        """Held-back ranked measures for each trained player with a ranked set, pull on or not."""
        rng = random.Random(self.cfg.seed + self.update)
        self._ranked_kinds = {}
        for p in self.cfg.players:
            rs = self.ranked.get(p)
            if p in self.cfg.frozen or rs is None or not (rs.copy or rs.value or rs.held_copy or rs.held_value):
                continue
            tag = "meta" if p == self.cfg.meta else "buggy"
            got = measure(self.nets[p], rs, rng, self.cfg.device)

            def rate(a):
                return a["all"][0] / a["all"][1] if a.get("all", (0, 0))[1] else None

            for part in ("held", "train"):
                row[f"ranked_{tag}_agree_{part}"] = rate(got[part]["agree"])
                row[f"ranked_{tag}_winner_{part}"] = got[part]["winner"]
            self._ranked_kinds[p] = {k: v[0] / v[1] for k, v in got["held"]["agree"].items() if v[1]}
            log.info("ranked @%d %s: held agreement by kind %s (train sample %s), winner sign held %s train %s",
                     self.update, p, {k: f"{v:.3f}" for k, v in self._ranked_kinds[p].items()},
                     row[f"ranked_{tag}_agree_train"], got["held"]["winner"], got["train"]["winner"])

    def _ranked_pull(self, p: str) -> bool:
        """Whether a ranked pull is on for this player: not frozen, a positive coefficient, a non-empty set."""
        rs = self.ranked.get(p)
        return (p not in self.cfg.frozen and self.cfg.ranked_coef > 0 and rs is not None
                and bool(rs.copy or rs.value))

    def _check_copying(self, row: dict) -> None:
        """At each eval: stop the run (exit 6) if a pull toward Zach's or ranked players' decisions is hurting Buggy,
        or a ranked pull is hurting Rocks (see copy_tripwire)."""
        buggy_pulls = ((["his games"] if self.human_examples and self.cfg.imitation_coef > 0 else [])
                       + (["ranked games"] if self._ranked_pull(self.cfg.buggy) else []))
        rocks_pulls = ["ranked games"] if self._ranked_pull(self.cfg.meta) else []
        if self._tripwire(row, "Buggy", self.cfg.buggy, "buggy", self.last_sureness, self.last_choices,
                          buggy_pulls, "improve_buggy_low"):
            return
        self._tripwire(row, "Rocks", self.cfg.meta, "meta", self.meta_sureness, self.meta_choices, rocks_pulls,
                       "improve_meta_low")

    def _tripwire(self, row: dict, who: str, player: str, key: str, sureness: float | None, choices: list,
                  pulls: list[str], streak_attr: str) -> bool:
        if sureness is None:
            return False
        improve = row.get(f"improve_{key}")
        reference = None
        back = self._lookback(player)
        if choices and back < self.update:
            measured = mean_top_prob(self._frozen(f"{player}@{back}").net, choices)
            if measured is not None:
                reference = (back, measured)
                row[f"{key}_sureness_lookback"] = measured
        reason, streak = copy_tripwire(
            sureness, reference, improve if isinstance(improve, float) else None, getattr(self, streak_attr),
            self.update, self.cfg.eval_games, bool(pulls), who=who, pulls=tuple(pulls),
            improve_name=f"improve_{key}")
        setattr(self, streak_attr, streak)
        if reason:
            self.halt_reason, self.exit_code = reason, 6
            log.error("stopping: %s", reason)
            return True
        return False

    def _fill_row(self, row: dict, sstats: dict, ppo_stats: dict, tb: SummaryWriter) -> None:
        current = sum(self.selfplay) / len(self.selfplay) if self.selfplay else None
        row.update(update=self.update, games=self.games, hours=round(self.hours, 4),
                   games_per_hour=round(self.games / self.hours, 1) if self.hours > 0 else "",
                   selfplay_meta_winrate=current, decisions=sstats["decisions"], noops=sstats["noops"],
                   stalls=sstats["stalls"], aborts=sstats["aborts"], disconnects=sstats["disconnects"],
                   errors=sstats["errors"], timeouts=sstats["timeouts"], probe_fails=sstats["probe_fails"],
                   buggy_sureness=self.last_sureness, meta_sureness=self.meta_sureness)
        for key, value in row.items():
            if key != "update" and isinstance(value, (int, float)) and value is not None:
                tb.add_scalar(key, value, self.update)
        for player, kinds in getattr(self, "_ranked_kinds", {}).items():
            for kind, rate in kinds.items():
                tb.add_scalar(f"ranked/{player}/agree_held/{kind}", rate, self.update)
        self._ranked_kinds = {}
        for player, stats in ppo_stats.items():
            tag = "meta" if player == self.cfg.meta else "buggy"
            for part in ("pi", "v"):
                if f"loss_ranked_{part}" in stats and self._ranked_pull(player):
                    row[f"ranked_{tag}_{part}"] = stats[f"loss_ranked_{part}"]
            for key, value in stats.items():
                tb.add_scalar(f"ppo/{player}/{key}", value, self.update)


def exit_message(trainer: Trainer) -> str | None:
    """What to tell the person when the run ends, or None for a stop they asked for."""
    if trainer.stop_requested:
        return None
    if trainer.exit_code:
        return f"stopped at update {trainer.update}: {trainer.halt_reason}"
    return f"finished at update {trainer.update} ({trainer.games} games, {trainer.hours:.1f} h)"


def notify(title: str, message: str) -> None:
    """A macOS notification on this Mac (nothing leaves it). Never fails the run."""
    script = f"display notification {json.dumps(message[:400])} with title {json.dumps(title)} sound name \"Basso\""
    try:
        subprocess.run(["osascript", "-e", script], timeout=10, check=False, capture_output=True)
    except (OSError, subprocess.TimeoutExpired) as e:
        log.warning("could not show a notification: %s", e)


def main(argv: list[str] | None = None) -> int:
    import sys
    cfg = parse_args(sys.argv[1:] if argv is None else argv)
    cfg.run_dir.mkdir(parents=True, exist_ok=True)
    handler = logging.FileHandler(cfg.run_dir / "events.log")
    handler.setFormatter(logging.Formatter("%(asctime)s %(levelname)s %(name)s: %(message)s"))
    root = logging.getLogger()
    root.addHandler(handler)
    root.setLevel(logging.INFO)
    message, trainer = None, None
    try:
        trainer = Trainer(cfg)
        code = asyncio.run(trainer.run())
        if trainer.exit_code:
            trainer.record_halt()
        message = exit_message(trainer)
        return code
    except Exception as e:
        message = f"crashed: {e!r}"
        if trainer is not None:
            trainer.exit_code, trainer.halt_reason = trainer.exit_code or 1, message
            trainer.record_halt()
        raise
    finally:
        if message:
            log.info("%s", message)
            notify(f"optcg-ai {cfg.run}", message)
        root.removeHandler(handler)
        handler.close()


if __name__ == "__main__":
    raise SystemExit(main())
