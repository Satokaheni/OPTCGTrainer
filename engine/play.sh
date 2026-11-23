#!/bin/sh
# Builds the test board and starts it. Any flags go to optcg-app (see README.md).
# The build runs at low priority, so training on this Mac keeps its CPU. The app runs at normal priority.
cd "$(dirname "$0")" || exit 1
nice -n 10 cargo build --release -p optcg_app
status=$?
if [ "$status" -ne 0 ]; then
    echo "play.sh: the build failed (exit $status), so the test board did not start."
    exit "$status"
fi
exec target/release/optcg-app "$@"
