#!/bin/sh
# Builds the wheel, unpacks the newest one into target/py-test and runs the Python tests against
# it with the venv's interpreter, which is only read. Extra arguments go to pytest.
set -eu
cd "$(dirname "$0")/.."
tools/py_build.sh
wheel=$(ls -t target/wheels/optcg_engine-*.whl | head -n 1)
rm -rf target/py-test
mkdir -p target/py-test
unzip -q "$wheel" -d target/py-test
PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=target/py-test ../python/.venv/bin/python -m pytest crates/py/tests -q -p no:cacheprovider "$@"
