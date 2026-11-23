"""Zach's games against the AI: the record of each one, and his decisions as examples to imitate.

A record keeps every move of the game in order, both seats (the replay milestone will need the AI's too). An
imitation example is one of his decisions encoded exactly as the Buggy AI would see it from his seat, so the
AI learns from what he could actually see, labelled with the action he took."""
from __future__ import annotations

import json
import math
import os
from dataclasses import asdict, dataclass, field
from pathlib import Path

import torch

from optcg_ai.cards import CardDB, Deck
from optcg_ai.cardtext import load_card_text
from optcg_ai.dondrags import MainPhaseRules, learn_rules, with_drags
from optcg_ai.encode import Encoded, collate, encode
from optcg_ai.infofilter import build_view
from optcg_ai.moves import Cuts, cuts_for, offered
from optcg_ai.ppo import Step, Trajectory
from optcg_ai.putbacks import with_put_backs
from optcg_ai.reveals import RevealTracker

MAX_GRAD_NORM = 0.5  # same clip as the PPO updates


@dataclass
class HumanGameRecord:
    game: int
    human_seat: int
    first: int  # the seat that went first
    decks: dict[int, str]  # seat -> deck name
    winner: int
    reason: str  # "win" or "concede"
    # in order: {"by": "human"|"ai", "step", "actor", "state", "log", "actions", "chosen"}; AI moves also carry
    # "logp" and "value", what the Rocks that played gave its choice (records from before 2026-11-08 don't)
    moves: list[dict] = field(default_factory=list)
    ai_update: int | None = None  # the trainer update of the Rocks that played this game
    ai_lineage: str | None = None  # the run lineage it belonged to (a restore starts a new one)
    # Rocks played this game with the look-ahead: his moves never reach PPO (the look-ahead's choices are not the
    # net's), while Zach's still train Buggy and the you bot.
    lookahead: bool = False
    ai_checkpoint: str | None = None  # the Rocks checkpoint the look-ahead's net was

    @staticmethod
    def from_json(raw: dict) -> HumanGameRecord:
        raw = dict(raw)
        raw["decks"] = {int(k): v for k, v in raw["decks"].items()}
        for m in raw.get("moves") or []:
            correct_old_power(m["state"])
        return HumanGameRecord(**raw)


def correct_old_power(state: dict) -> None:
    """Saved games from before 2026-11-08 left attached DON out of every field card's power. DON counts (+1000 each)
    only for the turn player's cards, so add it to those, in place. Everything else already matched the engine (the
    sim's fixtures, re-recorded after the fix, differ by exactly that). States the fixed bridge wrote
    ("power_on_owners_turn") are left as they are."""
    if state.get("power_on_owners_turn") or "players" not in state:
        return
    p = state["players"][state["turn_player"]]
    for c in ([p["leader"]] if p.get("leader") else []) + list(p.get("characters") or []):
        c["power"] += 1000 * c.get("don", 0)
    state["power_on_owners_turn"] = True


class HumanGameStore:
    """One JSON file per finished game: `<root>/<game>.json`. Broken games are never saved."""

    def __init__(self, root: Path):
        self.root = Path(root)
        self._cache: dict[Path, tuple[tuple[int, int], HumanGameRecord]] = {}  # file -> ((mtime, size), record)

    def save(self, record: HumanGameRecord) -> Path:
        self.root.mkdir(parents=True, exist_ok=True)
        path = self.root / f"{record.game}.json"
        tmp = path.with_suffix(".tmp")
        tmp.write_text(json.dumps(asdict(record), allow_nan=False))  # Infinity/NaN: not JSON, the engine's tools refuse
        os.replace(tmp, path)
        return path

    def load_all(self) -> list[HumanGameRecord]:
        """Every saved game, by game id. A file is parsed again only when it changed since this store last read it
        (the trainer asks every update); treat the records as read-only."""
        if not self.root.exists():
            return []
        records = []
        for p in self.root.glob("*.json"):
            st = p.stat()
            key = (st.st_mtime_ns, st.st_size)
            hit = self._cache.get(p)
            if hit is None or hit[0] != key:
                hit = (key, HumanGameRecord.from_json(json.loads(p.read_text())))
                self._cache[p] = hit
            records.append(hit[1])
        return sorted(records, key=lambda r: r.game)


def offered_moves(m: dict, cuts: Cuts) -> tuple[list[dict], int | None]:
    """A saved decision as the AI is offered it (moves.py): the moves, and where the chosen one is among them (None if
    it is one the AI is never offered)."""
    keep = offered(m["state"], m["actions"], cuts)
    return [m["actions"][i] for i in keep], keep.index(m["chosen"]) if m["chosen"] in keep else None


def his_moves(moves: list[dict], rules: MainPhaseRules) -> list[dict]:
    """A game's moves in order, with his DON drags (dondrags.py) and his put-back orders (putbacks.py) rebuilt as
    decisions of their own."""
    return with_put_backs(with_drags(sorted(moves, key=lambda mv: mv["step"]), rules))


def imitation_examples(records: list[HumanGameRecord], db: CardDB, decks: dict[str, Deck]) -> list[tuple[Encoded, int]]:
    """Each of his decisions, encoded from his seat's view (the reveal tracker replays the game's log in order) with
    the moves the AI is offered; a choice the AI is never offered (DON on a card that can't attack) is left out.
    DON he dragged onto a card several at a time, and the order he dragged put-back cards into, which the bridge
    couldn't record, come back as decisions of their own (his_moves)."""
    out = []
    rules = learn_rules(records, load_card_text())
    for rec in records:
        tracker = RevealTracker()
        seat_decks = {seat: decks[name] for seat, name in rec.decks.items()}
        cuts = cuts_for(seat_decks.values())
        for m in his_moves(rec.moves, rules):  # the tracker must see the game in order
            tracker.feed(m["log"])
            if m["by"] != "human":
                continue
            actions, label = offered_moves(m, cuts)
            if label is None:
                continue
            view = build_view(m["state"], rec.human_seat, tracker, seat_decks)
            out.append((encode(view, actions, db), label))
    return out


def human_trajectories(records: list[HumanGameRecord], db: CardDB, decks: dict[str, Deck], current_update: int,
                       window: int, lineage: str | None = None) -> list[Trajectory]:
    """The AI seat's side of his games, as PPO trajectories, for `window` updates after the update that played them.

    Each AI decision is encoded again from the record exactly as it was live (the reveal tracker fed every move's
    log in order, both seats), with the probability and value the playing Rocks gave its move, so PPO can treat
    them like its own self-play games. After `window` updates the network has moved too far from the version that
    played for that to hold, and the game retires (it stays on disk). Records without those numbers are skipped, and
    so are look-ahead games, games played with a pinned `--checkpoint` (its net need not be this run's
    current one), and games against a Rocks a restore threw away (another `lineage`: its update numbers are reused)."""
    out = []
    for rec in records:
        if rec.lookahead or rec.ai_checkpoint is not None or rec.ai_update is None or not 0 <= current_update - rec.ai_update < window:
            continue
        if lineage is not None and rec.ai_lineage != lineage:
            continue
        ai_seat = 1 - rec.human_seat
        tracker = RevealTracker()
        seat_decks = {seat: decks[name] for seat, name in rec.decks.items()}
        cuts = cuts_for(seat_decks.values())
        steps = []
        for m in sorted(rec.moves, key=lambda mv: mv["step"]):
            tracker.feed(m["log"])
            if m["by"] != "ai" or m.get("logp") is None:
                continue
            actions, choice = offered_moves(m, cuts)
            if choice is None:  # played before the AI stopped being offered it
                continue
            enc = encode(build_view(m["state"], ai_seat, tracker, seat_decks), actions, db)
            steps.append(Step(enc=enc, action=choice, logp=float(m["logp"]), value=float(m["value"])))
        if steps:
            out.append(Trajectory(player=rec.decks[ai_seat], steps=steps, reward=1.0 if rec.winner == ai_seat else -1.0))
    return out


def imitation_steps(n: int, batch: int, epochs: int) -> int:
    """Minibatches that show each of `n` decisions about `epochs` times. Copying him nudges a self-play player;
    a fixed step count on a small set memorizes it and overwrites what self-play taught."""
    return math.ceil(epochs * n / batch) if n > 0 else 0


def imitation_update(net, opt, examples: list[tuple[Encoded, int]], steps: int, batch: int, device) -> dict[str, float]:
    """`steps` minibatches of cross-entropy on his chosen actions, sampled with replacement. Returns the mean loss
    and the share of all examples where the net's top action is his, measured after the steps."""
    if not examples or steps <= 0:
        return {"loss_bc": 0.0, "acc": 0.0}
    labels = torch.tensor([label for _, label in examples], dtype=torch.long)
    net.train()
    total = 0.0
    for _ in range(steps):
        idx = torch.randint(len(examples), (min(batch, len(examples)),))
        b = collate([examples[i][0] for i in idx.tolist()]).to(device)
        logits, _ = net(b)
        loss = -torch.log_softmax(logits, dim=1).gather(1, labels[idx].to(device).unsqueeze(1)).mean()
        opt.zero_grad()
        loss.backward()
        torch.nn.utils.clip_grad_norm_(net.parameters(), MAX_GRAD_NORM)
        opt.step()
        total += loss.item()
    net.eval()
    return {"loss_bc": total / steps, "acc": imitation_accuracy(net, examples, device)}


@torch.no_grad()
def imitation_accuracy(net, examples: list[tuple[Encoded, int]], device="cpu") -> float:
    """Share of these decisions where the net's top action is the one he took."""
    if not examples:
        return 0.0
    net.eval()
    hits = 0
    for start in range(0, len(examples), 256):
        chunk = examples[start:start + 256]
        logits, _ = net(collate([e for e, _ in chunk]).to(device))
        hits += sum(int(i) == label for i, (_, label) in zip(logits.argmax(1).cpu(), chunk))
    return hits / len(examples)
