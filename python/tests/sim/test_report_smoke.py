"""The training report end to end on the real sim: a tiny new run against an "old" copy of itself."""
import pytest

from optcg_ai.report import write_training_report
from tests.test_report import _runs


@pytest.mark.sim
def test_a_tiny_report_runs_end_to_end(tmp_path):
    _runs(tmp_path)
    text = write_training_report("t", games=2, sample=2, runs_dir=tmp_path, workers=2).read_text()
    assert "## New against old" in text and "## Misplays" in text and "Today's level:" in text
    assert not (tmp_path / "t" / "report_logs").exists(), "sim logs are deleted afterwards"
