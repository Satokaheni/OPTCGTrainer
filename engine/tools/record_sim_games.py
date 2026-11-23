"""Record complete sim games for the Rust engine's replay tests.

Runs headless sim workers with -optcgSendForced, so single-option moves reach the recorder too, and saves every
finished game as gzipped JSON in the saved-game shape (optcg_ai.imitation.HumanGameRecord) plus "source" and "agents".

    cd python && uv run python ../engine/tools/record_sim_games.py --games 1000
"""
from __future__ import annotations

import argparse
import asyncio
import gzip
import itertools
import json
import logging
import os
import shutil
import subprocess
import tempfile
from pathlib import Path

from optcg_ai.agents import NetAgent
from optcg_ai.cards import CardDB, load_deck
from optcg_ai.model import load as load_net
from optcg_ai.protocol import Decision, GameEnd
from optcg_ai.selfplay import RANDOM, AgentRegistry, SelfPlayPolicy
from optcg_ai.server import BridgeServer, Matchup, Policy
from optcg_ai.train import REPO
from optcg_ai.workers import SIM_DATA_DIR, RestartBudget, WorkerPool, install_decks

log = logging.getLogger("optcg.record")

SOURCE = "sim-1.45b-recorder"
DECKS = ("rocks", "buggy_user")
WORKER_ARGS = ["-optcgMaxDecisions", "1500", "-optcgSendForced"]
GB = 10**9


class RecordingPolicy:
    """Server Policy that plays through `inner` and saves each finished game to out_dir/<game>.json.gz.

    Forced decisions go to `inner` like any other, because its reveal tracker must see every log line."""

    def __init__(self, inner: Policy, out_dir: Path, cap_bytes: int):
        self.inner = inner
        self.out_dir = Path(out_dir)
        self.cap_bytes = cap_bytes
        self.written = 0
        self.aborted = 0
        self.skipped = 0  # finished games not saved because the folder was full
        self._games: dict[int, tuple[Matchup, list[dict]]] = {}
        self._bytes = sum(p.stat().st_size for p in self.out_dir.glob("*.json.gz"))
        self._cap_logged = False

    @property
    def capped(self) -> bool:
        return self._bytes >= self.cap_bytes

    def begin_game(self, worker: int, m: Matchup) -> None:
        self._games[worker] = (m, [])
        self.inner.begin_game(worker, m)

    async def act(self, worker: int, d: Decision) -> int:
        chosen = await self.inner.act(worker, d)
        game = self._games.get(worker)
        if game is not None:
            m, moves = game
            # last_noop describes the PREVIOUS move: its pick changed nothing (the sim's own Progress.Signature
            # check). It is not a property of this decision.
            moves.append({"by": m.agents[d.actor], "step": d.step, "actor": d.actor, "state": d.state, "log": d.log,
                          "actions": d.actions, "chosen": chosen, "forced": d.forced, "last_noop": d.last_noop})
        return chosen

    def end_game(self, worker: int, e: GameEnd) -> None:
        self.inner.end_game(worker, e)
        game = self._games.pop(worker, None)
        if game is None or game[0].game != e.game:
            return
        if self.capped:
            self.skipped += 1
            if not self._cap_logged:
                log.warning("%s holds %d bytes, over the %d byte cap: no more games are saved", self.out_dir,
                            self._bytes, self.cap_bytes)
                self._cap_logged = True
            return
        m, moves = game
        record = {"game": m.game, "human_seat": None, "first": m.first, "decks": {0: m.deck_a, 1: m.deck_b},
                  "winner": e.winner, "reason": e.reason, "moves": moves, "source": SOURCE,
                  "agents": {0: m.agents[0], 1: m.agents[1]}}
        self.out_dir.mkdir(parents=True, exist_ok=True)
        path = self.out_dir / f"{m.game}.json.gz"
        tmp = path.with_name(path.name + ".tmp")
        with gzip.open(tmp, "wt", encoding="utf-8") as f:
            json.dump(record, f, separators=(",", ":"))
        os.replace(tmp, path)
        self._bytes += path.stat().st_size
        self.written += 1

    def abort_game(self, worker: int, game: int, reason: str) -> None:
        held = self._games.get(worker)
        if held is not None and held[0].game == game:
            del self._games[worker]
            self.aborted += 1
        self.inner.abort_game(worker, game, reason)

    def observe_human(self, worker: int, m) -> None:
        self.inner.observe_human(worker, m)


def make_matchups(games: int, random_share: float, start: int = 0) -> list[Matchup]:
    """Seats swap every game and the first player every two games, so all four seat/first combinations
    come up equally. The first random_share of the games are random vs random, the rest net vs net."""
    n_random = round(random_share * games)
    out = []
    for i in range(games):
        a, b = DECKS if i % 2 == 0 else DECKS[::-1]
        agents = (RANDOM, RANDOM) if i < n_random else (a, b)
        out.append(Matchup(game=start + i, deck_a=a, deck_b=b, agents=agents, mode="eval", first=(i // 2) % 2))
    return out


class _Playlist:
    def __init__(self, matchups: list[Matchup]):
        self._left = list(reversed(matchups))

    @property
    def empty(self) -> bool:
        return not self._left

    def next_game(self, worker: int) -> Matchup | None:
        return self._left.pop() if self._left else None


def sim_running() -> bool:
    return subprocess.run(["pgrep", "-f", "OPTCGSim"], capture_output=True).returncode == 0


def next_free_game(out_dir: Path) -> int:
    """One past the highest saved game id, so a second run adds games instead of overwriting the first's."""
    ids = [int(p.name.split(".")[0]) for p in Path(out_dir).glob("*.json.gz") if p.name.split(".")[0].isdigit()]
    return max(ids, default=-1) + 1


def _resolve(path: str) -> Path:
    p = Path(path)
    return p if p.is_absolute() else REPO / p


def parse_args(argv: list[str]) -> argparse.Namespace:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--games", type=int, default=1000)
    ap.add_argument("--random-share", type=float, default=0.5, help="share of games played random vs random")
    ap.add_argument("--workers", type=int, default=4)
    ap.add_argument("--out", default="engine/recordings")
    ap.add_argument("--cap-gb", type=float, default=1.0)
    ap.add_argument("--rocks-ckpt", default="runs/rocks_v3/checkpoints/rocks@latest.pt")
    ap.add_argument("--buggy-ckpt", default="runs/rocks_v3/checkpoints/buggy_user@latest.pt")
    return ap.parse_args(argv)


async def record(policy: RecordingPolicy, matchups: list[Matchup], workers: int, log_dir: Path) -> int:
    playlist = _Playlist(matchups)
    server = BridgeServer(policy, playlist, idle_timeout=600, games_per_worker=250)
    # The server seeds the sim's deals from a counter that starts at 1 every run; carry on past the earlier runs' games.
    server._seeds = itertools.count(min((m.game for m in matchups), default=0) + 1)
    port = await server.start()
    pool = WorkerPool(REPO / "sim" / "OPTCGSim.app", port, log_dir, min(workers, len(matchups)),
                      extra_args=WORKER_ARGS)
    pool.start()
    budget = RestartBudget(limit=2 * workers)
    seen = 0
    try:
        while policy.written + policy.skipped + policy.aborted < len(matchups):
            await asyncio.sleep(1)
            if not playlist.empty:
                budget.restarted(len(pool.restart_dead()))
            if policy.written + policy.skipped > seen:
                seen = policy.written + policy.skipped
                budget.game_finished()
                if seen % 25 == 0:
                    log.info("%d games recorded, %d aborted", policy.written, policy.aborted)
            if server.fatal:
                log.error("the sim no longer matches the bridge; rebuild with scripts/make_sim_copy.sh: %s", server.fatal)
                return 3
            if budget.tripped:
                log.error("sim workers keep dying with no game finishing (logs in %s)", log_dir)
                return 2
            if policy.capped:
                log.warning("recording folder is full; stopping")
                break
            if playlist.empty and not any(p.poll() is None for p in pool.procs.values()):
                log.warning("every worker has exited and the playlist is empty, with games unaccounted for")
                break
    finally:
        pool.stop()
        await server.stop()
    log.info("done: %d recorded, %d aborted, %d not saved (folder full)", policy.written, policy.aborted,
             policy.skipped)
    return 0


def main(argv: list[str] | None = None) -> int:
    import sys
    args = parse_args(sys.argv[1:] if argv is None else argv)
    logging.basicConfig(level=logging.INFO, format="%(asctime)s %(levelname)s %(name)s: %(message)s")
    if sim_running():
        log.error("an OPTCGSim process is running (pgrep -f OPTCGSim); stop it before recording")
        return 1
    db = CardDB.from_dump(REPO / "data" / "cards_dump.jsonl")
    decks = {name: load_deck(REPO / "decks" / f"{name}.txt") for name in DECKS}
    current: dict[str, NetAgent] = {}
    if args.random_share < 1:
        for name, ckpt in zip(DECKS, (args.rocks_ckpt, args.buggy_ckpt)):
            current[name] = NetAgent(load_net(_resolve(ckpt), db.size).eval(), "cpu")
    out_dir = _resolve(args.out)
    start = next_free_game(out_dir)
    registry = AgentRegistry(current, frozen_loader=None, seed=start)
    policy = RecordingPolicy(SelfPlayPolicy(decks, db, registry), out_dir, int(args.cap_gb * GB))
    install_decks({name: REPO / "decks" / f"{name}.txt" for name in DECKS}, SIM_DATA_DIR)
    log_dir = Path(tempfile.mkdtemp(prefix="optcg-record-"))
    try:
        return asyncio.run(record(policy, make_matchups(args.games, args.random_share, start), args.workers, log_dir))
    finally:
        if not any(log_dir.glob("*.crash.log")):
            shutil.rmtree(log_dir, ignore_errors=True)
        else:
            log.warning("a sim copy crashed; its log is kept in %s", log_dir)


if __name__ == "__main__":
    raise SystemExit(main())
