#!/bin/bash
# Train with the Mac kept awake (caffeinate -i stops idle sleep while training runs).
#   scripts/train.sh --run rocks_v1            start
#   scripts/train.sh --run rocks_v1 --resume   continue after stopping
set -euo pipefail
REPO="$(cd "$(dirname "$0")/.." && pwd)"
cd "$REPO/python"
exec caffeinate -i uv run python -m optcg_ai.train "$@"
