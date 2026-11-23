"""Upgrade a run's networks to version 3 inputs (model.widen_to_v3), so they read the put-back and deck-knowledge
columns with zero weights to start: the same play until training teaches them. Only the resume files
(<player>@latest.pt) change; each keeps its version 2 original as <player>@latest.v2.pt. League snapshots stay
version 2 and still play (a version 2 network reads only its own columns).
    uv run python -m optcg_ai.widen --run rocks_v3"""
from __future__ import annotations

import argparse
import shutil
from pathlib import Path

import torch

from optcg_ai.model import widen_to_v3

REPO = Path(__file__).resolve().parents[2]


def widen_run(run_dir: Path) -> list[str]:
    """Widen every version 2 resume file in this run; the players widened."""
    done = []
    for latest in sorted((Path(run_dir) / "checkpoints").glob("*@latest.pt")):
        blob = torch.load(latest, map_location="cpu", weights_only=True)
        if blob["config"].get("inputs", 1) != 2:
            continue
        shutil.copy2(latest, latest.with_name(latest.name.replace("@latest.pt", "@latest.v2.pt")))
        tmp = latest.with_suffix(".tmp")
        torch.save(widen_to_v3(blob), tmp)
        tmp.replace(latest)
        done.append(latest.name.split("@")[0])
    return done


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--run", required=True)
    args = p.parse_args()
    players = widen_run(REPO / "runs" / args.run)
    print(f"widened {', '.join(players) or 'nothing (already version 3)'}")


if __name__ == "__main__":
    main()
