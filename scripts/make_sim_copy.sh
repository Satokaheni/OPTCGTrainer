#!/bin/bash
# Rebuild sim/OPTCGSim.app from the untouched original: patched to load OptcgBridge and to send nothing
# off the machine, with its own bundle ID (so its data and prefs stay apart from the real install).
# Safe to rerun. Never writes to the original app or the real data folder.
#
# OPTCG_SIM_VERSION=<version> (like 1.46a) makes a second copy instead, at sim/<version>/OPTCGSim.app with bundle
# id com.Batsu.OPTCGSim.ai-<version>; scripts/update_cards.sh does this per sim version. It is the only way to
# choose where a copy goes, so a second copy can never land on the training copy or the original. It also skips the
# "card database" step, which only the training copy owns.
# The original must be a sim download (bundle id com.Batsu.OPTCGSim), not one of our patched copies.
# The copy is built next to its place and swapped in whole: the old copy is renamed aside, the new one renamed into
# place, then the old one deleted. A failed or stopped run puts the old copy back, and a killed run's leftovers
# are settled at the next start. One run at a time: runs for different copies share the bridge's build folder.
# --print-config prints the paths the run would use and stops.
set -euo pipefail

REPO="$(cd "$(dirname "$0")/.." && pwd)"
# The untouched sim to copy; tests/conftest.py reads the same variable and default.
ORIG_APP="${OPTCG_ORIG_APP:-$HOME/Downloads/${OPTCG_SIM_VERSION:-1.45b}_Mac/OPTCGSim.app}"
export OPTCG_ORIG_APP="$ORIG_APP"  # the bridge project compiles against the same download
ORIG_MANAGED="$ORIG_APP/Contents/Resources/Data/Managed"
export DOTNET_ROOT="${DOTNET_ROOT:-/opt/homebrew/opt/dotnet/libexec}"

if [[ -z "${OPTCG_SIM_VERSION+x}" ]]; then
  SIM_APP="$REPO/sim/OPTCGSim.app"
  BUNDLE_ID="com.Batsu.OPTCGSim.ai"
  CARD_DATABASE_STEP=run
elif [[ "$OPTCG_SIM_VERSION" =~ ^[0-9]+\.[0-9]+[a-z]?$ ]]; then
  SIM_APP="$REPO/sim/$OPTCG_SIM_VERSION/OPTCGSim.app"
  BUNDLE_ID="com.Batsu.OPTCGSim.ai-$OPTCG_SIM_VERSION"
  CARD_DATABASE_STEP=skip
else
  echo "OPTCG_SIM_VERSION must look like 1.46a (digits, a dot, digits, at most one lowercase letter), not '$OPTCG_SIM_VERSION'." >&2
  exit 1
fi
DATA_DIR="$HOME/Library/Application Support/$BUNDLE_ID"
CARD_DUMP_SRC="$HOME/Work/optcg-spike/spike_logs/cards_dump.jsonl"

if [[ "${1:-}" == "--print-config" ]]; then
  printf '%s=%s\n' ORIG_APP "$ORIG_APP" SIM_APP "$SIM_APP" BUNDLE_ID "$BUNDLE_ID" DATA_DIR "$DATA_DIR" \
    CARD_DATABASE_STEP "$CARD_DATABASE_STEP"
  exit 0
fi

[[ -d "$ORIG_APP" ]] || { echo "original sim not found at $ORIG_APP" >&2; exit 1; }
ORIG_ID="$(plutil -extract CFBundleIdentifier raw -o - "$ORIG_APP/Contents/Info.plist" 2>/dev/null || true)"
if [[ "$ORIG_ID" != com.Batsu.OPTCGSim ]]; then
  echo "the original sim at $ORIG_APP has bundle id '$ORIG_ID', not com.Batsu.OPTCGSim. It is not a sim download (one of our own copies?), so nothing was built or deleted." >&2
  exit 1
fi

PARENT="$(dirname "$SIM_APP")"
NAME="$(basename "$SIM_APP")"
OLD="$PARENT/.old-$NAME"
STAGE="$PARENT/.stage-$$-$NAME"
# Settles what a stopped run left. The place holds a whole copy or none at every moment: an old copy renamed aside
# with the place empty goes back, and one beside a copy that is in place is a leftover to delete.
settle() {
  if [[ -e "$OLD" || -L "$OLD" ]]; then
    if [[ -e "$SIM_APP" || -L "$SIM_APP" ]]; then rm -rf "$OLD" || return 1; else mv "$OLD" "$SIM_APP" || return 1; fi
  fi
  rm -rf "$STAGE" "$PARENT"/.stage-*-"$NAME" || return 1
}
trap 'settle || echo "warning: could not clean up beside $SIM_APP; the next run tries again" >&2' EXIT
trap 'exit 1' HUP INT TERM
mkdir -p "$PARENT"
settle || { echo "cannot clear what an earlier run left beside $SIM_APP ($OLD or .stage-*-$NAME); remove it by hand" >&2; exit 1; }

echo "== build bridge and patcher"
dotnet build "$REPO/bridge" -c Release --no-incremental -nologo -v quiet
dotnet build "$REPO/patcher" -c Release -nologo -v quiet
BRIDGE_DLL="$REPO/bridge/bin/Release/netstandard2.1/OptcgBridge.dll"
PATCHER_DLL="$REPO/patcher/bin/Release/net10.0/Patcher.dll"

echo "== check patch targets in the original"
dotnet "$PATCHER_DLL" check "$ORIG_MANAGED/Assembly-CSharp.dll" "$ORIG_MANAGED"

echo "== copy app"
ditto "$ORIG_APP" "$STAGE"
plutil -replace CFBundleIdentifier -string "$BUNDLE_ID" "$STAGE/Contents/Info.plist"
chmod +x "$STAGE/Contents/MacOS/OPTCGSim"  # the 1.45b download came without execute bits

echo "== patch game code and install bridge"
SIM_MANAGED="$STAGE/Contents/Resources/Data/Managed"
dotnet "$PATCHER_DLL" patch "$ORIG_MANAGED/Assembly-CSharp.dll" "$ORIG_MANAGED" "$BRIDGE_DLL" "$SIM_MANAGED/Assembly-CSharp.dll"
cp "$BRIDGE_DLL" "$SIM_MANAGED/"

echo "== re-sign"
codesign --force --deep -s - "$STAGE"
codesign -v "$STAGE"

echo "== put the copy in place"
if [[ -e "$SIM_APP" || -L "$SIM_APP" ]]; then mv "$SIM_APP" "$OLD"; fi
mv "$STAGE" "$SIM_APP"
rm -rf "$OLD" || echo "warning: could not delete the old copy at $OLD; the next run tries again" >&2

echo "== install decks into $DATA_DIR"
mkdir -p "$DATA_DIR"
cp "$REPO"/decks/*.txt "$DATA_DIR/"

if [[ "$CARD_DATABASE_STEP" == run ]]; then
  echo "== card database"
  mkdir -p "$REPO/data"
  if [[ -f "$CARD_DUMP_SRC" ]]; then
    cp "$CARD_DUMP_SRC" "$REPO/data/cards_dump.jsonl"
  else
    echo "no spike card dump; regenerate with: $SIM_APP/Contents/MacOS/OPTCGSim -batchmode -nographics -logFile /tmp/p.log -optcgDumpCards $REPO/data/cards_dump.jsonl"
  fi
fi

echo "done: $SIM_APP"
