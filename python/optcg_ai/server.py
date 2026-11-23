"""Asyncio TCP server that the in-sim bridges connect to. One connection per sim worker."""
from __future__ import annotations

import asyncio
import itertools
import logging
import os
import signal
from collections.abc import Callable
from dataclasses import dataclass
from typing import Protocol

from optcg_ai.protocol import (
    Act, Config, Decision, ErrorMsg, GameEnd, Hello, HumanMove, ProtocolError, Quit, decode, encode,
)

log = logging.getLogger(__name__)


@dataclass(frozen=True)
class Matchup:
    game: int
    deck_a: str  # player 0's deck (sim deck name)
    deck_b: str  # player 1's deck
    agents: tuple[str, str]  # who plays seat 0 and seat 1
    mode: str  # "train", "eval", or "human" (a person plays human_seat)
    human_seat: int | None = None
    first: int | None = None  # the seat that goes first, when set


class Matchmaker(Protocol):
    def next_game(self, worker: int) -> Matchup | None: ...


class Policy(Protocol):
    def begin_game(self, worker: int, m: Matchup) -> None: ...
    async def act(self, worker: int, d: Decision) -> int: ...
    def end_game(self, worker: int, e: GameEnd) -> None: ...
    def abort_game(self, worker: int, game: int, reason: str) -> None: ...
    def observe_human(self, worker: int, m: HumanMove) -> None: ...


class BridgeServer:
    """Hands each connecting worker a game, answers its decisions via the policy, and counts outcomes."""

    def __init__(self, policy: Policy, matchmaker: Matchmaker, host: str = "127.0.0.1", port: int = 0,
                 idle_timeout: float | None = None, kill: Callable[[int], None] | None = None,
                 games_per_worker: int | None = None):
        self.policy = policy
        self.matchmaker = matchmaker
        # After this many games a worker is told to quit; the pool relaunches it with a fresh log and process.
        self.games_per_worker = games_per_worker
        self.host = host
        self.port = port
        # A worker silent for idle_timeout seconds mid-game is presumed hung: its game is aborted and its
        # process killed (by the pid from hello) so the pool can relaunch it.
        self.idle_timeout = idle_timeout
        self.kill = kill or (lambda pid: os.kill(pid, signal.SIGKILL))
        self.stats = {k: 0 for k in ("decisions", "games", "noops", "stalls", "aborts", "disconnects", "forced",
                                     "errors", "timeouts", "probe_fails")}
        self.act_grace = 5.0  # seconds a stopped decision may take to end before it is cancelled
        self.fatal: str | None = None  # set when a worker reports the sim no longer matches the bridge
        self._server: asyncio.base_events.Server | None = None
        self._seeds = itertools.count(1)
        self._tasks: set[asyncio.Task] = set()

    async def start(self) -> int:
        self._server = await asyncio.start_server(self._on_connect, self.host, self.port)
        self.port = self._server.sockets[0].getsockname()[1]
        return self.port

    async def stop(self) -> None:
        if self._server is not None:
            self._server.close()
            await self._server.wait_closed()
        for task in list(self._tasks):
            task.cancel()
        await asyncio.gather(*self._tasks, return_exceptions=True)

    async def _on_connect(self, reader: asyncio.StreamReader, writer: asyncio.StreamWriter) -> None:
        task = asyncio.current_task()
        if task is not None:
            self._tasks.add(task)
            task.add_done_callback(self._tasks.discard)
        await self._serve(reader, writer)

    async def _send_next(self, worker: int, writer: asyncio.StreamWriter) -> Matchup | None:
        m = self.matchmaker.next_game(worker)
        if m is None:
            writer.write(encode(Quit()))
        else:
            self.policy.begin_game(worker, m)
            writer.write(encode(Config(game=m.game, deck_a=m.deck_a, deck_b=m.deck_b, seed=next(self._seeds),
                                       human_seat=m.human_seat, first=m.first)))
        await writer.drain()
        return m

    async def _serve(self, reader: asyncio.StreamReader, writer: asyncio.StreamWriter) -> None:
        worker, pid = -1, None
        current: Matchup | None = None
        played = 0

        def abort(reason: str, counter: str) -> None:
            if current is not None:
                self.stats[counter] += 1
                self.policy.abort_game(worker, current.game, reason)

        read_task: asyncio.Future | None = None  # the one outstanding readline; a line it fetched is never lost
        act_task: asyncio.Future | None = None

        def next_line() -> asyncio.Future:
            nonlocal read_task
            if read_task is None:
                read_task = asyncio.ensure_future(reader.readline())
            return read_task

        def take_line() -> bytes:
            nonlocal read_task
            task, read_task = read_task, None
            return task.result()

        try:
            hello = decode(await reader.readline())
            if not isinstance(hello, Hello):
                raise ProtocolError(f"expected hello, got {type(hello).__name__}")
            worker, pid = hello.worker, hello.pid
            # Only a bridge in human-seat mode waits for answers without blocking, so only it is listened to mid-think.
            waits_without_blocking = hello.human_seat is not None
            current = await self._send_next(worker, writer)
            while current is not None:
                # Training bridges (no human seat) keep the plain path: read a line, then await the policy inline.
                # Only a person's game also listens for a concede while Rocks thinks.
                concurrent = waits_without_blocking
                timed_out = False
                if concurrent:
                    # With no decision pending, a silent worker is on the idle clock.
                    done, _ = await asyncio.wait({next_line()}, timeout=self.idle_timeout)
                    timed_out = not done
                    if timed_out:
                        read_task.cancel()
                        read_task = None
                else:
                    try:
                        line = await asyncio.wait_for(reader.readline(), self.idle_timeout)
                    except asyncio.TimeoutError:
                        timed_out = True
                if timed_out:
                    log.error("worker %d (pid %s) silent for %ss in game %d; killing it", worker, pid,
                              self.idle_timeout, current.game)
                    abort("timeout", "timeouts")
                    current = None
                    if pid is not None:
                        try:
                            self.kill(pid)
                        except ProcessLookupError:
                            pass
                    break
                if concurrent:
                    line = take_line()
                if not line:
                    raise ConnectionResetError("worker closed the connection")
                msg = decode(line)
                if isinstance(msg, Decision) and not concurrent:
                    self.stats["decisions"] += 1
                    try:
                        index = await self.policy.act(worker, msg)
                    except Exception:
                        log.exception("policy failed on worker %d game %d", worker, msg.game)
                        abort("error", "errors")
                        current = None
                        break
                    if not 0 <= index < len(msg.actions):
                        raise ValueError(f"policy chose {index} of {len(msg.actions)} actions")
                    writer.write(encode(Act(index=index)))
                    await writer.drain()
                elif isinstance(msg, Decision):
                    self.stats["decisions"] += 1
                    act_task = asyncio.ensure_future(self.policy.act(worker, msg))
                    # While Rocks thinks the sim may still talk to us: a concede or a closed window ends the game.
                    ended: GameEnd | None = None
                    while ended is None and not act_task.done():
                        await asyncio.wait({act_task, next_line()}, return_when=asyncio.FIRST_COMPLETED)
                        if act_task.done() or not read_task.done():
                            continue
                        line = take_line()
                        if not line:
                            abort("disconnect", "disconnects")
                            await self._stop_act(act_task, worker)
                            act_task = None
                            current = None
                            break
                        other = decode(line)
                        if isinstance(other, GameEnd):
                            ended = other
                        elif isinstance(other, ErrorMsg):
                            self._on_error(worker, other)
                        else:
                            raise ProtocolError(f"unexpected {type(other).__name__} from worker {worker} "
                                                f"while its decision was being answered")
                    if current is None:
                        break
                    if ended is not None:
                        # The game is over: the policy stops its search, and the answer is never sent.
                        self._finish(worker, ended)
                        await self._stop_act(act_task, worker)
                        act_task = None
                        played += 1
                        if self.games_per_worker is not None and played >= self.games_per_worker:
                            writer.write(encode(Quit()))
                            await writer.drain()
                            current = None
                        else:
                            current = await self._send_next(worker, writer)
                        continue
                    task, act_task = act_task, None
                    try:
                        index = task.result()
                    except Exception:
                        log.exception("policy failed on worker %d game %d", worker, msg.game)
                        abort("error", "errors")
                        current = None
                        break
                    if not 0 <= index < len(msg.actions):
                        raise ValueError(f"policy chose {index} of {len(msg.actions)} actions")
                    writer.write(encode(Act(index=index)))
                    await writer.drain()
                elif isinstance(msg, HumanMove):
                    self.policy.observe_human(worker, msg)
                elif isinstance(msg, GameEnd):
                    self._finish(worker, msg)
                    played += 1
                    if self.games_per_worker is not None and played >= self.games_per_worker:
                        writer.write(encode(Quit()))
                        await writer.drain()
                        current = None
                    else:
                        current = await self._send_next(worker, writer)
                elif isinstance(msg, ErrorMsg):
                    self._on_error(worker, msg)
                else:
                    raise ProtocolError(f"unexpected {type(msg).__name__} from worker {worker}")
        except (ConnectionError, asyncio.IncompleteReadError):
            abort("disconnect", "disconnects")
        except asyncio.CancelledError:
            raise
        except Exception:
            log.exception("worker %d connection failed", worker)
            abort("disconnect", "disconnects")
        finally:
            for task in (read_task, act_task):
                if task is not None and not task.done():
                    task.cancel()
                elif task is not None and not task.cancelled():
                    task.exception()  # retrieved, so asyncio doesn't warn about it
            writer.close()

    def _on_error(self, worker: int, msg: ErrorMsg) -> None:
        log.error("worker %d reported: %s", worker, msg.message)
        if "OPTCGSim no longer has" in msg.message:
            self.fatal = msg.message

    async def _stop_act(self, task: asyncio.Future, worker: int) -> None:
        """Waits for a decision the policy was told to stop; past the grace period it is cancelled."""
        done, _ = await asyncio.wait({task}, timeout=self.act_grace)
        if not done:
            log.warning("worker %d: the policy ignored the end of the game for %ss; cancelling its decision",
                        worker, self.act_grace)
            task.cancel()
            await asyncio.wait({task}, timeout=1.0)
        if task.done() and not task.cancelled() and task.exception() is not None:
            log.warning("worker %d: the stopped decision raised %r", worker, task.exception())

    def _finish(self, worker: int, e: GameEnd) -> None:
        self.stats["noops"] += e.noops
        self.stats["forced"] += e.forced
        self.stats["probe_fails"] += e.probe_fails
        # A concession is a finished game: the person on the human seat lost it.
        if e.reason in ("win", "concede") and e.winner in (0, 1):
            self.stats["games"] += 1
            self.policy.end_game(worker, e)
            return
        self.stats["aborts"] += 1
        if e.reason.startswith("stall:"):
            self.stats["stalls"] += 1
        log.warning("worker %d game %d aborted: %s", worker, e.game, e.reason)
        self.policy.abort_game(worker, e.game, e.reason)
