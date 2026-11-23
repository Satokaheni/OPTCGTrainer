"""-optcgSendForced: the bridge sends single-option decisions to the trainer too, marked forced, and plays the reply.
Without the flag they are played unseen, as before."""
import pytest

from optcg_ai.agents import RandomPolicy
from tests.sim.conftest import run_games

pytestmark = pytest.mark.sim

ARGS = ["-optcgMaxDecisions", "20000"]


@pytest.mark.sim
def test_forced_decisions_are_sent():
    result = run_games(RandomPolicy, n_games=2, extra_args=[*ARGS, "-optcgSendForced"], timeout=600)

    assert result.aborts == []
    assert len(result.ends) == 2
    forced = [d for d in result.decisions if d.forced]
    assert forced, "no forced decision was sent"
    assert all(len(d.actions) == 1 for d in forced)
    assert all(len(d.actions) >= 2 for d in result.decisions if not d.forced)
    assert len(result.decisions) == sum(e.decisions + e.forced for e in result.ends)
    assert len(forced) == sum(e.forced for e in result.ends)
    for game in {d.game for d in result.decisions}:
        steps = [d.step for d in result.decisions if d.game == game]
        assert steps == list(range(len(steps))), "forced decisions take their place in the step count"


@pytest.mark.sim
def test_no_flag_unchanged():
    result = run_games(RandomPolicy, n_games=2, extra_args=ARGS, timeout=600)

    assert result.aborts == []
    assert len(result.ends) == 2
    assert not any(d.forced for d in result.decisions)
    assert all(len(d.actions) >= 2 for d in result.decisions)
    assert len(result.decisions) == sum(e.decisions for e in result.ends)
    assert sum(e.forced for e in result.ends) > 0, "single-option moves are still played, unseen"
