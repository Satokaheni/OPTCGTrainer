"""The look-ahead agent: net, then lethal check, then the flat search or the search tree, for one AI seat, within a
time budget."""
from __future__ import annotations

import asyncio
import math
import threading
import time
from collections.abc import Callable
from dataclasses import dataclass, field

import torch

from optcg_ai.cards import CardDB, Deck
from optcg_ai.encode import Encoded
from optcg_ai.lookahead.clock import Budget, Clock, ClockConfig
from optcg_ai.lookahead.flat import FlatConfig, RootInfo, SearchResult, flat_search
from optcg_ai.lookahead.guesses import Guess, SeedStream, deal
from optcg_ai.lookahead.lethal import defensive, offensive
from optcg_ai.lookahead.players import NetPlayers, Players, forward
from optcg_ai.lookahead.playout import PASS_THROUGH, Cancelled
from optcg_ai.lookahead.protocols import SeatCopier
from optcg_ai.lookahead.tree import Key, Options, Tree, TreeConfig, rocks_options, rocks_view_key, tree_search
from optcg_ai.protocol import Decision
from optcg_ai.reveals import RevealTracker


@dataclass
class LookaheadConfig:
    passes: int | None = None  # None: think for as long as the clock allows; an int: that many playouts per decision
    flat: FlatConfig = field(default_factory=FlatConfig)
    clock: ClockConfig = field(default_factory=ClockConfig)
    rocks_sampled: bool = False
    tree: bool = False  # the search tree (step 2) in place of the flat search
    tree_cfg: TreeConfig = field(default_factory=TreeConfig)


@dataclass
class DecisionContext:
    decision: Decision
    keep: list[int]            # offered() indices into decision.actions
    enc: Encoded               # the decision as Rocks's net sees it, over `keep`
    tracker: RevealTracker
    decks: dict[int, Deck]
    rocks_seat: int
    source: SeatCopier | None  # None: following the game is broken right now


@dataclass
class Choice:
    index: int  # into `keep`, as NetAgent.choose does
    logp: float
    value: float
    info: dict


class _Game:
    """Everything one running game owns; a decision holds this object for its whole run."""

    def __init__(self, clock: Clock):
        self.clock = clock
        self.cancel = threading.Event()
        self.last_turn: int | None = None
        self.tree: Tree | None = None  # the last search tree, for Rocks's next decision in the same turn


TreeHooks = Callable[[DecisionContext], tuple[Key, Options | None]]


def _rocks_tree_hooks(ctx: DecisionContext) -> tuple[Key, Options]:
    """The tree's node key (Rocks's view) and what a decision offers, for this game's decks."""
    return rocks_view_key(ctx.decks, ctx.rocks_seat), rocks_options(ctx.decks)


RootEval = Callable[[DecisionContext], tuple[list[float], float]]


def _finite(x: float) -> float | None:
    """None for a number JSON can't hold (an error over fewer than 2 worlds is infinite)."""
    return x if math.isfinite(x) else None


class LookaheadAgent:
    def __init__(self, rocks_net, buggy_net, db: CardDB, cfg: LookaheadConfig, seed: int,
                 players_factory: Callable[[DecisionContext], Players] | None = None,
                 root_eval: RootEval | None = None, tree_hooks: TreeHooks | None = None):
        self.rocks_net = rocks_net
        self.buggy_net = buggy_net
        self.db = db
        self.cfg = cfg
        self._stream = SeedStream(seed)
        self._seed_lock = threading.Lock()
        self._games: dict[int, _Game] = {}
        self._games_lock = threading.Lock()
        self._players_factory = players_factory
        self._root_eval = root_eval or self._net_root_eval
        self._tree_hooks = tree_hooks or _rocks_tree_hooks

    # games

    def begin_game(self, worker: int) -> None:
        with self._games_lock:
            old = self._games.get(worker)
            if old is not None:
                old.cancel.set()
            self._games[worker] = _Game(Clock(self.cfg.clock))

    def end_game(self, worker: int) -> None:
        with self._games_lock:
            game = self._games.pop(worker, None)
        if game is not None:
            game.cancel.set()

    def clock(self, worker: int) -> Clock:
        with self._games_lock:
            return self._games[worker].clock

    # deciding

    async def choose_decision(self, worker: int, ctx: DecisionContext) -> Choice:
        # the game is resolved here, on the calling thread, so a call queued behind a busy thread pool
        # stays with the game it was made in
        with self._games_lock:
            game = self._games.get(worker)
        return await asyncio.to_thread(self._decide, game, ctx)

    def decide(self, worker: int, ctx: DecisionContext) -> Choice:
        with self._games_lock:
            game = self._games.get(worker)
        return self._decide(game, ctx)

    def _decide(self, game: _Game | None, ctx: DecisionContext) -> Choice:
        started = time.monotonic()
        probs, value = self._root_eval(ctx)
        info = {"net_pick": None, "pick": None, "candidates": [], "seconds": 0.0, "passes": 0,
                "lethal": {"dropped": [], "forced": None, "unknown": 0, "unmatched": 0, "skipped": None},
                "fallback": None, "forced": False, "worlds_mismatched": 0, "worlds_failed": 0}
        keep = ctx.keep
        net_i = self._net_index(probs)
        net_pick = keep[net_i]
        info["net_pick"] = info["pick"] = net_pick

        def finish(i: int) -> Choice:
            info["seconds"] = time.monotonic() - started
            return Choice(i, math.log(max(probs[i], 1e-12)), value, info)

        if len(keep) == 1:
            info["forced"] = True
            return finish(0)
        if ctx.source is None:
            info["fallback"] = "following broken"
            return finish(net_i)
        safe = {"pick": net_pick, "lethal": False}  # what an error plays: the net's pick until the lethal check ran
        try:
            if game is None:
                raise RuntimeError("no game begun for this worker")
            pick = self._search(game, ctx, probs, net_pick, info, safe)
            info["pick"] = pick
            return finish(keep.index(pick))
        except PASS_THROUGH:
            raise
        except BaseException as e:  # the game goes on with a safe move (pyo3's PanicException is a BaseException)
            info["pick"] = safe["pick"]
            info["fallback"] = f"error: {type(e).__name__}: {e}" + (
                "; played the most likely move the lethal check kept" if safe["lethal"] else "")
            return finish(keep.index(safe["pick"]))

    def _search(self, game: _Game, ctx: DecisionContext, probs: list[float], net_pick: int, info: dict,
                safe: dict) -> int:
        cfg = self.cfg
        d = ctx.decision
        seat = ctx.rocks_seat
        own_turn = d.state["turn_player"] == seat
        turn = d.state["turn"]
        if own_turn and game.last_turn != turn:
            game.last_turn = turn
            game.clock.begin_own_turn()
        started = time.monotonic()
        if cfg.passes is None:
            allowance = game.clock.allowance(own_turn)
            budget = Budget.seconds(allowance)
            lethal_deadline = started + allowance / 2  # the lethal check gets at most half of this decision's time
        else:
            budget = Budget.passes(cfg.passes)
            lethal_deadline = None  # a passes budget is a measurement, which times the lethal check as it is
        try:
            cancel = game.cancel.is_set
            with self._seed_lock:
                players_seed = self._stream.next()
                seeds = [self._stream.next() for _ in range(cfg.flat.lethal_worlds)]
                tree_seed = self._stream.next() if cfg.tree else None  # the Gumbel noise
            players = (self._players_factory(ctx) if self._players_factory is not None else
                       NetPlayers(self.rocks_net, self.buggy_net, self.db, ctx.decks, seat, players_seed,
                                  rocks_greedy=not cfg.rocks_sampled))
            tracker = ctx.tracker.redacted(seat)  # the live tracker read both seats' log lines
            dealt = deal(ctx.source, seat, seeds, tracker)

            def deal_block(n: int) -> list[Guess]:
                lo = deal_block.pos
                deal_block.pos += n
                if deal_block.pos > len(seeds):
                    with self._seed_lock:
                        seeds.extend(self._stream.next() for _ in range(deal_block.pos - len(seeds)))
                if deal_block.pos > len(dealt):
                    dealt.extend(deal(ctx.source, seat, seeds[len(dealt):deal_block.pos], tracker))
                return dealt[lo:deal_block.pos]

            deal_block.pos = 0

            options, actions = ctx.keep, d.actions
            allowed = None
            must_keep = None
            if turn == 0:  # the mulligan (the sim's turn 0): no turn to win or lose in yet
                info["lethal"]["skipped"] = "mulligan"
            elif own_turn:
                forced = offensive(options, actions, dealt[:cfg.flat.lethal_worlds], seat, cfg.flat.node_cap, probs,
                                   cancel=cancel, deadline=lethal_deadline)
                info["lethal"]["forced"] = forced
                if forced is not None:
                    return forced
            else:
                res = defensive(options, actions, dealt[:cfg.flat.lethal_worlds], seat, cfg.flat.node_cap,
                                cfg.flat.lethal_slack_games, cancel=cancel, deadline=lethal_deadline)
                info["lethal"].update(dropped=list(res.dropped), unknown=res.unknown, unmatched=res.unmatched)
                safe["lethal"] = True
                if res.dropped:
                    allowed = res.kept
                    prob = dict(zip(options, probs))
                    lowest = min(res.counts[o] for o in res.kept)
                    must_keep = [max((o for o in res.kept if res.counts[o] == lowest), key=prob.__getitem__)]
                    safe["pick"] = max(res.kept, key=prob.__getitem__)
            if cancel():
                raise Cancelled()
            root = RootInfo(actions, options, probs, seat, own_turn)
            if cfg.tree:
                key, offers = self._tree_hooks(ctx)
                # the real root's key, by the same function as the guesses' keys; it reads only the tracker
                root_key = key(Guess(None, tracker), {"state": d.state, "actions": d.actions, "actor": d.actor,
                                                      "log": d.log})
                old, game.tree = game.tree, None  # an error mid-search leaves no half-counted tree behind
                result, tree = tree_search(root, lambda: deal_block(1)[0], players, budget, cfg.flat, cfg.tree_cfg,
                                           allowed, old, cancel, key=key, seed=tree_seed, must_keep=must_keep,
                                           root_key=root_key, turn=turn, options=offers)
                game.tree = tree
            else:
                result: SearchResult = flat_search(root, deal_block, players, budget, cfg.flat, allowed, cancel,
                                                   must_keep=must_keep)
            info["candidates"] = [{"index": s.index, "mean": _finite(s.mean), "diff": _finite(s.diff),
                                   "se": _finite(s.se), "passes": s.passes} for s in result.candidates]
            info["passes"] = result.passes
            info["worlds_mismatched"] = result.worlds_mismatched
            info["worlds_failed"] = result.worlds_failed
            if cfg.tree:
                info["tree"] = {"reused": tree.reused, "nodes": len(tree.nodes), "max_depth": tree.max_depth}
            if result.worlds == 0 and result.worlds_mismatched + result.worlds_failed > 0:
                info["fallback"] = "no guessed game matched"
            if result.overrode or (allowed is not None and net_pick not in allowed):
                return result.pick
            return net_pick
        finally:
            game.clock.charge(own_turn, time.monotonic() - started)

    # the net

    @staticmethod
    def _net_index(probs: list[float]) -> int:
        """The real move's net pick is always the net's favourite; `rocks_sampled` only changes Rocks inside guesses."""
        return max(range(len(probs)), key=probs.__getitem__)

    def _net_root_eval(self, ctx: DecisionContext) -> tuple[list[float], float]:
        logits, values = forward(self.rocks_net, [ctx.enc])
        n = len(ctx.keep)
        return torch.softmax(logits[0, :n], dim=0).tolist(), float(values[0])
