"""The training report: how a run's players compare with rocks_v1's, and whether Zach's misplays went down.

Read before he plays the next batch and before any overnight run:

    scripts/report.sh --run rocks_v2 [--old rocks_v1@127] [--games 200] [--sample 100]

It plays (headless, on the sim copies) the new Buggy against the old Rocks, the new Rocks against the old Buggy and
the old pair against each other (`games` each), records `sample` self-play games of the new pair and of the old
pair, and writes runs/<run>/reports/<date-time>.md.
"""
from __future__ import annotations

import argparse
import asyncio
import csv
import json
import math
import random
import re
import shutil
from collections import Counter
import time
from functools import lru_cache
from pathlib import Path

from optcg_ai.agents import NetAgent
from optcg_ai.cards import CardDB, load_deck
from optcg_ai.encode import Encoded, encode
from optcg_ai.imitation import HumanGameRecord, HumanGameStore
from optcg_ai.infofilter import build_view
from optcg_ai.moves import cuts_for, offered
from optcg_ai.misplays import alvida_checks, chance_on_his_alvida_picks, count_misplays
from optcg_ai.model import load as load_net, mean_top_prob
from optcg_ai.ranked_train import load_ranked, measure
from optcg_ai.play import _AlternatingEval, _ci, measure_winrate
from optcg_ai.reveals import RevealTracker
from optcg_ai.selfplay import AgentRegistry, SelfPlayPolicy
from optcg_ai.server import BridgeServer
from optcg_ai.textcheck import check_decks
from optcg_ai.train import REPO
from optcg_ai.workers import SIM_DATA_DIR, WorkerPool, install_decks

META, BUGGY = "rocks", "buggy_user"
EXPECTED_META = 0.453
LEVEL = {"buggy": 0.11, "rocks": 0.89}  # rocks_v1 at update 127, the level the first rocks_v2 run must reach
MISPLAYS = [  # (label, count, out of)
    ("DON on a card that already attacked", "don_after_attack", "attaches"),
    ("DON on a character played this turn", "don_on_new_character", "attaches"),
    ("Attack into higher power", "attack_into_higher_power", "attacks"),
    ("Countered but still took the hit (battles)", "counter_cant_save", "battles_countered"),
    ("Counter after the attack was already stopped", "counter_after_safe", "counters_played"),
    ('"During this battle" boost on a card not in the battle', "boost_outside_battle", "battle_boosts"),
    ("Removal aimed at a character while Kyo is active", "removal_into_active_kyo", "removals"),
]


class _RecordingPolicy:
    """Plays both seats with the given networks and keeps every finished game's moves, in the play-record format."""

    def __init__(self, inner: SelfPlayPolicy, b_deck: str, on_record=None):
        self.inner, self.b_deck, self.on_record = inner, b_deck, on_record
        self.moves: dict[int, list[dict]] = {}
        self.matchups: dict[int, object] = {}
        self.records: list[HumanGameRecord] = []

    def begin_game(self, worker, m):
        self.inner.begin_game(worker, m)
        self.moves[worker], self.matchups[worker] = [], m

    async def act(self, worker, d):
        index = await self.inner.act(worker, d)
        self.moves[worker].append({"by": "ai", "step": d.step, "actor": d.actor, "state": d.state, "log": d.log,
                                   "actions": d.actions, "chosen": index})
        return index

    def observe_human(self, worker, m):
        pass

    def end_game(self, worker, e):
        self.inner.end_game(worker, e)
        m = self.matchups.pop(worker, None)
        moves = self.moves.pop(worker, [])
        if m is None or m.game != e.game or e.winner is None:
            return
        record = HumanGameRecord(
            game=e.game, human_seat=0 if m.deck_a == self.b_deck else 1, first=0, decks={0: m.deck_a, 1: m.deck_b},
            winner=e.winner, reason=e.reason, moves=sorted(moves, key=lambda mv: mv["step"]))
        if self.on_record is not None:
            self.on_record(record)  # summarised and dropped: a game's states take megabytes
        else:
            self.records.append(record)

    def abort_game(self, worker, game, reason):
        self.inner.abort_game(worker, game, reason)
        self.moves.pop(worker, None)
        self.matchups.pop(worker, None)


def record_games(a_ckpt: Path, b_ckpt: Path, a_deck: str, b_deck: str, games: int, out_dir: Path,
                 workers: int = 4, on_record=None) -> list[HumanGameRecord]:
    """Play `games` headless games (seats alternating), recording every move of both seats. With `on_record`, each
    finished game is handed to it and not kept (the list comes back empty); otherwise they are all returned. The
    sim logs go to `out_dir`, which is deleted afterwards."""
    db = CardDB.from_dump(REPO / "data" / "cards_dump.jsonl")
    decks = {name: load_deck(REPO / "decks" / f"{name}.txt") for name in (a_deck, b_deck)}
    agents = {a_deck: NetAgent(load_net(Path(a_ckpt), db.size).eval(), "cpu"),
              b_deck: NetAgent(load_net(Path(b_ckpt), db.size).eval(), "cpu")}
    policy = _RecordingPolicy(SelfPlayPolicy(decks, db, AgentRegistry(agents, frozen_loader=None)), b_deck,
                              on_record=on_record)

    async def go() -> None:
        server = BridgeServer(policy, _AlternatingEval(games, (a_deck, b_deck)), idle_timeout=600)
        port = await server.start()
        pool = WorkerPool(REPO / "sim" / "OPTCGSim.app", port, Path(out_dir), min(workers, games),
                          extra_args=["-optcgMaxDecisions", "1500"])
        pool.start()
        try:
            while any(p.poll() is None for p in pool.procs.values()):
                await asyncio.sleep(0.5)
        finally:
            pool.stop()
            await server.stop()

    try:
        asyncio.run(go())
    finally:
        shutil.rmtree(out_dir, ignore_errors=True)
    return policy.records


class GameSummary:
    """What the report needs from a group of games, added one game at a time: misplay counts for both decks,
    Buggy's Alvida checks, and Buggy's decisions (encoded) for its sureness."""

    def __init__(self, db: CardDB):
        self.db = db
        self.misplays = {META: Counter(), BUGGY: Counter()}
        self.alvida = {"offered": 0, "taken": 0, "in_hand_at_discard": 0, "discarded": 0}
        self.decisions: list[Encoded] = []
        self.games = 0

    def add(self, rec: HumanGameRecord) -> None:
        for deck in (META, BUGGY):
            self.misplays[deck] += count_misplays([rec], _seat_of(deck))
        for k, v in alvida_checks([rec], _seat_of(BUGGY)).items():
            self.alvida[k] += v
        self.decisions += _decisions([rec], BUGGY, self.db)
        self.games += 1


def summarize_games(a_ckpt: Path, b_ckpt: Path, a_deck: str, b_deck: str, games: int, out_dir: Path, db: CardDB,
                    workers: int = 4) -> GameSummary:
    summary = GameSummary(db)
    for rec in record_games(a_ckpt, b_ckpt, a_deck, b_deck, games, out_dir, workers, on_record=summary.add):
        summary.add(rec)  # only if record_games handed back a list instead of streaming
    return summary


def _seat_of(deck: str):
    return lambda r: next(s for s, d in r.decks.items() if d == deck)


@lru_cache(maxsize=8)
def _deck(name: str):
    return load_deck(REPO / "decks" / f"{name}.txt")


def _decisions(records: list[HumanGameRecord], deck: str, db: CardDB) -> list[Encoded]:
    """That deck's decisions with a real choice, encoded from its own seat as it saw them."""
    out = []
    for rec in records:
        seat = _seat_of(deck)(rec)
        tracker = RevealTracker()
        seat_decks = {s: _deck(name) for s, name in rec.decks.items()}
        cuts = cuts_for(seat_decks.values())
        for m in sorted(rec.moves, key=lambda mv: mv["step"]):
            tracker.feed(m["log"])
            actions = [m["actions"][i] for i in offered(m["state"], m["actions"], cuts)]
            if m["actor"] == seat and len(actions) > 1:
                out.append(encode(build_view(m["state"], seat, tracker, seat_decks), actions, db))
    return out


def _selfplay_rate(run_dir: Path) -> float | None:
    path = run_dir / "metrics.csv"
    if not path.exists():
        return None
    rows = [r for r in csv.DictReader(path.open()) if r.get("selfplay_meta_winrate")]
    return float(rows[-1]["selfplay_meta_winrate"]) if rows else None


def _pct(x: float | None, n: int) -> str:
    return "not measured" if x is None else f"{x:.0%} (±{_ci(x, n) * 100:.0f})"


def _nm(c, key: str, of: str) -> str:
    return f"{c[key]} of {c[of]}"


def drift_baseline(reports_dir: Path, run: str, before: int) -> list[tuple[int, int, int]]:
    """(old update, Buggy drift, Rocks drift) from each of the run's earlier reports against its own @N, N < before.
    Buggy drift is new Buggy against old Rocks minus old Buggy against old Rocks; Rocks drift is new Rocks against old
    Buggy minus what old Rocks would win against old Buggy (100 minus old Buggy's). Whole points, update order."""
    head = re.compile(rf"\({re.escape(run)} against {re.escape(run)}@(\d+)\)")
    out = []
    for path in Path(reports_dir).glob("*.md"):
        text = path.read_text()
        m = head.search(text.splitlines()[0]) if text else None
        if not m or int(m.group(1)) >= before:
            continue
        got = {key: re.search(rf"- {key}: (\d+)%", text) for key in
               ("new Buggy against old Rocks", "new Rocks against old Buggy", "old Buggy against old Rocks")}
        if not all(got.values()):
            continue
        nb, nr, ob = (int(got[k].group(1)) for k in got)
        out.append((int(m.group(1)), nb - ob, nr - (100 - ob)))
    return sorted(out)


def drift_verdict(drift: float, baseline: list[int], noise: float) -> str:
    if not baseline:
        return "no baseline yet"
    if drift > max(baseline) + noise:
        return "gain beyond training alone"
    if drift < min(baseline) - noise:
        return "weaker than training alone"
    if drift < min(baseline):
        return "below training alone's range (within noise)"
    return "no clear change"


def _drift_noise(p1: float, n1: int, p2: float, n2: int) -> float:
    """95% half-width of a difference of two win rates, in points."""
    return 196 * math.sqrt(p1 * (1 - p1) / n1 + p2 * (1 - p2) / n2) if n1 and n2 else 0.0


def _agree_cell(hn: tuple[int, int] | None) -> str:
    return "-" if not hn or not hn[1] else f"{hn[0] / hn[1]:.0%} ({hn[0]} of {hn[1]})"


def _ranked_lines(held: dict[str, dict]) -> list[str]:
    """held[player] has "new"/"old" (measure(...) of that net), "games" and "seats" (the held-back set's size).
    A table of agreement by kind and the winner guess with its count: held-back games for the new and old nets,
    and the new net on an equal-sized sample of training decisions (the memorisation check)."""
    names = ((META, "Rocks"), (BUGGY, "Buggy"))
    cols = []
    for p, name in names:
        h = held[p]
        cols += [(f"new {name}", h["new"]["held"], "winner_count"), (f"old {name}", h["old"]["held"], "winner_count"),
                 (f"new {name} (training sample)", h["new"]["train"], "winner_count")]
    kinds = sorted({k for _, h, _ in cols for k in h["agree"] if k != "all"}) + ["all"]
    lines = ["Held back from training: " + "; ".join(
        f"{name}: {held[p]['games']} held-back games, {held[p]['seats']} seats" for p, name in names) + ".",
             "The held-back sets are small, so changes of a few points are noise.", "",
             "How often each AI's favourite move is the ranked player's move, on games held back from training "
             "(and, for the new net, on an equal-sized sample of games it trained on).", "",
             "| Decision | " + " | ".join(label for label, _, _ in cols) + " |", "| --- |" + " --- |" * len(cols)]
    for k in kinds:
        lines.append(f"| {k} | " + " | ".join(_agree_cell(h["agree"].get(k)) for _, h, _ in cols) + " |")
    lines.append("| Winner guess | " + " | ".join(
        "not measured" if not h["winner_count"][1] else _agree_cell(h["winner_count"]) for _, h, _ in cols) + " |")
    return lines


def write_training_report(run: str, old: str = "rocks_v1@127", games: int = 200, sample: int = 100,
                          runs_dir: Path = REPO / "runs", workers: int = 4) -> Path:
    runs_dir = Path(runs_dir)
    run_dir = runs_dir / run
    old_run, old_update = old.split("@")
    new = {p: run_dir / "checkpoints" / f"{p}@latest.pt" for p in (META, BUGGY)}
    prev = {p: runs_dir / old_run / "checkpoints" / f"{p}@{old_update}.pt" for p in (META, BUGGY)}
    db = CardDB.from_dump(REPO / "data" / "cards_dump.jsonl")

    logs = run_dir / "report_logs"  # all of this report's sim logs stay with the run being reported on
    new_buggy, n_nb = measure_winrate(new[BUGGY], prev[META], BUGGY, META, games, workers, log_dir=logs)
    new_rocks, n_nr = measure_winrate(new[META], prev[BUGGY], META, BUGGY, games, workers, log_dir=logs)
    old_buggy, n_ob = measure_winrate(prev[BUGGY], prev[META], BUGGY, META, games, workers, log_dir=logs)
    new_games = summarize_games(new[BUGGY], new[META], BUGGY, META, sample, run_dir / "report_logs", db, workers)
    old_games = summarize_games(prev[BUGGY], prev[META], BUGGY, META, sample, run_dir / "report_logs", db, workers)
    his = HumanGameStore(run_dir / "human_games").load_all()
    his_summary = GameSummary(db)
    for rec in his:
        his_summary.add(rec)
    decks = {name: load_deck(REPO / "decks" / f"{name}.txt") for name in (META, BUGGY)}

    reached = (new_buggy is not None and new_rocks is not None
               and new_buggy >= LEVEL["buggy"] and new_rocks >= LEVEL["rocks"])
    selfplay = _selfplay_rate(run_dir)
    groups = [("new Rocks", new_games, META), ("new Buggy", new_games, BUGGY), ("old Rocks", old_games, META),
              ("old Buggy", old_games, BUGGY), ("Rocks vs Zach", his_summary, META), ("Zach", his_summary, BUGGY)]
    counts = {label: summary.misplays[deck] for label, summary, deck in groups}
    new_net, old_net = load_net(new[BUGGY], db.size), load_net(prev[BUGGY], db.size)
    alv_new, alv_old = new_games.alvida, old_games.alvida
    his_alvida = chance_on_his_alvida_picks(new_net, his, db, decks) if his else None
    sure_new = mean_top_prob(new_net, new_games.decisions)
    sure_old = mean_top_prob(old_net, old_games.decisions)
    state = json.loads((run_dir / "state.json").read_text()) if (run_dir / "state.json").exists() else {}
    ranked_from = state.get("ranked_from")
    ranked_dir = (state.get("config") or {}).get("ranked")
    held = {}
    if ranked_from is not None and ranked_dir:
        sets = load_ranked(Path(ranked_dir), db)
        for p in (META, BUGGY):
            held[p] = {which: measure(load_net(ckpt[p], db.size), sets[p], random.Random(0))
                       for which, ckpt in (("new", new), ("old", prev))}
            held[p]["games"], held[p]["seats"] = len(sets[p].held_games), len(sets[p].held_seats)
    mismatches = {k: v for k, v in check_decks([REPO / "decks" / f"{BUGGY}.txt", REPO / "decks" / f"{META}.txt"]).items()
                  if v}

    def alv(a):
        return (f"took Alvida {a['taken']} of {a['offered']} times she was on offer from a search or a play; "
                f"discarded or trashed her {a['discarded']} of {a['in_hand_at_discard']} times she could have been")

    lines = [
        f"# Training report {time.strftime('%Y-%m-%d-%H%M')} ({run} against {old})",
        "",
        "## Self-play",
        "",
        (f"Rocks's self-play win rate (last 500 games): {selfplay:.1%}, against the expected {EXPECTED_META:.1%}."
         if selfplay is not None else "Rocks's self-play win rate: not available yet."),
        "",
        "## New against old",
        "",
        f"- new Buggy against old Rocks: {_pct(new_buggy, n_nb)}, {n_nb} games",
        f"- new Rocks against old Buggy: {_pct(new_rocks, n_nr)}, {n_nr} games",
        f"- old Buggy against old Rocks: {_pct(old_buggy, n_ob)}, {n_ob} games",
        "",
        ("Today's level: reached" if reached else "Today's level: not reached: Zach decides whether to train on")
        + f" (new Buggy at least {LEVEL['buggy']:.0%} against old Rocks and new Rocks at least {LEVEL['rocks']:.0%} "
          "against old Buggy).",
        "",
        f"## Misplays ({sample} self-play games each for new and old; Zach's saved games)",
        "",
        "| Misplay | " + " | ".join(label for label, _, _ in groups) + " |",
        "| --- |" + " --- |" * len(groups),
    ]
    for label, key, of in MISPLAYS:
        lines.append(f"| {label} | " + " | ".join(_nm(counts[g], key, of) for g, _, _ in groups) + " |")
    lines += [
        "",
        "## Alvida",
        "",
        f"- new Buggy in self-play: {alv(alv_new)}",
        f"- old Buggy in self-play: {alv(alv_old)}",
        ("- new Buggy's average chance on Alvida where Zach took her: "
         + (f"{his_alvida:.0%}" if his_alvida is not None else "no such decisions")
         + " (trained on these: may be memory)"),
        "",
        "## Sureness",
        "",
        "How sure Buggy is of its own self-play moves (average chance on its favourite):",
        f"- new: {sure_new:.0%}" if sure_new is not None else "- new: no decisions",
        f"- old: {sure_old:.0%}" if sure_old is not None else "- old: no decisions",
        "",
        "## Card text",
        "",
        ("Official text against the sim's effect data, both decks: no mismatches." if not mismatches else
         "Official text against the sim's effect data, both decks:"),
    ]
    lines += [f"- {cid}: {'; '.join(v)}" for cid, v in mismatches.items()]
    if ranked_from is not None:
        lines += ["", "## Ranked games (held back)", ""]
        lines += _ranked_lines(held) if held else ["The ranked examples folder is not recorded for this run: not measured."]
        base = drift_baseline(run_dir / "reports", run, ranked_from)
        drifts = [("new Buggy", int(round((new_buggy - old_buggy) * 100)), [b for _, b, _ in base],
                   _drift_noise(new_buggy, n_nb, old_buggy, n_ob)),
                  ("new Rocks", int(round((new_rocks - (1 - old_buggy)) * 100)), [r for _, _, r in base],
                   _drift_noise(new_rocks, n_nr, 1 - old_buggy, n_ob))] if None not in (
            new_buggy, new_rocks, old_buggy) else []
        lines += ["", "## Against training alone", "",
                  f"Change against the fixed old opponent in the run's stretches before ranked training began (update {ranked_from}):"]
        lines += ([f"- against {run}@{u}: Buggy {b:+d}, Rocks {r:+d}" for u, b, r in base]
                  or ["- no earlier report of this run against its own checkpoint"])
        lines += [""]
        lines += [f"- {name}: {d:+d} points (training alone: {min(b)} to {max(b)}; noise ±{n:.0f}): "
                  f"{drift_verdict(d, b, n)}" if b else f"- {name}: {d:+d} points: no baseline yet"
                  for name, d, b, n in drifts] or ["- not measured"]
    lines.append("")
    path = run_dir / "reports" / f"{time.strftime('%Y-%m-%d-%H%M')}.md"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines))
    return path


def main(argv: list[str] | None = None) -> int:
    import sys
    p = argparse.ArgumentParser(prog="optcg_ai.report")
    p.add_argument("--run", required=True)
    p.add_argument("--old", default="rocks_v1@127")
    p.add_argument("--games", type=int, default=200)
    p.add_argument("--sample", type=int, default=100)
    p.add_argument("--workers", type=int, default=4)
    a = p.parse_args(sys.argv[1:] if argv is None else argv)
    install_decks({name: REPO / "decks" / f"{name}.txt" for name in (META, BUGGY)}, SIM_DATA_DIR)
    path = write_training_report(a.run, a.old, a.games, a.sample, workers=a.workers)
    print(path.read_text())
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
