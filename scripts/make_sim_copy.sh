#!/bin/bash
# Rebuild sim/OPTCGSim.app from the untouched original: patched to load OptcgBridge and to send nothing
# off the machine, with its own bundle ID (so its data and prefs stay apart from the real install).
# Safe to rerun. Never writes to the original app or the real data folder.
set -euo pipefail

REPO="$(cd "$(dirname "$0")/.." && pwd)"
# The untouched sim to copy; tests/conftest.py reads the same variable and default.
ORIG_APP="${OPTCG_ORIG_APP:-$HOME/Downloads/1.45b_Mac/OPTCGSim.app}"
ORIG_MANAGED="$ORIG_APP/Contents/Resources/Data/Managed"
SIM_APP="$REPO/sim/OPTCGSim.app"
BUNDLE_ID="com.Batsu.OPTCGSim.ai"
DATA_DIR="$HOME/Library/Application Support/$BUNDLE_ID"
CARD_DUMP_SRC="$HOME/Work/optcg-spike/spike_logs/cards_dump.jsonl"
export DOTNET_ROOT="${DOTNET_ROOT:-/opt/homebrew/opt/dotnet/libexec}"

[[ -d "$ORIG_APP" ]] || { echo "original sim not found at $ORIG_APP" >&2; exit 1; }

echo "== build bridge and patcher"
dotnet build "$REPO/bridge" -c Release -nologo -v quiet
dotnet build "$REPO/patcher" -c Release -nologo -v quiet
BRIDGE_DLL="$REPO/bridge/bin/Release/netstandard2.1/OptcgBridge.dll"
PATCHER_DLL="$REPO/patcher/bin/Release/net10.0/Patcher.dll"

echo "== check patch targets in the original"
dotnet "$PATCHER_DLL" check "$ORIG_MANAGED/Assembly-CSharp.dll" "$ORIG_MANAGED"

echo "== copy app"
rm -rf "$SIM_APP"
mkdir -p "$REPO/sim"
ditto "$ORIG_APP" "$SIM_APP"
plutil -replace CFBundleIdentifier -string "$BUNDLE_ID" "$SIM_APP/Contents/Info.plist"
chmod +x "$SIM_APP/Contents/MacOS/OPTCGSim"  # the 1.45b download came without execute bits

echo "== patch game code and install bridge"
SIM_MANAGED="$SIM_APP/Contents/Resources/Data/Managed"
dotnet "$PATCHER_DLL" patch "$ORIG_MANAGED/Assembly-CSharp.dll" "$ORIG_MANAGED" "$BRIDGE_DLL" "$SIM_MANAGED/Assembly-CSharp.dll"
cp "$BRIDGE_DLL" "$SIM_MANAGED/"

echo "== re-sign"
codesign --force --deep -s - "$SIM_APP"
codesign -v "$SIM_APP"

echo "== install decks into $DATA_DIR"
mkdir -p "$DATA_DIR"
cp "$REPO"/decks/*.txt "$DATA_DIR/"

echo "== card database"
mkdir -p "$REPO/data"
if [[ -f "$CARD_DUMP_SRC" ]]; then
  cp "$CARD_DUMP_SRC" "$REPO/data/cards_dump.jsonl"
else
  echo "no spike card dump; regenerate with: $SIM_APP/Contents/MacOS/OPTCGSim -batchmode -nographics -logFile /tmp/p.log -optcgDumpCards $REPO/data/cards_dump.jsonl"
fi

echo "done: $SIM_APP"
