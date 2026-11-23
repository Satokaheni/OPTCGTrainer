"""Reading decisions out of a replay log (optcg_ai.logdecisions), on small made-up logs."""
from tests.test_logboard import Log as _Log

from optcg_ai.logdecisions import find_decisions

BLOCKER = [{"proc": {"Passive": True}, "steps": [{"effect": {"Blocker": True}}]}]
TRIGGER = [{"proc": {"Trigger": True}}]
DEFS = {
    "L1": {"cardPower": 5000, "cardCost": 0, "cardCounter": 0, "cardType": 0},
    "L2": {"cardPower": 5000, "cardCost": 0, "cardCounter": 0, "cardType": 0},
    "C1": {"cardPower": 3000, "cardCost": 2, "cardCounter": 1000, "cardType": 1},
    "C2": {"cardPower": 6000, "cardCost": 5, "cardCounter": 0, "cardType": 1},
    "B1": {"cardPower": 2000, "cardCost": 2, "cardCounter": 1000, "cardType": 1, "actionV3s": BLOCKER},
    "T1": {"cardPower": 0, "cardCost": 1, "cardCounter": 0, "cardType": 2, "actionV3s": TRIGGER},
    "J1": {"cardPower": 6000, "cardCost": 4, "cardCounter": 0, "cardType": 1, "characterName": "John",
           "actionV3s": [{"proc": {"Passive": True}, "steps": [{"effect": {"OpponentCanOnlyAttackMyName": True}}]}]},
    "R1": {"cardPower": 7000, "cardCost": 5, "cardCounter": 0, "cardType": 1,
           "actionV3s": [{"proc": {"Passive": True}, "steps": [{"effect": {"RushCharacters": True}}]}]},
    "A1": {"cardPower": 5000, "cardCost": 4, "cardCounter": 0, "cardType": 1,
           "actionV3s": [{"proc": {"Passive": True}, "steps": [{"effect": {"CanAttackActive": True}}]}]},
    "CB": {"cardPower": 4000, "cardCost": 4, "cardCounter": 0, "cardType": 1, "actionV3s": [
        {"proc": {"Passive": True, "AllyBaseCostOrMore": 5, "AllyCostCount": 2}, "steps": [{"effect": {"Blocker": True}}]}]},
    "CX": {"cardPower": 4000, "cardCost": 4, "cardCounter": 0, "cardType": 1, "actionV3s": [
        {"proc": {"Passive": True, "HandXOrLess": 3}, "steps": [{"effect": {"Blocker": True}}]}]},
    "LR": {"cardPower": 5000, "cardCost": 0, "cardCounter": 0, "cardType": 0, "cardCategories": [7]},
    "JR": {"cardPower": 6000, "cardCost": 4, "cardCounter": 0, "cardType": 1, "characterName": "John", "actionV3s": [
        {"proc": {"Passive": True, "Rested": True, "LeaderCategoryRequired": [7]},
         "steps": [{"effect": {"OpponentCanOnlyAttackMyName": True}}]}]},
    "EV": {"cardPower": 0, "cardCost": 1, "cardCounter": 0, "cardType": 2, "actionV3s": [
        {"proc": {"ActivateMain": True}, "steps": [{"effect": {"TrashSelf": True, "DonTap": 1}}]}]},
    "AB": {"cardPower": 4000, "cardCost": 3, "cardCounter": 0, "cardType": 1, "actionV3s": [
        {"proc": {"ActivateMain": True, "OncePerTurn": True}, "steps": [{"effect": {"DrawCards": 1}}]}]},
    "SD": {"cardPower": 3000, "cardCost": 3, "cardCounter": 0, "cardType": 1, "actionV3s": [
        {"proc": {"ActivateMain": True, "AvailableDon": 3, "Active": True},
         "steps": [{"effect": {"RestSelf": True, "DonTap": 3}}]}]},
    "LB": {"cardPower": 5000, "cardCost": 0, "cardCounter": 0, "cardType": 0, "actionV3s": [
        {"proc": {"ActivateMain": True}, "steps": [{"details": {"Required": True, "FullTargetsRequired": [0],
                                                                "HandXOrMore": 1},
                                                    "target": [{"TargetCount": 1, "HandCard": True, "FriendlyOnly": True}],
                                                    "effect": {"TrashCard": True, "DonTap": 1}}]}]},
    "PB": {"cardPower": 8000, "cardCost": 6, "cardCounter": 0, "cardType": 1, "actionV3s": [
        {"proc": {"Passive": True}, "steps": [{"effect": {"PassiveCantAttack": True}}]},
        {"proc": {"Passive": True, "LeaderNameRequired": ["Buggy"]},
         "steps": [{"target": [{"DeployedCharacter": True, "CostOrLess": 4, "CostOrMore": 3}],
                    "effect": {"FieldCantAttack": True}}]}]},
    "LG": {"cardPower": 5000, "cardCost": 0, "cardCounter": 0, "cardType": 0, "characterName": "Buggy"},
    "BO": {"cardPower": 6000, "cardCost": 6, "cardCounter": 0, "cardType": 1, "actionV3s": [
        {"proc": {"Passive": True, "MyHandTrashed": True}, "steps": [{"effect": {"HandCostChange": -3}}]}]},
    "OA": {"cardPower": 4000, "cardCost": 3, "cardCounter": 0, "cardType": 1, "actionV3s": [
        {"proc": {"OnPlay": True}, "steps": [{"effect": {"DrawCards": 1}}]},
        {"proc": {"ActivateMain": True, "OncePerTurn": True}, "steps": [{"effect": {"DrawCards": 1}}]}]},
    "RJ": {"cardPower": 6000, "cardCost": 4, "cardCounter": 0, "cardType": 1, "actionV3s": [
        {"proc": {"ActivateMain": True, "Active": True}, "steps": [{"effect": {"RestSelf": True, "DrawCards": 1}}]}]},
    "OD": {"cardPower": 6000, "cardCost": 5, "cardCounter": 0, "cardType": 1},
    "UB": {"cardPower": 6000, "cardCost": 4, "cardCounter": 0, "cardType": 1, "actionV3s": [
        {"proc": {"Passive": True}, "steps": [{"effect": {"Unblockable": True}}]}]},
    "KB": {"cardPower": 0, "cardCost": 1, "cardCounter": 0, "cardType": 1, "actionV3s": [
        {"proc": {"ActivateMain": True}, "steps": [{"details": {"Required": True, "FullTargetsRequired": [0]},
                                                    "target": [{"TargetCount": 2, "HandCard": True, "FriendlyOnly": True}],
                                                    "effect": {"SendToDeckBottom": True}}]}]},
    "Don": {"cardPower": 0, "cardCost": 0, "cardCounter": 0, "cardType": 4},
}


def name(cid):
    return f'X [<mark><link="{cid}">{cid}</link></mark>]'


class Log(_Log):
    def defender(self, owner, inst, mode="redirect"):
        self.lines.append(f"RZ1|DEFENDER|{self._n()}|{owner}|{inst}|{mode}")
        return self

    def combat(self, owner, attacker, target):
        self.lines.append(f"RZ1|COMBAT|{self._n()}|{owner}|{attacker}|{target}")
        return self

    def decisions(self, kind=None):
        return [d for d in find_decisions(self.lines, DEFS) if kind is None or d.kind == kind]


def _game(log):
    """Leaders, then seat 1's first turn under way."""
    log.move(1, "L1", 8, 0, 8, 0, inst=1).move(2, "L2", 8, 0, 8, 0, inst=2)
    log.move(1, "Don", 4, 0, 5, 0, inst=90).sem(1, "Log.DrawDon", i1=1)
    return log


def _taken(d):
    return d.actions[d.chosen]


def test_each_seat_s_mulligan_is_read_where_its_life_is_placed_or_its_hand_goes_back():
    log = Log()
    log.move(1, "L1", 8, 0, 8, 0, inst=1).move(2, "L2", 8, 0, 8, 0, inst=2)
    for k in range(5):
        log.move(1, "C1", 0, 0, 1, k, inst=10 + k)
    for k in range(5):
        log.move(2, "C1", 0, 0, 1, k, inst=20 + k)
    keep_at = len(log.lines)
    log.move(2, "C2", 0, 0, 3, 0, inst=30, vp=0, ve=0)  # seat 2 keeps: its life goes down
    back_at = len(log.lines)
    log.move(1, "C1", 1, 0, 0, 0, inst=10)  # seat 1 sends its hand back
    log.move(1, "C1", 0, 0, 1, 0, inst=10).move(1, "C2", 0, 0, 3, 0, inst=31, vp=0, ve=0)
    log.sem(1, "Log.Mulligan")
    two, one = log.decisions("mulligan")
    assert (two.seat, two.pos, _taken(two)["button"]) == (1, keep_at, "StartingHand_Keep")
    assert (one.seat, one.pos, _taken(one)["button"]) == (0, back_at, "StartingHand_Mulligan")
    assert [a["button"] for a in one.actions] == ["StartingHand_Keep", "StartingHand_Mulligan"]
    assert one.state["phase"] == "Start_WaitOnMulliganChoice" and one.state["actor"] == 0


def _rested_character(log, owner, cid, inst):
    log.move(owner, cid, 0, 0, 1, 0, inst=inst).move(owner, cid, 1, 0, 2, 0, inst=inst)
    return log.move(owner, cid, 2, 0, 2, 0, inst=inst, rested=1)


def test_an_attack_s_target_is_picked_after_the_attacker_rests_from_the_leader_and_rested_characters():
    log = _rested_character(_game(Log()), 2, "C1", 21)
    log.move(2, "C2", 0, 0, 1, 0, inst=22).move(2, "C2", 1, 0, 2, 1, inst=22)  # active: not a target
    log.move(1, "L1", 8, 0, 8, 0, inst=1, rested=1)
    at = len(log.lines)
    log.defender(2, 21).sem(1, "Log.Attack", name("L1"), name("C1"))
    [d] = log.decisions("target")
    assert (d.seat, d.pos, d.state["phase"], d.state["attacker"]) == (0, at, "Attack_SelectingTarget", 1)
    assert d.state["players"][0]["leader"]["rested"]
    assert d.actions == [{"kind": "click", "card": -2}, {"kind": "click", "card": -21}]
    assert _taken(d) == {"kind": "click", "card": -21}


def test_a_rested_only_attack_me_character_is_the_only_target():
    log = _rested_character(_game(Log()), 2, "J1", 21)
    log = _rested_character(log, 2, "C1", 22)
    log.move(1, "L1", 8, 0, 8, 0, inst=1, rested=1).defender(2, 21).sem(1, "Log.Attack", name("L1"), name("J1"))
    [d] = log.decisions("target")
    assert d.actions == [{"kind": "click", "card": -21}]


def test_a_rush_character_card_attacking_while_sick_can_t_target_the_leader():
    log = _rested_character(_game(Log()), 2, "C1", 21)
    log.move(1, "R1", 0, 0, 1, 0, inst=11).move(1, "R1", 1, 0, 2, 0, inst=11)
    log.move(1, "R1", 2, 0, 2, 0, inst=11, rested=1).defender(2, 21).sem(1, "Log.Attack", name("R1"), name("C1"))
    [d] = log.decisions("target")
    assert d.actions == [{"kind": "click", "card": -21}]


def test_a_can_attack_active_attacker_can_target_active_characters():
    log = _game(Log())
    log.move(2, "C1", 0, 0, 1, 0, inst=21).move(2, "C1", 1, 0, 2, 0, inst=21)
    log.move(1, "A1", 0, 0, 1, 0, inst=11).move(1, "A1", 1, 0, 2, 0, inst=11).sem(1, "Log.EndTurn")
    log.sem(2, "Log.EndTurn")
    log.move(1, "A1", 2, 0, 2, 0, inst=11, rested=1).defender(2, 21).sem(1, "Log.Attack", name("A1"), name("C1"))
    [d] = log.decisions("target")
    assert d.actions == [{"kind": "click", "card": -2}, {"kind": "click", "card": -21}]


def test_a_combat_line_names_the_target_too():
    log = _game(Log())
    log.move(1, "L1", 8, 0, 8, 0, inst=1, rested=1).combat(1, 1, 2).sem(1, "Log.Attack", name("L1"), name("L2"))
    [d] = log.decisions("target")
    assert _taken(d) == {"kind": "click", "card": -2}


def _attack_on_leader(log):
    log.move(1, "L1", 8, 0, 8, 0, inst=1, rested=1).defender(2, 2).sem(1, "Log.Attack", name("L1"), name("L2"))
    return log


def _blocker(log, inst=25):
    return log.move(2, "B1", 0, 0, 1, 0, inst=inst).move(2, "B1", 1, 0, 2, 0, inst=inst)


def test_a_block_is_read_from_the_blocker_s_rest_and_defender_line():
    log = _attack_on_leader(_blocker(_game(Log())))
    at = len(log.lines)
    log.move(2, "B1", 2, 0, 2, 0, inst=25, rested=1).defender(2, 25, "block").sem(2, "Log.Blocker", name("B1"))
    log.sem(0, "Log.CombatResult")
    [d] = log.decisions("block")
    assert (d.seat, d.pos, d.state["phase"], d.state["attacker"], d.state["defender"]) == \
        (1, at, "Attack_WaitOnBlocker", 1, -2)
    assert d.actions == [{"kind": "button", "button": "NoBlocker", "choice": -1}, {"kind": "click", "card": -25}]
    assert _taken(d) == {"kind": "click", "card": -25}


def test_no_block_line_before_the_battle_goes_on_means_no_blocker():
    log = _attack_on_leader(_blocker(_game(Log())))
    at = len(log.lines)
    log.sem(0, "Log.CombatResult")
    [d] = log.decisions("block")
    assert d.pos == at and _taken(d)["button"] == "NoBlocker"


def test_a_defending_character_s_field_update_before_the_block_line_is_not_a_block():
    log = _blocker(_game(Log()))
    log.move(2, "C1", 0, 0, 1, 0, inst=26).move(2, "C1", 1, 0, 2, 1, inst=26)
    log.move(2, "C1", 2, 1, 2, 1, inst=26, rested=1)
    _attack_on_leader(log)
    log.move(2, "C1", 2, 1, 2, 1, inst=26, rested=1, pd=-3000)  # an effect on another character
    at = len(log.lines)
    log.defender(2, 25, "block").move(2, "B1", 2, 0, 2, 0, inst=25, rested=1).sem(2, "Log.Blocker", name("B1"))
    log.sem(0, "Log.CombatResult")
    [d] = log.decisions("block")
    assert d.pos == at and _taken(d) == {"kind": "click", "card": -25}
    [resolve] = log.decisions("counter")
    assert resolve.state["defender"] == -25


def test_a_blocker_on_a_condition_blocks_only_while_it_holds():
    log = _game(Log())
    log.move(2, "CB", 0, 0, 1, 0, inst=25).move(2, "CB", 1, 0, 2, 0, inst=25)
    log.move(2, "C2", 0, 0, 1, 0, inst=26).move(2, "C2", 1, 0, 2, 1, inst=26)  # one cost-5 Character: not enough
    _attack_on_leader(log).sem(0, "Log.CombatResult")
    assert log.decisions("block") == []
    log.move(2, "C2", 0, 0, 1, 0, inst=27).move(2, "C2", 1, 0, 2, 2, inst=27)  # two
    log.move(1, "L1", 8, 0, 8, 0, inst=1).move(1, "L1", 8, 0, 8, 0, inst=1, rested=1).defender(2, 2)
    log.sem(1, "Log.Attack", name("L1"), name("L2")).sem(0, "Log.CombatResult")
    [d] = log.decisions("block")
    assert d.actions[1:] == [{"kind": "click", "card": -25}]


def test_a_blocker_on_a_condition_this_module_can_t_read_leaves_the_moves_unknown():
    log = _game(Log())
    log.move(2, "CX", 0, 0, 1, 0, inst=25).move(2, "CX", 1, 0, 2, 0, inst=25)
    _attack_on_leader(log).sem(0, "Log.CombatResult")
    [d] = log.decisions("block")
    assert (d.actions, d.chosen) == (None, None)


def test_an_only_attack_me_character_needs_its_leader_type():
    log = Log()
    log.move(1, "L1", 8, 0, 8, 0, inst=1).move(2, "LR", 8, 0, 8, 0, inst=2)
    log.move(1, "Don", 4, 0, 5, 0, inst=90).sem(1, "Log.DrawDon", i1=1)
    log = _rested_character(log, 2, "JR", 21)
    log = _rested_character(log, 2, "C1", 22)
    log.move(1, "L1", 8, 0, 8, 0, inst=1, rested=1).defender(2, 21).sem(1, "Log.Attack", name("L1"), name("JR"))
    [d] = log.decisions("target")
    assert d.actions == [{"kind": "click", "card": -21}]
    log2 = _rested_character(_game(Log()), 2, "JR", 21)  # leader L2 has no such type
    log2 = _rested_character(log2, 2, "C1", 22)
    log2.move(1, "L1", 8, 0, 8, 0, inst=1, rested=1).defender(2, 21).sem(1, "Log.Attack", name("L1"), name("JR"))
    [d2] = log2.decisions("target")
    assert len(d2.actions) == 3


def test_there_is_no_block_decision_without_an_active_blocker():
    log = _blocker(_game(Log()))
    log.move(2, "B1", 2, 0, 2, 0, inst=25, rested=1)
    _attack_on_leader(log).sem(0, "Log.CombatResult")
    assert log.decisions("block") == []


def test_each_counter_is_a_decision_where_it_is_logged_then_resolve_with_the_counter_amount_adding_up():
    log = _game(Log())
    log.move(2, "C1", 0, 0, 1, 0, inst=31).move(2, "C1", 0, 0, 1, 1, inst=32).move(2, "C2", 0, 0, 1, 2, inst=33)
    _attack_on_leader(log)
    at = [len(log.lines)]
    log.sem(2, "Log.Counter", name("C1"), i1=1000).move(2, "C1", 1, 1, 6, 0, inst=32)
    at.append(len(log.lines))
    log.sem(2, "Log.Counter", name("C1"), i1=1000).move(2, "C1", 1, 0, 6, 1, inst=31)
    at.append(len(log.lines))
    log.sem(0, "Log.CombatResult")
    first, second, last = log.decisions("counter")
    resolve = {"kind": "button", "button": "ResolveAttack", "choice": -1}
    assert [d.pos for d in (first, second, last)] == at
    assert [d.state["counter_amount"] for d in (first, second, last)] == [0, 1000, 2000]
    assert first.actions == [resolve, {"kind": "click", "card": -31}, {"kind": "click", "card": -32}]
    assert _taken(first) == {"kind": "click", "card": -32}
    assert second.actions == [resolve, {"kind": "click", "card": -31}] and _taken(second)["card"] == -31
    assert [c["uid"] for c in second.state["players"][1]["hand"]] == [-31, -33]  # the used one has left
    assert last.actions == [resolve] and _taken(last) == resolve
    assert last.state["phase"] == "Attack_WaitOnCounters" and last.seat == 1


RESOLVE = {"kind": "button", "button": "ResolveAttack", "choice": -1}


def _field_card(d, uid):
    return next((c for p in d.state["players"] for c in ([p["leader"]] if p["leader"] else []) + p["characters"]
                 if c["uid"] == uid), None)


def test_the_choice_to_stop_countering_comes_before_the_update_that_ends_the_battle_s_boost():
    """Ranked logs: a counter event's boost reaches the defender's field update, then the sim writes the defender again
    without it just before the result (the resolution's own line). The live sim shows the boost at that choice."""
    log = _attack_on_leader(_game(Log()))
    log.sem(2, "Log.CombatBuff", name("C1"), name("L2"), i1=2000).move(2, "L2", 8, 0, 8, 0, inst=2, pd=2000).chk(2)
    at = len(log.lines)
    log.move(2, "L2", 8, 0, 8, 0, inst=2).chk(2).sem(0, "Log.CombatResult")
    [last] = log.decisions("counter")
    assert last.pos == at and _taken(last) == RESOLVE
    assert _field_card(last, -2)["power"] == 7000


def test_the_boost_ends_after_a_character_counter_too():
    log = _game(Log())
    log.move(2, "C1", 0, 0, 1, 0, inst=31).move(2, "C1", 0, 0, 1, 1, inst=32)
    _attack_on_leader(log)
    log.sem(2, "Log.CombatBuff", name("C1"), name("L2"), i1=2000).move(2, "L2", 8, 0, 8, 0, inst=2, pd=2000)
    log.sem(2, "Log.Counter", name("C1"), i1=1000).move(2, "C1", 1, 1, 6, 0, inst=32).chk(2)
    at = len(log.lines)
    log.move(2, "L2", 8, 0, 8, 0, inst=2).chk(2).sem(0, "Log.CombatResult")
    last = log.decisions("counter")[-1]
    assert last.pos == at and _taken(last) == RESOLVE
    assert _field_card(last, -2)["power"] + last.state["counter_amount"] == 8000


def test_the_choice_to_stop_countering_comes_before_the_defender_is_knocked_out():
    log = _game(Log())
    log.move(2, "C1", 0, 0, 1, 0, inst=21).move(2, "C1", 1, 0, 2, 0, inst=21, rested=1)
    log.move(1, "L1", 8, 0, 8, 0, inst=1, rested=1).defender(2, 21).sem(1, "Log.Attack", name("L1"), name("C1"))
    at = len(log.lines)
    log.move(2, "C1", 2, 0, 6, 0, inst=21).chk(2).sem(0, "Log.CombatResult")
    [last] = log.decisions("counter")
    assert last.pos == at and _taken(last) == RESOLVE
    assert _field_card(last, -21)["power"] == 3000


def test_the_choice_not_to_block_comes_before_the_defender_is_knocked_out():
    log = _blocker(_game(Log()))
    log.move(2, "C1", 0, 0, 1, 1, inst=21).move(2, "C1", 1, 1, 2, 1, inst=21, rested=1)
    log.move(1, "L1", 8, 0, 8, 0, inst=1, rested=1).defender(2, 21).sem(1, "Log.Attack", name("L1"), name("C1"))
    at = len(log.lines)
    log.move(2, "C1", 2, 1, 6, 0, inst=21).chk(2).sem(0, "Log.CombatResult")
    [block] = log.decisions("block")
    assert block.pos == at and _taken(block) == {"kind": "button", "button": "NoBlocker", "choice": -1}
    assert _field_card(block, -21) is not None


def test_an_effect_s_own_update_of_the_card_it_names_belongs_to_the_effect():
    """A debuff right before the result lowers the card's power in the update that follows the effect's line; the
    choice still comes after it."""
    log = _attack_on_leader(_game(Log()))
    log.sem(1, "Log.ActionBuff", name("L1"), name("L2"), i1=-3000).move(2, "L2", 8, 0, 8, 0, inst=2, pd=-3000).chk(2)
    at = len(log.lines)
    log.sem(0, "Log.CombatResult")
    [last] = log.decisions("counter")
    assert last.pos == at and _field_card(last, -2)["power"] == 2000


def test_a_life_card_with_a_trigger_asks_its_owner_after_it_reaches_the_hand():
    log = _game(Log())
    log.move(2, "T1", 0, 0, 3, 0, inst=40, vp=0, ve=0)
    _attack_on_leader(log).sem(0, "Log.CombatResult").sem(0, "Log.LeaderHit", name("L2"), i1=1)
    log.move(2, "T1", 3, 0, 1, 0, inst=40, vp=0, ve=1)
    log.move(1, "L1", 8, 0, 8, 0, inst=1, rested=1, pd=0)  # a field update right after stays before the decision
    at = len(log.lines)
    log.sem(2, "Log.UseTrigger", name("T1"))
    [d] = log.decisions("trigger")
    assert (d.seat, d.pos, d.state["phase"]) == (1, at, "Life_ActivateTrigger")
    assert [a["button"] for a in d.actions] == ["NoTrigger", "Trigger"] and _taken(d)["button"] == "Trigger"


def test_a_life_card_without_a_trigger_asks_nothing():
    log = _game(Log())
    log.move(2, "C1", 0, 0, 3, 0, inst=40, vp=0, ve=0)
    _attack_on_leader(log).sem(0, "Log.CombatResult").sem(0, "Log.LeaderHit", name("L2"), i1=1)
    log.move(2, "C1", 3, 0, 1, 0, inst=40, vp=0, ve=1).sem(1, "Log.EndTurn")
    assert log.decisions("trigger") == []


# ---- main phase

END = {"kind": "end_turn"}


def _turn2(log, don=1):
    """Seat 1's second turn under way, with `don` active DON."""
    _game(log).sem(1, "Log.EndTurn").sem(2, "Log.DrawDon", i1=2).sem(2, "Log.EndTurn")
    for k in range(1, don):
        log.move(1, "Don", 4, 0, 5, k, inst=90 + k)
    return log.sem(1, "Log.DrawDon", i1=2)


def test_a_play_is_read_before_the_don_it_rests_with_the_moves_on_offer():
    log = _turn2(Log(), don=3)
    log.move(1, "C1", 0, 0, 1, 0, inst=11).move(1, "C2", 0, 0, 1, 1, inst=12)  # costs 2 and 5
    at = len(log.lines)
    log.move(1, "Don", 5, 0, 5, 0, inst=90, rested=1).move(1, "Don", 5, 1, 5, 1, inst=91, rested=1)
    log.sem(1, "Log.Deploy", name("C1")).move(1, "C1", 1, 0, 2, 0, inst=11)
    d = log.decisions("main")[-1]
    assert (d.seat, d.pos, d.state["phase"], d.state["players"][0]["don_active"]) == (0, at, "PlayerTurn_Action", 3)
    assert d.actions == [{"kind": "deploy", "card": 11}, {"kind": "attack", "card": 1}, {"kind": "attach", "target": 1},
                         END]
    assert _taken(d) == {"kind": "deploy", "card": 11}


def test_each_don_of_a_drag_is_a_decision_one_don_further_on():
    log = _turn2(Log(), don=3)
    at = len(log.lines)
    log.sem(1, "Log.AttachDonMulti", name("L1"), i1=2)
    second = len(log.lines) + 1
    log.move(1, "Don", 5, 0, 9, 9900, inst=90).move(1, "Don", 5, 0, 9, 9901, inst=91)
    one, two = log.decisions("main")[-2:]
    assert (one.pos, two.pos) == (at, second)
    assert [d.state["players"][0]["leader"]["don"] for d in (one, two)] == [0, 1]
    assert _taken(one) == _taken(two) == {"kind": "attach", "target": 1}


def test_an_attack_is_read_at_the_attacker_s_rest_and_only_able_attackers_are_offered():
    log = _turn2(Log())
    log.move(1, "C1", 0, 0, 1, 0, inst=11).move(1, "C1", 1, 0, 2, 0, inst=11)  # played this turn: sick
    at = len(log.lines)
    _attack_on_leader(log)
    d = log.decisions("main")[-1]
    assert d.pos == at
    assert d.actions == [{"kind": "attack", "card": 1}, {"kind": "attach", "target": 1},
                         {"kind": "attach", "target": 11}, END]
    assert _taken(d) == {"kind": "attack", "card": 1}


def test_nobody_attacks_on_turn_one():
    log = _game(Log()).sem(1, "Log.EndTurn")
    [d] = log.decisions("main")
    assert d.state["turn"] == 1 and not any(a["kind"] == "attack" for a in d.actions)


def test_a_character_kept_from_attacking_is_not_offered_until_it_is_restored():
    log = _turn2(Log())
    log.move(1, "C1", 0, 0, 1, 0, inst=11).move(1, "C1", 1, 0, 2, 0, inst=11).sem(1, "Log.EndTurn")
    log.sem(2, "Log.DrawDon").sem(2, "Log.DisableAttack", name("C9"), name("C1")).sem(2, "Log.EndTurn")
    log.sem(1, "Log.DrawDon").sem(1, "Log.RestoreAttack", name("C1")).sem(1, "Log.EndTurn")  # restored as it ends
    kept = log.decisions("main")[-1]
    assert {"kind": "attack", "card": 11} not in kept.actions and {"kind": "attack", "card": 1} in kept.actions
    log.sem(2, "Log.DrawDon").sem(2, "Log.EndTurn").sem(1, "Log.DrawDon").sem(1, "Log.EndTurn")
    assert {"kind": "attack", "card": 11} in log.decisions("main")[-1].actions


def test_ending_the_turn_is_a_decision_at_its_line():
    log = _turn2(Log())
    at = len(log.lines)
    log.sem(1, "Log.EndTurn")
    d = log.decisions("main")[-1]
    assert (d.seat, d.pos, _taken(d)) == (0, at, END)


def test_an_event_s_main_is_read_at_its_first_line_and_offered_while_its_don_is_there():
    log = _turn2(Log())
    log.move(1, "EV", 0, 0, 1, 0, inst=13)
    at = len(log.lines)
    log.sem(1, "Log.RestDon", name("EV"), i1=1).move(1, "Don", 5, 0, 5, 0, inst=90, rested=1)
    log.move(1, "EV", 1, 0, 6, 0, inst=13).sem(1, "Log.EndTurn")
    use, end = log.decisions("main")[-2:]
    assert use.pos == at and _taken(use) == {"kind": "ability", "card": 13, "choice": 0}
    log2 = _turn2(Log())
    log2.move(1, "Don", 5, 0, 5, 0, inst=90, rested=1).move(1, "EV", 0, 0, 1, 0, inst=13).sem(1, "Log.EndTurn")
    assert not any(a["kind"] == "ability" for a in log2.decisions("main")[-1].actions)  # no DON for it


def test_a_field_ability_whose_draw_is_logged_first_starts_at_the_draw_and_is_offered_once_per_turn():
    log = _turn2(Log())
    log.move(1, "AB", 0, 0, 1, 0, inst=14).move(1, "AB", 1, 0, 2, 0, inst=14)
    at = len(log.lines)
    log.move(1, "C1", 0, 0, 1, 0, inst=15).sem(1, "Log.ActionDrawCard", name("AB"), i1=1).sem(1, "Log.EndTurn")
    use, end = log.decisions("main")[-2:]
    assert use.pos == at and _taken(use) == {"kind": "ability", "card": 14, "choice": 0}
    assert {"kind": "ability", "card": 14, "choice": 0} not in end.actions


def test_an_ability_named_by_a_card_with_two_copies_out_gets_no_label():
    log = _turn2(Log())
    log.move(1, "AB", 0, 0, 1, 0, inst=14).move(1, "AB", 1, 0, 2, 0, inst=14)
    log.move(1, "AB", 0, 0, 1, 0, inst=16).move(1, "AB", 1, 0, 2, 1, inst=16)
    log.move(1, "C1", 0, 0, 1, 0, inst=15).sem(1, "Log.ActionDrawCard", name("AB"), i1=1)
    use = log.decisions("main")[-1]
    assert use.actions is not None and use.chosen is None


def test_no_character_is_offered_for_play_after_the_lock_line():
    log = _turn2(Log(), don=3)
    log.move(1, "C1", 0, 0, 1, 0, inst=11).sem(1, "Log.CantPlayAnyCharactersToField").sem(1, "Log.EndTurn")
    assert {"kind": "deploy", "card": 11} not in log.decisions("main")[-1].actions


def test_an_ability_that_needs_available_don_is_offered_only_with_that_much_active_don():
    for don, offered in ((2, False), (3, True)):
        log = _turn2(Log(), don=don)
        log.move(1, "SD", 0, 0, 1, 0, inst=14).move(1, "SD", 1, 0, 2, 0, inst=14).sem(1, "Log.EndTurn")
        assert ({"kind": "ability", "card": 14, "choice": 0} in log.decisions("main")[-1].actions) is offered


def test_a_leader_ability_that_needs_full_targets_is_still_offered():
    log = Log()
    log.move(1, "LB", 8, 0, 8, 0, inst=1).move(2, "L2", 8, 0, 8, 0, inst=2)
    log.move(1, "Don", 4, 0, 5, 0, inst=90).sem(1, "Log.DrawDon", i1=1)
    log.move(1, "C1", 0, 0, 1, 0, inst=11).sem(1, "Log.EndTurn")
    assert {"kind": "ability", "card": 1, "choice": 0} in log.decisions("main")[-1].actions


def test_the_attacker_s_own_ability_after_its_battle_is_a_new_decision():
    log = _turn2(Log())
    log.move(1, "AB", 0, 0, 1, 0, inst=14).move(1, "AB", 1, 0, 2, 0, inst=14).sem(1, "Log.EndTurn")
    log.sem(2, "Log.DrawDon").sem(2, "Log.EndTurn").sem(1, "Log.DrawDon")
    log.move(1, "AB", 2, 0, 2, 0, inst=14, rested=1).defender(2, 2).sem(1, "Log.Attack", name("AB"), name("L2"))
    log.sem(0, "Log.CombatResult")
    at = len(log.lines)
    log.move(1, "C1", 0, 0, 1, 0, inst=15).sem(1, "Log.ActionDrawCard", name("AB"), i1=1)
    use = log.decisions("main")[-1]
    assert use.pos == at and _taken(use) == {"kind": "ability", "card": 14, "choice": 0}


def test_resting_don_for_a_card_s_ability_is_a_new_use_even_right_after_its_last_one():
    log = Log()
    log.move(1, "LB", 8, 0, 8, 0, inst=1).move(2, "L2", 8, 0, 8, 0, inst=2)
    log.move(1, "Don", 4, 0, 5, 0, inst=90).sem(1, "Log.DrawDon", i1=1)
    log.move(1, "C1", 0, 0, 1, 0, inst=11).move(1, "C1", 0, 0, 1, 1, inst=12)
    log.sem(1, "Log.RestDon", name("LB"), i1=1).move(1, "C1", 1, 0, 6, 0, inst=11)
    log.sem(1, "Log.ActionTrashCard", name("LB"), name("C1"))
    at = len(log.lines)
    log.sem(1, "Log.RestDon", name("LB"), i1=1)
    uses = [d for d in log.decisions("main") if d.chosen is not None and _taken(d)["kind"] == "ability"]
    assert [d.pos for d in uses][-1] == at


def _turn2_with(log, leader2):
    log.move(1, "L1", 8, 0, 8, 0, inst=1).move(2, leader2, 8, 0, 8, 0, inst=2)
    log.move(1, "Don", 4, 0, 5, 0, inst=90).sem(1, "Log.DrawDon", i1=1).sem(1, "Log.EndTurn")
    return log.sem(2, "Log.DrawDon", i1=2).sem(2, "Log.EndTurn").sem(1, "Log.DrawDon", i1=2)


def test_a_card_that_can_t_attack_is_not_offered_and_its_field_rule_stops_cost_3_or_4_attackers():
    for leader2, stopped in (("LG", True), ("L2", False)):
        log = Log()
        log.move(2, "PB", 0, 0, 1, 0, inst=21).move(2, "PB", 1, 0, 2, 0, inst=21)
        log.move(1, "AB", 0, 0, 1, 0, inst=14).move(1, "AB", 1, 0, 2, 0, inst=14)  # cost 3
        log.move(1, "C2", 0, 0, 1, 0, inst=15).move(1, "C2", 1, 0, 2, 1, inst=15)  # cost 5
        log = _turn2_with(log, leader2).sem(1, "Log.EndTurn")
        moves = log.decisions("main")[-1].actions
        assert ({"kind": "attack", "card": 14} not in moves) is stopped
        assert {"kind": "attack", "card": 15} in moves
        log.sem(2, "Log.DrawDon").sem(2, "Log.EndTurn")
        assert {"kind": "attack", "card": -21} not in log.decisions("main")[-1].actions


def test_a_hand_cost_cut_after_an_effect_trashes_from_the_hand_makes_the_card_playable_that_turn():
    log = _turn2(Log(), don=3)
    log.move(1, "BO", 0, 0, 1, 0, inst=16).move(1, "C1", 0, 0, 1, 1, inst=17).sem(1, "Log.EndTurn")
    assert {"kind": "deploy", "card": 16} not in log.decisions("main")[-1].actions
    log.sem(2, "Log.DrawDon").sem(2, "Log.EndTurn").sem(1, "Log.DrawDon")
    log.move(1, "C1", 1, 1, 6, 0, inst=17).sem(1, "Log.ActionTrashCard", name("AB"), name("C1"))
    log.sem(1, "Log.EndTurn")
    assert {"kind": "deploy", "card": 16} in log.decisions("main")[-1].actions
    log.sem(2, "Log.DrawDon").sem(2, "Log.EndTurn").sem(1, "Log.DrawDon").sem(1, "Log.EndTurn")
    assert {"kind": "deploy", "card": 16} not in log.decisions("main")[-1].actions  # only that turn


def test_a_turn_with_no_don_left_to_draw_still_has_its_main_phase():
    log = _turn2(Log(), don=2).sem(1, "Log.EndTurn").sem(2, "Log.DrawDon").sem(2, "Log.EndTurn")
    log.sem(1, "Log.DrawCard", i1=1)  # the DON deck is empty: no DON line this turn
    at = len(log.lines)
    log.sem(1, "Log.AttachDonMulti", name("L1"), i1=1).move(1, "Don", 5, 0, 9, 9900, inst=90)
    d = log.decisions("main")[-1]
    assert d.pos == at and _taken(d) == {"kind": "attach", "target": 1}


def test_end_of_turn_restore_lines_come_after_the_end_turn_choice():
    log = _turn2(Log())
    at = len(log.lines)
    log.sem(1, "Log.RestoreAttack", name("C1")).sem(1, "Log.RestoreSilence", name("C1")).sem(1, "Log.EndTurn")
    d = log.decisions("main")[-1]
    assert d.pos == at and _taken(d) == END


def test_a_play_onto_a_full_field_is_read_at_its_don_before_the_swapped_character_s_trash_line():
    log = _turn2(Log(), don=2)
    for k in range(5):
        log.move(1, "C1", 0, 0, 1, 0, inst=30 + k).move(1, "C1", 1, 0, 2, k, inst=30 + k)
    log.move(1, "C1", 0, 0, 1, 0, inst=11)
    at = len(log.lines)
    log.move(1, "Don", 5, 0, 5, 0, inst=90, rested=1).move(1, "Don", 5, 1, 5, 1, inst=91, rested=1)
    log.sem(1, "Log.TrashCard", name("C1")).sem(1, "Log.Deploy", name("C1"))
    log.move(1, "C1", 2, 0, 6, 0, inst=30).move(1, "C1", 1, 0, 2, 4, inst=11)
    d = log.decisions("main")[-1]
    assert d.pos == at and _taken(d) == {"kind": "deploy", "card": 11}


def test_the_end_turn_choice_comes_before_the_turn_s_board_printouts_and_expiring_buffs():
    log = _turn2(Log())
    log.move(1, "C1", 0, 0, 1, 0, inst=11).move(1, "C1", 1, 0, 2, 0, inst=11)
    log.move(1, "C1", 2, 0, 2, 0, inst=11, pd=2000)  # a buff until the end of the turn
    at = len(log.lines)
    log.lines += ["[P1] Hand: []", "[P1] Board: [C1]", "[P1] Trash: []", "[P1] Life: 0"]
    log.move(1, "C1", 2, 0, 2, 0, inst=11, pd=0).sem(1, "Log.EndTurn")
    d = log.decisions("main")[-1]
    assert d.pos == at and _taken(d) == END
    assert d.state["players"][0]["characters"][0]["power"] == 5000  # 3000 + the buff, still on


def test_an_ability_right_after_its_card_is_played_counts_when_the_card_has_no_on_play():
    log = _turn2(Log(), don=3)
    log.move(1, "AB", 0, 0, 1, 0, inst=14)
    log.move(1, "Don", 5, 0, 5, 0, inst=90, rested=1).sem(1, "Log.Deploy", name("AB")).move(1, "AB", 1, 0, 2, 0, inst=14)
    at = len(log.lines)
    log.move(1, "C1", 0, 0, 1, 0, inst=15).sem(1, "Log.ActionDrawCard", name("AB"), i1=1)
    use = log.decisions("main")[-1]
    assert use.pos == at and _taken(use) == {"kind": "ability", "card": 14, "choice": 0}


def test_an_on_play_right_after_its_card_is_played_is_no_ability():
    log = _turn2(Log(), don=3)
    log.move(1, "OA", 0, 0, 1, 0, inst=14)
    log.move(1, "Don", 5, 0, 5, 0, inst=90, rested=1).sem(1, "Log.Deploy", name("OA")).move(1, "OA", 1, 0, 2, 0, inst=14)
    log.move(1, "C1", 0, 0, 1, 0, inst=15).sem(1, "Log.ActionDrawCard", name("OA"), i1=1)
    assert _taken(log.decisions("main")[-1])["kind"] == "deploy"



def test_the_turn_s_draw_logged_after_its_line_is_not_the_start_of_an_ability():
    log = Log()
    log.move(1, "LB", 8, 0, 8, 0, inst=1).move(2, "L2", 8, 0, 8, 0, inst=2)
    log.move(1, "Don", 4, 0, 5, 0, inst=90).sem(1, "Log.DrawDon", i1=1).sem(1, "Log.EndTurn")
    log.sem(2, "Log.DrawDon").sem(2, "Log.EndTurn")
    log.move(1, "C1", 0, 0, 1, 0, inst=11)
    log.sem(1, "Log.DrawCard", i1=1).move(1, "C1", 0, 0, 1, 1, inst=12)  # the turn's draw comes after its line
    at = len(log.lines)
    log.sem(1, "Log.RestDon", name("LB"), i1=1)
    use = log.decisions("main")[-1]
    assert use.pos == at and _taken(use) == {"kind": "ability", "card": 1, "choice": 0}


def test_a_second_copy_using_its_ability_right_after_the_first_is_its_own_decision():
    log = _turn2(Log())
    log.move(1, "RJ", 0, 0, 1, 0, inst=14).move(1, "RJ", 1, 0, 2, 0, inst=14)
    log.move(1, "RJ", 0, 0, 1, 0, inst=16).move(1, "RJ", 1, 0, 2, 1, inst=16).sem(1, "Log.EndTurn")
    log.sem(2, "Log.DrawDon").sem(2, "Log.EndTurn").sem(1, "Log.DrawDon")
    first = len(log.lines)
    log.move(1, "C1", 0, 0, 1, 0, inst=15).sem(1, "Log.ActionDrawCard", name("RJ"), i1=1)
    log.sem(1, "Log.SetOtherRest", name("RJ"), name("RJ")).move(1, "RJ", 2, 0, 2, 0, inst=14, rested=1)
    second = len(log.lines)
    log.move(1, "C1", 0, 0, 1, 0, inst=17).sem(1, "Log.ActionDrawCard", name("RJ"), i1=1)
    log.sem(1, "Log.SetOtherRest", name("RJ"), name("RJ")).move(1, "RJ", 2, 1, 2, 1, inst=16, rested=1)
    uses = [d for d in log.decisions("main") if d.pos in (first, second)]
    assert [d.pos for d in uses] == [first, second]
    assert _taken(uses[1]) == {"kind": "ability", "card": 16, "choice": 0}


def test_the_copy_that_rests_for_its_ability_is_the_one_that_used_it_and_its_later_steps_are_no_new_use():
    log = _turn2(Log())
    log.move(1, "RJ", 0, 0, 1, 0, inst=14).move(1, "RJ", 1, 0, 2, 0, inst=14)
    log.move(1, "RJ", 0, 0, 1, 0, inst=16).move(1, "RJ", 1, 0, 2, 1, inst=16).sem(1, "Log.EndTurn")
    log.sem(2, "Log.DrawDon").sem(2, "Log.EndTurn").sem(1, "Log.DrawDon")
    first = len(log.lines)
    log.move(1, "C1", 0, 0, 1, 0, inst=15).sem(1, "Log.ActionDrawCard", name("RJ"), i1=1)
    log.sem(1, "Log.SetOtherRest", name("RJ"), name("RJ")).move(1, "RJ", 2, 1, 2, 1, inst=16, rested=1)
    log.move(1, "C1", 1, 0, 6, 0, inst=15).sem(1, "Log.ActionTrashCard", name("RJ"), name("C1"))
    uses = [d for d in log.decisions("main") if d.pos >= first]
    assert [d.pos for d in uses] == [first] and _taken(uses[0]) == {"kind": "ability", "card": 16, "choice": 0}


def test_a_line_that_names_the_card_it_moves_is_never_that_card_s_ability():
    log = _turn2(Log(), don=3)
    log.move(1, "EV", 0, 0, 1, 0, inst=13).move(1, "EV", 0, 0, 1, 1, inst=18).move(1, "EV", 1, 1, 6, 0, inst=18)
    log.move(1, "OA", 0, 0, 1, 0, inst=14)
    log.move(1, "Don", 5, 0, 5, 0, inst=90, rested=1).sem(1, "Log.Deploy", name("OA")).move(1, "OA", 1, 1, 2, 0, inst=14)
    log.sem(1, "Log.DrawFromTrash", name("EV")).move(1, "EV", 6, 0, 1, 1, inst=18)  # OA's On Play
    assert _taken(log.decisions("main")[-1])["kind"] == "deploy"


def test_an_attacker_granted_unblockable_leaves_the_defender_no_block_to_choose():
    log = _blocker(_game(Log()))
    log.sem(1, "Log.ActionGrantUnblockable", name("EV"), name("L1"))
    _attack_on_leader(log).sem(0, "Log.CombatResult")
    assert log.decisions("block") == []


def test_an_always_unblockable_attacker_leaves_the_defender_no_block_to_choose():
    log = _blocker(_turn2(Log()))
    log.move(1, "UB", 0, 0, 1, 0, inst=14).move(1, "UB", 1, 0, 2, 0, inst=14).sem(1, "Log.EndTurn")
    log.sem(2, "Log.DrawDon").sem(2, "Log.EndTurn").sem(1, "Log.DrawDon")
    log.move(1, "UB", 2, 0, 2, 0, inst=14, rested=1).defender(2, 2).sem(1, "Log.Attack", name("UB"), name("L2"))
    log.sem(0, "Log.CombatResult")
    assert log.decisions("block") == []


def test_a_character_that_cannot_be_rested_cannot_attack_or_block_until_its_owner_s_next_turn_ends():
    log = _turn2(Log())
    log.move(1, "C1", 0, 0, 1, 0, inst=11).move(1, "C1", 1, 0, 2, 0, inst=11)
    log.move(1, "B1", 0, 0, 1, 0, inst=12).move(1, "B1", 1, 0, 2, 1, inst=12).sem(1, "Log.EndTurn")
    log.sem(2, "Log.DrawDon").sem(2, "Log.DisableRest", name("OD"), name("C1"))
    log.sem(2, "Log.DisableRest", name("OD"), name("B1"))
    log.move(2, "L2", 8, 0, 8, 0, inst=2, rested=1).defender(1, 1).sem(2, "Log.Attack", name("L2"), name("L1"))
    log.sem(0, "Log.CombatResult").sem(2, "Log.EndTurn")
    assert log.decisions("block") == []
    log.sem(1, "Log.DrawDon").sem(1, "Log.EndTurn")
    assert {"kind": "attack", "card": 11} not in log.decisions("main")[-1].actions
    log.sem(2, "Log.DrawDon").sem(2, "Log.EndTurn").sem(1, "Log.DrawDon").sem(1, "Log.EndTurn")
    assert {"kind": "attack", "card": 11} in log.decisions("main")[-1].actions


def test_an_ability_whose_first_step_needs_n_hand_cards_is_offered_only_with_them():
    for hand, offered in ((1, False), (2, True)):
        log = _turn2(Log())
        log.move(1, "KB", 0, 0, 1, 0, inst=14).move(1, "KB", 1, 0, 2, 0, inst=14)
        for k in range(hand):
            log.move(1, "C1", 0, 0, 1, k, inst=20 + k)
        log.sem(1, "Log.EndTurn")
        assert ({"kind": "ability", "card": 14, "choice": 0} in log.decisions("main")[-1].actions) is offered


def test_a_trigger_left_unused_does_not_hide_the_next_play_s_don():
    log = _turn2(Log(), don=3)
    log.move(1, "C1", 0, 0, 1, 0, inst=11)
    log.move(2, "T1", 0, 0, 3, 0, inst=40, vp=0, ve=0)
    _attack_on_leader(log).sem(0, "Log.CombatResult").sem(0, "Log.LeaderHit", name("L2"), i1=1)
    log.move(2, "T1", 3, 0, 1, 0, inst=40, vp=0, ve=1)
    at = len(log.lines)
    log.move(1, "Don", 5, 0, 5, 0, inst=90, rested=1).move(1, "Don", 5, 1, 5, 1, inst=91, rested=1)
    log.sem(1, "Log.Deploy", name("C1")).move(1, "C1", 1, 0, 2, 0, inst=11)
    [trigger] = log.decisions("trigger")
    play = log.decisions("main")[-1]
    assert trigger.pos == at and _taken(trigger)["button"] == "NoTrigger"
    assert play.pos == at and _taken(play) == {"kind": "deploy", "card": 11}
