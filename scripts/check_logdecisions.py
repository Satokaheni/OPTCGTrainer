"""Check the log decision finder against Zach's saved games: every decision the bridge saved (of the kinds the finder
covers) against the decision found at the same point of the log, for the board, the moves and the move taken.

    cd python && uv run python ../scripts/check_logdecisions.py [--games DIR] [--examples 3]

The saved games give the sim's deck ids as uids; the finder gives the log's instance numbers. Cards are matched by
place (seat, zone, position) between the two boards, and moves are compared after mapping uids that way."""
import argparse
import collections
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check_logboard import compare, load_defs  # noqa: E402

from optcg_ai.imitation import HumanGameRecord  # noqa: E402
from optcg_ai.logdecisions import KINDS, find_decisions, saved_kind  # noqa: E402

REPO = Path(__file__).resolve().parents[1]
PLACES = ("characters", "stage", "hand", "life", "trash")


def uid_map(found: dict, saved: dict) -> dict[int, int]:
    """Found uid -> saved uid, by place on the board."""
    out = {}
    for g, w in zip(found["players"], saved["players"]):
        if g.get("leader") and w.get("leader"):
            out[g["leader"]["uid"]] = w["leader"]["uid"]
        for zone in PLACES:
            for a, b in zip(g[zone], w[zone]):
                out[a["uid"]] = b["uid"]
    return out


def mapped(action: dict, m: dict[int, int]) -> str:
    a = dict(action)
    for key in ("card", "target"):
        if key in a:
            a[key] = m.get(a[key], ("unmapped", a[key]))
    return json.dumps(a, sort_keys=True, default=str)


def rz_count(lines: list[str]) -> list[int]:
    """rz[i] = RZ1 lines in lines[:i]: two positions with the same count see the same board."""
    out, n = [0], 0
    for line in lines:
        n += line.startswith("RZ1|")
        out.append(n)
    return out


def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument("--games", type=Path, default=REPO / "runs" / "rocks_v3" / "human_games")
    p.add_argument("--examples", type=int, default=3)
    a = p.parse_args()
    defs = load_defs()
    tally = collections.defaultdict(collections.Counter)
    examples = collections.defaultdict(list)

    def note(kind, what, good, detail):
        tally[kind][what + (" ok" if good else " bad")] += 1
        if not good and len(examples[(kind, what)]) < a.examples:
            examples[(kind, what)].append(detail)

    for path in sorted(a.games.glob("*.json")):
        rec = HumanGameRecord.from_json(json.loads(path.read_text()))
        moves = sorted(rec.moves, key=lambda mv: mv["step"])
        lines, at = [], []
        for m in moves:
            lines += m["log"]
            at.append(len(lines))
        rz = rz_count(lines)
        found = collections.defaultdict(list)
        for d in find_decisions(lines, defs):
            found[(rz[d.pos], d.seat, d.kind)].append(d)
        used = set()
        for k, m in enumerate(moves):
            kind = saved_kind(m["state"])
            if kind is None:
                continue
            tally[kind]["saved"] += 1
            key = (rz[at[k]], m["state"]["actor"], kind)
            cands = [d for d in found.get(key, []) if id(d) not in used]
            if not cands:
                if not any(line.startswith(("RZ1|SEM", "RZ1|DEFENDER", "RZ1|COMBAT", "RZ1|END"))
                           for line in lines[at[k]:]):  # the record ends before the move's own line was saved
                    tally[kind]["record ends"] += 1
                else:
                    note(kind, "found", False, (rec.game, k, m["by"], m["actions"][m["chosen"]]))
                continue
            d = cands[0]
            used.add(id(d))
            tally[kind]["found"] += 1
            board = []
            compare(d.state, m["state"], lambda f, good, detail: board.append((f, good, detail)))
            umap = uid_map(d.state, m["state"])
            for f in ("phase", "counter_amount"):
                board.append((f, d.state[f] == m["state"][f], (d.state[f], m["state"][f])))
            for f in ("attacker", "defender"):
                got = umap.get(d.state[f], d.state[f]) if d.state[f] is not None else None
                board.append((f, got == m["state"][f], (got, m["state"][f])))
            bad = [(f, detail) for f, good, detail in board if not good]
            note(kind, "board", not bad, (rec.game, k, bad[:2]))
            if d.actions is None:
                note(kind, "moves", False, (rec.game, k, "not rebuilt"))
                continue
            got = sorted(mapped(x, umap) for x in d.actions)
            want = sorted(json.dumps(x, sort_keys=True) for x in m["actions"])
            note(kind, "moves", got == want, (rec.game, k, sorted(set(got) - set(want))[:3], sorted(set(want) - set(got))[:3]))
            taken = mapped(d.actions[d.chosen], umap) if d.chosen is not None else None
            note(kind, "taken", taken == json.dumps(m["actions"][m["chosen"]], sort_keys=True),
                 (rec.game, k, taken, m["actions"][m["chosen"]]))
        for ds in found.values():
            for d in ds:
                if id(d) not in used:
                    who = "his" if d.seat == rec.human_seat else "ai"
                    many = "one move" if d.actions is not None and len(d.actions) == 1 else "more moves"
                    tally[d.kind][f"extra {who} {many}"] += 1
                    note(d.kind, "extra", False, (rec.game, d.pos, who, d.actions and d.actions[d.chosen or 0],
                                                  len(d.actions or [])))

    print(f"{'kind':10} {'saved':>6} {'ends':>6} {'found':>6} {'board':>6} {'moves':>6} {'taken':>6} {'extra':>6}")
    for kind in KINDS:
        t = tally[kind]
        print(f"{kind:10} {t['saved']:6} {t['record ends']:6} {t['found']:6} {t['board ok']:6} {t['moves ok']:6} "
              f"{t['taken ok']:6} {t['extra bad']:6}")
    print("ends: saved near the record's end, before any action line the move caused was saved")
    for kind in KINDS:
        split = {k: v for k, v in tally[kind].items() if k.startswith("extra ") and k != "extra bad"}
        if split:
            print(f"  {kind} extras: {split}")
    for (kind, what), ex in examples.items():
        print(f"\n{kind} {what}:")
        for e in ex:
            print("  ", e)


if __name__ == "__main__":
    main()
