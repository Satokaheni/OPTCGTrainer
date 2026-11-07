"""Self-play policy (routes each seat to the right agent and records training steps), the league
matchmaker, and the done check."""
from __future__ import annotations

import random
from collections.abc import Callable
from dataclasses import dataclass, field

from optcg_ai.agents import NetAgent, RandomAgent
from optcg_ai.cards import CardDB, Deck
from optcg_ai.encode import encode
from optcg_ai.infofilter import build_view
from optcg_ai.ppo import Step, Trajectory
from optcg_ai.protocol import Decision, GameEnd
from optcg_ai.reveals import RevealTracker
from optcg_ai.server import Matchup

RANDOM = "random"


class AgentRegistry:
    """Agents by name: a player name is that player's current net, "<player>@<update>" a frozen
    checkpoint (loaded on first use), "random" the uniform baseline."""

    def __init__(self, current: dict[str, NetAgent], frozen_loader: Callable[[str], NetAgent], seed: int = 0):
        self.current = current
        self._loader = frozen_loader
        self._frozen: dict[str, NetAgent] = {}
        self.random = RandomAgent(seed)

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


class SelfPlayPolicy:
    """Server Policy: one game per worker; records steps for current-net seats in training games."""

    def __init__(self, decks: dict[str, Deck], db: CardDB, registry: AgentRegistry):
        self.decks = decks
        self.db = db
        self.registry = registry
        self._games: dict[int, _Game] = {}
        self._trajectories: list[Trajectory] = []
        self.pending_train_games = 0  # finished training games whose trajectories are not taken yet
        self.results: list[tuple[Matchup, int]] = []  # every completed game and its winning seat
        self.aborted: set[int] = set()  # game ids that ended without a result

    def begin_game(self, worker: int, m: Matchup) -> None:
        self._games[worker] = _Game(m, {0: self.decks[m.deck_a], 1: self.decks[m.deck_b]})

    async def act(self, worker: int, d: Decision) -> int:
        g = self._games[worker]
        g.tracker.feed(d.log)
        name = g.matchup.agents[d.actor]
        agent = self.registry.get(name)
        if isinstance(agent, RandomAgent):
            return agent.choose(d)
        enc = encode(build_view(d.state, d.actor, g.tracker, g.decks), d.actions, self.db)
        action, logp, value = await agent.choose(enc)
        if g.matchup.mode == "train" and name in self.registry.current:
            g.steps[d.actor].append(Step(enc=enc, action=action, logp=logp, value=value))
        return action

    def end_game(self, worker: int, e: GameEnd) -> None:
        g = self._games.pop(worker, None)
        if g is None or g.matchup.game != e.game:
            return
        self.results.append((g.matchup, e.winner))
        if g.matchup.mode != "train":
            return
        self.pending_train_games += 1
        for seat, steps in g.steps.items():
            if steps:
                reward = 1.0 if e.winner == seat else -1.0
                self._trajectories.append(Trajectory(player=g.matchup.agents[seat], steps=steps, reward=reward))

    def abort_game(self, worker: int, game: int, reason: str) -> None:
        self.aborted.add(game)
        g = self._games.get(worker)
        if g is not None and g.matchup.game == game:
            del self._games[worker]

    def take_trajectories(self) -> list[Trajectory]:
        out, self._trajectories = self._trajectories, []
        self.pending_train_games = 0
        return out


class LeagueMatchmaker:
    """Training games: the two decks swap seats every game; with probability league_prob one side is a
    past checkpoint of that player. Queued evaluation games are handed out first."""

    def __init__(self, players: tuple[str, str], league_prob: float, rng: random.Random, start_game: int = 0):
        self.players = players  # (meta, buggy)
        self.league_prob = league_prob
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


def meta_won(m: Matchup, winner_seat: int, meta: str) -> bool:
    return (m.deck_a if winner_seat == 0 else m.deck_b) == meta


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
