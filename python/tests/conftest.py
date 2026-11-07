import os
import subprocess
from pathlib import Path

import pytest

REPO = Path(__file__).resolve().parents[2]
SIM_APP = REPO / "sim" / "OPTCGSim.app"
SIM_EXE = SIM_APP / "Contents" / "MacOS" / "OPTCGSim"
ORIGINAL_MANAGED = Path.home() / "Downloads/1.44a_Mac/OPTCGSim.app/Contents/Resources/Data/Managed"
PATCHER_DLL = REPO / "patcher" / "bin" / "Release" / "net10.0" / "Patcher.dll"
BRIDGE_DLL = REPO / "bridge" / "bin" / "Release" / "netstandard2.1" / "OptcgBridge.dll"
DOTNET_ENV = {**os.environ, "DOTNET_ROOT": "/opt/homebrew/opt/dotnet/libexec"}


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
