"""The power the bridge reports is the engine's own current power, the one battles and effects check: on the owner's
turn it counts attached DON and [Your Turn] effects, on the other player's turn [Opponent's Turn] effects and no DON.
Before 2026-11-08 it always asked for the other player's turn, which leaves attached DON out (turn effects such as
Cabaji's were already right)."""
import pytest

from optcg_ai.agents import RandomPolicy
from tests.sim.conftest import run_games

pytestmark = pytest.mark.sim

LEADERS = {"OP17-039": 5000, "OP09-042": 5000}  # Rocks and Buggy: neither leader changes its own power
CABAJI = "ST25-002"  # 1000 printed; [Opponent's Turn] +5000


def test_power_counts_don_on_the_owners_turn_and_turn_effects_on_the_right_turn():
    result = run_games(RandomPolicy, n_games=3, extra_args=["-optcgMaxDecisions", "20000"])
    leaders_with_don = leaders_with_don_off_turn = cabaji_own_turn = 0
    for d in result.decisions:
        st = d.state
        if st["phase"] != "PlayerTurn_Action" or st["attacker"] is not None:
            continue  # outside battles, so no "during this battle" boosts
        for seat, p in enumerate(st["players"]):
            mine = seat == st["turn_player"]
            lead = p["leader"]
            if lead and lead["id"] in LEADERS:
                expected = LEADERS[lead["id"]] + (1000 * lead["don"] if mine else 0)
                assert lead["power"] == expected, (st["turn"], seat, lead)
                leaders_with_don += mine and lead["don"] > 0
                # DON stays attached through the other player's turn but adds nothing then (Rocks + 2 DON: 7000 on
                # Rocks's turn, 5000 on Buggy's)
                leaders_with_don_off_turn += not mine and lead["don"] > 0
            for c in p["characters"]:
                if c["id"] == CABAJI and mine:
                    # no +5000 on his own turn (Shiki's -3000 may lower him further)
                    assert c["power"] - 1000 * c["don"] <= 1000, (st["turn"], seat, c)
                    cabaji_own_turn += 1
    assert leaders_with_don > 0 and leaders_with_don_off_turn > 0, "a leader with DON was not seen on both turns"
    # saved games carry this, so ones from before the fix can be told apart and corrected
    assert all(d.state.get("power_on_owners_turn") is True for d in result.decisions)


def test_hand_cards_carry_the_counter_value_the_engine_adds():
    """Each hand card's "counter" is what using it as a counter adds (the engine's own value, conditions included:
    the 118 Rocks.D.Xebec has +2000 only while its owner's Characters have no Counter)."""
    result = run_games(RandomPolicy, n_games=4, extra_args=["-optcgMaxDecisions", "20000"])
    checked = 0
    ds = result.decisions
    for d, nxt in zip(ds, ds[1:]):
        st = d.state
        assert all("counter" in c for p in st["players"] for c in p["hand"])
        if st["phase"] != "Attack_WaitOnCounters" or st.get("effect") or nxt.game != d.game:
            continue
        nst = nxt.state
        if nst["phase"] != "Attack_WaitOnCounters" or nst.get("attacker") != st["attacker"]:
            continue
        hand = {c["uid"]: c for c in st["players"][d.actor]["hand"]}
        # the policy's pick is not in the record here; find the hand card that left between the two decisions
        gone = [c for uid, c in hand.items() if uid not in {x["uid"] for x in nst["players"][d.actor]["hand"]}]
        if len(gone) == 1 and gone[0]["counter"] > 0:
            assert nst["counter_amount"] - st["counter_amount"] == gone[0]["counter"], (gone[0], st["turn"])
            checked += 1
    assert checked > 0, "no counter card was used: nothing was checked"
