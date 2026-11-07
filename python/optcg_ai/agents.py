"""Agents that pick an action index for a decision."""
from __future__ import annotations

import asyncio
import random

import torch

from optcg_ai.encode import Encoded, collate
from optcg_ai.protocol import Decision, GameEnd
from optcg_ai.server import Matchup


class NetAgent:
    """Runs a PolicyValueNet, batching decisions that arrive together from several sim workers."""

    def __init__(self, net, device: str = "cpu", max_batch: int = 64, max_wait_ms: float = 2.0, greedy: bool = False):
        self.net = net
        self.device = device
        self.max_batch = max_batch
        self.max_wait = max_wait_ms / 1000
        self.greedy = greedy
        self._queue: asyncio.Queue | None = None
        self._task: asyncio.Task | None = None

    async def choose(self, enc: Encoded) -> tuple[int, float, float]:
        """Return (action index, its log-probability, the state value)."""
        loop = asyncio.get_running_loop()
        if self._queue is None or self._task is None or self._task.done() or self._task.get_loop() is not loop:
            self._queue = asyncio.Queue()
            self._task = loop.create_task(self._serve(self._queue))
        fut = loop.create_future()
        await self._queue.put((enc, fut))
        return await fut

    async def _serve(self, queue: asyncio.Queue) -> None:
        while True:
            items = [await queue.get()]
            deadline = asyncio.get_running_loop().time() + self.max_wait
            while len(items) < self.max_batch:
                remaining = deadline - asyncio.get_running_loop().time()
                if remaining <= 0:
                    break
                try:
                    items.append(await asyncio.wait_for(queue.get(), remaining))
                except asyncio.TimeoutError:
                    break
            try:
                results = self._infer([enc for enc, _ in items])
                for (_, fut), res in zip(items, results):
                    if not fut.done():
                        fut.set_result(res)
            except Exception as exc:  # surface the failure to every waiter instead of hanging them
                for _, fut in items:
                    if not fut.done():
                        fut.set_exception(exc)

    @torch.no_grad()
    def _infer(self, encs: list[Encoded]) -> list[tuple[int, float, float]]:
        self.net.eval()
        logits, values = self.net(collate(encs).to(self.device))
        logp = torch.log_softmax(logits, dim=1)
        if self.greedy:
            actions = logits.argmax(1)
        else:
            actions = torch.distributions.Categorical(logits=logits).sample()
        chosen = logp.gather(1, actions.unsqueeze(1)).squeeze(1)
        return [(int(a), float(lp), float(v)) for a, lp, v in zip(actions.cpu(), chosen.cpu(), values.cpu())]


class RandomAgent:
    """Picks uniformly among the legal actions. The fixed baseline opponent."""

    def __init__(self, seed: int = 0):
        self._rng = random.Random(seed)

    def choose(self, d: Decision) -> int:
        return self._rng.randrange(len(d.actions))


class RandomPolicy:
    """A server Policy where both seats play RandomAgent and nothing is recorded."""

    def __init__(self, seed: int = 0):
        self._agent = RandomAgent(seed)

    def begin_game(self, worker: int, m: Matchup) -> None:
        pass

    async def act(self, worker: int, d: Decision) -> int:
        return self._agent.choose(d)

    def end_game(self, worker: int, e: GameEnd) -> None:
        pass

    def abort_game(self, worker: int, game: int, reason: str) -> None:
        pass
