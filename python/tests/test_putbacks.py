import base64

from optcg_ai.putbacks import with_put_backs

FINALIZE = {"kind": "button", "button": "FinalizeTopDeck", "choice": -1}


def _sem(name):
    return f"RZ1|SEM|500|1|{base64.b64encode(name.encode()).decode()}|"


def _to_bottom(card):
    return f"RZ1|501|1|{card}|0|30|0|0|0|0|0|0|0|1"


def _to_top(card):
    return f"RZ1|501|1|{card}|0|29|0|30|0|0|0|0|0|1"


def _card(uid, cid):
    return {"uid": uid, "id": cid, "power": 0, "cost": 1, "rested": False, "face_up": True, "don": 0, "sick": False,
            "silenced": False}


def _game(shown, direction, moved, mover=_to_bottom):
    state = {"turn": 3, "turn_player": 0, "actor": 0, "phase": "PlayerTurn_Action", "shown": shown,
             "effect": {"card": 99, "step": 2}, "players": [{"deck": 31}, {"deck": 40}]}
    finalize = {"by": "human", "step": 5, "actor": 0, "state": state, "log": ["x", _sem(direction), "[You] Placing"],
                "actions": [FINALIZE], "chosen": 0}
    after = {"by": "human", "step": 6, "actor": 0, "state": {**state, "shown": []},
             "log": [mover(c) for c in moved] + ["RZ1|CHK|1"], "actions": [{"kind": "end_turn"}], "chosen": 0}
    return [finalize, after]


A, B, C = _card(1, "A"), _card(2, "B"), _card(3, "C")


def clicks(*uids):
    return [{"kind": "click", "card": u} for u in uids]


def test_his_bottom_order_becomes_a_pick_then_finalize():
    moves = _game([A, B, C], "Log.TopDeckToBottom", ["C", "A", "B"])
    out = with_put_backs(moves)
    pick, fin, after = out
    assert pick["state"]["shown"] == [A, B, C] and pick["state"]["placed"] == 0 and pick["state"]["to_top"] is False
    assert pick["actions"] == [FINALIZE, *clicks(1, 2, 3)] and pick["chosen"] == 3
    assert fin["state"]["shown"] == [C, A, B] and fin["state"]["placed"] == 1
    assert fin["actions"] == [FINALIZE, *clicks(1, 2)] and fin["chosen"] == 0
    assert pick["log"] == moves[0]["log"] and fin["log"] == [] and pick.get("rebuilt") and fin.get("rebuilt")
    assert after == moves[1]
    assert moves[0]["state"]["shown"] == [A, B, C] and "placed" not in moves[0]["state"]  # saved game untouched


def test_on_top_the_last_card_moved_is_the_one_he_put_first():
    out = with_put_backs(_game([A, B], "Log.TopDeckToTop", ["A", "B"], mover=_to_top))  # B ends on top
    pick, fin, _ = out
    assert pick["state"]["to_top"] is True and pick["actions"][pick["chosen"]] == {"kind": "click", "card": 2}
    assert fin["state"]["shown"] == [B, A] and fin["actions"] == [FINALIZE] and fin["chosen"] == 0


def test_keeping_the_order_as_laid_out_is_one_finalize():
    fin, _ = with_put_backs(_game([A, B, C], "Log.TopDeckToBottom", ["A", "B", "C"]))
    assert fin["state"]["placed"] == 0 and fin["actions"] == [FINALIZE, *clicks(1, 2, 3)] and fin["chosen"] == 0


def test_copies_of_one_card_are_matched_in_order():
    p, q, r = _card(10, "OP16-056"), _card(20, "OP16-056"), _card(30, "OP09-056")
    pick, fin, _ = with_put_backs(_game([p, q, r], "Log.TopDeckToBottom", ["OP09-056", "OP16-056", "OP16-056"]))
    assert pick["actions"][pick["chosen"]] == {"kind": "click", "card": 30}
    assert fin["state"]["shown"] == [r, p, q]


def test_moves_that_dont_fit_the_shown_cards_leave_the_game_as_saved():
    moves = _game([A, B, C], "Log.TopDeckToBottom", ["A", "Z", "C"])
    assert with_put_backs(moves) == moves


def test_the_ais_put_backs_are_not_his():
    moves = _game([A, B, C], "Log.TopDeckToBottom", ["C", "A", "B"])
    moves[0]["by"] = "ai"
    assert with_put_backs(moves) == moves


def test_his_games_feed_imitation_with_both_rebuilds():
    from optcg_ai.dondrags import MainPhaseRules
    from optcg_ai.imitation import his_moves
    moves = _game([A, B, C], "Log.TopDeckToBottom", ["C", "A", "B"])
    rules = MainPhaseRules(frozenset(), frozenset(), {})
    out = his_moves(list(reversed(moves)), rules)  # sorted by step first
    assert [m.get("rebuilt", False) for m in out] == [True, True, False]
