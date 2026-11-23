#!/bin/bash
# The training report: a run's players against rocks_v1's, misplay counts, Alvida, sureness, card-text check.
#   scripts/report.sh --run rocks_v2 [--old rocks_v1@127] [--games 200] [--sample 100]
set -euo pipefail
REPO="$(cd "$(dirname "$0")/.." && pwd)"
cd "$REPO/python"
exec caffeinate -i uv run python -m optcg_ai.report "$@"
