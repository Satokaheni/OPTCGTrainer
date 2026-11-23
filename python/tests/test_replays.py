"""Merging downloaded ranked replays (scripts/replays/collect_replays.js) into the store under data/replays/ranked."""
import hashlib
import json

from optcg_ai.replays import known_ids, merge


def _log(winner_seat="2", end="concede", extra=""):
    return "\n".join([
        "Setting up a Relay Room...",
        "P1 Has Connected",
        "RZ1|HDR|1.45a|2|RZ1|STATE1|SEM1|SEAL1|IID1",
        "RZ1|PLY|1|P1|OP17-039|",
        "RZ1|PLY|2|||",
        "RZ1|PLY|2|P2|OP09-042|",
        "[P1] Leader is Rocks D. Xebec",
        extra,
        f"RZ1|END|700|{winner_seat}|{end}|abc",
    ])


def _record(log, **kw):
    return {"id": kw.pop("id", "a" * 64), "seats": "P1P2", "sha": hashlib.sha256(log.encode()).hexdigest(), "log": log, **kw}


def _write(path, records):
    path.write_text("".join(json.dumps(r) + "\n" for r in records))
    return path


def _index(store):
    return [json.loads(l) for l in (store / "index.jsonl").read_text().splitlines()]


def test_a_new_game_is_stored_once_even_when_downloaded_twice(tmp_path):
    log = _log()
    new = _write(tmp_path / "dl.jsonl", [_record(log, id="a" * 64), _record(log, id="b" * 64)])
    result = merge(new, tmp_path / "store", day="2026-11-15")
    assert (result.added, result.duplicates, result.rejected) == (1, 1, 0)
    assert len((tmp_path / "store" / "2026-11-15.jsonl").read_text().splitlines()) == 1
    assert len(_index(tmp_path / "store")) == 1


def test_a_game_already_in_the_store_is_skipped(tmp_path):
    new = _write(tmp_path / "dl.jsonl", [_record(_log())])
    merge(new, tmp_path / "store", day="2026-11-15")
    result = merge(new, tmp_path / "store", day="2026-11-16")
    assert (result.added, result.duplicates) == (0, 1)
    assert not (tmp_path / "store" / "2026-11-16.jsonl").exists()


def test_a_log_that_still_names_a_player_is_never_stored(tmp_path):
    new = _write(tmp_path / "dl.jsonl", [_record(_log(extra="Somebody#4821 Has Connected"))])
    result = merge(new, tmp_path / "store", day="2026-11-15")
    assert (result.added, result.rejected) == (0, 1)
    assert not (tmp_path / "store" / "index.jsonl").exists() or _index(tmp_path / "store") == []


def test_the_index_lists_leaders_winner_and_how_the_game_ended(tmp_path):
    new = _write(tmp_path / "dl.jsonl", [_record(_log(winner_seat="2", end="concede"))])
    merge(new, tmp_path / "store", day="2026-11-15")
    [entry] = _index(tmp_path / "store")
    assert entry["leaders"] == {"1": "OP17-039", "2": "OP09-042"}
    assert entry["winner_seat"] == "2" and entry["winner"] == "OP09-042"
    assert entry["end"] == "concede" and entry["file"] == "2026-11-15.jsonl"


def test_the_stored_sha_is_the_log_s_own_not_the_downloaded_one(tmp_path):
    log = _log()
    bad = dict(_record(log), sha="0" * 64)
    new = _write(tmp_path / "dl.jsonl", [bad, _record(log, id="c" * 64)])
    result = merge(new, tmp_path / "store", day="2026-11-15")
    assert (result.added, result.duplicates) == (1, 1)
    assert _index(tmp_path / "store")[0]["sha"] == hashlib.sha256(log.encode()).hexdigest()


def test_a_game_with_no_end_line_is_stored_but_marked_incomplete(tmp_path):
    log = _log().rsplit("\n", 1)[0]
    new = _write(tmp_path / "dl.jsonl", [_record(log)])
    merge(new, tmp_path / "store", day="2026-11-15")
    [entry] = _index(tmp_path / "store")
    assert entry["winner_seat"] is None and entry["end"] is None


def test_known_ids_lists_the_last_week_s_games_so_the_collector_skips_them(tmp_path):
    store = tmp_path / "store"
    merge(_write(tmp_path / "old.jsonl", [_record(_log(extra="a"), id="a" * 64)]), store, day="2026-11-01")
    merge(_write(tmp_path / "new.jsonl", [_record(_log(extra="b"), id="b" * 64)]), store, day="2026-11-14")
    assert known_ids(store, days=7, today="2026-11-15") == ["b" * 12]


def test_known_ids_is_empty_for_a_new_store(tmp_path):
    assert known_ids(tmp_path / "store", days=7, today="2026-11-15") == []
