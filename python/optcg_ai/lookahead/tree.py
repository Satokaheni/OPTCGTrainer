"""Step 2: the search tree. Each pass deals a fresh guessed game and walks down a tree of Rocks's own decisions, keyed
by what Rocks can see; Zach's moves and the draws happen as sampled in that guessed game. The root runs Gumbel
AlphaZero's sequential halving, and the net's pick is replaced only by step 1's override rule."""
from __future__ import annotations

import dataclasses
import hashlib
import json
import math
import random
import time
from collections.abc import Callable
from dataclasses import dataclass

from optcg_ai.cards import Deck
from optcg_ai.infofilter import build_view
from optcg_ai.lookahead.clock import Budget
from optcg_ai.lookahead.flat import CandidateStat, FlatConfig, RootInfo, SearchResult, _clearly_ahead
from optcg_ai.lookahead.guesses import Guess, match_action
from optcg_ai.lookahead.players import Item, Players
from optcg_ai.lookahead.playout import PASS_THROUGH, Cancelled, playout_many
from optcg_ai.moves import cuts_for, offered

Key = Callable[[Guess, dict], str]
Options = Callable[[dict], list[int]]

WAVE = 64  # the most passes stepped together


@dataclass
class TreeConfig:
    m: int = 4             # root candidates: the Gumbel top-m
    c_visit: float = 50.0  # sigma's scale (Gumbel AlphaZero's starting values)
    c_scale: float = 1.0


# ---- node keys ---------------------------------------------------------------------------------------------------

def _canon(o):
    """A JSON-ready form that is the same for equal views: dataclasses by field, dicts and Counters as sorted pairs."""
    if dataclasses.is_dataclass(o):
        return {f.name: _canon(getattr(o, f.name)) for f in dataclasses.fields(o)}
    if isinstance(o, dict):
        return sorted([str(k), _canon(v)] for k, v in o.items())
    if isinstance(o, (list, tuple)):
        return [_canon(v) for v in o]
    return o


def rocks_view_key(decks: dict[int, Deck], rocks_seat: int) -> Key:
    """The tree's node key: a digest of Rocks's view at the decision and of the decision's actions (Rocks's own moves,
    which it can see; with them, nodes that share a key share an action list). No guessed hidden card enters it.

    The tracker is redacted for Rocks once more here. A guess's tracker was redacted when it was dealt, but it has
    since been fed the guessed game's own log lines, which can name guessed hidden cards (Zach's draws, his
    put-backs); redacting again keeps those out of the view, so guesses Rocks can't tell apart share a node. It also
    leaves the guess's tracker as it was (build_view syncs the tracker it reads). The real root's key is made by this
    same function, from the real decision and the agent's tracker."""
    def key(g: Guess, d: dict) -> str:
        view = build_view(d["state"], rocks_seat, g.tracker.redacted(rocks_seat), decks)
        text = json.dumps([_canon(view), d["actions"]], sort_keys=True, separators=(",", ":"))
        return hashlib.blake2b(text.encode(), digest_size=16).hexdigest()
    return key


def rocks_options(decks: dict[int, Deck]) -> Options:
    """The options offered at a decision, as NetPlayers offers them: a Rocks decision with more than one is a node."""
    cuts = cuts_for(decks.values())
    return lambda d: offered(d["state"], d["actions"], cuts)


# ---- the tree ----------------------------------------------------------------------------------------------------

def _unit(q: float) -> float:
    """A value on Rocks's [-1, 1] scale, moved to [0, 1] (a fixed range, not the tree's min-max)."""
    return (q + 1.0) / 2.0


class Node:
    """One of Rocks's decisions. Edge stats are kept by bridge index (an index into the decision's actions)."""

    __slots__ = ("keep", "log_prior", "value", "n", "done", "w", "w2", "children")

    def __init__(self, keep: list[int], probs: list[float], value: float | None):
        self.value = value  # Rocks's value from the expansion; None for a root that was never expanded
        self.n: dict[int, int] = {}       # visits, the ones still in flight included
        self.done: dict[int, int] = {}    # visits with a backed-up value
        self.w: dict[int, float] = {}     # the sum of those values
        self.w2: dict[int, float] = {}    # and of their squares
        self.children: dict[int, set[str]] = {}  # per edge: the keys of the tree decisions first reached below it
        self.set_priors(keep, probs)

    def set_priors(self, keep: list[int], probs: list[float]) -> None:
        self.keep = list(keep)
        self.log_prior = {a: math.log(max(p, 1e-12)) for a, p in zip(keep, probs)}
        for a in self.keep:
            self.n.setdefault(a, 0)
            self.done.setdefault(a, 0)
            self.w.setdefault(a, 0.0)
            self.w2.setdefault(a, 0.0)

    def mean(self, a: int) -> float:
        return self.w[a] / self.done[a] if self.done.get(a) else 0.0

    def variance(self, a: int) -> float:
        """The sample variance of the edge's values; infinite under 2 of them."""
        k = self.done.get(a, 0)
        if k < 2:
            return math.inf
        return max(0.0, (self.w2[a] - self.w[a] ** 2 / k) / (k - 1))

    def v_mix(self) -> float:
        """Gumbel MuZero's v_mix: the expansion value mixed with the prior-weighted mean of the visited edges."""
        visited = [a for a in self.keep if self.done[a]]
        if not visited:
            return 0.0 if self.value is None else self.value
        prior = {a: math.exp(self.log_prior[a]) for a in visited}
        weighted = sum(prior[a] * self.mean(a) for a in visited) / sum(prior.values())
        if self.value is None:
            return weighted
        total = sum(self.done[a] for a in self.keep)
        return (self.value + total * weighted) / (1 + total)

    def sigma(self, cfg: TreeConfig) -> Callable[[int, float], float]:
        """sigma(completed Q(a)) for this node's edges, as a function of (edge, v_mix)."""
        scale = (cfg.c_visit + max(self.n[a] for a in self.keep)) * cfg.c_scale
        return lambda a, vmix: scale * _unit(self.mean(a) if self.done[a] else vmix)

    def select(self, cfg: TreeConfig) -> int:
        """Gumbel MuZero's non-root rule, argmax pi'(a) - N(a) / (1 + sum N) with pi' = softmax(log prior +
        sigma(completed Q)). The visit counts at once, so passes in the same wave spread out."""
        sigma, vmix = self.sigma(cfg), self.v_mix()
        logits = [self.log_prior[a] + sigma(a, vmix) for a in self.keep]
        top = max(logits)
        exps = [math.exp(x - top) for x in logits]
        z = sum(exps)
        total = sum(self.n[a] for a in self.keep)
        best = max(range(len(self.keep)), key=lambda i: exps[i] / z - self.n[self.keep[i]] / (1 + total))
        a = self.keep[best]
        self.n[a] += 1
        return a


class Tree:
    """The decisions searched so far in one turn, by key, and which one is the root."""

    def __init__(self, root_key: str, turn: int, nodes: dict[str, Node] | None = None, reused: bool = False):
        self.root_key = root_key
        self.turn = turn
        self.nodes: dict[str, Node] = {} if nodes is None else nodes
        self.reused = reused
        self.max_depth = 0  # the deepest tree decision this search's passes reached below the root

    @property
    def root(self) -> Node:
        return self.nodes[self.root_key]

    def leads_to(self, key: str, turn: int) -> bool:
        """Whether `key` is a tree decision first reached by one edge from this root, on the same turn."""
        root = self.nodes.get(self.root_key)
        return turn == self.turn and root is not None and any(key in ks for ks in root.children.values())


# ---- the search --------------------------------------------------------------------------------------------------

class _Search:
    """One tree_search call: deals and steps the waves of passes, and keeps the counts."""

    def __init__(self, tree: Tree, root: RootInfo, deal_one: Callable[[], Guess], players: Players, budget: Budget,
                 cfg: TreeConfig, cancel: Callable[[], bool], key: Key, options: Options):
        self.tree, self.root, self.deal_one, self.players = tree, root, deal_one, players
        self.budget, self.cfg, self.cancel, self.key, self.options = budget, cfg, cancel, key, options
        self.timed = math.isfinite(budget.seconds_left())
        self.root_turn_player = root.rocks_seat if root.own_turn else 1 - root.rocks_seat
        self.spent = self.worlds = self.mismatched = self.failed = 0
        self.last: tuple[float, int] | None = None  # the last wave's (seconds, passes)

    def rate(self) -> float:
        secs, passes = self.last
        return passes / max(secs, 1e-9)

    def fits(self, n: int) -> bool:
        """Whether a wave of n passes may start: never one that can't be paid for, nor (after the search's first wave)
        one that the last wave's duration says won't fit in the time left."""
        if self.cancel():
            raise Cancelled()
        if not self.timed:
            return n <= self.budget.passes_left()
        if self.last is None:
            return True
        return self.budget.left() and n / self.rate() <= self.budget.seconds_left()

    def run(self, actions: list[int], per: int) -> bool:
        """`per` more passes for each root action, in even waves of at most WAVE. False once one won't fit, or a wave
        gave no value: the search stops there."""
        plan = [a for _ in range(per) for a in actions]
        if not plan:
            return False
        size = math.ceil(len(plan) / math.ceil(len(plan) / WAVE))
        for lo in range(0, len(plan), size):
            chunk = plan[lo:lo + size]
            if not self.fits(len(chunk)) or not self.wave(chunk):
                return False
        return True

    def run_until_out(self, actions: list[int]) -> None:
        """Seconds mode's last phase: waves for `actions` while the time left fits them."""
        while True:
            per = max(1, min(WAVE // len(actions), int(self.rate() * self.budget.seconds_left() / len(actions))))
            if not self.run(actions, per):
                return

    def wave(self, plan: list[int]) -> bool:
        """One pass per entry of `plan` (a root action each), dealt and stepped together; back up their scores.
        Whether any pass gave a value."""
        started = time.monotonic()
        root = self.tree.root
        guesses: list[Guess] = []
        paths: list[list[tuple[Node, int]]] = []
        for a in plan:
            if self.cancel():
                raise Cancelled()
            self.budget.spend(1)  # every dealt guess spends a pass, whether its play-out runs or not
            self.spent += 1
            try:
                g = self.deal_one()
                d = g.next_decision()
                i = None if d is None else match_action(d["actions"], self.root.actions[a])
                if i is None:
                    self.mismatched += 1
                    continue
                g.apply(i)
            except PASS_THROUGH:
                raise
            except Cancelled:
                raise
            except BaseException:  # the guess, or its engine with this move, failed
                self.failed += 1
                continue
            root.n[a] += 1  # in flight: counted now, its value added at backup
            guesses.append(g)
            paths.append([(root, a)])
        used = 0
        if guesses:
            walking = [True] * len(guesses)  # still in the tree: no new node expanded yet

            def choose(idx: list[int], items: list[Item]) -> list[int]:
                return self.choose(paths, walking, idx, items)

            scores = playout_many(guesses, self.players, self.root.rocks_seat, root_turn_player=self.root_turn_player,
                                  cancel=self.cancel, choose=choose)
            for path, s in zip(paths, scores):
                for node, a in path:
                    if s is None:
                        node.n[a] -= 1
                    else:
                        node.done[a] += 1
                        node.w[a] += s
                        node.w2[a] += s * s
                if s is None:
                    self.failed += 1
                else:
                    used += 1
                self.tree.max_depth = max(self.tree.max_depth, len(path) - 1)
        self.worlds += used
        self.last = (time.monotonic() - started, len(plan))
        return used > 0

    def choose(self, paths: list[list[tuple[Node, int]]], walking: list[bool], idx: list[int],
               items: list[Item]) -> list[int]:
        """One step's moves. A pass still in the tree, at a Rocks decision with more than one option, chooses by its
        node (the first unknown one is expanded: one `evaluate` for the step's new keys, shared by every pass that
        reached the key); every other move is `players.pick`'s."""
        picks: list[int | None] = [None] * len(items)
        plain: list[int] = []
        new: dict[str, list[int]] = {}
        for pos, (i, (g, d)) in enumerate(zip(idx, items)):
            if walking[i] and d["actor"] == self.root.rocks_seat and len(self.options(d)) > 1:
                k = self.key(g, d)
                parent, edge = paths[i][-1]
                parent.children.setdefault(edge, set()).add(k)
                node = self.tree.nodes.get(k)
                if node is None:
                    new.setdefault(k, []).append(pos)
                    continue
                picks[pos] = node.select(self.cfg)
                paths[i].append((node, picks[pos]))
            else:
                plain.append(pos)
        if new:
            evals = self.players.evaluate([items[ps[0]] for ps in new.values()])
            for (k, ps), ev in zip(new.items(), evals):
                node = self.tree.nodes[k] = Node(ev.keep, ev.probs, ev.value)
                for pos in ps:
                    i = idx[pos]
                    picks[pos] = node.select(self.cfg)
                    paths[i].append((node, picks[pos]))
                    walking[i] = False  # its one new node: a plain play-out from here
        if plain:
            for pos, p in zip(plain, self.players.pick([items[pos] for pos in plain])):
                picks[pos] = p
        return picks


def _gumbel(rng: random.Random) -> float:
    return -math.log(-math.log(rng.random() or 1e-300))


def tree_search(root: RootInfo, deal_one: Callable[[], Guess], players: Players, budget: Budget, flat_cfg: FlatConfig,
                cfg: TreeConfig, allowed: list[int] | None, reuse: Tree | None,
                cancel: Callable[[], bool] = lambda: False, *, key: Key, seed: int,
                must_keep: list[int] | None = None, root_key: str, turn: int,
                options: Options | None = None) -> tuple[SearchResult, Tree]:
    """Search Rocks's decision `root` with a tree of its own decisions; return the result and the tree.

    `deal_one()` deals a fresh guessed game at the root for each pass. `key` keys the tree's nodes by Rocks's view;
    `root_key` is the real decision's key and `turn` its turn: `reuse` is searched on from that node when it is a
    child of reuse's root on the same turn, else the tree starts fresh. `seed` draws the Gumbel noise, which only
    picks the root actions searched. `options(d)` is what a decision offers (every action when None). `allowed` and
    `must_keep` are as flat_search takes them. The pick is the default (the most likely allowed or must-keep move)
    unless the best other searched root action is clearly ahead of it by step 1's rule."""
    options = options or (lambda d: list(range(len(d["actions"]))))
    prob = dict(zip(root.keep, root.probs))
    base = list(dict.fromkeys(root.keep if allowed is None else allowed))
    keepers = list(dict.fromkeys(must_keep or []))
    default = max(base + keepers, key=lambda i: prob.get(i, 0.0))
    forced = list(dict.fromkeys([default] + keepers))  # never left out, never dropped

    if reuse is not None and reuse.leads_to(root_key, turn):
        tree = Tree(root_key, turn, reuse.nodes, reused=True)
        tree.root.set_priors(root.keep, root.probs)  # the real decision's priors; the edge stats are kept
    else:
        tree = Tree(root_key, turn)
        tree.nodes[root_key] = Node(root.keep, root.probs, None)
    top = tree.root

    rng = random.Random(seed)
    gumbel = {a: _gumbel(rng) for a in root.keep}
    first = {a: gumbel.get(a, 0.0) + top.log_prior.get(a, math.log(1e-12)) for a in base + keepers}
    others = sorted((a for a in base if a not in forced), key=lambda a: -first[a])
    cands = forced + others[:max(0, cfg.m - len(forced))]

    def halve(remaining: list[int]) -> list[int]:
        """The top half by g + log prior + sigma(completed Q); forced actions stay, as does the best other one."""
        sigma, vmix = top.sigma(cfg), top.v_mix()
        score = {a: first[a] + sigma(a, vmix) for a in remaining}
        kept = [a for a in remaining if a in forced]
        rest = sorted((a for a in remaining if a not in forced), key=lambda a: -score[a])
        return kept + rest[:max(math.ceil(len(remaining) / 2) - len(kept), 1 if rest else 0)]

    search = _Search(tree, root, deal_one, players, budget, cfg, cancel, key, options)
    remaining = list(cands)
    phases = math.ceil(math.log2(len(cands))) if len(cands) > 1 else 0
    n = budget.passes_left()
    for phase in range(phases):
        last = phase == phases - 1
        r = len(remaining)
        if search.timed:
            if phase == 0:  # the first wave: a block each; its pass rate sizes the rest
                ok = search.run(remaining, flat_cfg.block)
            elif not last:
                n = search.spent + search.rate() * budget.seconds_left()
                ok = search.run(remaining, max(1, int(n // (phases * r))))
            else:
                ok = True
            if ok and last:
                search.run_until_out(remaining)
        else:
            left = budget.passes_left()
            per = max(1, n // (phases * r))
            if last:
                per = max(per, left // r)  # the last phase takes what is left
            ok = search.run(remaining, min(per, left // r))
        if not ok:
            break
        if not last:
            remaining = halve(remaining)

    nd = top.done.get(default, 0)
    stats = []
    for a in sorted(cands):
        na = top.done.get(a, 0)
        if a == default:
            diff, se = 0.0, 0.0
        elif na and nd:
            diff = top.mean(a) - top.mean(default)
            se = math.sqrt(top.variance(a) / na + top.variance(default) / nd)  # unpaired: each pass a fresh guess
        else:
            diff, se = 0.0, math.inf
        stats.append(CandidateStat(a, top.mean(a), diff, se, na))
    pick = default
    rivals = [s for s in stats if s.index != default and s.passes]
    if rivals:
        best = max(rivals, key=lambda s: s.mean)
        if _clearly_ahead(best.diff, best.se, min(best.passes, nd), flat_cfg):
            pick = best.index
    result = SearchResult(pick, default, stats, search.spent, search.worlds, search.mismatched, pick != default,
                          search.failed)
    return result, tree
