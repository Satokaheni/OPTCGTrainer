import os
import subprocess
from pathlib import Path

import pytest

REPO = Path(__file__).resolve().parents[2]
SIM_APP = REPO / "sim" / "OPTCGSim.app"
SIM_EXE = SIM_APP / "Contents" / "MacOS" / "OPTCGSim"
# The untouched sim the copy is built from; scripts/make_sim_copy.sh reads the same variable and default.
ORIGINAL_APP = Path(os.environ.get("OPTCG_ORIG_APP", Path.home() / "Downloads/1.45b_Mac/OPTCGSim.app"))
ORIGINAL_MANAGED = ORIGINAL_APP / "Contents/Resources/Data/Managed"
ILSPY = Path.home() / ".dotnet/tools/ilspycmd"
PATCHER_DLL = REPO / "patcher" / "bin" / "Release" / "net10.0" / "Patcher.dll"
BRIDGE_DLL = REPO / "bridge" / "bin" / "Release" / "netstandard2.1" / "OptcgBridge.dll"
DOTNET_ENV = {**os.environ, "DOTNET_ROOT": "/opt/homebrew/opt/dotnet/libexec", "DOTNET_ROLL_FORWARD": "Major"}


def run_patcher(*args: str) -> subprocess.CompletedProcess:
    """Run the built patcher CLI and capture its combined output."""
    return subprocess.run(
        ["dotnet", str(PATCHER_DLL), *args],
        env=DOTNET_ENV, capture_output=True, text=True, timeout=120,
    )


@pytest.fixture
def sim_app() -> Path:
    if not SIM_EXE.exists():
        pytest.skip("sim copy missing: run scripts/make_sim_copy.sh")
    return SIM_APP


def pytest_collection_modifyitems(config, items):
    """Window tests open a visible sim window: run them only when -m names them, never in a plain -m sim run."""
    if "window" in (config.getoption("-m") or ""):
        return
    skip = pytest.mark.skip(reason="opens a sim window; run with -m \"sim and window\"")
    for item in items:
        if "window" in item.keywords:
            item.add_marker(skip)
