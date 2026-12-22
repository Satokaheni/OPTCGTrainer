"""Self-play policy (routes each seat to the right agent and records training steps), the league
matchmaker, and the done check."""
from __future__ import annotations

import json
import math
import logging
import random
from collections import Counter, deque
from collections.abc import Callable
from dataclasses import dataclass, field, replace
from typing import Any, Protocol

from optcg_ai.agents import NetAgent, RandomAgent
from optcg_ai.cards import CardDB, Deck
from optcg_ai.encode import encode
from optcg_ai.infofilter import build_view
from optcg_ai.lookahead.agent import DecisionContext
from optcg_ai.lookahead.playout import PASS_THROUGH
from optcg_ai.moves import Cuts, cuts_for, offered
from optcg_ai.ppo import Step, Trajectory
from optcg_ai.protocol import Decision, GameEnd
from optcg_ai.reveals import RevealTracker
from optcg_ai.server import Matchup

log = logging.getLogger(__name__)

RANDOM = "random"
SPARRING = "sparring"  # the fixed Buggy loaded from --sparring
# A game that hits the bridge's decision cap was dragged out by whoever made most of its last decisions.
STALL_WINDOW = 200
# The trainer's watchdog judges the abort rate over this many most recent games, once it has HEALTH_MIN_GAMES.
HEALTH_WINDOW = 200
HEALTH_MIN_GAMES = 50


class GameFollower(Protocol):
    """Follows one game's table for the look-ahead (the real one is optcg_ai.engine_link's)."""

    def sync(self, decision: dict) -> bool: ...
    def apply(self, action: dict) -> None: ...
    def source(self) -> Any: ...  # a SeatCopier, or None while following is broken


def _move(d: Decision) -> dict:
    return {"state": d.state, "actions": d.actions, "actor": d.actor, "log": d.log}


class AgentRegistry:
    """Agents by name: a player name is that player's current net, "<player>@<update>" a frozen
    checkpoint (loaded on first use), "random" the uniform baseline."""

    def __init__(self, current: dict[str, NetAgent], frozen_loader: Callable[[str], NetAgent], seed: int = 0):
        self.current = current
        self._loader = frozen_loader
        self._frozen: dict[str, NetAgent] = {}
        self.random = RandomAgent(seed)

    def forget(self, name: str) -> None:
        """Drop a frozen checkpoint from the cache (its snapshot was pruned)."""
        self._frozen.pop(name, None)

    def get(self, name: str) -> NetAgent | RandomAgent:
        if name == RANDOM:
            return self.random
        if name in self.current:
            return self.current[name]
        if name not in self._frozen:
            self._frozen[name] = self._loader(name)
        return self._frozen[name]


@dataclass
class _Game:
    matchup: Matchup
    decks: dict[int, Deck]
    tracker: RevealTracker = field(default_factory=RevealTracker)
    steps: dict[int, list[Step]] = field(default_factory=lambda: {0: [], 1: []})
    # (actor, turn, phase, chosen action) for the last STALL_WINDOW decisions
    recent: deque = field(default_factory=lambda: deque(maxlen=STALL_WINDOW))
    cuts: Cuts = Cuts()  # moves that can't help in this matchup, left out (see moves.py)
    follower: GameFollower | None = None  # follows the table for a look-ahead agent, when there is one
    follow_error: str | None = None  # why following broke for the rest of this game, if a follower call raised


class SelfPlayPolicy:
    """Server Policy: one game per worker; records steps for current-net seats in training games."""

    def __init__(self, decks: dict[str, Deck], db: CardDB, registry: AgentRegistry,
                 follower_factory: Callable[[Matchup, dict[int, Deck]], GameFollower] | None = None):
        self.decks = decks
        self.follower_factory = follower_factory
        self.db = db
        self.registry = registry
        self._games: dict[int, _Game] = {}
        self._trajectories: list[Trajectory] = []
        self.pending_train_games = 0  # finished training games whose trajectories are not taken yet
        self.results: list[tuple[Matchup, int]] = []  # every completed game and its winning seat
        self.aborted: set[int] = set()  # game ids that ended without a result
        self.outcomes: deque[bool] = deque(maxlen=HEALTH_WINDOW)  # recent games: True finished, False aborted
        self.last_cap: str | None = None  # the latest decision-cap summary: what that game kept repeating
        # Games cut off by the decision cap, a stall or a policy error (not sim crashes): a checkpoint taken
        # after any of these may hold weights trained on them, so it is not a clean one to restore to.
        self.bad_games = 0
        self.last_choice: dict[int, tuple[float, float]] = {}  # worker -> (logp, value) of the net's latest move
        self.last_lookahead: dict[int, dict] = {}  # worker -> the look-ahead's info on its latest move

    def begin_game(self, worker: int, m: Matchup) -> None:
        lookahead = self._lookahead_agents(m)
        if lookahead and self.follower_factory is None:
            raise ValueError(f"game {m.game} ({' vs '.join(m.agents)}): a look-ahead agent needs a follower_factory to "
                             f"follow the table; without one it would play its net's moves all game")
        seat_decks = {0: self.decks[m.deck_a], 1: self.decks[m.deck_b]}
        g = _Game(m, seat_decks, cuts=cuts_for(seat_decks.values()))
        if self.follower_factory is not None:
            g.follower = self.follower_factory(m, seat_decks)
        self._games[worker] = g
        for agent in lookahead:
            agent.begin_game(worker)

    async def act(self, worker: int, d: Decision) -> int:
        """Pick a move for the acting seat among the moves it is offered; return its index in the bridge's list."""
        g = self._games[worker]
        g.tracker.feed(d.log)
        name = g.matchup.agents[d.actor]
        agent = self.registry.get(name)
        keep = offered(d.state, d.actions, g.cuts)
        actions = [d.actions[i] for i in keep]
        self.last_lookahead.pop(worker, None)
        self._follow(g, "sync", _move(d))
        info = None
        if isinstance(agent, RandomAgent):
            choice = agent.choose(replace(d, actions=actions))
        else:
            enc = encode(build_view(d.state, d.actor, g.tracker, g.decks), actions, self.db)
            if hasattr(agent, "choose_decision"):
                ctx = DecisionContext(decision=d, keep=keep, enc=enc, tracker=g.tracker, decks=g.decks,
                                      rocks_seat=d.actor, source=self._follow(g, "source"))
                picked = await agent.choose_decision(worker, ctx)
                choice, logp, value, info = picked.index, picked.logp, picked.value, picked.info
            else:
                choice, logp, value = await agent.choose(enc)
            if self._games.get(worker) is not g:
                return keep[choice]  # the game ended, or a new one began, while this move was chosen: keep nothing
            self.last_choice[worker] = (logp, value)
            if g.matchup.mode in ("train", "human") and name in self.registry.current:
                g.steps[d.actor].append(Step(enc=enc, action=choice, logp=logp, value=value))
        action = keep[choice]
        self._follow(g, "apply", d.actions[action])
        if info is not None:
            self.last_lookahead[worker] = info if g.follow_error is None else {**info, "follow_error": g.follow_error}
        g.recent.append((d.actor, d.state.get("turn"), d.state.get("phase"), d.actions[action]))
        return action

    def _follow(self, g: _Game, call: str, *args) -> Any:
        """Call the game's follower. If it raises, following is broken for the rest of the game (no source) and his
        game goes on; the error is kept for the record."""
        if g.follower is None:
            return None
        try:
            return getattr(g.follower, call)(*args)
        except PASS_THROUGH:
            raise
        except BaseException as e:  # pyo3's PanicException is a BaseException
            g.follower = None
            g.follow_error = f"{call}: {type(e).__name__}: {e}"
            # the engine's message can quote hidden cards: only the call and the exception type are shown above DEBUG
            log.warning("game %d: following the table broke (%s: %s); the look-ahead is off for the rest of it",
                        g.matchup.game, call, type(e).__name__)
            log.debug("game %d: the follow error: %s", g.matchup.game, g.follow_error)
            return None

    def _lookahead_agents(self, m: Matchup) -> list:
        """The look-ahead agents (those with choose_decision) among a game's current-net players."""
        found = [self.registry.current[name] for name in m.agents if name in self.registry.current]
        return [a for a in found if hasattr(a, "choose_decision")]

    def _end_lookahead(self, worker: int, g: _Game) -> None:
        """The game is over or dropped: the look-ahead agents stop thinking about it, and its follower goes."""
        for agent in self._lookahead_agents(g.matchup):
            agent.end_game(worker)
        g.follower = None
        self.last_lookahead.pop(worker, None)

    def end_game(self, worker: int, e: GameEnd) -> None:
        g = self._games.get(worker)
        if g is None or g.matchup.game != e.game:
            return  # not this worker's current game (a new one began after it was cut off)
        del self._games[worker]
        self._end_lookahead(worker, g)
        self.results.append((g.matchup, e.winner))
        self.outcomes.append(True)
        if g.matchup.mode not in ("train", "human"):
            return
        self.pending_train_games += 1
        for seat, steps in g.steps.items():
            if steps:
                reward = 1.0 if e.winner == seat else -1.0
                self._trajectories.append(Trajectory(player=g.matchup.agents[seat], steps=steps, reward=reward))

    def abort_game(self, worker: int, game: int, reason: str) -> None:
        """Drop an unfinished game. A decision-cap game is the exception: the player who kept acting
        without the game moving on (most of the last STALL_WINDOW decisions) takes it as a loss, so
        stalling to dodge a loss is never better than losing."""
        if game not in self.aborted:
            self.outcomes.append(False)
            if reason not in ("disconnect", "timeout"):
                self.bad_games += 1
        self.aborted.add(game)
        g = self._games.get(worker)
        if g is None or g.matchup.game != game:
            return
        del self._games[worker]
        self._end_lookahead(worker, g)
        if reason != "decision_cap" or not g.recent:
            return
        counts = Counter(actor for actor, *_ in g.recent)
        staller, n = counts.most_common(1)[0]
        turns = [t for _, t, _, _ in g.recent]
        self.last_cap = (
            f"decision_cap game {game} ({g.matchup.agents[staller]}): seat {staller} made {n} of the last "
            f"{len(g.recent)} decisions, turns {turns[0]}-{turns[-1]}; "
            f"phases {dict(Counter(p for _, _, p, _ in g.recent).most_common(3))}; top actions "
            f"{Counter(json.dumps(a, sort_keys=True) for _, _, _, a in g.recent).most_common(4)}")
        log.warning("%s", self.last_cap)
        if g.matchup.mode != "train" or n * 2 <= len(g.recent):
            return  # nothing to learn from, or no clear staller
        if g.matchup.agents[staller] in self.registry.current and g.steps[staller]:
            self._trajectories.append(Trajectory(player=g.matchup.agents[staller], steps=g.steps[staller], reward=-1.0))
            self.pending_train_games += 1

    def agents_in_use(self) -> set[str]:
        """Agent names in games still being played (their snapshots must not be pruned yet)."""
        return {a for g in self._games.values() for a in g.matchup.agents}

    def observe_human(self, worker: int, m) -> None:
        """A move from the human seat: its log lines reach the AI's reveal tracker like any other game lines (they
        carry cards leaving and entering his hand). Recording the move itself is the play session's job."""
        g = self._games.get(worker)
        if g is not None and g.matchup.game == m.game:
            g.tracker.feed(m.log)
            self._follow(g, "sync", {"state": m.state, "actions": m.actions, "actor": m.actor, "log": m.log})
            self._follow(g, "apply", m.actions[m.chosen])

    def take_trajectories(self) -> list[Trajectory]:
        out, self._trajectories = self._trajectories, []
        self.pending_train_games = 0
        return out


class LeagueMatchmaker:
    """Training games: the two decks swap seats every game; with probability league_prob one side is a
    past checkpoint of that player. Queued evaluation games are handed out first."""

    def __init__(self, players: tuple[str, str], league_prob: float, rng: random.Random, start_game: int = 0,
                 you_prob: float = 0.0, sparring_prob: float = 0.0):
        self.players = players  # (meta, buggy)
        self.league_prob = league_prob
        # Share of training games where the Buggy seat is the "you" bot (trained only to copy Zach) against the
        # current meta player, so the meta player keeps facing his style.
        self.you_prob = you_prob
        # Share of the other training games where the Buggy seat is the sparring partner, a fixed Buggy trained to
        # beat a fixed Rocks (the weak-spot hunter), against the current meta player.
        self.sparring_prob = sparring_prob
        self.rng = rng
        self.league: dict[str, list[int]] = {p: [] for p in players}
        self._next_id = start_game
        self._train_count = 0
        self._eval: list[Matchup] = []

    def next_game(self, worker: int) -> Matchup:
        if self._eval:
            return self._eval.pop(0)
        a, b = self.players if self._train_count % 2 == 0 else self.players[::-1]
        self._train_count += 1
        agents = [a, b]
        if self.rng.random() < self.league_prob:
            side = self.rng.randrange(2)
            past = self.league.get(agents[side], [])
            if past:
                agents[side] = f"{agents[side]}@{self.rng.choice(past)}"
        if self.you_prob > 0 and self.rng.random() < self.you_prob:
            meta, buggy = self.players
            agents = ["you" if deck == buggy else meta for deck in (a, b)]
        elif self.sparring_prob > 0 and self.rng.random() < self.sparring_prob:
            meta, buggy = self.players
            agents = [SPARRING if deck == buggy else meta for deck in (a, b)]
        return self._make(a, b, tuple(agents), "train")

    def queue_eval(self, games_per_pairing: int, lookback: dict[str, int]) -> list[int]:
        """Queue the four evaluation pairings; return their game ids."""
        meta, buggy = self.players
        pairings = [
            (meta, RANDOM),                       # current meta vs random Buggy
            (RANDOM, buggy),                      # current Buggy vs random meta
            (f"{meta}@{lookback[meta]}", buggy),  # look-back meta vs current Buggy
            (meta, f"{buggy}@{lookback[buggy]}"),  # current meta vs look-back Buggy
        ]
        ids = []
        for meta_agent, buggy_agent in pairings:
            for i in range(games_per_pairing):
                if i % 2 == 0:
                    m = self._make(meta, buggy, (meta_agent, buggy_agent), "eval")
                else:
                    m = self._make(buggy, meta, (buggy_agent, meta_agent), "eval")
                self._eval.append(m)
                ids.append(m.game)
        return ids

    def _make(self, deck_a: str, deck_b: str, agents: tuple[str, str], mode: str) -> Matchup:
        m = Matchup(game=self._next_id, deck_a=deck_a, deck_b=deck_b, agents=agents, mode=mode)
        self._next_id += 1
        return m


def too_many_aborts(outcomes, max_rate: float, min_games: int = HEALTH_MIN_GAMES) -> bool:
    """Whether more than max_rate of these recent games (True finished, False aborted) were aborted. A healthy
    run aborts almost none; a run where most games hit the decision cap learns only from the cap penalty."""
    outcomes = list(outcomes)
    return len(outcomes) >= min_games and outcomes.count(False) > max_rate * len(outcomes)


def meta_won(m: Matchup, winner_seat: int, meta: str) -> bool:
    return (m.deck_a if winner_seat == 0 else m.deck_b) == meta


def prune_league(updates: list[int], current: int, keep_recent: int, keep_every: int,
                 protect: set[int] = frozenset()) -> list[int]:
    """Snapshots worth keeping: every one from the last keep_recent updates (covers the plateau look-back
    and recent league opponents), one every keep_every updates from further back, and any in protect (the
    latest clean checkpoint, which a restore may need)."""
    return sorted(u for u in updates if current - u <= keep_recent or u % keep_every == 0 or u in protect)


NOT_PLATEAUED = (float("inf"), float("inf"))  # an eval that cannot count toward a plateau


def plateau_entry(update: int, lookback: dict[str, int], plateau_lookback: int, current: float,
                  old_meta: float | None, vs_old_buggy: float | None) -> tuple[float, float]:
    """One eval's (improve_meta, improve_buggy). NOT_PLATEAUED until both look-back checkpoints are a full
    plateau_lookback updates old, or when an eval pairing produced no results, so is_done's "two
    consecutive evals" really are two consecutive, valid evals."""
    if any(update - u < plateau_lookback for u in lookback.values()) or old_meta is None or vs_old_buggy is None:
        return NOT_PLATEAUED
    return improvement(current, old_meta), improvement(1 - current, 1 - vs_old_buggy)


def improvement(current: float, old: float) -> float:
    """Head-to-head-style score from win rates against a common opponent: 0.5 = no change."""
    return 0.5 + (current - old) / 2


def is_done(recent: list[tuple[float, float]], selfplay_meta_winrate: float, expected: float,
            band: float, threshold: float) -> bool:
    """Done when the last two evals show neither player improving past `threshold`, and the meta deck's
    self-play win rate sits within `band` of the expected matchup rate."""
    if len(recent) < 2:
        return False
    plateaued = all(m <= threshold and b <= threshold for m, b in recent[-2:])
    return plateaued and abs(selfplay_meta_winrate - expected) <= band


def copy_tripwire_prefix(who: str, pulls: tuple[str, ...]) -> str:
    return f"copying is hurting {who} ({' and '.join(pulls)}): "


def copy_tripwire(sureness: float, reference: tuple[int, float] | None, improve_buggy: float | None, low_streak: int,
                  update: int, eval_games: int, copying: bool, who: str = "Buggy",
                  pulls: tuple[str, ...] = ("his games",),
                  improve_name: str = "improve_buggy") -> tuple[str | None, int]:
    """Stop the run if pulling Buggy toward Zach's decisions is making it worse. Returns (reason or None, the count of
    consecutive evals with improve_buggy below noise).

    Two signals, only while copying is on:
    - how sure Buggy is of its own self-play moves (its average chance on its favourite) is more than 10 points below
      the look-back Buggy's on the same decisions (reference: that Buggy's update and sureness): copying his games
      made Buggy close to random in the first play batch. Judged on the same decisions because sureness depends on
      the games as much as on Buggy: rocks_v3 read 55-65% from one update to the next without Buggy changing, and the
      2026-11-08 move cuts moved it too;
    - from update 50 (before that there is no 50-update-old Buggy to compare against), improve_buggy is below 0.5 by
      more than the noise of eval_games games on two evals in a row."""
    if not copying:
        return None, 0
    prefix = copy_tripwire_prefix(who, pulls)
    if reference is not None and sureness < reference[1] - 0.10:
        return (f"{prefix}how sure {who} is of its own moves fell from {reference[1]:.0%} ({who}@{reference[0]}) "
                f"to {sureness:.0%} on the same decisions (more than 10 points)"), low_streak
    streak = low_streak
    if update >= 50 and improve_buggy is not None:
        floor = 0.5 - 1.96 * math.sqrt(0.5 / eval_games) / 2
        streak = low_streak + 1 if improve_buggy < floor else 0
        if streak >= 2:
            return (f"{prefix}{improve_name} {improve_buggy:.2f} is below {floor:.2f} (0.5 minus the noise of "
                    f"{eval_games} games) on two evals in a row"), streak
    return None, streak
