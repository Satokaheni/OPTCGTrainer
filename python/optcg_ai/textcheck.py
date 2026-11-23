"""Does the official text say what the sim does? A quick comparison per card, for the training report.

Compared: the timing tags ([On Play], [When Attacking], [Activate: Main] / [Main], [Counter], [Trigger], [On K.O.],
[Once Per Turn], [On Your Opponent's Attack], [Blocker], [Rush]) against the sim's flags, and the main numbers
(cards drawn, "cost of N or less", power changes) against its effect values. A mismatch is reported, never fixed:
it means the sim may play a card differently from how it's printed.
"""
from __future__ import annotations

import json
import re
from pathlib import Path

from optcg_ai.cardtext import CardText, load_card_text

REPO = Path(__file__).resolve().parents[2]

# text tag -> the sim flags (proc or effect keys) that mean it
_TAGS = {
    "[on play]": ("OnPlay",),
    "[when attacking]": ("OnAttack",),
    "[activate: main]": ("ActivateMain",),
    "[main]": ("ActivateMain",),
    "[counter]": ("Counter",),
    "[trigger]": ("Trigger",),
    "[on k.o.]": ("OnKO",),
    "[once per turn]": ("OncePerTurn",),
    "[on your opponent's attack]": ("OnOpponentAttack",),
    "[blocker]": ("Blocker",),
    "[rush]": ("Rush", "RushCharacters"),
    "[rush: character]": ("Rush", "RushCharacters"),
}
_DRAW = re.compile(r"\bdraw (\d+) cards?", re.IGNORECASE)
_COST = re.compile(r"cost of (\d+) or less", re.IGNORECASE)
_COST_RANGE = re.compile(r"cost of \d+ or (\d+)\b", re.IGNORECASE)  # "a cost of 3 or 4": the sim stores 4 as the limit
_POWER = re.compile(r"([+\-−])(\d+) power")


def _flags_and_values(defn: dict) -> tuple[set[str], dict[str, set[int]]]:
    flags: set[str] = set()
    values = {"draw": set(), "cost": set(), "power": set()}

    def walk(x):
        if isinstance(x, dict):
            for k, v in x.items():
                if v is True:
                    flags.add(k)
                elif k == "DrawCards" and isinstance(v, int) and v > 0:
                    values["draw"].add(v)
                elif k in ("CostOrLess", "OriginalCostOrLess") and isinstance(v, int) and v > 0:
                    values["cost"].add(v)
                elif k in ("BuffPower", "BuffCombatPower", "PassivePowerChange") and isinstance(v, int) and v != 0:
                    values["power"].add(v)
                walk(v)
        elif isinstance(x, list):
            for v in x:
                walk(v)

    walk(defn.get("actionV3s") or [])
    walk(defn.get("cardActions") or [])
    return flags, values


def _fmt(s: set[int]) -> str:
    return ", ".join(str(v) for v in sorted(s)) or "none"


def cross_check(ct: CardText, defn: dict) -> list[str]:
    text = f"{ct.effect} {ct.trigger}"
    tags = {f"[{t.strip().lower()}]" for t in re.findall(r"\[([^\]]+)\]", text)}
    flags, sim = _flags_and_values(defn)
    out = []
    for tag, keys in _TAGS.items():
        in_text, in_sim = tag in tags, any(k in flags for k in keys)
        if tag == "[main]" or tag == "[activate: main]":
            in_text = "[main]" in tags or "[activate: main]" in tags
            if tag == "[main]":
                continue  # one check covers both spellings
        if tag == "[rush: character]":
            continue  # covered by [rush]
        if tag == "[rush]":
            in_text = "[rush]" in tags or "[rush: character]" in tags
        if in_text and not in_sim:
            out.append(f"{tag}: in the text, not in the sim")
        elif in_sim and not in_text:
            out.append(f"{tag}: in the sim, not in the text")
    said = {
        "draw": {int(n) for n in _DRAW.findall(text)},
        "cost": {int(n) for n in _COST.findall(text) + _COST_RANGE.findall(text)},
        "power": {(-1 if s in "-−" else 1) * int(n) for s, n in _POWER.findall(text)},
    }
    for what in ("draw", "cost", "power"):
        if said[what] != sim[what]:
            out.append(f"{what}: text says {_fmt(said[what])}, sim says {_fmt(sim[what])}")
    return out


def check_decks(deck_paths: list[Path], texts: dict[str, CardText] | None = None,
                dump: Path = REPO / "data" / "cards_dump.jsonl") -> dict[str, list[str]]:
    """cross_check for every distinct card in these deck lists (including leaders). A card without official text
    reports that instead."""
    texts = texts if texts is not None else load_card_text()
    ids: list[str] = []
    for path in deck_paths:
        for line in Path(path).read_text().splitlines():
            if line.strip():
                cid = line.strip().split("x", 1)[1]
                if cid not in ids:
                    ids.append(cid)
    defs = {}
    for line in Path(dump).read_text().splitlines():
        cid, _, payload = line.partition("\t")
        if cid in ids and payload:
            defs[cid] = json.loads(payload)["cardDefinition"]
    return {cid: (cross_check(texts[cid], defs.get(cid, {})) if cid in texts else ["no official text"]) for cid in ids}
