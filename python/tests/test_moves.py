"""The moves the AI is offered: the bridge's legal moves minus ones that can't help in this matchup (Rocks vs Buggy):
- DON attached to a card that can't attack now (DON only adds power to an attack; it can be attached later, right
  before the card attacks);
- counters once the attack is already stopped, or when every counter in hand together can't stop it;
- a "+N power during this battle" boost on one of its own cards that is not in the battle;
- an attack that can never win: weaker than everything it could hit, with no [When Attacking] effect, nothing that
  boosts it when it attacks, and no use in being rested (Captain John); and, for such an attacker, a target it can't
  beat.
Each cut applies only when neither deck has a card that gives the cut move another use."""
from optcg_ai.cards import load_deck
from optcg_ai.moves import Cuts, cuts_for, offered
from tests.conftest import REPO

ALL = Cuts(attach=True, counters=True, boosts=True, attacks=True)


def deck(name):
    return load_deck(REPO / "decks" / f"{name}.txt")


def card(uid, cid, power, rested=False, counter=None, don=0):
    c = {"uid": uid, "id": cid, "power": power, "cost": 0, "rested": rested, "face_up": True, "don": don,
         "sick": False, "silenced": False}
    if counter is not None:
        c["counter"] = counter
    return c


def state(phase="PlayerTurn_Action", turn_player=0, actor=0, attacker=None, defender=None, counter_amount=0,
          effect=None, rocks=None, buggy=None, rocks_hand=(), buggy_hand=()):
    """Seat 0 Rocks, seat 1 Buggy."""
    rocks = rocks or [card(1, "OP17-039", 5000)]
    buggy = buggy or [card(-1, "OP09-042", 5000)]
    return {"turn": 5, "turn_player": turn_player, "actor": actor, "phase": phase, "counter_amount": counter_amount,
            "attacker": attacker, "defender": defender, "effect": effect, "shown": [], "action_choices": [],
            "power_on_owners_turn": True,
            "players": [{"leader": rocks[0], "characters": rocks[1:], "hand": list(rocks_hand), "stage": [], "trash": [],
                         "life": []},
                        {"leader": buggy[0], "characters": buggy[1:], "hand": list(buggy_hand), "stage": [],
                         "trash": [], "life": []}]}


# --- DON -------------------------------------------------------------------------------------------------------------

# the leader (uid 1) can attack; uid 5 is rested (it already attacked), uid 6 was played this turn
DON_ACTIONS = [{"kind": "attack", "card": 1}, {"kind": "attach", "target": 1}, {"kind": "attach", "target": 5},
               {"kind": "attach", "target": 6}, {"kind": "deploy", "card": 40}, {"kind": "end_turn"}]
DON_STATE = state(rocks=[card(1, "OP17-039", 5000), card(5, "OP17-045", 4000, rested=True), card(6, "OP17-050", 2000)])


def test_don_is_offered_only_for_cards_that_can_attack_now():
    assert offered(DON_STATE, DON_ACTIONS, Cuts(attach=True)) == [0, 1, 4, 5]


def test_every_move_is_offered_without_cuts():
    assert offered(DON_STATE, DON_ACTIONS, Cuts()) == list(range(len(DON_ACTIONS)))


def test_a_weak_attacker_still_gets_don_to_become_a_real_one():
    # Streusen (2000) can't beat Buggy's 5000 leader, so its attack is not offered; DON on it still is (4 DON make
    # it 6000), or Rocks could never build an attack out of it
    st = state(rocks=[card(1, "OP17-039", 5000), card(7, "OP17-050", 2000)])
    actions = [{"kind": "attack", "card": 7}, {"kind": "attach", "target": 7}, {"kind": "end_turn"}]
    assert offered(st, actions, ALL) == [1, 2]


# --- counters --------------------------------------------------------------------------------------------------------

RESOLVE = {"kind": "button", "button": "ResolveAttack"}


def counter_window(defender_power, attack_power, counter_amount=0, hand=()):
    """Buggy's leader attacks Rocks's leader; Rocks (seat 0) chooses counters."""
    return state(phase="Attack_WaitOnCounters", turn_player=1, actor=0, attacker=-1, defender=1,
                 counter_amount=counter_amount, rocks=[card(1, "OP17-039", defender_power)],
                 buggy=[card(-1, "OP09-042", attack_power)], rocks_hand=hand)


HAND = [card(30, "OP17-055", 0, counter=0), card(31, "OP08-051", 2000, counter=1000)]  # an event (+2000), Buckin (+1000)
COUNTERS = [RESOLVE, {"kind": "click", "card": 30}, {"kind": "click", "card": 31}]


def test_no_more_counters_once_the_attack_is_stopped():
    # 7000 (after one event) against a 5000 attacker: a second counter changes nothing (Zach's 9k-on-a-5k)
    assert offered(counter_window(7000, 5000, hand=HAND), COUNTERS, ALL) == [0]
    # counter cards already added count too: 5000 + 1000 against 5000 is stopped (ties go to the attacker)
    assert offered(counter_window(5000, 5000, counter_amount=1000, hand=HAND), COUNTERS, ALL) == [0]


def test_no_counters_when_all_of_them_together_cant_stop_the_attack():
    # 8000 into 5000 with +2000 and +1000 in hand: 8000 at most, still a hit
    assert offered(counter_window(5000, 8000, hand=HAND), COUNTERS, ALL) == [0]


def test_counters_are_offered_while_they_can_still_stop_the_attack():
    assert offered(counter_window(5000, 7000, hand=HAND), COUNTERS, ALL) == [0, 1, 2]
    assert offered(counter_window(5000, 5000, hand=HAND), COUNTERS, ALL) == [0, 1, 2]


def test_saved_games_without_counter_values_only_lose_counters_after_the_attack_is_stopped():
    old = [card(30, "OP17-055", 0), card(31, "OP08-051", 2000)]  # saved before hand cards carried "counter"
    assert offered(counter_window(5000, 8000, hand=old), COUNTERS, ALL) == [0, 1, 2]
    assert offered(counter_window(7000, 5000, hand=old), COUNTERS, ALL) == [0]


# --- "during this battle" boosts -------------------------------------------------------------------------------------

def boost_pick(defender):
    """Rocks's +2000 event (uid 30) picks its target while Buggy's leader attacks `defender`."""
    st = state(phase="Attack_WaitOnCounters", turn_player=1, actor=0, attacker=-1, defender=defender,
               effect={"card": 30, "step": 0, "targets": []},
               rocks=[card(1, "OP17-039", 5000), card(2, "OP17-044", 6000, rested=True), card(3, "OP17-045", 4000)],
               rocks_hand=[card(30, "OP17-055", 0, counter=0)])
    actions = [{"kind": "button", "button": "SelectFriendlyTargets"}, {"kind": "click", "card": 1},
               {"kind": "click", "card": 2}, {"kind": "click", "card": 3}]
    return st, actions


def test_a_battle_boost_goes_only_on_the_card_in_the_battle():
    st, actions = boost_pick(defender=2)  # Captain John is attacked: the +2000 can't go on the leader or Kyo
    assert offered(st, actions, ALL) == [0, 2]
    st, actions = boost_pick(defender=1)
    assert offered(st, actions, ALL) == [0, 1]


def test_a_boost_outside_a_battle_is_left_alone():
    st, actions = boost_pick(defender=2)
    st["attacker"] = st["defender"] = None
    assert offered(st, actions, ALL) == [0, 1, 2, 3]


# --- attacks ---------------------------------------------------------------------------------------------------------

def test_an_attack_weaker_than_every_target_is_not_offered():
    # Streusen 2000 and Kyo 4000 into a 5000 leader with no rested Characters to hit instead
    st = state(rocks=[card(1, "OP17-039", 5000), card(2, "OP17-050", 2000), card(3, "OP17-045", 4000)])
    actions = [{"kind": "attack", "card": 2}, {"kind": "attack", "card": 3}, {"kind": "end_turn"}]
    assert offered(st, actions, ALL) == [2]


def test_an_attack_that_can_beat_some_target_is_offered():
    # a rested 1000 Cabaji (on Rocks's turn: 1000 + his +5000 = 6000) and a rested 2000 Mr.3 to hit
    st = state(rocks=[card(1, "OP17-039", 5000), card(2, "OP17-050", 2000)],
               buggy=[card(-1, "OP09-042", 5000), card(-2, "ST25-002", 6000, rested=True), card(-3, "OP09-056", 2000, rested=True)])
    assert offered(st, [{"kind": "attack", "card": 2}, {"kind": "end_turn"}], ALL) == [0, 1]
    # an active Character can't be attacked, so it doesn't count
    st["players"][1]["characters"][1]["rested"] = False
    assert offered(st, [{"kind": "attack", "card": 2}, {"kind": "end_turn"}], ALL) == [1]


def test_attacks_kept_for_their_effects():
    # Rocks's leader draws when it attacks (and Newgate adds +3000), Shiki's [When Attacking] gives -3000, and
    # Captain John is worth resting: all keep their attacks into a 7000 leader
    st = state(rocks=[card(1, "OP17-039", 5000), card(2, "OP17-048", 5000), card(3, "OP17-044", 6000)],
               buggy=[card(-1, "OP09-042", 7000)])
    actions = [{"kind": "attack", "card": 1}, {"kind": "attack", "card": 2}, {"kind": "attack", "card": 3},
               {"kind": "end_turn"}]
    assert offered(st, actions, ALL) == [0, 1, 2, 3]


def test_a_leader_with_no_boost_loses_a_hopeless_attack():
    # Buggy's 5000 leader into Rocks's 6000 leader: nothing in Buggy's list adds power when it attacks
    st = state(turn_player=1, actor=1, rocks=[card(1, "OP17-039", 6000)], buggy=[card(-1, "OP09-042", 5000)])
    assert offered(st, [{"kind": "attack", "card": -1}, {"kind": "end_turn"}], ALL) == [1]


def test_a_leader_boosted_when_it_attacks_keeps_its_attack():
    # with a "When your Leader ... attacks" card on its field (Newgate's kind of effect) the same attack stays
    st = state(turn_player=1, actor=1, rocks=[card(1, "OP17-039", 6000)],
               buggy=[card(-1, "OP09-042", 5000), card(-5, "OP17-040", 8000)])
    assert offered(st, [{"kind": "attack", "card": -1}, {"kind": "end_turn"}], ALL) == [0, 1]


def target_pick(attacker, targets):
    """Rocks (seat 0) picks the target for `attacker`'s attack; `targets` are Buggy's leader and characters."""
    st = state(phase="Attack_SelectingTarget", attacker=attacker["uid"],
               rocks=[card(1, "OP17-039", 5000), *([attacker] if attacker["uid"] != 1 else [])], buggy=targets)
    if attacker["uid"] == 1:
        st["players"][0]["leader"] = attacker
    return st, [{"kind": "click", "card": t["uid"]} for t in targets]


def test_a_target_the_attacker_cant_beat_is_not_offered():
    # Streusen (2000) may attack because a rested 1000 is there to beat, but not then pick the 5000 leader (40 games
    # of rocks_v3@100: all 29 of Rocks's attacks into higher power went past a weaker target like this)
    st, actions = target_pick(card(7, "OP17-050", 2000), [card(-1, "OP09-042", 5000), card(-3, "OP09-056", 1000, rested=True)])
    assert offered(st, actions, ALL) == [1]


def test_a_target_of_equal_power_is_offered():
    # ties go to the attacker
    st, actions = target_pick(card(3, "OP17-045", 5000), [card(-1, "OP09-042", 5000), card(-3, "OP09-056", 6000, rested=True)])
    assert offered(st, actions, ALL) == [0]


def test_an_attacker_that_can_change_the_battle_keeps_every_target():
    # Shiki's [When Attacking] -3000 lands after the pick: the rested 7000 can become 4000
    st, actions = target_pick(card(2, "OP17-048", 5000), [card(-3, "EB05-021", 7000, rested=True),
                                                         card(-4, "OP09-056", 2000, rested=True)])
    assert offered(st, actions, ALL) == [0, 1]


def test_a_drawing_leader_and_a_resting_john_still_pick_a_target_they_can_beat():
    # the Rocks leader draws and Captain John is rested whatever they hit (their attacks are kept for that), so a
    # target they can't beat only gives up the hit (40 games of rocks_v3@100: 14 such picks)
    targets = [card(-1, "OP09-042", 5000), card(-3, "EB05-021", 7000, rested=True)]
    st, actions = target_pick(card(1, "OP17-039", 5000), targets)
    assert offered(st, actions, ALL) == [0]
    st, actions = target_pick(card(4, "OP17-044", 6000), targets)
    assert offered(st, actions, ALL) == [0]


def test_with_no_target_it_can_beat_an_attack_kept_for_its_effect_keeps_every_target():
    st, actions = target_pick(card(1, "OP17-039", 5000), [card(-1, "OP09-042", 7000), card(-3, "EB05-021", 6000, rested=True)])
    assert offered(st, actions, ALL) == [0, 1]


def test_targets_are_left_alone_without_the_attack_cut():
    st, actions = target_pick(card(7, "OP17-050", 2000), [card(-1, "OP09-042", 5000), card(-3, "OP09-056", 1000, rested=True)])
    assert offered(st, actions, Cuts(attach=True, counters=True, boosts=True)) == [0, 1]


# --- which cuts apply ------------------------------------------------------------------------------------------------

def test_every_cut_applies_to_rocks_against_buggy():
    assert cuts_for([deck("rocks"), deck("buggy_user")]) == ALL


def test_a_deck_with_don_conditions_keeps_every_don_move():
    # Luffy's list has [DON!! x1] cards (power or effects that need DON attached)
    assert not cuts_for([deck("rocks"), deck("luffy_rg")]).attach
