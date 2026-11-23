"""Check the log board reader against Zach's saved games: at every decision, the board rebuilt from the log lines
so far against the board the sim saved.

    cd python && uv run python ../scripts/check_logboard.py [--games DIR] [--examples 3]

Prints, per field, how many decisions match, and the first few differences of each kind."""
import argparse
import collections
import json
import re
from pathlib import Path

from optcg_ai.cards import _keywords
from optcg_ai.imitation import HumanGameRecord
from optcg_ai.logboard import LogBoard

REPO = Path(__file__).resolve().parents[1]
ZONES = ("characters", "stage", "hand", "life", "trash")
FIELD_KEYS = ("power", "cost", "rested", "don", "sick", "silenced")


def load_defs(path: Path = REPO / "data" / "cards_dump.jsonl") -> dict[str, dict]:
    defs = {}
    for line in path.read_text().splitlines():
        cid, _, payload = line.partition("\t")
        if payload:
            defs[cid] = json.loads(payload)["cardDefinition"]
    return defs


def compare(got: dict, want: dict, note) -> None:
    for key in ("turn", "turn_player"):
        note(key, got[key] == want[key], (got[key], want[key]))
    for seat, (g, w) in enumerate(zip(got["players"], want["players"])):
        for key in ("don_deck", "don_active", "don_rested"):
            note(key, g[key] == w[key], (seat, g[key], w[key]))
        note("leader id", (g["leader"] or {}).get("id") == (w["leader"] or {}).get("id"), seat)
        for zone in ZONES:
            gi, wi = [c["id"] for c in g[zone]], [c["id"] for c in w[zone]]
            note(f"{zone} cards", gi == wi, (seat, gi, wi))
        gd, wd = g["deck"], w["deck"]
        note("deck count", len(gd) == len(wd), (seat, len(gd), len(wd)))
        if len(gd) == len(wd):
            known = [(i, c["id"], wd[i]["id"]) for i, c in enumerate(gd) if c["id"]]
            bad = [k for k in known if k[1] != k[2]]
            note("deck known cards in place", not bad, (seat, bad[:3], f"{len(known)} known"))
        pairs = [("leader", g["leader"], w["leader"])] if g["leader"] and w["leader"] else []
        for zone in ("characters", "stage"):
            if len(g[zone]) == len(w[zone]):
                pairs += [(zone, a, b) for a, b in zip(g[zone], w[zone])]
        for zone, a, b in pairs:
            for key in FIELD_KEYS:
                note(f"field {key}", a[key] == b[key], (seat, zone, a["id"], a[key], b[key]))
        for zone in ("hand", "life"):
            if [c["id"] for c in g[zone]] == [c["id"] for c in w[zone]]:
                for a, b in zip(g[zone], w[zone]):
                    note(f"{zone} face_up", a["face_up"] == b["face_up"], (seat, a["id"], a["face_up"], b["face_up"]))
                    if zone == "hand" and b.get("counter") is not None:
                        note("hand counter", a["counter"] == b["counter"], (seat, a["id"], a["counter"], b["counter"]))


SNAPSHOT = re.compile(r"^\[(P[12]|You|Opponent|)\] (Hand|Board|Trash|Life): (.*)$")


def check_ranked(store: Path, defs: dict, n_examples: int) -> None:
    """Every ranked game: no reader problems, and each per-turn snapshot line ("[P1] Hand: [...]", Board, Trash,
    Life) matches the rebuilt zones at that point of the log."""
    ok, total, examples = collections.Counter(), collections.Counter(), collections.defaultdict(list)
    games = with_problems = unknown_ids = 0
    for day in sorted(store.glob("2*.jsonl")):
        for raw in day.read_text().splitlines():
            log = json.loads(raw)["log"].splitlines()
            games += 1
            lb = LogBoard(defs)
            leaders = {}
            for line in log:
                lb.feed(line)
                f = line.split("|")
                if line.startswith("RZ1|PLY|") and len(f) > 4 and f[4]:
                    leaders[int(f[2]) - 1] = f[4]
                if line.startswith("RZ1|COMBAT|"):  # an attacker without printed Rush is never sick (the sim
                    # keeps printed-Rush cards marked sick and checks Rush itself)
                    owner, attacker, target = int(f[3]), int(f[4]), int(f[5])
                    on_leader = target in lb.zones[3 - owner][8]  # [Rush: Character] cards may hit Characters
                    if on_leader and attacker in lb.zones[owner][2] and \
                            "Rush" not in _keywords(defs.get(lb.cards[attacker].id, {})):
                        sick = lb.cards[attacker].sick
                        total["attacker not sick"] += 1
                        ok["attacker not sick"] += not sick
                        if sick and len(examples["attacker not sick"]) < n_examples:
                            examples["attacker not sick"].append((day.name, games, f[2], lb.cards[attacker].id))
                m = SNAPSHOT.match(line)
                if not m or not m.group(1).startswith("P"):
                    continue
                seat, what = int(m.group(1)[1]) - 1, m.group(2)
                p = lb.state()["players"][seat]
                if what == "Hand":  # every snapshot: the leader carries its card id
                    lead = (p["leader"] or {}).get("id")
                    total["leader named"] += 1
                    ok["leader named"] += lead == leaders.get(seat)
                    if lead != leaders.get(seat) and len(examples["leader named"]) < n_examples:
                        examples["leader named"].append((day.name, games, seat + 1, lead, leaders.get(seat)))
                if what == "Life":
                    got, want = len(p["life"]), int(m.group(3))
                else:
                    zone = {"Hand": "hand", "Board": "characters", "Trash": "trash"}[what]
                    got = [c["id"] for c in p[zone]]
                    want = [x for x in m.group(3).strip("[]").split(",") if x]
                total[what] += 1
                ok[what] += got == want
                if got != want and len(examples[what]) < n_examples:
                    examples[what].append((day.name, games, seat + 1, got, want))
            with_problems += bool(lb.problems)
            if lb.problems and len(examples["problems"]) < n_examples:
                examples["problems"].append((day.name, games, lb.problems[:2]))
            unknown_ids += sum(1 for c in lb.cards.values() if c.id and c.id != "Don" and c.id not in defs)
    print(f"\nranked: {games} games, {with_problems} with reader problems, {unknown_ids} cards missing from card data")
    for what in total:
        print(f"{'snapshot ' + what:32} {ok[what]:8} {total[what]:8}" + ("" if ok[what] == total[what] else "   <--"))
    for what, ex in examples.items():
        print(f"\n{what}:")
        for e in ex:
            print("  ", e)


def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument("--games", type=Path, default=REPO / "runs" / "rocks_v3" / "human_games")
    p.add_argument("--ranked", type=Path, default=REPO / "data" / "replays" / "ranked")
    p.add_argument("--examples", type=int, default=3)
    a = p.parse_args()
    defs = load_defs()
    check_ranked(a.ranked, defs, a.examples)
    ok, total, examples = collections.Counter(), collections.Counter(), collections.defaultdict(list)
    problems, decisions = [], 0
    for path in sorted(a.games.glob("*.json")):
        rec = HumanGameRecord.from_json(json.loads(path.read_text()))
        lb = LogBoard(defs)
        for k, m in enumerate(rec.moves):
            for line in m["log"]:
                lb.feed(line)
            decisions += 1

            def note(field, good, detail, _k=k, _g=rec.game):
                total[field] += 1
                ok[field] += bool(good)
                if not good and len(examples[field]) < a.examples:
                    examples[field].append((_g, _k, m["state"]["phase"], detail))
            compare(lb.state(), m["state"], note)
        problems += [(rec.game, p) for p in lb.problems]
    print(f"{decisions} decisions in {len(list(a.games.glob('*.json')))} games; reader problems: {len(problems)}")
    for g, pr in problems[:a.examples * 3]:
        print(f"  game {g}: {pr}")
    print(f"{'field':32} {'match':>8} {'of':>8}")
    for field in sorted(total, key=lambda f: (ok[f] == total[f], f)):
        print(f"{field:32} {ok[field]:8} {total[field]:8}" + ("" if ok[field] == total[field] else "   <--"))
    for field, ex in examples.items():
        print(f"\n{field}:")
        for e in ex:
            print("  ", e)


if __name__ == "__main__":
    main()
