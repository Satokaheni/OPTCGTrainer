"""A play session: Zach plays his Buggy list against the latest Rocks AI in a window of the patched sim.

Neither AI changes during a session. After every game the game is saved (Rocks's moves with the probability and value
it gave them, so its next 10 self-play updates can train on the game) and he gets his result and record. After the
batch, the "you" bot is rebuilt from the current Buggy and copies all his decisions so far; it is then measured
against Rocks and joins Rocks's training only if it wins at least as often as the Buggy AI.
A broken game (unmatched input, crash, closed window, 15 minutes of silence) is dropped: nothing saved.

    scripts/play.sh --run rocks_v1 [--games 6]
"""
from __future__ import annotations

import argparse
import asyncio
import json
import logging
import math
import shutil
import signal
import tempfile
import time
from dataclasses import dataclass, field
from pathlib import Path

import torch

from optcg_ai.agents import NetAgent
from optcg_ai.cards import CardDB, load_deck
from optcg_ai.imitation import (
    HumanGameRecord, HumanGameStore, imitation_accuracy, imitation_examples, imitation_steps, imitation_update,
)
from optcg_ai.model import PolicyValueNet, from_config, load as load_net
from optcg_ai.ppo import PPOConfig
from optcg_ai.protocol import Decision, GameEnd, HumanMove
from optcg_ai.selfplay import AgentRegistry, SelfPlayPolicy
from optcg_ai.server import BridgeServer, Matchup
from optcg_ai.train import REPO, _atomic_json, _atomic_save, notify
from optcg_ai.workers import SIM_DATA_DIR, WorkerPool, install_decks

log = logging.getLogger("optcg.play")
HUMAN_SEAT = 0  # the window draws the board from seat 0's side


@dataclass
class PlayConfig:
    run: str
    runs_dir: str = str(REPO / "runs")
    games: int = 6
    ai_delay_ms: int = 1000
    human_deck: str = "buggy_user"
    ai_deck: str = "rocks"
    you_bc_epochs: int = 8  # passes over his decisions when the you bot is rebuilt after a batch
    bc_batch: int = 64
    measure_games: int = 200  # games each for the you bot and the Buggy AI against Rocks after a batch
    idle_timeout: float = 900.0  # Zach: 15 minutes of silence from the window drops the game
    checkpoint: str | None = None  # an absolute path: this Rocks plays instead of rocks@latest.pt
    scripted_human: int | None = None  # test only: a stand-in plays his seat
    windowed: bool = True
    notify: bool = True
    device: str = "cpu"
    ppo: PPOConfig = field(default_factory=PPOConfig)

    @property
    def run_dir(self) -> Path:
        return Path(self.runs_dir) / self.run


def parse_args(argv: list[str]) -> PlayConfig:
    p = argparse.ArgumentParser(prog="optcg_ai.play")
    p.add_argument("--run", required=True)
    defaults = PlayConfig(run="")
    for name in ("runs_dir", "games", "ai_delay_ms", "you_bc_epochs", "bc_batch", "measure_games", "idle_timeout"):
        p.add_argument("--" + name.replace("_", "-"), type=type(getattr(defaults, name)), default=getattr(defaults, name))
    p.add_argument("--checkpoint", help="absolute path of the Rocks checkpoint to play (default: rocks@latest.pt)")
    p.add_argument("--scripted-human", type=int, help="test only: a scripted stand-in plays the human seat")
    p.add_argument("--headless", action="store_true", help="test only: no window")
    a = vars(p.parse_args(argv))
    headless = a.pop("headless")
    return PlayConfig(windowed=not headless, notify=not headless, **a)


class HumanMatchmaker:
    """Zach (seat 0, his Buggy list) against the AI's Rocks list. Going first alternates by finished game, carrying
    on from the games he played in earlier sessions (`played_before`), so a broken game is replayed with the same first player and a batch stays half and half. No more
    games after `games` finished ones, after two broken games in a row, or once stopped."""

    def __init__(self, games: int, start_game: int, human_deck: str = "buggy_user", ai_deck: str = "rocks",
                 played_before: int = 0):
        self.games, self._next_id = games, start_game
        self.played_before = played_before
        self.human_deck, self.ai_deck = human_deck, ai_deck
        self.finished = 0
        self.broken_in_a_row = 0
        self.stopped = False
        self.current_game: int | None = None

    def next_game(self, worker: int) -> Matchup | None:
        if self.done:
            return None
        first = HUMAN_SEAT if (self.played_before + self.finished) % 2 == 0 else 1 - HUMAN_SEAT
        m = Matchup(game=self._next_id, deck_a=self.human_deck, deck_b=self.ai_deck, agents=("human", self.ai_deck),
                    mode="human", human_seat=HUMAN_SEAT, first=first)
        self._next_id += 1
        self.current_game = m.game
        return m

    @property
    def done(self) -> bool:
        return self.stopped or self.finished >= self.games or self.broken_in_a_row >= 2

    def finish_game(self, broken: bool) -> None:
        if broken:
            self.broken_in_a_row += 1
        else:
            self.finished += 1
            self.broken_in_a_row = 0


class HumanSessionPolicy:
    """Plays the AI seat with the current Rocks net, keeps every move of the game in order (Rocks's with the
    probability and value it gave them), and hands finished or broken games to the session."""

    def __init__(self, session: Session, inner: SelfPlayPolicy):
        self.session, self.inner = session, inner
        self.moves: dict[int, list[dict]] = {}
        self.matchups: dict[int, Matchup] = {}

    def begin_game(self, worker: int, m: Matchup) -> None:
        self.inner.begin_game(worker, m)
        self.moves[worker], self.matchups[worker] = [], m

    async def act(self, worker: int, d: Decision) -> int:
        m, moves = self.matchups.get(worker), self.moves.get(worker)
        self.inner.last_choice.pop(worker, None)
        index = await self.inner.act(worker, d)
        if moves is None or self.matchups.get(worker) is not m:
            return index  # the game ended, or a new one began, while this move was chosen
        logp, value = self.inner.last_choice.get(worker, (None, None))
        move = {"by": "ai", "step": d.step, "actor": d.actor, "state": d.state, "log": d.log,
                "actions": d.actions, "chosen": index, "logp": logp, "value": value}
        if worker in self.inner.last_lookahead:
            move["lookahead"] = self.inner.last_lookahead[worker]
        moves.append(move)
        return index

    def observe_human(self, worker: int, m: HumanMove) -> None:
        self.inner.observe_human(worker, m)  # his moves' log lines reach Rocks's reveal tracker
        self.moves.setdefault(worker, []).append({"by": "human", "step": m.step, "actor": m.actor, "state": m.state,
                                                  "log": m.log, "actions": m.actions, "chosen": m.chosen})

    def end_game(self, worker: int, e: GameEnd) -> None:
        m = self.matchups.get(worker)
        self.inner.end_game(worker, e)
        self.inner.take_trajectories()  # Rocks trains on the saved record later, in self-play, not now
        if m is None or m.game != e.game:
            return  # not this worker's current game
        del self.matchups[worker]
        moves = self.moves.pop(worker, [])
        record = HumanGameRecord(game=e.game, human_seat=m.human_seat, first=m.first,
                                 decks={0: m.deck_a, 1: m.deck_b}, winner=e.winner, reason=e.reason,
                                 moves=sorted(moves, key=lambda mv: mv["step"]),
                                 ai_update=self.session.ai_update,
                                 ai_checkpoint=self.session.ai_checkpoint,
                                 lookahead=any("lookahead" in mv for mv in moves))
        self.session.after_game(record)

    def abort_game(self, worker: int, game: int, reason: str) -> None:
        self.inner.abort_game(worker, game, reason)
        self.inner.take_trajectories()
        m = self.matchups.get(worker)
        if m is not None and m.game == game:  # an old game's abort can arrive after the next game began
            del self.matchups[worker]
            self.moves.pop(worker, None)
        self.session.on_broken(game, reason)


class Session:
    def __init__(self, cfg: PlayConfig):
        self.cfg = cfg
        self.dir = cfg.run_dir
        if (self.dir / "halt.json").exists():
            halt = json.loads((self.dir / "halt.json").read_text())
            raise SystemExit(f"{cfg.run} stopped itself at update {halt['halted_at']} ({halt['reason']}). Fix the cause "
                             f"and restart training with --restore-to clean before playing against it.")
        self.db = CardDB.from_dump(REPO / "data" / "cards_dump.jsonl")
        self.decks = {name: load_deck(REPO / "decks" / f"{name}.txt") for name in (cfg.human_deck, cfg.ai_deck)}
        self.store = HumanGameStore(self.dir / "human_games")
        state = json.loads((self.dir / "state.json").read_text())
        self.update = state["update"]
        self.lineage = state.get("lineage")  # the Rocks playing belongs to this line of training
        ckpts = self.dir / "checkpoints"
        self.ai_path = ckpts / f"{cfg.ai_deck}@latest.pt"  # the Rocks file that plays, and that the batch measures against
        if cfg.checkpoint is not None:
            self.ai_path = Path(cfg.checkpoint)
            if not self.ai_path.is_absolute():
                raise SystemExit(f"--checkpoint {cfg.checkpoint}: give an absolute path")
            if not self.ai_path.is_file():
                raise SystemExit(f"--checkpoint {cfg.checkpoint}: no such file")
        self.nets, self.opts = {}, {}
        for name, path in ((cfg.ai_deck, self.ai_path),
                           (cfg.human_deck, ckpts / f"{cfg.human_deck}@latest.pt"),
                           ("you", ckpts / "you@latest.pt")):
            source = path if path.exists() else ckpts / f"{cfg.human_deck}@latest.pt"  # the you bot starts as Buggy
            blob = torch.load(source, map_location=cfg.device, weights_only=True)
            net = PolicyValueNet(**blob["config"]).to(cfg.device)
            net.load_state_dict(blob["state_dict"])
            opt = torch.optim.Adam(net.parameters(), lr=cfg.ppo.lr)
            if path.exists() and "optimizer" in blob:
                opt.load_state_dict(blob["optimizer"])
            self.nets[name], self.opts[name] = net.eval(), opt
            if name == cfg.ai_deck:
                self.ai_update = blob["update"] if cfg.checkpoint is not None else self.update
                self.ai_checkpoint = self.ai_path.name if cfg.checkpoint is not None else None
        self.rocks_infer = PolicyValueNet(**self.nets[cfg.ai_deck].config)
        self._sync_rocks()
        # Against him Rocks plays the move it rates highest, not a roll among them (self-play keeps rolling).
        registry = AgentRegistry({cfg.ai_deck: NetAgent(self.rocks_infer, "cpu", greedy=True)}, frozen_loader=None)
        self.policy = HumanSessionPolicy(self, SelfPlayPolicy(self.decks, self.db, registry))
        start = max([r.game for r in self.store.load_all()], default=-1) + 1
        record = self.dir / "play_record.json"
        played = len(json.loads(record.read_text())) if record.exists() else 0
        self.matchmaker = HumanMatchmaker(cfg.games, start_game=max(start, 1_000_000), human_deck=cfg.human_deck,
                                          ai_deck=cfg.ai_deck, played_before=played)
        self.results: list[tuple[str, bool]] = []  # this session: (win/loss, went first)
        self.finished = 0
        self.record_line = ""
        self.you_heldout: list[tuple[float, int]] = []  # per game: the you bot's accuracy on it before training on it
        self.n_decisions = 0
        self.session_records: list[HumanGameRecord] = []  # this session's games, copied once the batch is over

    def _sync_rocks(self) -> None:
        self.rocks_infer.load_state_dict({k: v.detach().cpu() for k, v in self.nets[self.cfg.ai_deck].state_dict().items()})
        self.rocks_infer.eval()

    def _say(self, message: str) -> None:
        log.info("%s", message)
        print(message, flush=True)
        if self.cfg.notify:
            notify("optcg-ai", message)

    def after_game(self, record: HumanGameRecord) -> None:
        """Save a finished game and tell him the result. Nothing trains here: Rocks stays the same for the whole
        session, and learns from this game in its next self-play updates."""
        record.ai_update = self.ai_update  # the Rocks that played: its next updates may train on this game
        record.ai_lineage = self.lineage
        record.ai_checkpoint = self.ai_checkpoint
        self.store.save(record)
        won = record.winner == record.human_seat
        went_first = record.first == record.human_seat
        self.results.append(("win" if won else "loss", went_first))
        self.finished += 1
        self.matchmaker.finish_game(broken=False)
        history_path = self.dir / "play_record.json"
        history = json.loads(history_path.read_text()) if history_path.exists() else []
        history.append({"game": record.game, "time": time.strftime("%Y-%m-%d %H:%M"), "first": went_first,
                        "result": "win" if won else "loss", "reason": record.reason})
        _atomic_json(history, history_path)
        verb = "won" if won else ("conceded" if record.reason == "concede" else "lost")
        self.record_line = f"You {verb} going {'first' if went_first else 'second'}. Record {record_text(self.results)}"
        self._say(self.record_line)
        self.session_records.append(record)

    def _multi(self, records: list[HumanGameRecord]) -> list:
        """His decisions in these games that had a real choice (a forced move teaches nothing)."""
        return [(e, label) for e, label in imitation_examples(records, self.db, self.decks) if e.act_kind.shape[0] > 1]

    def _you_from_buggy(self, examples: list):
        """A you bot built from the current Buggy (fresh optimizer), then copying these decisions."""
        cfg = self.cfg
        buggy = self.nets[cfg.human_deck]
        net = from_config(buggy.config).to(cfg.device)
        net.load_state_dict(buggy.state_dict())
        opt = torch.optim.Adam(net.parameters(), lr=cfg.ppo.lr)
        if examples:
            imitation_update(net, opt, examples, imitation_steps(len(examples), cfg.bc_batch, cfg.you_bc_epochs),
                             cfg.bc_batch, cfg.device)
        return net.eval(), opt

    def rebuild_you_bot(self) -> tuple[float, int] | None:
        """After the batch: score a you bot that copied only his earlier games on this session's decisions (held out,
        so the score means something), then rebuild it from the current Buggy copying every saved decision, and save
        it. Returns (held-out accuracy, decisions copied); None when no game finished."""
        if not self.session_records:
            return None
        cfg = self.cfg
        this = {r.game for r in self.session_records}
        everything = self.store.load_all()
        scorer, _ = self._you_from_buggy(self._multi([r for r in everything if r.game not in this]))
        self.you_heldout = [(imitation_accuracy(scorer, self._multi(self.session_records), cfg.device),
                             len(self._multi(self.session_records)))]
        examples = self._multi(everything)
        self.n_decisions = len(examples)
        self.nets["you"], self.opts["you"] = self._you_from_buggy(examples)
        self._save("you")
        return self.you_acc, self.n_decisions

    @property
    def you_acc(self) -> float:
        n = sum(k for _, k in self.you_heldout)
        return sum(a * k for a, k in self.you_heldout) / n if n else 0.0

    def _save(self, name: str) -> None:
        net = self.nets[name]
        _atomic_save({"config": net.config, "state_dict": net.state_dict(), "optimizer": self.opts[name].state_dict(),
                      "update": self.update}, self.dir / "checkpoints" / f"{name}@latest.pt")

    def on_broken(self, game: int, reason: str) -> None:
        with (self.dir / "play_broken.log").open("a") as f:
            f.write(f"{time.strftime('%Y-%m-%d %H:%M:%S')} game {game}: {reason}\n")
        self.matchmaker.finish_game(broken=True)
        ending = " Two in a row: ending the session." if self.matchmaker.broken_in_a_row >= 2 else ""
        self._say(f"Game dropped ({reason}); nothing was trained on it.{ending}")

    async def serve(self, pool_factory) -> None:
        """Run games until the batch is done, the session is stopped, or the window goes away."""
        server = BridgeServer(self.policy, self.matchmaker, idle_timeout=self.cfg.idle_timeout)
        port = await server.start()
        pool = pool_factory(port)
        loop = asyncio.get_running_loop()
        try:
            for sig in (signal.SIGINT, signal.SIGTERM):
                loop.add_signal_handler(sig, self._stop)
        except (NotImplementedError, RuntimeError):
            pass
        relaunches = 0
        try:
            while True:
                await asyncio.sleep(0.5)
                codes = [p.poll() for p in pool.procs.values()]
                if all(c is None for c in codes):
                    continue
                await asyncio.sleep(0.5)  # let the server finish the connection's abort handling
                # A window that crashed or was killed (the 15-minute timeout) is reopened for the next game; one
                # that closed normally (the batch is over, or he closed it) ends the session.
                if self.matchmaker.done or all(c == 0 for c in codes if c is not None) or relaunches >= 2:
                    break
                relaunches += 1
                self._say("The game window closed unexpectedly; opening a new one for the next game.")
                pool.restart_dead()
        finally:
            for sig in (signal.SIGINT, signal.SIGTERM):
                try:
                    loop.remove_signal_handler(sig)
                except (NotImplementedError, RuntimeError):
                    pass
            pool.stop()
            await server.stop()

    def _stop(self) -> None:
        self.matchmaker.stopped = True
        self._say("Stopping after this game.")

    def window_pool(self, port: int) -> WorkerPool:
        extra = ["-optcgHumanSeat", str(HUMAN_SEAT), "-optcgAiDelayMs", str(self.cfg.ai_delay_ms)]
        if self.cfg.scripted_human is not None:
            extra += ["-optcgScriptedHuman", str(self.cfg.scripted_human)]
        pool = WorkerPool(REPO / "sim" / "OPTCGSim.app", port, self.dir / "play_logs", 1, extra_args=extra,
                          windowed=self.cfg.windowed, keep_logs=True)
        pool.start()
        return pool


class _AlternatingEval:
    """`games` evaluation games of the two decks, swapping seats every game."""

    def __init__(self, games: int, decks: tuple[str, str]):
        self.games, self.decks, self.i = games, decks, 0

    def next_game(self, worker: int) -> Matchup | None:
        if self.i >= self.games:
            return None
        a, b = self.decks if self.i % 2 == 0 else self.decks[::-1]
        m = Matchup(game=self.i, deck_a=a, deck_b=b, agents=(a, b), mode="eval")
        self.i += 1
        return m


def _winrate(finished: list, a_deck: str) -> tuple[float | None, int]:
    """Deck a's share of these (matchup, winning seat) results and how many there were; None when no game finished
    (a broken sim must never look like a measured 0%)."""
    if not finished:
        return None, 0
    return sum((m.deck_a if w == 0 else m.deck_b) == a_deck for m, w in finished) / len(finished), len(finished)


def _write_games(finished: list, a_deck: str, path: Path) -> None:
    """One JSON line per finished (matchup, winning seat): which seat deck a played and who won. `first` is the
    matchup's set first seat, which is None for the sim's own roll (nothing tells us who went first)."""
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w") as f:
        for m, w in finished:
            f.write(json.dumps({"game": m.game, "rocks_seat": 0 if m.deck_a == a_deck else 1, "first": m.first,
                                "winner": w}) + "\n")


def _tidy_logs(log_dir: Path) -> None:
    """Measurement logs are deleted unless a sim copy crashed (its worker<i>.crash.log is worth keeping)."""
    if not any(Path(log_dir).glob("*.crash.log")):
        shutil.rmtree(log_dir, ignore_errors=True)
    else:
        log.warning("a sim copy crashed while measuring; logs kept in %s", log_dir)


def measure_winrate(a_ckpt: Path, b_ckpt: Path, a_deck: str, b_deck: str, games: int, workers: int = 4,
                    log_dir: Path | None = None, greedy: frozenset[str] = frozenset(),
                    results_out: Path | None = None) -> tuple[float | None, int]:
    """Deck a (played by the a_ckpt network) against deck b (b_ckpt), headless, seats alternating: a's win rate (None
    if no game finished) and the number of games that finished, for its ±95% range. Either checkpoint may be from any
    network version (rocks_v1's or a text-reading one). Logs go to a temporary folder (or `log_dir`), kept only if a
    sim copy crashed.

    Decks named in `greedy` play their network's top move; the others sample (so with no `greedy`, both sample).
    `results_out` gets one JSON line per finished game, even if the run is cut short: {"game", "rocks_seat", "first",
    "winner"}. "rocks_seat" is the seat deck a (the first deck argument, Rocks in the sim reference) played; "winner"
    is the winning seat (0 or 1); "first" is the seat that went first, or null: the sim rolls it and neither the
    matchup nor the game's end reports it, so it is never guessed."""
    db = CardDB.from_dump(REPO / "data" / "cards_dump.jsonl")
    decks = {name: load_deck(REPO / "decks" / f"{name}.txt") for name in (a_deck, b_deck)}
    agents = {a_deck: NetAgent(load_net(Path(a_ckpt), db.size).eval(), "cpu", greedy=a_deck in greedy),
              b_deck: NetAgent(load_net(Path(b_ckpt), db.size).eval(), "cpu", greedy=b_deck in greedy)}
    policy = SelfPlayPolicy(decks, db, AgentRegistry(agents, frozen_loader=None))
    log_dir = Path(log_dir) if log_dir is not None else Path(tempfile.mkdtemp(prefix="optcg-measure-"))

    async def go() -> None:
        server = BridgeServer(policy, _AlternatingEval(games, (a_deck, b_deck)), idle_timeout=600)
        port = await server.start()
        pool = WorkerPool(REPO / "sim" / "OPTCGSim.app", port, log_dir, min(workers, games),
                          extra_args=["-optcgMaxDecisions", "1500"])
        pool.start()
        try:
            while any(p.poll() is None for p in pool.procs.values()):
                await asyncio.sleep(0.5)
        finally:
            pool.stop()
            await server.stop()

    try:
        asyncio.run(go())
    finally:
        _tidy_logs(log_dir)
        if results_out is not None:
            _write_games(policy.results, a_deck, Path(results_out))
    return _winrate(policy.results, a_deck)


def _ci(p: float, n: int) -> float:
    """95% half-width of a win rate measured over n games."""
    return 1.96 * math.sqrt(p * (1 - p) / n) if n else 0.0


def write_report(run_dir: Path, run: str, results: list[tuple[str, bool]], you_acc: float, n_decisions: int,
                 you_rate: float | None, buggy_rate: float | None, games: tuple[int, int], admitted: bool,
                 rocks_trains: bool = True) -> Path:
    """runs/<run>/sessions/<date-time>.md: his record, and the you bot's check against Rocks (`games`: how many
    finished for the you bot and for the Buggy AI). `rocks_trains`: whether Rocks's self-play trains on these games
    (not when it played a pinned --checkpoint or with the look-ahead)."""
    stamp = time.strftime("%Y-%m-%d-%H%M")
    you_n, buggy_n = games
    if you_rate is not None and buggy_rate is not None:
        check = (f"Against Rocks: the you bot won {you_rate:.0%} (±{_ci(you_rate, you_n) * 100:.0f}, {you_n} games), "
                 f"the Buggy AI {buggy_rate:.0%} (±{_ci(buggy_rate, buggy_n) * 100:.0f}, {buggy_n} games). ")
    else:
        check = "The you bot was not measured against Rocks. "
    verdict = ("The you bot joins Rocks's training: it wins at least as often as the Buggy AI." if admitted else
               "The you bot stays out of Rocks's training until it wins at least as often as the Buggy AI.")
    text = "\n".join([
        f"# Play session {stamp} ({run})",
        "",
        f"Record {record_text(results)}",
        "",
        "Neither AI changed during the session. " + (
            "Rocks trains on these games in its next self-play updates." if rocks_trains else
            "Rocks does not train on these games: it played a pinned checkpoint or with the look-ahead. Your moves "
            "still go into the Buggy AI and the you bot."),
        "",
        f"The you bot copied {n_decisions} of your decisions (not counting ones with a single option). On this "
        f"session's games, before it trained on them, it picked what you picked {you_acc:.0%} of the time.",
        "",
        check + verdict,
        "",
    ])
    path = Path(run_dir) / "sessions" / f"{stamp}.md"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)
    return path


def finish_session(session: Session, cfg: PlayConfig) -> Path | None:
    """After the batch: rebuild the you bot, measure it and the Buggy AI against Rocks, record whether it may join
    Rocks's training (checkpoints/you_admission.json), and write the report. Nothing happens if no game finished."""
    if not session.results:
        return None
    ckpts = cfg.run_dir / "checkpoints"
    _atomic_json({"update": session.update, "you": None, "buggy": None, "games": 0, "admitted": False},
                 ckpts / "you_admission.json")  # until the rebuilt bot is measured, it stays out
    acc, n = session.rebuild_you_bot()
    (you_rate, you_n), (buggy_rate, buggy_n) = (None, 0), (None, 0)
    if cfg.measure_games > 0:
        print(f"Measuring the you bot and the Buggy AI against Rocks ({cfg.measure_games} games each)...", flush=True)
        rocks = session.ai_path
        you_rate, you_n = measure_winrate(ckpts / "you@latest.pt", rocks, cfg.human_deck, cfg.ai_deck,
                                          cfg.measure_games)
        buggy_rate, buggy_n = measure_winrate(ckpts / f"{cfg.human_deck}@latest.pt", rocks, cfg.human_deck,
                                              cfg.ai_deck, cfg.measure_games)
    admitted = you_rate is not None and buggy_rate is not None and you_rate >= buggy_rate
    _atomic_json({"update": session.update, "you": you_rate, "buggy": buggy_rate, "games": [you_n, buggy_n],
                  "admitted": admitted}, ckpts / "you_admission.json")
    rocks_trains = session.ai_checkpoint is None and not any(r.lookahead for r in session.session_records)
    return write_report(cfg.run_dir, cfg.run, session.results, acc, n, you_rate, buggy_rate, (you_n, buggy_n),
                        admitted, rocks_trains=rocks_trains)


def record_text(results: list[tuple[str, bool]]) -> str:
    """'2-1 (first 1-1, second 1-0)' from (win/loss, went first) pairs."""
    def wl(rs):
        return f"{sum(r == 'win' for r, _ in rs)}-{sum(r == 'loss' for r, _ in rs)}"
    return f"{wl(results)} (first {wl([x for x in results if x[1]])}, second {wl([x for x in results if not x[1]])})"


def main(argv: list[str] | None = None) -> int:
    import sys
    cfg = parse_args(sys.argv[1:] if argv is None else argv)
    logging.basicConfig(level=logging.INFO, format="%(asctime)s %(levelname)s %(name)s: %(message)s")
    install_decks({name: REPO / "decks" / f"{name}.txt" for name in (cfg.human_deck, cfg.ai_deck)}, SIM_DATA_DIR)
    session = Session(cfg)
    asyncio.run(session.serve(session.window_pool))
    report = finish_session(session, cfg)
    if report is not None:
        print(report.read_text(), flush=True)
        if cfg.notify:
            notify("optcg-ai", f"Session over: {record_text(session.results)}. Report: {report.name}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
