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
    Act, Config, Decision, ErrorMsg, GameEnd, Hello, ProtocolError, Quit, decode, encode,
)

log = logging.getLogger(__name__)


@dataclass(frozen=True)
class Matchup:
    game: int
    deck_a: str  # player 0's deck (sim deck name)
    deck_b: str  # player 1's deck
    agents: tuple[str, str]  # who plays seat 0 and seat 1
    mode: str  # "train" or "eval"


class Matchmaker(Protocol):
    def next_game(self, worker: int) -> Matchup | None: ...


class Policy(Protocol):
    def begin_game(self, worker: int, m: Matchup) -> None: ...
    async def act(self, worker: int, d: Decision) -> int: ...
    def end_game(self, worker: int, e: GameEnd) -> None: ...
    def abort_game(self, worker: int, game: int, reason: str) -> None: ...


class BridgeServer:
    """Hands each connecting worker a game, answers its decisions via the policy, and counts outcomes."""

    def __init__(self, policy: Policy, matchmaker: Matchmaker, host: str = "127.0.0.1", port: int = 0,
                 idle_timeout: float | None = None, kill: Callable[[int], None] | None = None):
        self.policy = policy
        self.matchmaker = matchmaker
        self.host = host
        self.port = port
        # A worker silent for idle_timeout seconds mid-game is presumed hung: its game is aborted and its
        # process killed (by the pid from hello) so the pool can relaunch it.
        self.idle_timeout = idle_timeout
        self.kill = kill or (lambda pid: os.kill(pid, signal.SIGKILL))
        self.stats = {k: 0 for k in ("decisions", "games", "noops", "stalls", "aborts", "disconnects", "forced",
                                     "errors", "timeouts", "probe_fails")}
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
            writer.write(encode(Config(game=m.game, deck_a=m.deck_a, deck_b=m.deck_b, seed=next(self._seeds))))
        await writer.drain()
        return m

    async def _serve(self, reader: asyncio.StreamReader, writer: asyncio.StreamWriter) -> None:
        worker, pid = -1, None
        current: Matchup | None = None

        def abort(reason: str, counter: str) -> None:
            if current is not None:
                self.stats[counter] += 1
                self.policy.abort_game(worker, current.game, reason)

        try:
            hello = decode(await reader.readline())
            if not isinstance(hello, Hello):
                raise ProtocolError(f"expected hello, got {type(hello).__name__}")
            worker, pid = hello.worker, hello.pid
            current = await self._send_next(worker, writer)
            while current is not None:
                try:
                    line = await asyncio.wait_for(reader.readline(), self.idle_timeout)
                except asyncio.TimeoutError:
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
                if not line:
                    raise ConnectionResetError("worker closed the connection")
                msg = decode(line)
                if isinstance(msg, Decision):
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
                elif isinstance(msg, GameEnd):
                    self._finish(worker, msg)
                    current = await self._send_next(worker, writer)
                elif isinstance(msg, ErrorMsg):
                    log.error("worker %d reported: %s", worker, msg.message)
                    if "OPTCGSim no longer has" in msg.message:
                        self.fatal = msg.message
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
            writer.close()

    def _finish(self, worker: int, e: GameEnd) -> None:
        self.stats["noops"] += e.noops
        self.stats["forced"] += e.forced
        self.stats["probe_fails"] += e.probe_fails
        if e.reason == "win" and e.winner in (0, 1):
            self.stats["games"] += 1
            self.policy.end_game(worker, e)
            return
        self.stats["aborts"] += 1
        if e.reason.startswith("stall:"):
            self.stats["stalls"] += 1
        log.warning("worker %d game %d aborted: %s", worker, e.game, e.reason)
        self.policy.abort_game(worker, e.game, e.reason)
