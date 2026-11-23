import copy

from optcg_ai.cardtext import CardText
from optcg_ai.dondrags import Drag, MainPhaseRules, learn_rules, rebuild_drags, trailing_drags, with_drags
from optcg_ai.imitation import HumanGameRecord

BUGGY_DRAG = '[You] Attach 3 Don to Buggy [<mark><link="OP09-042">OP09-042</link></mark>] (3 Total)'
MOHJI_DRAG = '[You] Attach 2 Don to Mohji [<mark><link="ST25-002">ST25-002</link></mark>] (2 Total)'
DON_MOVE = "RZ1|576|1|Don|5|7|9|9900|1|1|0|0|0|117"
CHECK = "RZ1|CHK|576|1|25|10|5|3|0|9|7|0|1|1"
ATTACH_SEM = "RZ1|SEM|575|1|TG9nLkF0dGFjaERvbk11bHRp|QnVnZ3kgWzxtYXJrPjxsaW5rPSJPUDA5LTA0MiI+T1AwOS0wNDI8L2xpbms+PC9tYXJrPl0=||3|3"
BEFORE = 'Rocks D. Xebec [<mark><link="OP17-039">OP17-039</link></mark>] hit for 1 damage'


def test_a_drag_at_the_end_of_the_log_is_read():
    log = [BEFORE, ATTACH_SEM, BUGGY_DRAG, DON_MOVE, CHECK, DON_MOVE, CHECK, DON_MOVE, CHECK]
    assert trailing_drags(log) == [Drag(count=3, card_id="OP09-042", total=3)]


def test_two_drags_in_a_row_are_read_in_order():
    log = [BEFORE, BUGGY_DRAG, DON_MOVE, CHECK, MOHJI_DRAG, DON_MOVE, CHECK]
    assert trailing_drags(log) == [Drag(3, "OP09-042", 3), Drag(2, "ST25-002", 2)]


def test_no_drag_reads_as_none_found():
    assert trailing_drags([BEFORE, CHECK]) == []


def test_anything_else_after_a_drag_makes_it_unreadable():
    played = '[You] Deployed Mohji [<mark><link="ST25-002">ST25-002</link></mark>]'
    assert trailing_drags([BUGGY_DRAG, DON_MOVE, played]) is None
    assert trailing_drags([BUGGY_DRAG, "RZ1|577|1|ST25-002|1|2|0|150|1|1|0|0|0|9"]) is None


def test_the_opponents_attaches_are_not_his():
    rocks = '[Opponent] Attach 2 Don to Shiki [<mark><link="OP17-041">OP17-041</link></mark>] (2 Total)'
    assert trailing_drags([rocks, DON_MOVE]) == []


def _card(uid, cid, power, cost=0, don=0, rested=False):
    return {"uid": uid, "id": cid, "power": power, "cost": cost, "rested": rested, "face_up": True, "don": don,
            "sick": False, "silenced": False}


def after_buggy_drag():
    """His main phase right after dragging 3 DON onto his leader: no active DON left."""
    me = {"leader": _card(1, "OP09-042", 8000, don=3),
          "characters": [_card(130, "ST25-002", 1000, cost=5), _card(370, "EB05-021", 7000, cost=9, rested=True)],
          "stage": [],
          "hand": [_card(480, "OP09-057", 0, cost=1), _card(150, "ST25-002", 1000, cost=4),
                   _card(110, "ST25-001", 5000, cost=2)],
          "life": [], "trash": [], "deck": 30, "don_deck": 0, "don_active": 0, "don_rested": 7}
    opp = {"leader": _card(-1, "OP17-039", 5000), "characters": [], "stage": [], "hand": [], "life": [],
           "trash": [], "deck": 30, "don_deck": 0, "don_active": 0, "don_rested": 10}
    state = {"turn": 5, "turn_player": 0, "actor": 0, "phase": "PlayerTurn_Action", "counter_amount": 0,
             "effect": None, "attacker": None, "defender": None, "shown": [], "action_choices": [],
             "players": [me, opp], "power_on_owners_turn": True}
    actions = [{"kind": "attack", "card": 1}, {"kind": "attack", "card": 130}, {"kind": "end_turn"}]
    return state, actions


RULES = MainPhaseRules(deployable=frozenset({"ST25-002", "ST25-001"}), hand_abilities=frozenset({("OP09-057", 0)}),
                       field_ability_don={})


def test_each_don_of_a_drag_becomes_its_own_attach_from_the_board_before_it():
    state, actions = after_buggy_drag()
    out = rebuild_drags(state, actions, [Drag(3, "OP09-042", 3)], RULES)
    assert [s["players"][0]["leader"]["don"] for s, _, _ in out] == [0, 1, 2]
    assert [s["players"][0]["leader"]["power"] for s, _, _ in out] == [5000, 6000, 7000]
    assert [s["players"][0]["don_active"] for s, _, _ in out] == [3, 2, 1]
    for s, offered, chosen in out:
        assert offered[chosen] == {"kind": "attach", "target": 1}
    assert state["players"][0]["leader"]["don"] == 3  # the saved board is left as it was


def test_the_moves_before_each_don_are_listed_in_the_bridges_order():
    state, actions = after_buggy_drag()
    (_, three, _), (_, two, _), (_, one, _) = rebuild_drags(state, actions, [Drag(3, "OP09-042", 3)], RULES)
    attach = [{"kind": "attach", "target": 1}, {"kind": "attach", "target": 130}, {"kind": "attach", "target": 370}]
    # hand first (plays it can now afford), then leader and characters, then DON, then end turn
    assert three == [{"kind": "ability", "card": 480, "choice": 0}, {"kind": "deploy", "card": 110},
                     {"kind": "attack", "card": 1}, {"kind": "attack", "card": 130}, *attach, {"kind": "end_turn"}]
    assert two == [{"kind": "ability", "card": 480, "choice": 0}, {"kind": "deploy", "card": 110},
                   {"kind": "attack", "card": 1}, {"kind": "attack", "card": 130}, *attach, {"kind": "end_turn"}]
    assert one == [{"kind": "ability", "card": 480, "choice": 0},
                   {"kind": "attack", "card": 1}, {"kind": "attack", "card": 130}, *attach, {"kind": "end_turn"}]


def test_a_play_missing_after_the_drag_for_another_reason_stays_missing():
    """A card he could still afford but wasn't offered is blocked by something else (a lock): no DON brings it back."""
    state, actions = after_buggy_drag()
    state["players"][0]["don_active"] = 2  # 2 left after the drag: the cost-2 ST25-001 was affordable yet not offered
    out = rebuild_drags(state, actions, [Drag(3, "OP09-042", 3)], RULES)
    assert all({"kind": "deploy", "card": 110} not in offered for _, offered, _ in out)


def test_a_field_ability_that_rests_don_comes_back_when_enough_don_was_active():
    state, actions = after_buggy_drag()
    rules = MainPhaseRules(deployable=frozenset(), hand_abilities=frozenset(), field_ability_don={("ST25-002", 1): 3})
    out = rebuild_drags(state, actions, [Drag(3, "OP09-042", 3)], rules)
    ability = {"kind": "ability", "card": 130, "choice": 1}
    assert [ability in offered for _, offered, _ in out] == [True, False, False]
    assert out[0][1].index(ability) == out[0][1].index({"kind": "attack", "card": 130}) + 1  # right after its attack


def test_a_drag_onto_one_of_two_identical_cards_is_skipped():
    state, actions = after_buggy_drag()
    me = state["players"][0]
    me["characters"].append(_card(140, "ST25-002", 3000, cost=5, don=2))
    me["characters"][0]["don"], me["characters"][0]["power"] = 2, 3000
    assert rebuild_drags(state, actions, [Drag(2, "ST25-002", 2)], RULES) is None


def test_counts_that_dont_fit_the_board_are_skipped():
    state, actions = after_buggy_drag()
    assert rebuild_drags(state, actions, [Drag(3, "OP09-042", 4)], RULES) is None  # leader shows 3, not 4


def test_two_drags_rebuild_back_to_front():
    state, actions = after_buggy_drag()
    me = state["players"][0]
    me["characters"][0]["don"], me["characters"][0]["power"] = 2, 3000
    me["leader"]["don"], me["leader"]["power"] = 1, 6000
    out = rebuild_drags(state, actions, [Drag(1, "OP09-042", 1), Drag(2, "ST25-002", 2)], RULES)
    assert [offered[chosen]["target"] for _, offered, chosen in out] == [1, 130, 130]
    assert [s["players"][0]["don_active"] for s, _, _ in out] == [3, 2, 1]


def test_rules_are_learned_from_what_the_games_offered():
    state, actions = after_buggy_drag()
    before = copy.deepcopy(state)
    before["players"][0]["don_active"] = 5
    offered = [{"kind": "ability", "card": 480, "choice": 0}, {"kind": "deploy", "card": 150},
               {"kind": "ability", "card": 130, "choice": 1}, {"kind": "attack", "card": 1}, {"kind": "end_turn"}]
    moves = [{"by": "human", "step": 1, "actor": 0, "state": before, "log": [], "actions": offered, "chosen": 3}]
    rec = HumanGameRecord(game=1, human_seat=0, first=0, decks={0: "buggy_user", 1: "rocks"}, winner=0, reason="win",
                          moves=moves)
    texts = {"ST25-002": CardText("ST25-002", "Mohji", [], "[On Play] Draw 1 card. [Activate: Main] You may rest 2 of "
                                                         "your DON!! cards and this Character: K.O. up to 1.", "")}
    rules = learn_rules([rec], texts)
    assert rules.deployable == frozenset({"ST25-002"})
    assert rules.hand_abilities == frozenset({("OP09-057", 0)})
    assert rules.field_ability_don == {("ST25-002", 1): 2}


def test_his_moves_get_the_rebuilt_attaches_in_front_of_them():
    state, actions = after_buggy_drag()
    log = [BEFORE, BUGGY_DRAG, DON_MOVE, CHECK]
    moves = [{"by": "ai", "step": 1, "actor": 1, "state": state, "log": ["x"], "actions": actions, "chosen": 0},
             {"by": "human", "step": 2, "actor": 0, "state": state, "log": log, "actions": actions, "chosen": 0}]
    out = with_drags(moves, RULES)
    assert [m["by"] for m in out] == ["ai", "human", "human", "human", "human"]
    assert [m.get("rebuilt", False) for m in out] == [False, True, True, True, False]
    assert out[1]["log"] == log and out[2]["log"] == [] and out[4]["log"] == []  # the tracker sees each line once
    assert out[4] == {**moves[1], "log": []}
    assert with_drags([moves[0]], RULES) == [moves[0]]


LOCK = "[You] Can't Play Characters to Field!"


def _drag_after(earlier_log: list[str], earlier_turn: int):
    state, actions = after_buggy_drag()
    earlier = {"by": "ai", "step": 1, "actor": 1, "state": {**state, "turn": earlier_turn}, "log": earlier_log,
               "actions": actions, "chosen": 0}
    m = {"by": "human", "step": 2, "actor": 0, "state": state, "log": [BUGGY_DRAG, DON_MOVE], "actions": actions,
         "chosen": 0}
    return [earlier, m]


def test_no_plays_come_back_while_he_cant_play_characters_this_turn():
    """Alvida's play ends with "you cannot play Character cards during this turn": with no DON left after the drag,
    nothing on the board after it shows the lock, the log line does."""
    out = with_drags(_drag_after([LOCK], earlier_turn=5), RULES)
    rebuilt = [m for m in out if m.get("rebuilt")]
    assert len(rebuilt) == 3 and all(a["kind"] != "deploy" for m in rebuilt for a in m["actions"])


def test_last_turns_lock_is_over():
    out = with_drags(_drag_after([LOCK], earlier_turn=3), RULES)
    assert any(a["kind"] == "deploy" for m in out if m.get("rebuilt") for a in m["actions"])


def test_his_recorded_single_attach_is_not_rebuilt_again():
    """A one-DON attach he made the normal way is already a decision of its own; its log line lands in the next
    move's log, ahead of any drag after it."""
    state, actions = after_buggy_drag()
    me = state["players"][0]
    me["characters"][0]["don"], me["characters"][0]["power"] = 1, 2000
    single = '[You] Attach 1 Don to Mohji [<mark><link="ST25-002">ST25-002</link></mark>] (1 Total)'
    first = {"by": "human", "step": 1, "actor": 0, "state": state,
             "actions": [{"kind": "attach", "target": 130}], "chosen": 0, "log": []}
    only_single = {"by": "human", "step": 2, "actor": 0, "state": state, "log": [single, DON_MOVE],
                   "actions": actions, "chosen": 0}
    assert with_drags([first, only_single], RULES) == [first, only_single]
    then_drag = {**only_single, "log": [single, DON_MOVE, BUGGY_DRAG, DON_MOVE]}
    out = with_drags([first, then_drag], RULES)
    assert [m.get("rebuilt", False) for m in out] == [False, True, True, True, False]
    assert all(m["state"]["players"][0]["characters"][0]["don"] == 1 for m in out[1:4])
