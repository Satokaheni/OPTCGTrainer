import math
import sys

from optcg_ai.lookahead import clock as clock_mod
from optcg_ai.lookahead.clock import Budget, Clock


def test_first_turn_gets_30_to_60_seconds():
    c = Clock(); c.begin_own_turn()
    assert 30 <= c.turn_left <= 60


def test_a_deciding_turn_gets_two_to_three_minutes():
    c = Clock()
    for _ in range(2):
        c.begin_own_turn(); c.charge(True, c.turn_left)
    c.begin_own_turn()
    assert 120 <= c.turn_left <= 180


def test_unused_time_rolls_over():
    c = Clock(); c.begin_own_turn(); a = c.allowance(True); c.charge(True, a / 4)
    assert c.allowance(True) > a  # less spent, more left for the rest of the turn


def test_the_reserve_floor_is_one_second():
    c = Clock(); c.charge(True, 900 - 120)
    c.begin_own_turn()
    assert c.allowance(True) == 1.0


def test_his_turn_caps_at_30_then_pool_then_3_seconds():
    c = Clock()
    assert c.allowance(False) == 30.0
    c.charge(False, 300.0)
    assert c.allowance(False) == 3.0


def test_long_games_never_go_negative_and_keep_the_floor():
    c = Clock()
    for turn in range(12):
        c.begin_own_turn()
        for _ in range(25):
            a = c.allowance(True)
            assert 0.0 <= a <= max(c.own_left, 0.0)
            c.charge(True, a)
    assert c.own_left >= 0.0


def test_pass_budgets_count_passes():
    b = Budget.passes(3); b.spend(); b.spend(2)
    assert not b.left() and b.used_passes == 3


def test_charges_come_off_the_right_pool_and_never_below_zero():
    c = Clock(); c.begin_own_turn()
    t0 = c.turn_left
    c.charge(True, 10.0)
    assert c.own_left == 890.0 and c.turn_left == t0 - 10.0 and c.pool_left == 300.0
    c.charge(False, 12.0)
    assert c.pool_left == 288.0 and c.own_left == 890.0
    c.charge(True, 5000.0); c.charge(False, 5000.0)
    assert c.own_left == 0.0 and c.turn_left == 0.0 and c.pool_left == 0.0
    assert c.allowance(True) == 0.0


def test_an_overlong_turn_keeps_thinking_at_the_floor():
    c = Clock(); c.begin_own_turn(); c.charge(True, c.turn_left)
    assert c.own_left > 120
    assert c.allowance(True) == 1.0


def test_a_new_turn_never_exceeds_what_is_above_the_reserve():
    c = Clock(); c.charge(True, 900 - 120 - 5)
    c.begin_own_turn()
    assert c.turn_left == 5.0


def test_seconds_budget_runs_out_on_the_clock(monkeypatch):
    now = [100.0]
    monkeypatch.setattr(clock_mod.time, "monotonic", lambda: now[0])
    b = Budget.seconds(10.0)
    assert b.left() and b.seconds_left() == 10.0
    b.spend(4)
    assert b.used_passes == 4
    now[0] = 107.5
    assert b.left() and b.seconds_left() == 2.5
    now[0] = 111.0
    assert not b.left() and b.seconds_left() == 0.0


def test_remaining_helpers_for_each_kind():
    p = Budget.passes(5); p.spend(2)
    assert p.passes_left() == 3 and math.isinf(p.seconds_left())
    s = Budget.seconds(5.0)
    assert s.passes_left() == sys.maxsize
