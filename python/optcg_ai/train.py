"""Self-play training loop: python -m optcg_ai.train --run rocks_v1 [--resume] ...

Plays games through headless sim workers, runs PPO per player, checkpoints, evaluates, and reports when
the matchup is done (both players plateaued and the meta deck's self-play win rate is near the expected
human matchup rate).
"""
from __future__ import annotations

import argparse
import asyncio
import csv
import json
import logging
import os
import random
import time
from collections import deque
from dataclasses import asdict, dataclass, field
from pathlib import Path

import torch
from torch.utils.tensorboard import SummaryWriter

from optcg_ai.agents import NetAgent
from optcg_ai.cards import CardDB, load_deck
from optcg_ai.model import PolicyValueNet
from optcg_ai.ppo import PPOConfig, all_finite, ppo_update
from optcg_ai.selfplay import (
    NOT_PLATEAUED, AgentRegistry, LeagueMatchmaker, SelfPlayPolicy, is_done, meta_won, plateau_entry,
)
from optcg_ai.server import BridgeServer
from optcg_ai.workers import SIM_DATA_DIR, RestartBudget, WorkerPool, install_decks

REPO = Path(__file__).resolve().parents[2]
log = logging.getLogger("optcg.train")

METRIC_FIELDS = ["update", "games", "hours", "games_per_hour", "selfplay_meta_winrate",
                 "eval_meta_vs_random", "eval_buggy_vs_random", "eval_old_meta_vs_buggy", "eval_meta_vs_old_buggy",
                 "improve_meta", "improve_buggy", "done", "decisions", "noops", "stalls", "aborts", "disconnects",
                 "errors", "timeouts", "probe_fails"]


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
    worker_timeout: float = 600.0  # seconds a worker may stay silent mid-game before it is killed
    warm_start: dict[str, str] = field(default_factory=dict)
    runs_dir: str = str(REPO / "runs")
    d_model: int = 128
    layers: int = 2
    resume: bool = False

    @property
    def run_dir(self) -> Path:
        return Path(self.runs_dir) / self.run

    @property
    def buggy(self) -> str:
        return next(p for p in self.players if p != self.meta)


def parse_args(argv: list[str]) -> TrainConfig:
    p = argparse.ArgumentParser(prog="optcg_ai.train")
    p.add_argument("--run", required=True)
    p.add_argument("--players", type=json.loads, help='JSON {"name": "decks/x.txt", ...}')
    p.add_argument("--warm-start", type=json.loads, help='JSON {"player": "path/to/checkpoint.pt"}')
    defaults = TrainConfig(run="")
    for name in ("meta", "expected_meta_winrate", "workers", "games_per_update", "league_prob", "checkpoint_every",
                 "eval_every", "eval_games", "plateau_lookback", "plateau_threshold", "band", "device", "seed",
                 "max_hours", "max_updates", "runs_dir", "d_model", "layers", "worker_timeout"):
        value = getattr(defaults, name)
        kind = type(value) if value is not None else (float if name == "max_hours" else int)
        p.add_argument("--" + name.replace("_", "-"), type=kind, default=value)
    p.add_argument("--stop-when-done", action="store_true")
    p.add_argument("--resume", action="store_true")
    a = vars(p.parse_args(argv))
    players = a.pop("players") or defaults.players
    warm = a.pop("warm_start") or {}
    return TrainConfig(players=players, warm_start=warm, **a)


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
        self.nets = {p: PolicyValueNet(self.db.size, d=cfg.d_model, layers=cfg.layers).to(cfg.device) for p in cfg.players}
        self.opts = {p: torch.optim.Adam(self.nets[p].parameters(), lr=cfg.ppo.lr) for p in cfg.players}
        for player, path in cfg.warm_start.items():
            self.nets[player].load_state_dict(torch.load(path, map_location=cfg.device, weights_only=True)["state_dict"])
            log.info("warm start %s from %s", player, path)
        if cfg.resume:
            self._load()
        else:
            self._checkpoint()  # update 0: the untrained (or warm-started) players, the first look-back targets
        # Inference copies on CPU, always separate from the training nets: PPO updates run in a background
        # thread while the sims keep playing with these, and the trained weights are copied over after.
        self.infer = {p: self._cpu_copy(self.nets[p]) for p in cfg.players}
        self.exit_code = 0
        self.broken = False  # a diverged update: never checkpoint those weights
        self._last_checkpoint = self.update

    def _cpu_copy(self, net: PolicyValueNet) -> PolicyValueNet:
        copy = PolicyValueNet(**net.config)
        copy.load_state_dict({k: v.detach().cpu().clone() for k, v in net.state_dict().items()})
        return copy.eval()

    def _sync_inference(self, player: str) -> None:
        self.infer[player].load_state_dict({k: v.detach().cpu() for k, v in self.nets[player].state_dict().items()})

    def _ckpt_path(self, player: str, update: int) -> Path:
        return self.dir / "checkpoints" / f"{player}@{update}.pt"

    def _checkpoint(self) -> None:
        for p, net in self.nets.items():
            _atomic_save({"config": net.config, "state_dict": net.state_dict(), "optimizer": self.opts[p].state_dict(),
                          "update": self.update}, self._ckpt_path(p, self.update))
            if self.update not in self.league[p]:
                self.league[p].append(self.update)
        self._last_checkpoint = self.update
        _atomic_json({"update": self.update, "games": self.games, "hours": self.hours, "league": self.league,
                      "selfplay": list(self.selfplay), "improvements": self.improvements,
                      "config": {k: v for k, v in asdict(self.cfg).items() if k != "ppo"}}, self.dir / "state.json")

    def _load(self) -> None:
        state = json.loads((self.dir / "state.json").read_text())
        self.update, self.games, self.hours = state["update"], state["games"], state["hours"]
        self.league = {p: list(v) for p, v in state["league"].items()}
        self.selfplay.extend(state["selfplay"])
        self.improvements = [tuple(x) for x in state["improvements"]]
        for p, net in self.nets.items():
            blob = torch.load(self._ckpt_path(p, self.update), map_location=self.cfg.device, weights_only=True)
            net.load_state_dict(blob["state_dict"])
            self.opts[p].load_state_dict(blob["optimizer"])
        log.info("resumed %s at update %d (%d games, %.2f h)", self.cfg.run, self.update, self.games, self.hours)

    def _frozen(self, name: str) -> NetAgent:
        player, update = name.split("@")
        blob = torch.load(self._ckpt_path(player, int(update)), map_location="cpu", weights_only=True)
        net = PolicyValueNet(**blob["config"])
        net.load_state_dict(blob["state_dict"])
        return NetAgent(net.eval(), "cpu")

    def _lookback(self, player: str) -> int:
        target = self.update - self.cfg.plateau_lookback
        past = [u for u in self.league[player] if u <= max(target, 0)]
        return max(past) if past else min(self.league[player])

    async def run(self) -> int:
        cfg = self.cfg
        install_decks({name: REPO / path for name, path in cfg.players.items()}, SIM_DATA_DIR)
        registry = AgentRegistry({p: NetAgent(self.infer[p], "cpu") for p in cfg.players}, self._frozen, seed=cfg.seed)
        policy = SelfPlayPolicy(self.decks, self.db, registry)
        mm = LeagueMatchmaker((cfg.meta, cfg.buggy), cfg.league_prob, random.Random(cfg.seed + self.update),
                              start_game=self.games * 10)
        mm.league = self.league
        server = BridgeServer(policy, mm, idle_timeout=cfg.worker_timeout)
        port = await server.start()
        pool = WorkerPool(REPO / "sim" / "OPTCGSim.app", port, self.dir / "sim_logs", cfg.workers)
        pool.start()
        self._server, self._pool, self._policy = server, pool, policy
        self._budget = RestartBudget(limit=2 * cfg.workers)
        self._results_checked = 0
        tb = SummaryWriter(str(self.dir / "tb"))
        metrics_path = self.dir / "metrics.csv"
        new_file = not metrics_path.exists()
        metrics_file = metrics_path.open("a", newline="")
        writer = csv.DictWriter(metrics_file, fieldnames=METRIC_FIELDS)
        if new_file:
            writer.writeheader()
        start = time.time()
        hours_at_start = self.hours
        results_seen = 0
        log.info("training %s: %s vs %s on %d workers (port %d)", cfg.run, cfg.meta, cfg.buggy, cfg.workers, port)
        try:
            while True:
                while policy.pending_train_games < cfg.games_per_update and not self._unhealthy():
                    await asyncio.sleep(0.2)
                if self.exit_code:
                    break
                results_seen = self._count_results(policy, results_seen)
                trajectories = policy.take_trajectories()
                stats = {}
                for p in cfg.players:
                    mine = [t for t in trajectories if t.player == p]
                    # In a thread, so the sims keep playing (with the inference copies) during the update.
                    stats[p] = await asyncio.to_thread(ppo_update, self.nets[p], self.opts[p], mine, cfg.ppo, cfg.device)
                    if not all_finite(stats[p]):
                        log.error("PPO update for %s diverged %s; stopping without saving these weights", p, stats[p])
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
                    if self.exit_code:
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
                if cfg.max_updates is not None and self.update >= cfg.max_updates:
                    break
                if cfg.max_hours is not None and self.hours >= cfg.max_hours:
                    break
        finally:
            if not self.broken and self.update != self._last_checkpoint:
                self._checkpoint()
            metrics_file.close()
            tb.close()
            pool.stop()
            await server.stop()
        return self.exit_code

    def _unhealthy(self) -> bool:
        """Relaunch dead workers; stop the run (exit_code) on a changed sim or a relaunch loop."""
        restarted = self._pool.restart_dead()
        for w in restarted:
            log.warning("restarted sim worker %d", w)
        self._budget.restarted(len(restarted))
        if len(self._policy.results) > self._results_checked:
            self._results_checked = len(self._policy.results)
            self._budget.game_finished()
        if self._server.fatal:
            log.error("the sim no longer matches the bridge; rebuild with scripts/make_sim_copy.sh: %s", self._server.fatal)
            self.exit_code = 3
        elif self._budget.tripped:
            log.error("sim workers keep dying with no game finishing; stopping (see %s)", self.dir / "sim_logs")
            self.exit_code = 2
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
        return seen

    def _fill_row(self, row: dict, sstats: dict, ppo_stats: dict, tb: SummaryWriter) -> None:
        current = sum(self.selfplay) / len(self.selfplay) if self.selfplay else None
        row.update(update=self.update, games=self.games, hours=round(self.hours, 4),
                   games_per_hour=round(self.games / self.hours, 1) if self.hours > 0 else "",
                   selfplay_meta_winrate=current, decisions=sstats["decisions"], noops=sstats["noops"],
                   stalls=sstats["stalls"], aborts=sstats["aborts"], disconnects=sstats["disconnects"],
                   errors=sstats["errors"], timeouts=sstats["timeouts"], probe_fails=sstats["probe_fails"])
        for key, value in row.items():
            if key != "update" and isinstance(value, (int, float)) and value is not None:
                tb.add_scalar(key, value, self.update)
        for player, stats in ppo_stats.items():
            for key, value in stats.items():
                tb.add_scalar(f"ppo/{player}/{key}", value, self.update)


def main(argv: list[str] | None = None) -> int:
    import sys
    cfg = parse_args(sys.argv[1:] if argv is None else argv)
    cfg.run_dir.mkdir(parents=True, exist_ok=True)
    handler = logging.FileHandler(cfg.run_dir / "events.log")
    handler.setFormatter(logging.Formatter("%(asctime)s %(levelname)s %(name)s: %(message)s"))
    root = logging.getLogger()
    root.addHandler(handler)
    root.setLevel(logging.INFO)
    try:
        return asyncio.run(Trainer(cfg).run())
    finally:
        root.removeHandler(handler)
        handler.close()


if __name__ == "__main__":
    raise SystemExit(main())
