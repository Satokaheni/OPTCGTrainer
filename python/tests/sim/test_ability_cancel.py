"""An ability the AI activates and cancels straight away is not offered again until it does something else.

Activate, cancel, activate... was the you bot's 100-cycle stall (2026-11-08): the cancel puts the game back as it was,
so a player that always takes its favourite move (Rocks against Zach) would never get out."""
import random

import pytest

from tests.sim.conftest import run_games

pytestmark = pytest.mark.sim


class _Dithering:
    """Activates an ability whenever one is offered and cancels it at once; random otherwise."""

    def __init__(self):
        self.rng = random.Random(0)
        self.just_activated = None  # the ability it just activated
        self.just_cancelled = None  # the ability it just cancelled
        self.cycles = 0
        self.reoffered = 0

    def begin_game(self, worker, m):
        self.just_activated = self.just_cancelled = None

    async def act(self, worker, d):
        acts = d.actions
        if self.just_cancelled is not None:
            self.cycles += 1
            self.reoffered += self.just_cancelled in acts
            self.just_cancelled = None
        if self.just_activated is not None:
            ability, self.just_activated = self.just_activated, None
            cancel = [i for i, a in enumerate(acts) if a.get("button") == "Cancel"]
            if cancel:
                self.just_cancelled = ability
                return cancel[0]
        abilities = [i for i, a in enumerate(acts) if a["kind"] == "ability"]
        if abilities:
            self.just_activated = acts[abilities[0]]
            return abilities[0]
        return self.rng.randrange(len(acts))

    def end_game(self, worker, e):
        pass

    def abort_game(self, worker, game, reason):
        pass


def test_an_ability_cancelled_at_once_is_not_offered_again_straight_away():
    policy = _Dithering()
    result = run_games(lambda: policy, n_games=2, extra_args=["-optcgMaxDecisions", "3000"])
    assert policy.cycles > 0, "no ability was activated and cancelled: nothing was checked"
    assert policy.reoffered == 0
    assert result.aborts == []
