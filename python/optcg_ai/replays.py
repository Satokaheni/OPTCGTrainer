"""The store of ranked replays downloaded from an online replay site.

scripts/replays/collect_replays.js downloads them from Zach's logged-in Chrome as one JSON line per game, with the
player names already replaced by P1/P2. merge() adds a download to data/replays/ranked: new games go to
<day>.jsonl, and index.jsonl gets one line per game (sha of the log, leaders by seat, winner, how it ended). A game
already in the store (same log) is skipped, and a log that still carries a name like "Somebody#4821" is never
stored. The logs are omniscient (both hands, deck order): whatever trains on them must show each seat only its view.

    uv run python -m optcg_ai.replays merge DOWNLOAD.jsonl [--store DIR] [--day YYYY-MM-DD]"""
import argparse
import datetime
import hashlib
import json
import re
from dataclasses import dataclass
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
STORE = REPO / "data" / "replays" / "ranked"
NAME = re.compile(r"[^\s\[\]|]+#\d{3,6}")


@dataclass
class MergeResult:
    added: int = 0
    duplicates: int = 0
    rejected: int = 0


def describe(log: str) -> dict:
    """Leaders by seat, and the winner's seat and how the game ended (the END line names the winner's seat)."""
    leaders, end = {}, None
    for line in log.splitlines():
        f = line.split("|")
        if line.startswith("RZ1|PLY|") and len(f) > 4 and f[3]:
            leaders[f[2]] = f[4]
        elif line.startswith("RZ1|END|") and len(f) > 4:
            end = f
    seat = end[3] if end else None
    return {"leaders": leaders, "winner_seat": seat, "winner": leaders.get(seat), "end": end[4] if end else None}


def merge(download: Path, store: Path = STORE, day: str | None = None) -> MergeResult:
    day = day or datetime.date.today().isoformat()
    store.mkdir(parents=True, exist_ok=True)
    index = store / "index.jsonl"
    known = {json.loads(l)["sha"] for l in index.read_text().splitlines()} if index.exists() else set()
    result, games, entries = MergeResult(), [], []
    for line in Path(download).read_text().splitlines():
        if not line.strip():
            continue
        rec = json.loads(line)
        log = rec["log"]
        if NAME.search(log):
            result.rejected += 1
            continue
        sha = hashlib.sha256(log.encode()).hexdigest()
        if sha in known:
            result.duplicates += 1
            continue
        known.add(sha)
        games.append(json.dumps({"id": rec.get("id"), "sha": sha, "log": log}))
        entries.append(json.dumps({"sha": sha, "id": rec.get("id"), "file": f"{day}.jsonl", **describe(log)}))
        result.added += 1
    if games:
        with open(store / f"{day}.jsonl", "a") as f:
            f.write("\n".join(games) + "\n")
        with open(index, "a") as f:
            f.write("\n".join(entries) + "\n")
    return result


def known_ids(store: Path = STORE, days: int = 7, today: str | None = None) -> list[str]:
    """The first 12 characters of the id of every game stored in the last `days` days. The site keeps several
    days of games, so the daily collector skips these instead of fetching them again."""
    index = store / "index.jsonl"
    if not index.exists():
        return []
    since = (datetime.date.fromisoformat(today) if today else datetime.date.today()) - datetime.timedelta(days=days)
    out = []
    for line in index.read_text().splitlines():
        e = json.loads(line)
        if e.get("id") and datetime.date.fromisoformat(e["file"].removesuffix(".jsonl")) >= since:
            out.append(e["id"][:12])
    return sorted(set(out))


def main() -> None:
    p = argparse.ArgumentParser(prog="optcg_ai.replays")
    sub = p.add_subparsers(dest="cmd", required=True)
    m = sub.add_parser("merge", help="add a downloaded replay file to the store")
    m.add_argument("download", type=Path)
    m.add_argument("--store", type=Path, default=STORE)
    m.add_argument("--day")
    k = sub.add_parser("known", help="print the last week's stored ids (12-character prefixes) as a JSON list")
    k.add_argument("--store", type=Path, default=STORE)
    k.add_argument("--days", type=int, default=7)
    a = p.parse_args()
    if a.cmd == "known":
        print(json.dumps(known_ids(a.store, a.days)))
        return
    r = merge(a.download, a.store, a.day)
    print(f"added {r.added}, already stored {r.duplicates}, rejected (a name left in the log) {r.rejected}")


if __name__ == "__main__":
    main()
