#!/bin/bash
# Save every card's official English text to data/card_text.jsonl (about 63 page reads, one a second).
# Rerun when new sets come out.
set -euo pipefail
REPO="$(cd "$(dirname "$0")/.." && pwd)"
cd "$REPO/python"
exec uv run python -m optcg_ai.cardtext_fetch "$@"
