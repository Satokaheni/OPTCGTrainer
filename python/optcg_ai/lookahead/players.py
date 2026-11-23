"""The two fixed nets playing inside guessed games, each seat from its own view only."""
from __future__ import annotations

import time
from dataclasses import dataclass
from typing import Protocol

import torch

from optcg_ai.cards import CardDB, Deck
from optcg_ai.encode import Encoded, collate, encode
from optcg_ai.infofilter import build_view
from optcg_ai.lookahead.guesses import Guess
from optcg_ai.moves import cuts_for, offered

Item = tuple[Guess, dict]


@torch.no_grad()
def forward(net, encs: list[Encoded]) -> tuple[torch.Tensor, torch.Tensor]:
    """One batched pass of a policy/value net over encoded decisions: (logits, values)."""
    net.eval()
    return net(collate(encs))


@dataclass
class Eval:
    keep: list[int]       # offered() indices into d["actions"]
    probs: list[float]    # the actor's net's probabilities, lined up with `keep`
    value: float          # the actor's value for the position, in [-1, 1]


class Players(Protocol):
    def pick(self, items: list[Item]) -> list[int]:
        """An index into each d["actions"]."""

    def evaluate(self, items: list[Item]) -> list[Eval]:
        """For each decision's actor."""

    def score(self, items: list[Item]) -> list[float]:
        """Rocks's value at each decision, in [-1, 1]."""


class NetPlayers:
    """Rocks's net plays Rocks's seat (greedy), the Buggy net plays the other seat (sampled)."""

    def __init__(self, rocks_net, buggy_net, db: CardDB, decks: dict[int, Deck], rocks_seat: int, seed: int,
                 rocks_greedy: bool = True):
        self.db = db
        self.decks = decks
        self.rocks_seat = rocks_seat
        self.rocks_greedy = rocks_greedy
        self.cuts = cuts_for(decks.values())
        self.nets = {rocks_seat: rocks_net, 1 - rocks_seat: buggy_net}
        self.buggy_gen = torch.Generator().manual_seed(seed)
        self.rocks_gen = torch.Generator().manual_seed(seed + 1)  # only used when rocks_greedy is False
        self.timing = {"view": 0.0, "net": 0.0}

    def _keep(self, d: dict) -> list[int]:
        return offered(d["state"], d["actions"], self.cuts)

    def _encode(self, g: Guess, d: dict, seat: int, actions: list[dict]) -> Encoded:
        return encode(build_view(d["state"], seat, g.tracker, self.decks), actions, self.db)

    def _forward(self, net, encs: list[Encoded]) -> tuple[torch.Tensor, torch.Tensor]:
        t = time.perf_counter()
        out = forward(net, encs)
        self.timing["net"] += time.perf_counter() - t
        return out

    def pick(self, items: list[Item]) -> list[int]:
        picks: list[int | None] = [None] * len(items)
        t = time.perf_counter()
        batches: dict[int, list[tuple[int, list[int], Encoded]]] = {0: [], 1: []}  # seat -> (item, keep, enc)
        for i, (g, d) in enumerate(items):
            keep = self._keep(d)
            if len(keep) == 1:
                picks[i] = keep[0]
                continue
            seat = d["actor"]
            batches[seat].append((i, keep, self._encode(g, d, seat, [d["actions"][k] for k in keep])))
        self.timing["view"] += time.perf_counter() - t
        for seat, batch in batches.items():
            if not batch:
                continue
            logits, _ = self._forward(self.nets[seat], [enc for _, _, enc in batch])
            if seat == self.rocks_seat and self.rocks_greedy:
                chosen = logits.argmax(1)
            else:
                gen = self.rocks_gen if seat == self.rocks_seat else self.buggy_gen
                chosen = torch.multinomial(torch.softmax(logits, dim=1), 1, generator=gen).squeeze(1)
            for (i, keep, _), c in zip(batch, chosen.tolist()):
                picks[i] = keep[c]
        return picks

    def evaluate(self, items: list[Item]) -> list[Eval]:
        evals: list[Eval | None] = [None] * len(items)
        t = time.perf_counter()
        batches: dict[int, list[tuple[int, list[int], Encoded]]] = {0: [], 1: []}
        for i, (g, d) in enumerate(items):
            keep = self._keep(d)
            seat = d["actor"]
            batches[seat].append((i, keep, self._encode(g, d, seat, [d["actions"][k] for k in keep])))
        self.timing["view"] += time.perf_counter() - t
        for seat, batch in batches.items():
            if not batch:
                continue
            logits, values = self._forward(self.nets[seat], [enc for _, _, enc in batch])
            probs = torch.softmax(logits, dim=1)
            for row, (i, keep, _) in enumerate(batch):
                evals[i] = Eval(keep, probs[row, :len(keep)].tolist(), float(values[row]))
        return evals

    def score(self, items: list[Item]) -> list[float]:
        """Rocks's value at each decision, from Rocks's seat view. The actor's moves aren't passed in: on Zach's turn
        they would show his hand, and the value head doesn't read them."""
        if not items:
            return []
        t = time.perf_counter()
        encs = [self._encode(g, d, self.rocks_seat, []) for g, d in items]
        self.timing["view"] += time.perf_counter() - t
        _, values = self._forward(self.nets[self.rocks_seat], encs)
        return values.tolist()
