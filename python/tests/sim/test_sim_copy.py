import os
import subprocess
import time
from pathlib import Path

import pytest

from tests.conftest import BRIDGE_DLL, DOTNET_ENV, ILSPY, ORIGINAL_MANAGED, SIM_EXE, run_patcher

pytestmark = pytest.mark.sim


def decompile(asm: Path, type_name: str) -> str:
    out = subprocess.run([str(ILSPY), "-t", type_name, "-r", str(ORIGINAL_MANAGED), str(asm)],
                         env=DOTNET_ENV, capture_output=True, text=True, timeout=300)
    assert out.returncode == 0, out.stderr
    return out.stdout


def body(source: str, signature: str) -> str:
    """The statements of the method whose declaration contains `signature`, whitespace-collapsed."""
    start = source.index(signature)
    open_brace = source.index("{", start)
    depth, i = 0, open_brace
    while True:
        depth += {"{": 1, "}": -1}.get(source[i], 0)
        if depth == 0:
            return " ".join(source[open_brace + 1:i].split())
        i += 1


@pytest.mark.skipif(not ILSPY.exists(), reason="needs ilspycmd")
def test_patched_game_sends_no_replays_or_bounty_results(tmp_path: Path):
    """1.45a added a replay uploader (ReplayEvidenceJournal, posts to a Cloud Run endpoint every 30 s) and a
    ranked-result sender (OPBountyMatchDelivery). Neither may run in the copy."""
    if not (ORIGINAL_MANAGED / "Assembly-CSharp.dll").exists():
        pytest.skip("original sim missing")
    out = tmp_path / "Assembly-CSharp.dll"
    result = run_patcher("patch", str(ORIGINAL_MANAGED / "Assembly-CSharp.dll"), str(ORIGINAL_MANAGED),
                         str(BRIDGE_DLL), str(out))
    assert result.returncode == 0, result.stdout + result.stderr
    journal = decompile(out, "ReplayEvidenceJournal")
    assert body(journal, "Task RetryUploads(") == "return Task.CompletedTask;"
    assert body(journal, "void QueueUpload(") == ""
    delivery = decompile(out, "OPBountyMatchDelivery")
    assert body(delivery, "Task PumpAsync(") == "return Task.CompletedTask;"
    assert body(delivery, "Task EnqueueAsync(") == "return Task.CompletedTask;"


def test_patcher_check_passes_on_original():
    result = run_patcher("check", str(ORIGINAL_MANAGED / "Assembly-CSharp.dll"), str(ORIGINAL_MANAGED))
    assert result.returncode == 0, result.stdout + result.stderr


def test_patcher_check_fails_on_wrong_assembly():
    result = run_patcher("check", str(BRIDGE_DLL), str(ORIGINAL_MANAGED))
    assert result.returncode == 3, result.stdout + result.stderr
    assert "RecordWinAnalytic" in result.stdout + result.stderr


def test_sim_copy_program_can_run(sim_app: Path):
    """The copy's program is executable even when the downloaded original lost its execute bits (1.45b's did)."""
    assert os.access(SIM_EXE, os.X_OK)


def test_bridge_loads_and_dumps_cards(sim_app: Path, tmp_path: Path):
    dump = tmp_path / "cards.jsonl"
    proc = subprocess.Popen(
        [str(SIM_EXE), "-batchmode", "-nographics", "-logFile", str(tmp_path / "p.log"),
         "-optcgDumpCards", str(dump)],
        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
    )
    try:
        deadline = time.time() + 60
        lines: list[str] = []
        while time.time() < deadline:
            if dump.exists():
                lines = dump.read_text().splitlines()
                if len(lines) >= 2900:
                    break
            time.sleep(1)
        assert len(lines) >= 2900, f"dump has {len(lines)} lines"
        assert any(line.startswith("EB04-038\t") for line in lines)
    finally:
        proc.kill()
        proc.wait(timeout=30)
