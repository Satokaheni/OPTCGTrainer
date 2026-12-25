#!/bin/sh
# Builds the optcg_engine wheel into target/wheels. Run from anywhere; it works in engine/.
set -eu
cd "$(dirname "$0")/.."
if [ ! -x target/tools/bin/maturin ]; then
    nice -n 10 cargo install maturin --version 1.16.0 --locked --root target/tools
fi
nice -n 10 target/tools/bin/maturin build --release -m crates/py/Cargo.toml \
    -i ../python/.venv/bin/python3.12 --out target/wheels
