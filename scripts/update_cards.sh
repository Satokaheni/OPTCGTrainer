#!/bin/bash
# One command per sim version: from the untouched download at ~/Downloads/<version>_Mac/OPTCGSim.app to our
# patched copy at sim/<version>/OPTCGSim.app (bundle id com.Batsu.OPTCGSim.ai-<version>), then the sim's card
# list and deck rules, dumped by that copy's bridge. Prints the temp folder holding cards.jsonl and rules.json
# on its last line; everything else goes to stderr.
#
# Never downloads the sim, never touches sim/OPTCGSim.app, and stops the one sim it starts. The copy may fetch
# the sim's own small updates, as every copy does.
set -euo pipefail

REPO="$(cd "$(dirname "$0")/.." && pwd)"
VERSION="${1:-}"
if [[ $# -ne 1 || ! "$VERSION" =~ ^[0-9]+\.[0-9]+[a-z]?$ ]]; then
  echo "usage: scripts/update_cards.sh <version>   (for example 1.46a: digits, a dot, digits, at most one lowercase letter)" >&2
  exit 2
fi

ORIG_APP="$HOME/Downloads/${VERSION}_Mac/OPTCGSim.app"
SIM_APP="$REPO/sim/$VERSION/OPTCGSim.app"
BUNDLE_ID="com.Batsu.OPTCGSim.ai-$VERSION"
DATA_DIR="$HOME/Library/Application Support/$BUNDLE_ID"
WAIT_SECS="${OPTCG_DUMP_WAIT_SECS:-600}"

refuse_if_a_sim_runs() {
  if pgrep -x OPTCGSim >/dev/null; then
    echo "an OPTCGSim process is running (pgrep -x OPTCGSim). Stop it, and tell the AI training session if it is theirs, before importing a sim." >&2
    exit 1
  fi
}
refuse_if_a_sim_runs
if [[ ! -d "$ORIG_APP" ]]; then
  echo "no download at $ORIG_APP. Download OPTCGSim $VERSION for Mac and unzip it there; this script never downloads the sim." >&2
  exit 1
fi

echo "== patched copy of $VERSION at $SIM_APP" >&2
OPTCG_ORIG_APP="$ORIG_APP" OPTCG_SIM_VERSION="$VERSION" "$REPO/scripts/make_sim_copy.sh" >&2

# The build took a while; a sim may have started since the first look.
refuse_if_a_sim_runs
update_files() {
  [[ -d "$DATA_DIR/$VERSION" ]] || return 0
  find "$DATA_DIR/$VERSION" -type f -exec stat -f '%N %Fm %z' {} + | sort
}
UPDATES_BEFORE="$(update_files)"

TMP_BASE="${TMPDIR:-/tmp}"
OUT="$(mktemp -d "${TMP_BASE%/}/optcg-cards-$VERSION.XXXXXX")"
LOG="$OUT/dump.log"
echo "== dumping cards and rules into $OUT" >&2
"$SIM_APP/Contents/MacOS/OPTCGSim" -batchmode -nographics -logFile "$LOG" \
  -optcgDumpCards "$OUT/cards.jsonl" -optcgDumpRules "$OUT/rules.json" >/dev/null 2>&1 &
SIM_PID=$!

stop_sim() {
  kill -0 "$SIM_PID" 2>/dev/null || return 0
  kill "$SIM_PID" 2>/dev/null || true
  for _ in $(seq 1 20); do
    kill -0 "$SIM_PID" 2>/dev/null || return 0
    sleep 0.5
  done
  kill -9 "$SIM_PID" 2>/dev/null || true
}
trap stop_sim EXIT

fail() {
  echo "$1" >&2
  echo "log: $LOG" >&2
  exit 1
}

waited=0
while [[ ! -s "$OUT/cards.jsonl" || ! -s "$OUT/rules.json" ]]; do
  if grep -q '^\[optcg\] rules: ' "$LOG" 2>/dev/null; then
    fail "$(grep '^\[optcg\] rules: ' "$LOG" | head -3)"
  fi
  kill -0 "$SIM_PID" 2>/dev/null || fail "the sim exited before it wrote both files"
  (( waited < WAIT_SECS )) || fail "no cards.jsonl and rules.json after ${WAIT_SECS}s"
  sleep 1
  waited=$((waited + 1))
done
stop_sim

if [[ ! -d "$DATA_DIR/$VERSION" ]]; then
  echo "warning: $DATA_DIR/$VERSION does not exist, so the sim applied no small updates. Offline, it skips them silently, so check the card list against what the sim shows before trusting it." >&2
elif [[ "$(update_files)" == "$UPDATES_BEFORE" ]]; then
  echo "warning: no file in $DATA_DIR/$VERSION was added or changed in this run. The sim may be offline, or may have nothing new to fetch. If it was offline, it skipped its small updates silently, so check the card list against what the sim shows before trusting it." >&2
fi
echo "cards: $(wc -l < "$OUT/cards.jsonl" | tr -d ' ') lines in $OUT/cards.jsonl" >&2

# The dump is then filed as a card set under data/, and compared with the set before it.
if [[ -f "$REPO/engine/Cargo.toml" ]]; then
  echo "== filing the card set, then comparing it with the set before" >&2
  (cd "$REPO/engine" && nice -n 10 cargo build --release --locked -q -p optcg) >&2
  OPTCG="$REPO/engine/target/release/optcg"
  "$OPTCG" --root "$REPO" sets add --version "$VERSION" --from "$OUT" >&2
  "$OPTCG" --root "$REPO" sets compare >&2 || echo "no earlier card set to compare with" >&2
else
  echo "no engine/ here, so the dump is not filed as a card set" >&2
fi
echo "$OUT"
