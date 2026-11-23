import pytest

from optcg_ai.agents import RandomPolicy
from tests.sim.conftest import run_games

pytestmark = pytest.mark.sim


def test_random_games_complete():
    # The interim enumerator offers raw clicks that are mostly no-ops (~70%), so a random game needs
    # ~5,000 decisions. Task 4's exact actions bring that back under the default 3,000 cap.
    result = run_games(RandomPolicy, n_games=5, extra_args=["-optcgMaxDecisions", "20000"])

    assert result.aborts == []
    assert len(result.ends) == 5
    for end in result.ends:
        assert end.reason == "win"
        assert end.winner in (0, 1)
        assert end.turns >= 3

    assert result.decisions, "no decisions were sent"
    assert all(len(d.actions) >= 2 for d in result.decisions)
    assert any(d.state["players"][d.actor]["hand"] for d in result.decisions)

    by_game = {m.game: m for m in result.matchups}
    assert [by_game[g].deck_a for g in (0, 2, 4)] == ["rocks"] * 3
    assert [by_game[g].deck_a for g in (1, 3)] == ["buggy_user"] * 2
