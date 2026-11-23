"""The official card list (en.onepiece-cardgame.com/cardlist) parsed into card text, from saved search pages."""
import json
from pathlib import Path

import pytest

from optcg_ai import cardtext_fetch
from optcg_ai.cardtext_fetch import fetch_all, parse_cardlist

PAGES = Path(__file__).resolve().parent / "fixtures" / "cardlist"


def FIX(card_id: str) -> str:
    return (PAGES / f"{card_id}.html").read_text()


def test_parse_reads_alvidas_effect_exactly():
    cards = {c["id"]: c for c in parse_cardlist(FIX("EB05-021"))}
    a = cards["EB05-021"]
    assert a["name"] == "Alvida" and a["types"] == ["Cross Guild"] and a["trigger"] == ""
    assert a["effect"].startswith("[On Play] Draw 2 cards and play up to 1 {Cross Guild} type Character card "
                                  "with a cost of 8 or less from your hand.")
    assert "[When Attacking] Negate the effect of up to 1 of your opponent's Characters" in a["effect"]
    assert a["category"] == "CHARACTER" and a["attribute"] == ["Strike"]


def test_parse_splits_types_and_keeps_triggers():
    cards = {c["id"]: c for c in parse_cardlist(FIX("ST25-003")) + parse_cardlist(FIX("OP09-057"))}
    assert cards["ST25-003"]["types"] == ["Cross Guild", "Former Baroque Works"]
    assert cards["OP09-057"]["trigger"] == "[Trigger] Activate this card's [Main] effect."


def test_reprints_fold_into_the_base_card(tmp_path, monkeypatch):
    # the EB05-021 page lists EB05-021 and EB05-021_p1 with the same text, and carries the series <select>
    monkeypatch.setattr(cardtext_fetch, "_get", lambda url: FIX("EB05-021"))
    fetch_all(tmp_path / "t.jsonl", {"EB05-021"}, delay=0)
    lines = [json.loads(line) for line in (tmp_path / "t.jsonl").read_text().splitlines()]
    assert [c["id"] for c in lines] == ["EB05-021"]


def test_a_failed_fetch_leaves_no_partial_file(tmp_path, monkeypatch):
    calls = iter(range(100))

    def flaky(url):
        if next(calls) == 3:
            raise OSError("network down")
        return FIX("EB05-021")

    monkeypatch.setattr(cardtext_fetch, "_get", flaky)
    with pytest.raises(OSError):
        fetch_all(tmp_path / "t.jsonl", {"EB05-021"}, delay=0)
    assert not (tmp_path / "t.jsonl").exists()


def test_a_page_read_is_retried_before_giving_up(monkeypatch):
    attempts = []

    def flaky(url):
        attempts.append(url)
        if len(attempts) < 3:
            raise OSError("connection reset")
        return "<html></html>"

    monkeypatch.setattr(cardtext_fetch, "_fetch_once", flaky)
    monkeypatch.setattr(cardtext_fetch.time, "sleep", lambda s: None)
    assert cardtext_fetch._get("https://example.invalid/x") == "<html></html>" and len(attempts) == 3
    attempts.clear()
    monkeypatch.setattr(cardtext_fetch, "_fetch_once", lambda url: attempts.append(url) or (_ for _ in ()).throw(OSError("down")))
    with pytest.raises(OSError):
        cardtext_fetch._get("https://example.invalid/x")
    assert len(attempts) == 3
