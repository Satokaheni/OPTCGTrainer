"""Fetch every card's official English text from the One Piece Card Game card list, once, into data/card_text.jsonl.

The list is read set by set (the page's series menu), about one request a second. Parallel-art printings
(EB05-021_p1) carry the same text as their base card and fold into it. Nothing is sent anywhere: these are plain
GETs of public pages.

    scripts/fetch_card_text.sh
"""
from __future__ import annotations

import json
import os
import time
import urllib.request
from html.parser import HTMLParser
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
BASE = "https://en.onepiece-cardgame.com/cardlist/"
USER_AGENT = "optcg-ai-cardtext/1.0"
_FIELDS = {"infoCol", "cardName", "attribute", "feature", "text", "trigger"}


def _fetch_once(url: str) -> str:
    req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(req, timeout=30) as resp:
        return resp.read().decode("utf-8")


def _get(url: str, attempts: int = 3, wait: float = 5.0) -> str:
    """One page, retried a couple of times (a moment's network trouble shouldn't end a 63-page fetch)."""
    for i in range(attempts):
        try:
            return _fetch_once(url)
        except OSError:
            if i == attempts - 1:
                raise
            time.sleep(wait * (i + 1))
    raise AssertionError("unreachable")


class _CardListParser(HTMLParser):
    """Collects each <dl class="modalCol" id=...> card's fields and the series menu's values."""

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.cards: list[dict[str, str]] = []
        self.series: list[str] = []
        self._card: dict[str, str] | None = None
        self._stack: list[str | None] = []  # the tracked field each open element belongs to (None = none)
        self._in_h3 = 0
        self._in_series = False

    def _field(self) -> str | None:
        return next((f for f in reversed(self._stack) if f), None)

    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if tag == "select" and a.get("id") == "series":
            self._in_series = True
        elif tag == "option" and self._in_series and a.get("value"):
            self.series.append(a["value"])
        if tag == "dl" and "modalCol" in (a.get("class") or "").split():
            self._card = {"id": a.get("id", "")}
            self._stack = []
        if self._card is None:
            return
        if tag == "br":
            self._data(" ")
            return
        if tag in ("img", "input", "meta", "link"):
            return
        if tag == "h3":
            self._in_h3 += 1
        classes = set((a.get("class") or "").split())
        self._stack.append(next(iter(classes & _FIELDS), None))

    def handle_endtag(self, tag):
        if tag == "select":
            self._in_series = False
        if self._card is None:
            return
        if tag == "dl":
            self.cards.append(self._card)
            self._card, self._stack = None, []
            return
        if tag in ("br", "img", "input", "meta", "link"):
            return
        if tag == "h3":
            self._in_h3 = max(0, self._in_h3 - 1)
        if self._stack:
            self._stack.pop()

    def handle_data(self, data):
        if self._card is not None and not self._in_h3:
            self._data(data)

    def _data(self, data: str) -> None:
        field = self._field()
        if field:
            self._card[field] = self._card.get(field, "") + data


def _clean(s: str) -> str:
    s = " ".join(s.split())
    return "" if s in ("", "-") else s


def _split(s: str) -> list[str]:
    return [p.strip() for p in _clean(s).split("/") if p.strip()]


def parse_cardlist(html: str) -> list[dict]:
    """Every card on one card-list page: id, name, category, types, attribute, effect, trigger."""
    p = _CardListParser()
    p.feed(html)
    out = []
    for raw in p.cards:
        info = [x.strip() for x in raw.get("infoCol", "").split("|")]
        out.append({
            "id": raw["id"],
            "name": _clean(raw.get("cardName", "")),
            "category": info[-1] if len(info) >= 3 else "",
            "types": _split(raw.get("feature", "")),
            "attribute": _split(raw.get("attribute", "")),
            "effect": _clean(raw.get("text", "")),
            "trigger": _clean(raw.get("trigger", "")),
        })
    return out


def parse_series(html: str) -> list[str]:
    p = _CardListParser()
    p.feed(html)
    return p.series


def fetch_all(out: Path, card_ids: set[str], delay: float = 1.0) -> dict[str, int]:
    """Read every set's list, fold reprints into their base card, and write `out` (one JSON line per card, sorted by
    id) only once everything has been read. Prints the ids in `card_ids` the site doesn't have."""
    series = parse_series(_get(BASE))
    cards: dict[str, dict] = {}
    for value in series:
        time.sleep(delay)
        for c in parse_cardlist(_get(f"{BASE}?series={value}")):
            base = c["id"].split("_")[0]
            cards.setdefault(base, {**c, "id": base})
    missing = sorted(set(card_ids) - set(cards))
    if missing:
        print(f"{len(missing)} cards in the sim's database have no official text: {', '.join(missing)}")
    out = Path(out)
    tmp = out.with_suffix(".tmp")
    tmp.write_text("".join(json.dumps(cards[k], ensure_ascii=False) + "\n" for k in sorted(cards)))
    os.replace(tmp, out)
    return {"cards": len(cards), "missing": len(missing)}


def sim_card_ids(dump: Path = REPO / "data" / "cards_dump.jsonl") -> set[str]:
    ids = set()
    for line in Path(dump).read_text().splitlines():
        cid, _, payload = line.partition("\t")
        if payload:
            ids.add(cid)
    return ids


def main() -> int:
    counts = fetch_all(REPO / "data" / "card_text.jsonl", sim_card_ids())
    print(f"saved {counts['cards']} cards to data/card_text.jsonl; {counts['missing']} sim cards without text")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
