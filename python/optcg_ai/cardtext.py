"""Each card's official text as words the network reads (data/card_text.jsonl, from cardtext_fetch).

A card is read in four parts: its name, its types, its effect and its trigger. Every card has a name and types; a
card without an effect or trigger says so with an explicit word. Words are lower-cased, with these rules:

- a bracketed timing tag is one word: "[on play]", "[when attacking]", "[activate: main]", "[don!! x1]";
- a bracketed card name inside the text ("your Leader is [Buggy]") is the same word as that card's own name,
  "name:buggy", and a type in braces or quotes ("{Cross Guild}", 'type including "Rocks Pirates"') is the same
  word as a card's type, "type:cross guild", so the network can match an effect to the cards it is about;
- a number is the word "<num>" carrying its exact value (n/10000 from 1000 up, else n/10): "cost of 8 or less" keeps
  the 8, "+3000" keeps the 3000, and a sign is its own word.

The text never changes, so it is turned into a fixed table, one row per CardDB index (row 0, the unknown card, is
empty: a card the seat can't identify has no text).
"""
from __future__ import annotations

import json
import logging
import re
from dataclasses import dataclass
from pathlib import Path

import torch

from optcg_ai.cards import CardDB

log = logging.getLogger("optcg.cardtext")
REPO = Path(__file__).resolve().parents[2]
SEG_NAME, SEG_TYPES, SEG_EFFECT, SEG_TRIGGER = 0, 1, 2, 3
PAD, UNK = "<pad>", "<unk>"
NUM, NO_EFFECT, NO_TRIGGER = "<num>", "<no effect>", "<no trigger>"

_TOKEN = re.compile(r'\[[^\]]+\]|\{[^}]+\}|"[^"]+"|[+\-−]?[0-9]+|K\.O\.|DON!!|[A-Za-z]+(?:\'[A-Za-z]+)?|[^\sA-Za-z0-9]')
_NUMBER = re.compile(r'[+\-−]?[0-9]+')


@dataclass
class CardText:
    id: str
    name: str
    types: list[str]
    effect: str
    trigger: str


def load_card_text(path: Path = REPO / "data" / "card_text.jsonl") -> dict[str, CardText]:
    out = {}
    for line in Path(path).read_text().splitlines():
        if line.strip():
            d = json.loads(line)
            out[d["id"]] = CardText(d["id"], d["name"], list(d["types"]), d["effect"], d["trigger"])
    return out


def _number(tok: str) -> list[tuple[str, float]]:
    sign = ""
    if tok[0] in "+-−":
        sign, tok = ("+" if tok[0] == "+" else "-"), tok[1:]
    n = int(tok)
    value = n / 10000 if n >= 1000 else n / 10
    return ([(sign, 0.0)] if sign else []) + [(NUM, value)]


def _words(text: str, names_lower: set[str]) -> list[tuple[str, float]]:
    out: list[tuple[str, float]] = []
    for tok in _TOKEN.findall(text):
        if tok.startswith("["):
            inner = tok[1:-1].strip().lower()
            out.append((f"name:{inner}" if inner in names_lower else f"[{inner}]", 0.0))
        elif tok.startswith("{") or tok.startswith('"'):
            out.append((f"type:{tok[1:-1].strip().lower()}", 0.0))
        elif _NUMBER.fullmatch(tok):
            out.extend(_number(tok))
        else:
            out.append((tok.lower(), 0.0))
    return out


def tokenize(ct: CardText, names: set[str]) -> list[tuple[str, float, int]]:
    """(word, value, segment) for one card: name, types, effect, trigger, in that order."""
    names_lower = {n.lower() for n in names}
    out = [(f"name:{ct.name.lower()}", 0.0, SEG_NAME)]
    out += [(f"type:{t.lower()}", 0.0, SEG_TYPES) for t in ct.types]
    for text, seg, empty in ((ct.effect, SEG_EFFECT, NO_EFFECT), (ct.trigger, SEG_TRIGGER, NO_TRIGGER)):
        words = _words(text, names_lower) if text else []
        out += [(w, v, seg) for w, v in words] if words else [(empty, 0.0, seg)]
    return out


class Vocab:
    def __init__(self, words: list[str]):
        self._words = [PAD, UNK] + [w for w in words if w not in (PAD, UNK)]
        self._ids = {w: i for i, w in enumerate(self._words)}

    @classmethod
    def build(cls, texts: dict[str, CardText]) -> Vocab:
        names = {t.name for t in texts.values()}
        words = {w for t in texts.values() for w, _, _ in tokenize(t, names)}
        return cls(sorted(words))

    def id(self, word: str) -> int:
        return self._ids.get(word, 1)

    def __len__(self) -> int:
        return len(self._words)


@dataclass
class TextTable:
    words: torch.Tensor     # [N + 1, L] long, vocab ids (0 = padding)
    values: torch.Tensor    # [N + 1, L] float, a number word's value, else 0
    segments: torch.Tensor  # [N + 1, L] long, SEG_*
    vocab_size: int = 0     # word ids run 0..vocab_size-1 (the reader's embedding size)

    @staticmethod
    def build(db: CardDB, texts: dict[str, CardText], vocab: Vocab, max_len: int = 256) -> TextTable:
        names = {t.name for t in texts.values()}
        rows: list[list[tuple[str, float, int]]] = [[]]  # index 0: the unknown card
        for cid in db.ids:
            ct = texts.get(cid) or texts.get(cid.split("_")[0])
            rows.append(tokenize(ct, names) if ct else [])
        longest = max((len(r) for r in rows), default=0)
        length = max(1, min(longest, max_len))
        truncated = [db.ids[i - 1] for i, r in enumerate(rows) if len(r) > length]
        if truncated:
            log.warning("card text longer than %d words, cut short: %s", length, truncated)
        words = torch.zeros(len(rows), length, dtype=torch.long)
        values = torch.zeros(len(rows), length, dtype=torch.float32)
        segments = torch.zeros(len(rows), length, dtype=torch.long)
        for i, r in enumerate(rows):
            for j, (w, v, s) in enumerate(r[:length]):
                words[i, j], values[i, j], segments[i, j] = vocab.id(w), v, s
        return TextTable(words, values, segments, len(vocab))


def load_text_table(db: CardDB, path: Path = REPO / "data" / "card_text.jsonl") -> TextTable:
    texts = load_card_text(path)
    return TextTable.build(db, texts, Vocab.build(texts))
