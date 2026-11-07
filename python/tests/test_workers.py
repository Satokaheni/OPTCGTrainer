import math

from optcg_ai.ppo import all_finite
from optcg_ai.workers import RestartBudget


def test_restart_budget_trips_after_limit_without_progress():
    budget = RestartBudget(limit=3)
    budget.restarted(2)
    assert not budget.tripped
    budget.restarted(2)
    assert budget.tripped


def test_finished_game_resets_restart_budget():
    budget = RestartBudget(limit=3)
    budget.restarted(3)
    budget.game_finished()
    budget.restarted(2)
    assert not budget.tripped


def test_all_finite():
    assert all_finite({"loss_pi": 0.1, "loss_v": 2.0})
    assert not all_finite({"loss_pi": math.nan, "loss_v": 2.0})
    assert not all_finite({"loss_pi": math.inf})
