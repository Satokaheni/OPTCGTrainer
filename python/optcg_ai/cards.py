"""Card database (from the sim's own dump) and static per-card features."""
from __future__ import annotations

import json
import re
from collections import Counter
from dataclasses import dataclass
from pathlib import Path

import numpy as np

TYPES = ["Leader", "Character", "Event", "Stage"]
COLORS = ["Red", "Green", "Blue", "Purple", "Black", "Yellow"]
KEYWORDS = ["Blocker", "Rush", "DoubleAttack", "Banish", "Trigger", "OnPlay", "ActivateMain", "CounterEvent",
            "OnKO", "WhenAttacking"]
F_CARD = len(TYPES) + len(COLORS) + 3 + len(KEYWORDS)

_EFFECT_KEYWORDS = ("Blocker", "Rush", "DoubleAttack", "Banish")
_PROC_KEYWORDS = {"Trigger": "Trigger", "OnPlay": "OnPlay", "ActivateMain": "ActivateMain", "OnKO": "OnKO",
                  "OnAttack": "WhenAttacking"}


@dataclass(frozen=True)
class Deck:
    leader: str
    cards: Counter  # the 50 non-leader cards


def load_deck(path: Path) -> Deck:
    """Read an OPTCGSim deck file: `NxCARDID` lines, leader first."""
    entries = []
    for line in Path(path).read_text().splitlines():
        line = line.strip()
        if not line:
            continue
        m = re.fullmatch(r"(\d+)x(\S+)", line)
        if not m:
            raise ValueError(f"bad deck line {line!r} in {path}")
        entries.append((int(m.group(1)), m.group(2)))
    (_, leader), body = entries[0], entries[1:]
    cards: Counter = Counter()
    for n, cid in body:
        cards[cid] += n
    return Deck(leader=leader, cards=cards)


def _keywords(defn: dict) -> set[str]:
    found: set[str] = set()
    for action in defn.get("actionV3s") or []:
        proc = action.get("proc") or {}
        for key, name in _PROC_KEYWORDS.items():
            if proc.get(key):
                found.add(name)
        if proc.get("Counter") and defn.get("cardType") == TYPES.index("Event"):
            found.add("CounterEvent")
        for step in action.get("steps") or []:
            effect = step.get("effect") or {}
            found.update(k for k in _EFFECT_KEYWORDS if effect.get(k))
    for action in defn.get("cardActions") or []:
        trigger, effect = action.get("actionTrigger") or {}, action.get("actionEffect") or {}
        found.update(k for k in _EFFECT_KEYWORDS if effect.get(k))
        for key, name in _PROC_KEYWORDS.items():
            if trigger.get(key):
                found.add(name)
    return found


class CardDB:
    """Card IDs mapped to dense indices (0 = unknown) and fixed feature vectors."""

    def __init__(self, defs: dict[str, dict]):
        self._ids = sorted(defs)
        self._index = {cid: i + 1 for i, cid in enumerate(self._ids)}
        self._features = {cid: self._featurize(d) for cid, d in defs.items()}
        self._unknown = np.zeros(F_CARD, dtype=np.float32)

    @classmethod
    def from_dump(cls, path: Path) -> CardDB:
        defs = {}
        for line in Path(path).read_text().splitlines():
            cid, _, payload = line.partition("\t")
            if payload:
                defs[cid] = json.loads(payload)["cardDefinition"]
        return cls(defs)

    @property
    def ids(self) -> list[str]:
        """Card ids in index order: ids[i - 1] has index i."""
        return list(self._ids)

    @property
    def size(self) -> int:
        """Number of known cards; valid indices are 0..size."""
        return len(self._ids)

    def index(self, card_id: str) -> int:
        return self._index.get(card_id, 0)

    def features(self, card_id: str) -> np.ndarray:
        return self._features.get(card_id, self._unknown)

    @staticmethod
    def _featurize(d: dict) -> np.ndarray:
        f = np.zeros(F_CARD, dtype=np.float32)
        t = d.get("cardType", 0)
        if 0 <= t < len(TYPES):
            f[t] = 1.0
        for c in d.get("cardColors") or []:
            if 0 <= c < len(COLORS):
                f[len(TYPES) + c] = 1.0
        base = len(TYPES) + len(COLORS)
        f[base] = d.get("cardCost", 0) / 10
        f[base + 1] = d.get("cardPower", 0) / 10000
        f[base + 2] = d.get("cardCounter", 0) / 2000
        kw = _keywords(d)
        for i, name in enumerate(KEYWORDS):
            f[base + 3 + i] = 1.0 if name in kw else 0.0
        return f
