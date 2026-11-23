#!/bin/bash
# Play your Buggy list against the latest Rocks AI in a sim window (the Mac kept awake while you play).
#   scripts/play.sh --run rocks_v2              a batch of 6 games, going first and second in turn
#   scripts/play.sh --run rocks_v2 --games 10   a longer batch
#   scripts/play.sh --run rocks_v3 --checkpoint /Users/zachstallbohm/Work/optcg-ai/runs/rocks_v3/checkpoints/rocks@600.pt
# Neither AI changes while you play: after each game you get your result and record, and the game is saved for
# Rocks's next self-play updates (not with --checkpoint); after the batch the you bot is rebuilt and checked, and you
# get a report.
set -euo pipefail
REPO="$(cd "$(dirname "$0")/.." && pwd)"
cd "$REPO/python"
exec caffeinate -i uv run python -m optcg_ai.play "$@"
