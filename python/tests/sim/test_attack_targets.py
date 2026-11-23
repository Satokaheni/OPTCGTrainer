"""An attack the bridge offers must be able to reach a target.

Shiki (OP17-048) has [Rush: Character]: on the turn it is played it may attack Characters but not the
Leader. The engine still shows its Attack button when the opponent has no rested Character, and the attack
then cancels straight back to the same main phase. A policy that likes attacking (as training makes it)
picked that attack until the decision cap ended the game (rocks_v1, updates 40-47)."""
import pytest

from tests.sim.conftest import run_games

pytestmark = pytest.mark.sim

SHIKI = "OP17-048"


class AttackerVsPassive:
    """Rocks attacks whenever it can and plays whatever it can; Buggy only plays cards and passes, so its
    Characters stay active and a freshly played Shiki has nothing it may hit."""

    def __init__(self):
        self.decks: dict[int, tuple[str, str]] = {}

    def begin_game(self, worker, m):
        self.decks[worker] = (m.deck_a, m.deck_b)

    async def act(self, worker, d):
        kinds = [a["kind"] for a in d.actions]
        rocks = self.decks[worker][d.actor] == "rocks"
        for kind in ("attack", "deploy", "click", "end_turn") if rocks else ("deploy", "end_turn"):
            if kind in kinds:
                return kinds.index(kind)
        return 0

    def end_game(self, worker, e):
        pass

    def abort_game(self, worker, game, reason):
        pass


def test_attacks_offered_always_have_a_target():
    result = run_games(AttackerVsPassive, n_games=6, workers=2, extra_args=["-optcgMaxDecisions", "600"])
    shiki_out = any(c["id"] == SHIKI and d.state["turn_player"] == d.actor
                    for d in result.decisions if d.state["phase"] == "PlayerTurn_Action"
                    for c in d.state["players"][d.actor]["characters"])
    assert shiki_out, "no game reached Shiki on the board; the test did not exercise the bug"
    assert [reason for *_, reason in result.aborts] == []
    assert len(result.ends) == 6
