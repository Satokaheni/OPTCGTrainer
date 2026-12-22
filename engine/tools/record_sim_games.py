"""Record complete sim games for the Rust engine's replay tests.

Runs headless sim workers with -optcgSendForced, so single-option moves reach the recorder too, and saves every
finished game as gzipped JSON in the saved-game shape (optcg_ai.imitation.HumanGameRecord) plus "source" and "agents".

    cd python && uv run python ../engine/tools/record_sim_games.py --games 1000

With --playlist FILE (made by `optcg playlist`) it plays the pairs of decks in the file, random bots only, on the
sim copy of the playlist's card set, and writes to engine/recordings-<set>/. Each game file then carries the deck
lists it was played with ("deck_texts") and the card set ("set"), so the replay test needs no deck files.

With --sim <version> it records on sim/<version>/OPTCGSim.app, the copy scripts/update_cards.sh makes, which has its
own data folder. That holds for --sim 1.45b too: it is a new copy, not the training copy. Without --sim it records on
sim/OPTCGSim.app, the copy the training code uses.
"""
from __future__ import annotations

import argparse
import asyncio
import gzip
import hashlib
import itertools
import json
import logging
import os
import re
import shutil
import subprocess
import tempfile
from pathlib import Path
from typing import NamedTuple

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
VERSION = re.compile(r"[0-9]+\.[0-9]+[a-z]?")  # like 1.46a; scripts/make_sim_copy.sh and update_cards.sh accept the same
BUNDLE_ID = "com.Batsu.OPTCGSim.ai"
DECKS = ("rocks", "buggy_user")
WORKER_ARGS = ["-optcgMaxDecisions", "1500", "-optcgSendForced"]
GB = 10**9


class RecordingPolicy:
    """Server Policy that plays through `inner` and saves each finished game to out_dir/<game>.json.gz.

    Forced decisions go to `inner` like any other, because its reveal tracker must see every log line."""

    def __init__(self, inner: Policy, out_dir: Path, cap_bytes: int, source: str = SOURCE,
                 deck_texts: dict[str, str] | None = None, set_name: str | None = None):
        self.inner = inner
        self.source = source
        self.deck_texts = deck_texts  # deck name -> its NxCARDID lines, for games whose decks have no file in decks/
        self.set_name = set_name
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
                  "winner": e.winner, "reason": e.reason, "moves": moves, "source": self.source,
                  "agents": {0: m.agents[0], 1: m.agents[1]}}
        if self.deck_texts is not None:
            record["deck_texts"] = {0: self.deck_texts[m.deck_a], 1: self.deck_texts[m.deck_b]}
        if self.set_name is not None:
            record["set"] = self.set_name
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


class SimCopy(NamedTuple):
    app: Path
    data_dir: Path
    source: str


def sim_copy(version: str | None) -> SimCopy:
    """The patched sim a recording runs on. No version is the 1.45b copy the training code uses; a version is
    the copy scripts/update_cards.sh made for it, with its own data folder. Its source label says so, because
    the same sim version in the training copy is a different install."""
    if version is None:
        return SimCopy(REPO / "sim" / "OPTCGSim.app", SIM_DATA_DIR, SOURCE)
    return SimCopy(REPO / "sim" / version / "OPTCGSim.app", SIM_DATA_DIR.with_name(f"{BUNDLE_ID}-{version}"),
                   f"sim-{version}-recorder-own-copy")


def sim_logs(copy: SimCopy) -> set[Path]:
    """The combat logs the sim has saved by itself in the copy's data folder, about 110 KB for each game."""
    folder = copy.data_dir / "CombatLogs" / "AutoSaved"
    if folder.is_symlink() or not folder.is_dir():
        return set()
    return {path for path in folder.iterdir() if path.is_file() and not path.is_symlink()}


def delete_new_sim_logs(copy: SimCopy, before: set[Path]) -> None:
    """Deletes the logs that came since `before`: the recordings hold everything in them. The training copy's
    folder is shared with other runs, so it is never touched."""
    if copy.data_dir == SIM_DATA_DIR:
        return
    for path in sim_logs(copy) - before:
        path.unlink(missing_ok=True)


class Playlist(NamedTuple):
    set: str
    pairs: list[tuple[str, str]]


SET_NAME = re.compile(r"[0-9]+\.[0-9]+[a-z]?(\.[0-9]+)?")


def read_playlist(path: Path) -> Playlist:
    """The playlist `optcg playlist` wrote: {"set": "1.46a", "pairs": [[deck text, deck text], ...]}."""
    try:
        data = json.loads(Path(path).read_text())
        name, pairs = data["set"], data["pairs"]
        ok = (isinstance(name, str) and SET_NAME.fullmatch(name) and isinstance(pairs, list) and pairs
              and all(isinstance(p, list) and len(p) == 2 and all(isinstance(t, str) and t.strip() for t in p)
                      for p in pairs))
    except (OSError, ValueError, KeyError, TypeError) as e:
        raise ValueError(f"{path} is not a playlist: {e}") from e
    if not ok:
        raise ValueError(f"{path} is not a playlist: it needs a card set name and a list of pairs of deck texts")
    return Playlist(name, [(a, b) for a, b in pairs])


def deck_name(text: str) -> str:
    """A sim deck name for a deck list: the same list always has the same name, and no list shares a name."""
    return "pl_" + hashlib.sha1(text.encode()).hexdigest()[:10]


def playlist_matchups(pairs: list[tuple[str, str]], start: int = 0) -> tuple[list[Matchup], dict[str, str]]:
    """Random bots play every pair. The first player alternates, so each deck goes first as often as second.
    Returns the games and each deck name's list."""
    texts: dict[str, str] = {}
    out = []
    for i, (a, b) in enumerate(pairs):
        names = [deck_name(a), deck_name(b)]
        texts[names[0]], texts[names[1]] = a, b
        out.append(Matchup(game=start + i, deck_a=names[0], deck_b=names[1], agents=(RANDOM, RANDOM), mode="eval",
                           first=i % 2))
    return out, texts


def sim_version_of(set_name: str) -> str:
    """The sim version a card set came from: 1.46a for 1.46a.2."""
    return set_name.split(".")[0] + "." + set_name.split(".")[1]


def cards_file(set_name: str) -> Path:
    """The set's card lines: data/<set>/cards.jsonl, or the old pair's file for 1.44a."""
    return REPO / "data" / "cards_dump.jsonl" if set_name == "1.44a" else REPO / "data" / set_name / "cards.jsonl"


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
    return subprocess.run(["pgrep", "-x", "OPTCGSim"], capture_output=True).returncode == 0


def next_free_game(out_dir: Path) -> int:
    """One past the highest saved game id, so a second run adds games instead of overwriting the first's."""
    ids = [int(p.name.split(".")[0]) for p in Path(out_dir).glob("*.json.gz") if p.name.split(".")[0].isdigit()]
    return max(ids, default=-1) + 1


def _resolve(path: str) -> Path:
    p = Path(path)
    return p if p.is_absolute() else REPO / p


def parse_args(argv: list[str]) -> argparse.Namespace:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--sim", default=None, metavar="VERSION",
                    help="record on the copy scripts/update_cards.sh made for this sim version "
                         "(default: the training copy at sim/OPTCGSim.app; --sim 1.45b is a separate, new copy)")
    ap.add_argument("--playlist", default=None, metavar="FILE",
                    help="play the pairs of decks in this file (from `optcg playlist`), random bots only, and write to "
                         "engine/recordings-<set>/ unless --out says otherwise; --sim defaults to the playlist's set")
    ap.add_argument("--games", type=int, default=None,
                    help="games to record (default: 1000, or every pair of the playlist)")
    ap.add_argument("--random-share", type=float, default=0.5, help="share of games played random vs random")
    ap.add_argument("--workers", type=int, default=4)
    ap.add_argument("--out", default=None, help="default: engine/recordings, or engine/recordings-<set> for a playlist")
    ap.add_argument("--cap-gb", type=float, default=1.0)
    ap.add_argument("--don-cards", action="store_true",
                    help="list every DON!! card by itself in each state, for games in which a player picks DON!! cards; "
                         "needs an engine that knows the field (older ones report a difference)")
    ap.add_argument("--rocks-ckpt", default="runs/rocks_v3/checkpoints/rocks@latest.pt")
    ap.add_argument("--buggy-ckpt", default="runs/rocks_v3/checkpoints/buggy_user@latest.pt")
    return ap.parse_args(argv)


def don_cards_of(args: argparse.Namespace) -> dict[str, bool]:
    """What `record` is told of --don-cards: nothing when it wasn't asked for."""
    return {"don_cards": True} if args.don_cards else {}


async def record(policy: RecordingPolicy, matchups: list[Matchup], workers: int, log_dir: Path,
                 app: Path = REPO / "sim" / "OPTCGSim.app", don_cards: bool = False) -> int:
    playlist = _Playlist(matchups)
    server = BridgeServer(policy, playlist, idle_timeout=600, games_per_worker=250)
    # The server seeds the sim's deals from a counter that starts at 1 every run; carry on past the earlier runs' games.
    server._seeds = itertools.count(min((m.game for m in matchups), default=0) + 1)
    port = await server.start()
    pool = WorkerPool(app, port, log_dir, min(workers, len(matchups)),
                      extra_args=WORKER_ARGS + (["-optcgDonCards"] if don_cards else []))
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
                log.error("the sim no longer matches the bridge; rebuild the copy with scripts/make_sim_copy.sh or scripts/update_cards.sh: %s", server.fatal)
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
    if args.sim is not None and not VERSION.fullmatch(args.sim):
        log.error("--sim needs a version like 1.46a (digits, a dot, digits, at most one lowercase letter), not %r; "
                  "leave it out to use the training copy", args.sim)
        return 2
    plan = None
    if args.playlist is not None:
        try:
            plan = read_playlist(_resolve(args.playlist))
        except ValueError as e:
            log.error("%s", e)
            return 2
        if args.sim is not None and sim_version_of(plan.set) != args.sim:
            log.error("the playlist is for the card set %s, which came from sim %s, and --sim says %s; games recorded "
                      "on one sim would be marked as the other's", plan.set, sim_version_of(plan.set), args.sim)
            return 2
    if sim_running():
        log.error("an OPTCGSim process is running (pgrep -x OPTCGSim); stop it before recording")
        return 1
    version = args.sim if plan is None or args.sim is not None else sim_version_of(plan.set)
    copy = sim_copy(version)
    if not copy.app.exists():
        make = f"scripts/update_cards.sh {version}" if version else "scripts/make_sim_copy.sh"
        log.error("no sim copy at %s; make it with %s", copy.app, make)
        return 1
    if plan is not None:
        return record_playlist(args, plan, copy)
    games = 1000 if args.games is None else args.games
    out_dir = _resolve(args.out or "engine/recordings")
    db = CardDB.from_dump(REPO / "data" / "cards_dump.jsonl")
    decks = {name: load_deck(REPO / "decks" / f"{name}.txt") for name in DECKS}
    current: dict[str, NetAgent] = {}
    if args.random_share < 1:
        for name, ckpt in zip(DECKS, (args.rocks_ckpt, args.buggy_ckpt)):
            current[name] = NetAgent(load_net(_resolve(ckpt), db.size).eval(), "cpu")
    start = next_free_game(out_dir)
    registry = AgentRegistry(current, frozen_loader=None, seed=start)
    policy = RecordingPolicy(SelfPlayPolicy(decks, db, registry), out_dir, int(args.cap_gb * GB), copy.source)
    install_decks({name: REPO / "decks" / f"{name}.txt" for name in DECKS}, copy.data_dir)
    log_dir = Path(tempfile.mkdtemp(prefix="optcg-record-"))
    logs_before = sim_logs(copy)
    try:
        return asyncio.run(record(policy, make_matchups(games, args.random_share, start), args.workers, log_dir,
                                  copy.app, **don_cards_of(args)))
    finally:
        if not any(log_dir.glob("*.crash.log")):
            shutil.rmtree(log_dir, ignore_errors=True)
            delete_new_sim_logs(copy, logs_before)
        else:
            log.warning("a sim copy crashed; its log is kept in %s", log_dir)


def record_playlist(args: argparse.Namespace, plan: Playlist, copy: SimCopy) -> int:
    """Random bots play the playlist's pairs of decks on the sim copy, and each game is saved with its deck lists
    and card set."""
    cards = cards_file(plan.set)
    if not cards.exists():
        log.error("the playlist is for the card set %s, which has no cards at %s", plan.set, cards)
        return 1
    out_dir = _resolve(args.out or f"engine/recordings-{plan.set}")
    pairs = plan.pairs if args.games is None else plan.pairs[:args.games]
    start = next_free_game(out_dir)
    matchups, texts = playlist_matchups(pairs, start)
    work = Path(tempfile.mkdtemp(prefix="optcg-playlist-"))
    log_dir = Path(tempfile.mkdtemp(prefix="optcg-record-"))
    logs_before = sim_logs(copy)
    try:
        files = {}
        for name, text in texts.items():
            files[name] = work / f"{name}.txt"
            files[name].write_text(text)
        decks = {name: load_deck(path) for name, path in files.items()}
        registry = AgentRegistry({}, frozen_loader=None, seed=start)
        policy = RecordingPolicy(SelfPlayPolicy(decks, CardDB.from_dump(cards), registry), out_dir,
                                 int(args.cap_gb * GB), copy.source, deck_texts=texts, set_name=plan.set)
        install_decks(files, copy.data_dir)
        return asyncio.run(record(policy, matchups, args.workers, log_dir, copy.app, **don_cards_of(args)))
    finally:
        shutil.rmtree(work, ignore_errors=True)
        if not any(log_dir.glob("*.crash.log")):
            shutil.rmtree(log_dir, ignore_errors=True)
            delete_new_sim_logs(copy, logs_before)
        else:
            log.warning("a sim copy crashed; its log is kept in %s", log_dir)


if __name__ == "__main__":
    raise SystemExit(main())
