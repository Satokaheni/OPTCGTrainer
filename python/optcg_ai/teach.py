"""Teaching the net from a search's recorded scores: the target distribution for each decision.

A decision the search scored gets a soft target: the net's own odds, with each scored rival shifted by beta times
how much the search rated it better or worse (shrunk toward zero when the search was unsure of it). A forced win
gets a one-hot on the move played. Everything here is pure: beta is passed in, never read from a module constant."""
from __future__ import annotations

import gzip
import json
import argparse
import math
import os
import sys
import time
from collections import Counter
from collections.abc import Iterator, Sequence
from pathlib import Path

import torch
from torch import Tensor

from optcg_ai.cards import CardDB, Deck, load_deck
from optcg_ai.encode import collate, encode
from optcg_ai.engine_link import REPO
from optcg_ai.imitation import HumanGameRecord
from optcg_ai.infofilter import build_view
from optcg_ai.moves import cuts_for, offered
from optcg_ai.ranked_examples import _same, _scrambled, load_examples, save_examples
from optcg_ai.reveals import RevealTracker


PROTECTED = tuple((REPO / "runs" / d).resolve() for d in ("rocks_v3", "hunter_v2", "lookahead"))


def decision_kind(la: dict) -> str:
    """Which kind of decision a look-ahead record is, checked in this order."""
    if la["fallback"]:
        return "fallback"
    if la["forced"]:
        return "one_move"
    if la["lethal"]["forced"] is not None:
        return "forced_win"
    if la["candidates"]:
        return "scored"
    return "none"


def shrunk(d: float, s: float) -> float:
    """Shrink a score difference d toward zero by its spread s: d*d^2/(d^2+s^2)."""
    if d == 0:
        return 0.0
    if math.isinf(s):
        return 0.0
    if s == 0:
        return d
    return d * d * d / (d * d + s * s)


def scores_target(logits0: Tensor, cand_idx: Tensor, cand_d: Tensor, cand_s: Tensor, dropped: Tensor,
                  kind: str, pick: int, beta: float) -> Tensor:
    """The target distribution over the n offered moves for one decision."""
    n = logits0.shape[0]
    if kind == "forced_win":
        target = torch.zeros(n, dtype=logits0.dtype)
        target[pick] = 1.0
        return target
    logits = logits0.clone()
    for i, d, s in zip(cand_idx.tolist(), cand_d.tolist(), cand_s.tolist()):
        logits[i] = logits[i] + beta * shrunk(d, s)
    if len(dropped):
        logits[dropped] = -math.inf
    return torch.softmax(logits, 0)


def pick_target(kind: str, pick: int) -> int:
    """The index a decision's label points at (one place for both A and B to read it)."""
    return pick


# ---- examples from one recorded game

class NetPickMismatch(Exception):
    """The net, run again on a decision the way the search saw it, does not pick what the record says it picked."""


class EncodingMismatch(Exception):
    """The rebuilt board's value or log-probability of the played move differs from what the live net recorded."""


def _load_record(path: Path) -> HumanGameRecord:
    return HumanGameRecord.from_json(json.load(gzip.open(path, "rt")))


def _walk(rec: HumanGameRecord, decks: dict[str, Deck]):
    """Yield (move, la, keep, tracker, seat_decks, rocks_seat) for each of the AI seat's moves in step order. The
    tracker is fed every move's log, the other seat's too, before anything is skipped."""
    rocks_seat = 1 - rec.human_seat
    tracker = RevealTracker()
    seat_decks = {seat: decks[name] for seat, name in rec.decks.items()}
    cuts = cuts_for(seat_decks.values())
    for m in sorted(rec.moves, key=lambda mv: mv["step"]):
        tracker.feed(m["log"])
        tracker.sync(m["state"])  # live play's build_view syncs at every decision of both seats
        la = m.get("lookahead")
        if m["by"] != "ai" or not la:
            continue
        yield m, la, offered(m["state"], m["actions"], cuts), tracker, seat_decks, rocks_seat


def record_examples(path: Path, run: str, db: CardDB, decks: dict[str, Deck], net) -> tuple[list[dict], Counter]:
    """One example per forced-win or scored decision of the AI seat in one recorded game, with the net's own
    logits and value on it. Raises NetPickMismatch when the net disagrees with the record's `net_pick`."""
    path = Path(path)
    deal = int(path.name.split(".")[0])
    rec = _load_record(path)
    counts: Counter = Counter()
    out = []
    for m, la, keep, tracker, seat_decks, rocks_seat in _walk(rec, decks):
        kind = decision_kind(la)
        counts[kind] += 1
        if kind not in ("forced_win", "scored"):
            continue
        pos = {full: i for i, full in enumerate(keep)}
        pick_full = la["lethal"]["forced"] if kind == "forced_win" else la["pick"]
        needed = [pick_full, la["net_pick"]] + [c["index"] for c in la["candidates"]] + list(la["lethal"]["dropped"])
        if any(i not in pos for i in needed):
            counts["skipped_unoffered"] += 1
            continue
        dropped = [pos[i] for i in la["lethal"]["dropped"]]
        if kind == "scored" and len(set(dropped)) >= len(keep):
            counts["all_dropped"] += 1
            continue
        actions = [m["actions"][i] for i in keep]
        enc = encode(build_view(m["state"], rocks_seat, tracker, seat_decks), actions, db)
        with torch.no_grad():
            logits, value = net(collate([enc]))
        logits0 = logits[0][:len(keep)].clone()
        net_pick = pos[la["net_pick"]]
        gap = float(logits0.max() - logits0[net_pick])
        if gap > 1e-4:
            raise NetPickMismatch(f"{run} deal {deal} step {m['step']}: the net's pick is {gap:.6f} below its top logit")
        if int(logits0.argmax()) != net_pick:
            counts["ties"] += 1
        where = f"{run} deal {deal} step {m['step']}"
        value0 = float(value[0])
        if abs(value0 - m["value"]) > 1e-5:
            raise EncodingMismatch(f"{where}: rebuilt value {value0:.6f}, recorded {m['value']:.6f}")
        logp0 = float(torch.log_softmax(logits0, 0)[pos[m["chosen"]]])
        if abs(logp0 - m["logp"]) > 1e-4:
            raise EncodingMismatch(f"{where}: rebuilt logp {logp0:.6f}, recorded {m['logp']:.6f}")
        cands = la["candidates"]
        out.append({
            "enc": enc, "logits0": logits0, "value0": value0,
            "pick": pos[pick_full], "net_pick": net_pick,
            "cand_idx": torch.tensor([pos[c["index"]] for c in cands], dtype=torch.long),
            "cand_d": torch.tensor([c["diff"] for c in cands], dtype=torch.float32),
            "cand_s": torch.tensor([math.inf if c["se"] is None else c["se"] for c in cands], dtype=torch.float32),
            "dropped": torch.tensor(dropped, dtype=torch.long),
            "kind": kind, "run": run, "deal": deal, "heldout": deal >= 900,
        })
    for key in ("one_move", "forced_win", "scored", "fallback", "none", "skipped_unoffered", "ties", "all_dropped"):
        counts.setdefault(key, 0)
    return out, counts


def audit_record(path: Path, db: CardDB, decks: dict[str, Deck]) -> dict[str, int]:
    """Encode each example's board a second time with everything the AI may not know scrambled; any difference
    means a hidden card reached the encoding."""
    rec = _load_record(Path(path))
    n = changed = 0
    for m, la, keep, tracker, seat_decks, rocks_seat in _walk(rec, decks):
        if decision_kind(la) not in ("forced_win", "scored"):
            continue
        actions = [m["actions"][i] for i in keep]
        a = encode(build_view(m["state"], rocks_seat, tracker, seat_decks), actions, db)
        scrambled = _scrambled(m["state"], rocks_seat, tracker)
        b = encode(build_view(scrambled, rocks_seat, tracker, seat_decks), actions, db)
        n += 1
        changed += not _same(a, b)
    return {"examples": n, "changed": changed}


# ---- the example store: shards of examples on disk

RUNS = ("flat_hunter_main", "flat_buggy_main", "flat_hunter_sampled", "flat_hunter_k8", "flat_hunter_clock",
        "tree_hunter_main")
COUNT_KEYS = ("one_move", "forced_win", "scored", "fallback", "none", "skipped_unoffered", "ties", "all_dropped",
              "train_examples", "heldout_examples")


def _games_of(run_dir: Path) -> list[int]:
    """The deal numbers of a run's recorded games: the `<deal>.json.gz` files, nothing else."""
    return sorted(int(p.name.split(".")[0]) for p in Path(run_dir).glob("*.json.gz") if p.name.split(".")[0].isdigit())


def _zero() -> dict[str, int]:
    return {k: 0 for k in COUNT_KEYS}


def check_store_out(out: Path) -> None:
    """Refuse an output folder inside the read-only runs."""
    resolved = Path(out).absolute().resolve()
    for p in PROTECTED:
        if resolved == p or p in resolved.parents:
            raise ValueError(f"{out} is inside {p}, which is read-only")


def build_store(runs_dir: Path, runs: Sequence[str], out: Path, db: CardDB, decks: dict[str, Deck], net,
                shard_games: int = 100) -> dict:
    """Examples for every recorded game of each run, one shard per `shard_games` deal slots at
    out/<run>/<first deal slot:04d>.pt. A shard already on disk is skipped, so an interrupted build resumes; its
    counts are kept in a `.counts.json` beside it. Writes out/counts.json and returns the same dict."""
    runs_dir, out = Path(runs_dir), Path(out)
    check_store_out(out)
    result: dict[str, dict[str, int]] = {}
    for run in runs:
        total = _zero()
        groups: dict[int, list[int]] = {}
        for deal in _games_of(runs_dir / run):
            groups.setdefault(deal // shard_games, []).append(deal)
        for group, deals in sorted(groups.items()):
            name = f"{group * shard_games:04d}"
            shard, side = out / run / f"{name}.pt", out / run / f"{name}.counts.json"
            if shard.exists():
                shard_counts = json.loads(side.read_text())
            else:
                t0 = time.time()
                examples: list[dict] = []
                shard_counts = Counter()
                for deal in deals:
                    ex, c = record_examples(runs_dir / run / f"{deal}.json.gz", run, db, decks, net)
                    examples += ex
                    shard_counts.update(c)
                shard_counts = {k: int(shard_counts.get(k, 0)) for k in COUNT_KEYS}
                shard_counts["heldout_examples"] = sum(e["heldout"] for e in examples)
                shard_counts["train_examples"] = len(examples) - shard_counts["heldout_examples"]
                (out / run).mkdir(parents=True, exist_ok=True)
                side.write_text(json.dumps(shard_counts))  # before the shard: the shard's existence is the done mark
                save_examples(examples, shard)
                print(f"{run} {name}: {len(examples)} examples, {time.time() - t0:.1f}s", flush=True)
            for k in COUNT_KEYS:
                total[k] += shard_counts[k]
        result[run] = total
    result["all"] = {k: sum(result[r][k] for r in runs) for k in COUNT_KEYS}
    out.mkdir(parents=True, exist_ok=True)
    tmp = out / "counts.json.tmp"
    tmp.write_text(json.dumps(result, indent=1))
    os.replace(tmp, out / "counts.json")
    return result


def iter_store(out: Path, db: CardDB, heldout: bool) -> Iterator[list[dict]]:
    """Each shard's examples whose held-out flag equals `heldout`, shard by shard."""
    for shard in sorted(Path(out).glob("*/*.pt")):
        yield [e for e in load_examples(shard, db) if e["heldout"] == heldout]


def audit_store(runs_dir: Path, runs: Sequence[str], db: CardDB, decks: dict[str, Deck]) -> dict[str, int]:
    """`audit_record` summed over every game of every run."""
    total = {"examples": 0, "changed": 0}
    for run in runs:
        for deal in _games_of(Path(runs_dir) / run):
            got = audit_record(Path(runs_dir) / run / f"{deal}.json.gz", db, decks)
            total["examples"] += got["examples"]
            total["changed"] += got["changed"]
    return total


def _main(argv: Sequence[str] | None = None) -> int:
    ap = argparse.ArgumentParser(prog="optcg_ai.teach")
    sub = ap.add_subparsers(dest="cmd", required=True)
    for name in ("build", "audit"):
        p = sub.add_parser(name)
        p.add_argument("--runs-dir", type=Path, default=REPO / "runs" / "lookahead" / "engine")
        p.add_argument("--runs", nargs="+", default=list(RUNS))
        p.add_argument("--db", type=Path, default=REPO / "data" / "cards_dump.jsonl")
        if name == "build":
            p.add_argument("--out", type=Path, required=True)
            p.add_argument("--net", type=Path, default=REPO / "runs/rocks_v3/checkpoints/rocks@600.pt")
            p.add_argument("--shard-games", type=int, default=100)
    args = ap.parse_args(argv)
    if args.cmd == "build":
        check_store_out(args.out)  # before any net loads
    db = CardDB.from_dump(args.db)
    decks = {n: load_deck(REPO / "decks" / f"{n}.txt") for n in ("rocks", "buggy_user")}
    if args.cmd == "build":
        from optcg_ai.model import load
        net = load(args.net, db.size).eval()
        counts = build_store(args.runs_dir, args.runs, args.out, db, decks, net, args.shard_games)
        print(json.dumps(counts["all"]))
        return 0
    got = audit_store(args.runs_dir, args.runs, db, decks)
    print(json.dumps(got))
    return 1 if got["changed"] > 0 else 0


if __name__ == "__main__":
    sys.exit(_main())
