"""The bridge says what a resolving effect is aimed at (the engine's main target, its target list, and the card a
Kyo-style "instead" effect would save), so the AI can see which of its cards an effect is about to hit."""
import pytest

from optcg_ai.agents import RandomPolicy
from tests.sim.conftest import run_games

pytestmark = pytest.mark.sim


def test_effects_report_their_targets():
    result = run_games(RandomPolicy, n_games=8, workers=2, timeout=400)
    effects = [d.state["effect"] for d in result.decisions if d.state["effect"]]
    assert effects and all("targets" in e for e in effects)
    assert any(e["targets"] for e in effects), "some effect had a target"
    on_board = lambda st: {c["uid"] for p in st["players"] for zone in ("characters", "stage", "hand", "trash", "life")
                           for c in p[zone]} | {p["leader"]["uid"] for p in st["players"] if p["leader"]}
    for d in result.decisions:
        e = d.state["effect"]
        if e and e["targets"]:
            assert set(e["targets"]) <= on_board(d.state) | {c["uid"] for c in d.state["shown"]}
