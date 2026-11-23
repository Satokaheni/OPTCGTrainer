"""Ranked replays as training examples for the Rocks and Buggy seats.

Each decision `find_decisions` reads out of a replay's log becomes one example:
- the board as the deciding seat saw it: `build_view`, with the reveal tracker fed the log up to that point and never
  trusting the visibility flags (the recording client shows its own hand face up), encoded as the AI sees its own games;
- the moves the AI would be offered there (`moves.offered`) and the move the ranked player took among them (`label`;
  None when it can't be read or isn't offered: the board and result still count);
- who won: +1 for the deciding seat's win, -1 for its loss.
See docs/superpowers/plans/2026-11-16-ranked-examples.md.

    uv run python -m optcg_ai.ranked_examples build [--store DIR] [--out DIR]
    uv run python -m optcg_ai.ranked_examples audit [--store DIR] [--out DIR]"""
from __future__ import annotations

import argparse
import copy
import hashlib
import json
import os
from collections import Counter
from dataclasses import fields
from pathlib import Path

import numpy as np
import torch

from optcg_ai.cards import F_CARD, CardDB, Deck
from optcg_ai.encode import Encoded, encode
from optcg_ai.infofilter import build_view
from optcg_ai.logboard import DECK, LEADER, LIFE, LogBoard, _b64
from optcg_ai.logdecisions import find_decisions
from optcg_ai.moves import cuts_for, offered
from optcg_ai.reveals import RevealTracker

ROCKS, BUGGY = "OP17-039", "OP09-042"
LEADERS = (ROCKS, BUGGY)
REPO = Path(__file__).resolve().parents[2]
STORE = REPO / "data" / "replays" / "ranked"
OUT = REPO / "data" / "replays" / "examples"
UNRELEASED = ("OP18-",)  # Zach, 2026-11-16: "any games with OP18 we can ignore as that isn't out yet"
# The lines that legitimately turn a life card face up; any other life card flagged face up is kept hidden (the sim can
# log a face-down life card as face up: SendDeployCardToLife_Internal, a non-forced RevealTopLife)
FACE_UP_KEYS = {"Log.FlipLifeUp", "Log.FlipLife", "Log.FlipBotLifeUp"}
SCRAMBLED = "SCRAMBLED"


def load_defs(path: Path = REPO / "data" / "cards_dump.jsonl") -> dict[str, dict]:
    defs = {}
    for line in Path(path).read_text().splitlines():
        cid, _, payload = line.partition("\t")
        if payload:
            defs[cid] = json.loads(payload)["cardDefinition"]
    return defs


def unreleased(lines: list[str]) -> bool:
    """The game has a card from a set that isn't out yet."""
    for line in lines:
        if line.startswith("RZ1|"):
            f = line.split("|")
            if (f[1].isdigit() and len(f) > 3 and f[3].startswith(UNRELEASED)) or \
                    (f[1] == "PLY" and len(f) > 4 and f[4].startswith(UNRELEASED)):
                return True
    return False


def winner(lines: list[str]) -> int | None:
    """The winning seat (0 or 1) from the END line, None without one."""
    for line in reversed(lines):
        if line.startswith("RZ1|END|"):
            f = line.split("|")
            return int(f[3]) - 1 if len(f) > 3 and f[3] in ("1", "2") else None
    return None


def game_decks(lines: list[str], defs: dict[str, dict]) -> dict[int, Deck]:
    """Each seat's decklist: every non-DON card the log names for it, leader aside. The setup shuffle names all 50."""
    lb = LogBoard(defs)
    for line in lines:
        lb.feed(line)
    out = {}
    for owner in (1, 2):
        lead = [i for i in lb.zones[owner][LEADER] if i is not None]
        cards = Counter(c.id for i, c in lb.cards.items() if c.owner == owner and c.id and c.id != "Don" and i not in lead)
        out[owner - 1] = Deck(leader=lb.cards[lead[0]].id if lead else "", cards=cards)
    return out


def decks_complete(lines: list[str], defs: dict[str, dict]) -> bool:
    """Every card of both decks is named somewhere in the log. A copy that is never named stayed in its deck all game
    (the setup shuffle names only the cards it moves), so a decklist without it would tell the AI it never comes up."""
    lb = LogBoard(defs)
    for line in lines:
        lb.feed(line)
    return all(None not in lb.zones[owner][DECK] for owner in (1, 2)) and all(c.id for c in lb.cards.values())


class _FaceUpLife:
    """Life cards a flip line (FACE_UP_KEYS) turned face up, by instance."""

    def __init__(self):
        self.up: set[int] = set()
        self.last_key = ""

    def feed(self, lines: list[str]) -> None:
        for line in lines:
            if not line.startswith("RZ1|"):
                continue
            f = line.split("|")
            if f[1] == "SEM" and len(f) > 4:
                self.last_key = _b64(f[4])
            elif f[1].isdigit() and len(f) >= 14:
                owner, oz, dz, inst = int(f[2]), int(f[4]), int(f[6]), int(f[13])
                other_sees = (f[9] if owner == 1 else f[8]) == "1"
                if dz == LIFE and other_sees and self.last_key in FACE_UP_KEYS:
                    self.up.add(inst)
                elif dz == LIFE and not other_sees or oz == LIFE and dz != LIFE:
                    self.up.discard(inst)

    def hide(self, state: dict) -> int:
        """Turn face down every life card flagged face up that no flip line explains; returns how many."""
        n = 0
        for p in state["players"]:
            for c in p["life"]:
                if c["face_up"] and abs(c["uid"]) not in self.up:
                    c["face_up"] = False
                    n += 1
        return n


def _views(game: dict, defs: dict[str, dict], leaders=LEADERS):
    """(decks, winner, [(decision, tracker after its lines)...]) for the given leaders' seats, or None for a game
    that gives none (an unreleased card, no result, no such seat). Views are built lazily by the callers because
    build_view syncs the tracker."""
    lines = game["log"].splitlines()
    won = winner(lines)
    if unreleased(lines) or won is None or not decks_complete(lines, defs):
        return None
    decks = game_decks(lines, defs)
    seats = {s for s, d in decks.items() if d.leader in leaders}
    if not seats:
        return None

    def walk():
        tracker, up, fed = RevealTracker(), _FaceUpLife(), 0
        for d in find_decisions(lines, defs):
            if d.pos > fed:
                tracker.feed(lines[fed:d.pos])
                up.feed(lines[fed:d.pos])
                fed = d.pos
            if d.seat in seats:
                up.hide(d.state)
                yield d, tracker
    return decks, won, walk()


def game_views(game: dict, defs: dict[str, dict], leaders=LEADERS):
    """(decision, SeatView) for each decision of the given leaders' seats."""
    got = _views(game, defs, leaders)
    if got is None:
        return
    decks, _, walk = got
    for d, tracker in walk:
        yield d, build_view(d.state, d.seat, tracker, decks)


def _example(d, view, decks, won, cuts, db: CardDB, gid: str) -> dict:
    actions, label = [], None
    if d.actions is not None:
        keep = offered(d.state, d.actions, cuts)
        actions = [d.actions[k] for k in keep]
        label = keep.index(d.chosen) if d.chosen in keep else None
    return {"enc": encode(view, actions, db), "label": label, "result": 1.0 if d.seat == won else -1.0,
            "leader": decks[d.seat].leader, "opp_leader": decks[1 - d.seat].leader, "kind": d.kind, "game": gid,
            "turn": d.state["turn"], "seat": d.seat, "moves": len(actions)}


def _gid(game: dict) -> str:
    return (game.get("id") or game.get("sha") or "")[:12]


def game_examples(game: dict, defs: dict[str, dict], db: CardDB, leaders=LEADERS) -> list[dict]:
    got = _views(game, defs, leaders)
    if got is None:
        return []
    decks, won, walk = got
    cuts = cuts_for(decks.values())
    return [_example(d, build_view(d.state, d.seat, tracker, decks), decks, won, cuts, db, _gid(game))
            for d, tracker in walk]


def _scrambled(state: dict, seat: int, tracker: RevealTracker) -> dict:
    """The board with everything the seat may not know replaced: the other hand's cards it hasn't seen revealed,
    every deck card, every face-down life card."""
    st = copy.deepcopy(state)
    known, kept = tracker.known_in_hand(1 - seat), Counter()
    for c in st["players"][1 - seat]["hand"]:
        if kept[c["id"]] < known[c["id"]]:
            kept[c["id"]] += 1
        else:
            c["id"] = SCRAMBLED
    for p in st["players"]:
        for c in p["deck"]:
            c["id"] = SCRAMBLED
        for c in p["life"]:
            if not c["face_up"]:
                c["id"] = SCRAMBLED
    return st


def _same(a: Encoded, b: Encoded) -> bool:
    return all(torch.equal(getattr(a, f.name), getattr(b, f.name)) for f in fields(Encoded))


def audit_game(game: dict, defs: dict[str, dict], db: CardDB, leaders=LEADERS) -> dict:
    """Encode every example twice, the second time from a board with the hidden cards scrambled: any difference
    means a hidden card reached the AI."""
    got = _views(game, defs, leaders)
    if got is None:
        return {"examples": 0, "changed": 0}
    decks, won, walk = got
    cuts = cuts_for(decks.values())
    n = changed = 0
    for d, tracker in walk:
        a = _example(d, build_view(d.state, d.seat, tracker, decks), decks, won, cuts, db, "")
        scrambled = copy.copy(d)
        scrambled.state = _scrambled(d.state, d.seat, tracker)
        b = _example(scrambled, build_view(scrambled.state, d.seat, tracker, decks), decks, won, cuts, db, "")
        n += 1
        changed += not _same(a["enc"], b["enc"])
    return {"examples": n, "changed": changed}


# ---- storage

def save_examples(examples: list[dict], path: Path) -> None:
    """One file of examples; card features (`tok_static`) are left out and rebuilt from the card ids on load."""
    rows = []
    for e in examples:
        enc = {f.name: getattr(e["enc"], f.name) for f in fields(Encoded) if f.name != "tok_static"}
        rows.append({**e, "enc": enc})
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_suffix(".tmp")
    torch.save(rows, tmp)
    os.replace(tmp, path)


def load_examples(path: Path, db: CardDB) -> list[dict]:
    ids = db.ids
    zero = np.zeros(F_CARD, dtype=np.float32)
    out = []
    for row in torch.load(path, weights_only=True):
        enc = row["enc"]
        static = [db.features(ids[i - 1]) if i > 0 else zero for i in enc["tok_card"].tolist()]
        enc["tok_static"] = torch.from_numpy(np.stack(static)) if static else torch.zeros(0, F_CARD)
        out.append({**row, "enc": Encoded(**enc)})
    return out


def _games(store: Path):
    for day in sorted(Path(store).glob("2*.jsonl")):
        yield day, [json.loads(raw) for raw in day.read_text().splitlines()]


def build(store: Path, out_dir: Path, defs: dict[str, dict], db: CardDB) -> dict:
    """Examples for every stored game, one file per day; returns what was made and what was skipped."""
    made: Counter = Counter()
    skipped: Counter = Counter()
    files = {}
    for day, games in _games(store):
        examples = []
        for game in games:
            lines = game["log"].splitlines()
            if unreleased(lines):
                skipped["unreleased cards"] += 1
            elif winner(lines) is None:
                skipped["no result"] += 1
            elif not decks_complete(lines, defs):
                skipped["a deck card the log never names"] += 1
            elif not any(d.leader in LEADERS for d in game_decks(lines, defs).values()):
                skipped["no Rocks or Buggy seat"] += 1
            else:
                examples += game_examples(game, defs, db)
        for e in examples:
            made[f"{e['leader']} {e['kind']}"] += 1
            made[f"{e['leader']} {e['kind']} labelled"] += e["label"] is not None
        path = Path(out_dir) / f"{day.stem}.pt"
        save_examples(examples, path)
        files[path.name] = {"examples": len(examples), "MB": round(path.stat().st_size / 1e6, 1)}
    return {"made": dict(sorted(made.items())), "skipped": dict(skipped), "files": files}


def _sha(path: Path) -> str:
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def audit(store: Path, defs: dict[str, dict], db: CardDB, out_dir: Path = OUT) -> dict:
    """Audit every stored game; returns the totals and writes `<day>.audit.json` beside each day's built `.pt`."""
    total: Counter = Counter()
    for day, games in _games(store):
        per_day: Counter = Counter()
        for game in games:
            per_day.update(audit_game(game, defs, db))
        total.update(per_day)
        pt = Path(out_dir) / f"{day.stem}.pt"
        if pt.exists():
            path = pt.with_suffix(".audit.json")
            tmp = path.with_suffix(".tmp")
            tmp.write_text(json.dumps({"sha": _sha(pt), "examples": per_day["examples"],
                                       "changed": per_day["changed"]}))
            os.replace(tmp, path)
    return dict(total)


def audit_ok(pt: Path) -> bool:
    """The day's file was audited clean as it is now: its audit file matches its bytes and row count, with no change."""
    pt = Path(pt)
    try:
        got = json.loads(pt.with_suffix(".audit.json").read_text())
        return (got["changed"] == 0 and got["sha"] == _sha(pt)
                and got["examples"] == len(torch.load(pt, weights_only=True)))
    except (OSError, ValueError, KeyError, TypeError):
        return False


def main(argv: list[str] | None = None) -> None:
    p = argparse.ArgumentParser()
    sub = p.add_subparsers(dest="cmd", required=True)
    b = sub.add_parser("build")
    b.add_argument("--store", type=Path, default=STORE)
    b.add_argument("--out", type=Path, default=OUT)
    a = sub.add_parser("audit")
    a.add_argument("--store", type=Path, default=STORE)
    a.add_argument("--out", type=Path, default=OUT)
    args = p.parse_args(argv)
    defs = load_defs()
    db = CardDB(defs)
    report = build(args.store, args.out, defs, db) if args.cmd == "build" else audit(args.store, defs, db, args.out)
    print(json.dumps(report, indent=1))


if __name__ == "__main__":
    main()
