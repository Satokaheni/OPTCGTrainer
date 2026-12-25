"""A toy card game for testing the look-ahead without the engine.

Cards are counter values (1 or 2). A seat's decklist is every card it owns (hand + deck + face-down life).
Only copies made by `seat_copy` answer `decision()`; `full_decision()` works on any game.
"""
from __future__ import annotations

import copy
import json
import random
from collections import Counter

from optcg_ai.lookahead.players import Eval

BASE_POWER = 3
BASE_DEFENSE = 2
DEFAULT_DECK = [1] * 8 + [2] * 4


class ToyTracker:
    def __init__(self):
        self.lines: list[str] = []

    def feed(self, lines: list[str]) -> None:
        self.lines.extend(lines)

    def redacted(self, viewer: int) -> ToyTracker:
        return copy.deepcopy(self)


class ToyGame:
    def __init__(self, *, turn_player, life_cards, hands, decks, decklists, seed, don, attacks, pending_attack):
        self.players = [
            {"life": list(life_cards[s]), "hand": list(hands[s]), "deck": list(decks[s]), "revealed": []}
            for s in (0, 1)
        ]
        self.decklists = [sorted(d) for d in decklists]
        self.turn = 1
        self.turn_player = turn_player
        self.don_total = don
        self.attacks_total = attacks
        self.don_left = don
        self.attacks_left = attacks
        self.power = BASE_POWER
        self.pending: dict | None = None  # the declared attack: {"power", "defense"}
        if pending_attack:
            self.attacks_left -= 1
            self.pending = {"power": BASE_POWER, "defense": BASE_DEFENSE}
        self.is_copy = False
        self.rng = random.Random(seed)
        self.history: list[dict] = []
        self._log: list[str] = []
        self._winner: int | None = None

    # construction

    @classmethod
    def start(cls, seed: int, first: int, life: int = 2, hand: int = 2) -> ToyGame:
        rng = random.Random(seed)
        decks, lifes, hands = [], [], []
        for _ in (0, 1):
            cards = list(DEFAULT_DECK)
            rng.shuffle(cards)
            lifes.append(cards[:life])
            hands.append(cards[life:life + hand])
            decks.append(cards[life + hand:])
        game = cls(
            turn_player=first, life_cards=lifes, hands=hands, decks=decks,
            decklists=[list(DEFAULT_DECK)] * 2, seed=seed, don=1, attacks=2, pending_attack=False,
        )
        game._draw(first)
        return game

    @classmethod
    def position(cls, turn_player, life, hands, decks, seed, don=1, attacks=2,
                 pending_attack=False, life_cards=None) -> ToyGame:
        """A hand-built position at the turn player's first decision, after the draw."""
        lifes = life_cards if life_cards is not None else [[1] * life[s] for s in (0, 1)]
        decklists = [list(hands[s]) + list(decks[s]) + list(lifes[s]) for s in (0, 1)]
        return cls(
            turn_player=turn_player, life_cards=lifes, hands=hands, decks=decks, decklists=decklists,
            seed=seed, don=don, attacks=attacks, pending_attack=pending_attack,
        )

    # the game

    def full_decision(self) -> dict | None:
        if self._winner is not None:
            return None
        if self.pending is not None:
            defender = 1 - self.turn_player
            actions = [{"kind": "counter", "value": v} for v in sorted(set(self.players[defender]["hand"]))]
            actions.append({"kind": "done"})
            actor, phase = defender, "counter"
            power, defense = self.pending["power"], self.pending["defense"]
        else:
            actions = []
            if self.don_left > 0:
                actions.append({"kind": "attach"})
            if self.attacks_left > 0:
                actions.append({"kind": "attack"})
            actions.append({"kind": "end"})
            actor, phase = self.turn_player, "main"
            power, defense = self.power, 0
        state = {
            "turn": self.turn,
            "turn_player": self.turn_player,
            "phase": phase,
            "effect": None,
            "players": [
                {"life": len(p["life"]), "hand_size": len(p["hand"]), "deck_size": len(p["deck"])}
                for p in self.players
            ],
            "attack_power": power,
            "defense": defense,
        }
        return {"state": state, "actions": actions, "actor": actor, "log": list(self._log)}

    def decision(self) -> dict | None:
        if not self.is_copy:
            raise PermissionError("the real game's decisions show hidden cards; use a seat copy")
        d = self.full_decision()
        self._log = []
        return d

    def apply(self, index: int) -> None:
        action = self.full_decision()["actions"][index]
        self.history.append(action)
        kind = action["kind"]
        if kind == "attach":
            self.don_left -= 1
            self.power += 1
        elif kind == "attack":
            self.attacks_left -= 1
            self.pending = {"power": self.power, "defense": BASE_DEFENSE}
            self.power = BASE_POWER
        elif kind == "counter":
            defender = 1 - self.turn_player
            self.players[defender]["hand"].remove(action["value"])
            self.players[defender]["revealed"].append(action["value"])
            self._log.append(f"REVEAL {defender} {action['value']}")
            self.pending["defense"] += action["value"]
        elif kind == "done":
            self._resolve_attack()
        else:  # end
            self._end_turn()

    def winner(self) -> int | None:
        return self._winner

    def copy(self) -> ToyGame:
        return copy.deepcopy(self)

    def hidden_hand(self, seat: int) -> list[int]:
        return list(self.players[seat]["hand"])

    def _resolve_attack(self) -> None:
        hit = self.pending["power"] >= self.pending["defense"]
        self.pending = None
        if not hit:
            return
        defender = self.players[1 - self.turn_player]
        if not defender["life"]:
            self._winner = self.turn_player
        else:
            defender["hand"].append(defender["life"].pop(0))

    def _end_turn(self) -> None:
        self.turn += 1
        self.turn_player = 1 - self.turn_player
        self.don_left = self.don_total
        self.attacks_left = self.attacks_total
        self.power = BASE_POWER
        self._draw(self.turn_player)

    def _draw(self, seat: int) -> None:
        p = self.players[seat]
        if p["deck"]:
            p["hand"].append(p["deck"].pop(0))

    # guesses

    def seat_copy(self, seat: int, seed: int) -> ToyGame:
        """A copy as `seat` can see the game: unknown cards are re-dealt from the decklists, from `seed` alone."""
        rng = random.Random(seed)
        game = copy.deepcopy(self)
        game.is_copy = True
        game.rng = rng
        game.history = []
        game._log = []
        for s in (0, 1):
            p = game.players[s]
            pool = Counter(game.decklists[s]) - Counter(p["revealed"])
            if s == seat:
                pool -= Counter(p["hand"])
            cards = sorted(pool.elements())  # canonical order, so the real order of hidden cards can't leak
            rng.shuffle(cards)
            if s != seat:
                p["hand"], cards = cards[:len(p["hand"])], cards[len(p["hand"]):]
            n_life = len(p["life"])
            p["life"], p["deck"] = cards[:n_life], cards[n_life:]
        return game


def play_fixed(game: ToyGame) -> list[tuple]:
    """Play a copy of `game` to the end, always choosing the first action: [(actor, actions, chosen)]."""
    g = game.copy()
    played = []
    while (d := g.decision()) is not None:
        played.append((d["actor"], d["actions"], d["actions"][0]))
        g.apply(0)
    return played


class RecordedGuess:
    """A saved human game standing in for a guessed game: `decision()` returns its moves in order, `apply` steps on."""

    def __init__(self, record, at: int = 0):
        self.record = record
        self.at = at

    def decision(self) -> dict | None:
        if self.at >= len(self.record.moves):
            return None
        m = self.record.moves[self.at]
        return {"state": m["state"], "actions": m["actions"], "actor": m["actor"], "log": m["log"]}

    def apply(self, index: int) -> None:
        self.at += 1

    def winner(self) -> int | None:
        return self.record.winner if self.at >= len(self.record.moves) else None

    def copy(self) -> RecordedGuess:
        return RecordedGuess(self.record, self.at)


class ToyPlayers:
    """Picks the first action for every item and scores `value` for every item; counts its calls."""

    def __init__(self, value: float = 0.0):
        self.value = value
        self.pick_calls = 0
        self.score_calls = 0
        self.pick_sizes: list[int] = []
        self.score_sizes: list[int] = []

    def pick(self, items):
        self.pick_calls += 1
        self.pick_sizes.append(len(items))
        return [0] * len(items)

    def score(self, items):
        self.score_calls += 1
        self.score_sizes.append(len(items))
        return [self.value] * len(items)

    def evaluate(self, items):
        """Every action offered, even priors, `value` for the position."""
        return [Eval(list(range(len(d["actions"]))), [1.0 / len(d["actions"])] * len(d["actions"]), self.value)
                for _, d in items]


def toy_key(g, d) -> str:
    """The toy's tree-node key. A toy decision shows no hidden card (only counts), so its state and actions are
    Rocks's whole view."""
    return json.dumps([d["state"], d["actions"]], sort_keys=True)


class CarelessPlayers:
    """A play-out policy that plays Rocks badly after the first move: Rocks's play-out picks its last action (it ends
    its turn, or keeps its counters), Zach's picks his first (he attaches, attacks and counters). `evaluate` puts
    `lean` of the prior on the last action, the rest spread evenly; every stopping point scores `value`."""

    def __init__(self, value: float = -0.5, lean: float = 0.7, rocks_seat: int = 0):
        self.value, self.lean, self.rocks_seat = value, lean, rocks_seat
        self.evaluated: list[int] = []  # items per evaluate call

    def pick(self, items):
        return [len(d["actions"]) - 1 if d["actor"] == self.rocks_seat else 0 for _, d in items]

    def evaluate(self, items):
        self.evaluated.append(len(items))
        out = []
        for _, d in items:
            n = len(d["actions"])
            probs = [1.0] if n == 1 else [(1 - self.lean) / (n - 1)] * (n - 1) + [self.lean]
            out.append(Eval(list(range(n)), probs, self.value))
        return out

    def score(self, items):
        return [self.value] * len(items)


class RecordingPlayers(ToyPlayers):
    """ToyPlayers that also appends ("pick" | "score", turn, turn_player) for each item it sees."""

    def __init__(self, seen: list, value: float = 0.0):
        super().__init__(value)
        self.seen = seen

    def pick(self, items):
        self.seen.extend(("pick", d["state"]["turn"], d["state"]["turn_player"]) for _, d in items)
        return super().pick(items)

    def score(self, items):
        self.seen.extend(("score", d["state"]["turn"], d["state"]["turn_player"]) for _, d in items)
        return super().score(items)


class ScriptedGame:
    """A three-step game for the flat search: Rocks picks one of `n_options` on its own turn, Zach has one move,
    then Rocks is on its next turn (the stopping point). It records `root_choice` and keeps its `world_seed`."""

    def __init__(self, n_options: int, world_seed: int):
        self.n_options = n_options
        self.world_seed = world_seed
        self.root_choice: int | None = None
        self.stage = 0
        self._log: list[str] = [f"WORLD {world_seed}"]

    def decision(self) -> dict | None:
        if self.stage == 0:
            actions = [{"kind": "opt", "i": i} for i in range(self.n_options)]
            actor, turn_player, turn = 0, 0, 1
        elif self.stage == 1:
            actions, actor, turn_player, turn = [{"kind": "pass"}], 1, 1, 1
        else:
            actions, actor, turn_player, turn = [{"kind": "pass"}], 0, 0, 2
        log, self._log = self._log, []
        state = {"turn": turn, "turn_player": turn_player, "phase": "main", "effect": None}
        return {"state": state, "actions": actions, "actor": actor, "log": log}

    def apply(self, index: int) -> None:
        if self.stage == 0:
            self.root_choice = index
        self.stage += 1

    def winner(self) -> int | None:
        return None

    def copy(self) -> ScriptedGame:
        return copy.deepcopy(self)


class ScriptedPlayers:
    """Scores a stopping point as table[root_choice] + a per-world effect + per-(world, choice) noise, clamped to
    [-1, 1]. The world effect is shared by every candidate in a world, so paired differences remove it."""

    def __init__(self, table: dict[int, float], world_sd: float = 0.0, noise_sd: float = 0.0):
        self.table = table
        self.world_sd = world_sd
        self.noise_sd = noise_sd
        self.scored: list[tuple[int, int]] = []  # (root_choice, world_seed) for each score
        self.score_sizes: list[int] = []

    def pick(self, items):
        return [0] * len(items)

    def evaluate(self, items):
        raise NotImplementedError

    def score(self, items):
        self.score_sizes.append(len(items))
        out = []
        for g, _ in items:
            c, w = g.game.root_choice, g.game.world_seed
            self.scored.append((c, w))
            effect = random.Random(w).gauss(0.0, 1.0) * self.world_sd
            noise = random.Random(w * 1009 + c + 7).gauss(0.0, 1.0) * self.noise_sd
            out.append(max(-1.0, min(1.0, self.table[c] + effect + noise)))
        return out
