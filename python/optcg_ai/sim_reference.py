"""The sim reference: plain Rocks@600 (greedy) against the hunter net and against Buggy@600 (both sampling), headless in
the real sim, seats alternating. The yardstick for the Rust engine's win rates of the same matchups.

    python -m optcg_ai.sim_reference --games 1000 --out /abs/path/sim_reference.json

A long run: it refuses to start while any OPTCGSim runs, and prints what to tell the Rust session before and after.
"""
from __future__ import annotations

import argparse
import json
import math
import subprocess
from pathlib import Path

from optcg_ai import play
from optcg_ai.train import REPO

RUST_SESSION = "local_0042c944-7fd6-45eb-9f9d-baa5e140e1ab"
ROCKS = REPO / "runs" / "rocks_v3" / "checkpoints" / "rocks@600.pt"
MATCHUPS = {  # key -> the opponent's checkpoint (deck buggy_user); Rocks (deck rocks) plays greedy
    "hunter": REPO / "runs" / "hunter_v2" / "checkpoints" / "buggy_user@150.pt",
    "buggy": REPO / "runs" / "rocks_v3" / "checkpoints" / "buggy_user@600.pt",
}
DEFAULT_OUT = REPO / "runs" / "lookahead" / "sim_reference.json"
SECONDS_PER_GAME = 10  # a rough guess for the hours estimate in the message


def sim_running() -> bool:
    return bool(subprocess.run(["pgrep", "-f", "OPTCGSim"], capture_output=True, text=True).stdout.strip())


def summarize(rows: list[dict]) -> dict:
    """{"opp_rate", "n", "se", "games"} from Rocks's finished games; null rate and se when none finished (a broken sim
    must never look like a measured 0%)."""
    n = len(rows)
    if n == 0:
        return {"opp_rate": None, "n": 0, "se": None, "games": []}
    p = 1 - sum(r["winner"] == r["rocks_seat"] for r in rows) / n
    return {"opp_rate": p, "n": n, "se": math.sqrt(p * (1 - p) / n), "games": rows}


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--games", type=int, default=1000, help="games per matchup")
    ap.add_argument("--out", default=str(DEFAULT_OUT), help="absolute path of the result JSON")
    ap.add_argument("--workers", type=int, default=4)
    args = ap.parse_args(argv)
    out = Path(args.out)
    if not out.is_absolute():
        print(f"--out must be an absolute path (got {args.out!r}); nothing was started.")
        return 2
    hours = max(1, round(2 * args.games * SECONDS_PER_GAME / 3600))
    if sim_running():
        print("A sim is running (pgrep -f OPTCGSim found it), so nothing was started. Message the Rust session "
              f"{RUST_SESSION} before taking the sim, then retry once it is free:")
        print(f'  "Taking the sim for the look-ahead sim reference: 2 x {args.games} headless games, about {hours} '
              "hours. I'll message again when it's free.\"")
        return 1
    print(f"Before taking the sim, send the Rust session {RUST_SESSION}:")
    print(f'  "Taking the sim for the look-ahead sim reference: 2 x {args.games} headless games, about {hours} '
          "hours. I'll message again when it's free.\"")
    out.parent.mkdir(parents=True, exist_ok=True)
    result = {}
    try:
        for key, opp in MATCHUPS.items():
            games_file = out.with_name(f"{out.stem}.{key}.games.jsonl")
            play.measure_winrate(ROCKS, opp, "rocks", "buggy_user", args.games, workers=args.workers,
                                 greedy=frozenset({"rocks"}), results_out=games_file)
            rows = [json.loads(line) for line in games_file.read_text().splitlines()] if games_file.exists() else []
            result[key] = summarize(rows)
            out.write_text(json.dumps(result, indent=1))  # after each matchup, so a cut-short run keeps the first
            print(f"{key}: opponent won {result[key]['opp_rate']} over {result[key]['n']} games", flush=True)
        print(f"Done: {out}.")
    finally:  # a matchup that fails still frees the sim
        print(f"The run is over. Send the Rust session {RUST_SESSION}:")
        print('  "The sim is free: the look-ahead sim reference has ended."', flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
