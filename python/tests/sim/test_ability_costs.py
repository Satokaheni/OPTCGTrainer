"""An ability the bridge offers must be able to pay its first step.

Buggy's Leader (OP09-042): "[Activate: Main] rest 5 DON!! and trash 1 card from your hand: play up to 1
{Cross Guild} Character from your hand". The engine shows the button on a check that ignores the step's DON
cost, and pressing it with fewer than 5 DON ends the ability before it starts, back on the same screen. A
policy that likes the ability (as training made it) pressed it on turn 1 until the decision cap ended the
game (rocks_v1, updates 70-173)."""
import pytest

from tests.sim.conftest import run_games

pytestmark = pytest.mark.sim


def leader_ability(d) -> int | None:
    leader = 1 if d.actor == 0 else -1
    return next((i for i, a in enumerate(d.actions) if a["kind"] == "ability" and a["card"] == leader), None)


class LeaderAbilityFirst:
    """Buggy presses its Leader's ability whenever offered; Rocks attacks so games end."""

    def __init__(self):
        self.decks: dict[int, tuple[str, str]] = {}

    def begin_game(self, worker, m):
        self.decks[worker] = (m.deck_a, m.deck_b)

    async def act(self, worker, d):
        kinds = [a["kind"] for a in d.actions]
        if self.decks[worker][d.actor] == "rocks":
            prefs = ("attack", "deploy", "click", "end_turn")
        else:
            i = leader_ability(d)
            if i is not None:
                return i
            prefs = ("click", "deploy", "end_turn")
        for kind in prefs:
            if kind in kinds:
                return kinds.index(kind)
        return 0

    def end_game(self, worker, e):
        pass

    def abort_game(self, worker, game, reason):
        pass


def test_leader_ability_is_offered_only_when_payable():
    result = run_games(LeaderAbilityFirst, n_games=6, workers=2, extra_args=["-optcgMaxDecisions", "600"])
    offered = [d for d in result.decisions if leader_ability(d) is not None
               and result_deck(result, d) == "buggy_user"]
    assert [reason for *_, reason in result.aborts] == []
    assert len(result.ends) == 6
    assert any(d.state["turn"] >= 5 for d in offered), "the ability never came up once payable; nothing was tested"


def result_deck(result, d) -> str:
    m = next(m for m in result.matchups if m.game == d.game)
    return m.deck_a if d.actor == 0 else m.deck_b
