"""The misplays Zach listed after his first batch, counted over recorded games, pinned to what his 6 games showed
(2026-11-07): Rocks put DON on cards that had already attacked or couldn't attack, attacked into higher power,
countered when it couldn't save the life, and gave Linlin's +1000 to its leader while his attack hit a character."""
from pathlib import Path

from optcg_ai.imitation import HumanGameStore
from optcg_ai.misplays import alvida_checks, count_misplays, final_hit_shortfalls

RECS = HumanGameStore(Path(__file__).resolve().parent / "fixtures" / "human_games_v1").load_all()


def AI(r):
    return 1 - r.human_seat


def HIM(r):
    return r.human_seat


def test_rocks_misplays_in_his_first_batch():
    c = count_misplays(RECS, AI)
    assert (c["don_after_attack"], c["don_on_new_character"], c["attaches"]) == (6, 5, 22)
    # 9 lower at the declaration; in 5 the leader took Newgate's +3000 (5000 -> 8000) before counters
    assert (c["attack_into_higher_power"], c["attacks"]) == (4, 36)
    # judged by the outcome of each battle Rocks countered in: 14 of 19 still took the hit, e.g. his 7000 Alvida into
    # 5000 + the 118 Rocks's 2000 (ties hit) or his 8000 leader into 5000 + 2000; that Rocks never saw his DON
    assert (c["counter_cant_save"], c["battles_countered"]) == (14, 19)
    assert (c["counter_after_safe"], c["counters_played"]) == (0, 21)
    # Linlin's +1000 to the leader while a character was attacked (twice), and a [Counter] event's +2000 on Captain
    # John while the leader was attacked (game 1000005, turn 5)
    assert (c["boost_outside_battle"], c["battle_boosts"]) == (3, 7)


def test_his_own_play_in_the_same_games():
    c = count_misplays(RECS, HIM)
    assert (c["don_after_attack"], c["attack_into_higher_power"], c["counter_cant_save"]) == (0, 0, 0)  # his one
    # "higher power" attack had DON that made it even
    assert (c["attaches"], c["attacks"]) == (9, 52)
    # his counters: 14 in 13 battles, every one of them saved, none played after the attack was stopped
    assert (c["counter_cant_save"], c["battles_countered"], c["counter_after_safe"], c["counters_played"]) == (0, 13, 0, 14)


def test_alvida_in_his_games():
    a = alvida_checks(RECS, HIM)
    assert (a["offered"], a["taken"]) == (16, 15)
    assert (a["discarded"], a["in_hand_at_discard"]) == (1, 33)


def test_only_effects_that_remove_characters_count_as_removal():
    from optcg_ai.misplays import _removes
    assert _removes("k.o. up to 1 of your opponent's characters with a cost of 4 or less.")
    assert _removes("[main] place up to 2 characters with a cost of 6 or less at the bottom of the owner's deck in any order.")
    assert _removes("[main] you may rest 5 of your don!! cards: return up to 1 character with a cost of 6 or less to the owner's hand.")
    assert not _removes("[on k.o.] draw 1 card.")
    assert not _removes("this character cannot be k.o.'d in battle.")


def test_alvida_chance_does_not_depend_on_move_order():
    import copy
    import torch
    from optcg_ai.cards import CardDB, load_deck
    from optcg_ai.misplays import chance_on_his_alvida_picks
    from optcg_ai.model import PolicyValueNet
    from optcg_ai.train import REPO
    db = CardDB.from_dump(REPO / "data" / "cards_dump.jsonl")
    decks = {n: load_deck(REPO / "decks" / f"{n}.txt") for n in ("rocks", "buggy_user")}
    torch.manual_seed(0)
    net = PolicyValueNet(db.size, d=16, layers=1, heads=2)
    shuffled = copy.deepcopy(RECS[0])
    shuffled.moves.reverse()
    assert chance_on_his_alvida_picks(net, [shuffled], db, decks) == chance_on_his_alvida_picks(net, [RECS[0]], db, decks)


def _attack_record(power_at_counters: int | None):
    """Rocks's 5000 leader (seat 0) attacks Cabaji, 6000 on Rocks's turn. At the counter step the leader has
    `power_at_counters` (8000 with Newgate's +3000), or the record never reaches that step (None)."""
    from optcg_ai.imitation import HumanGameRecord

    def card(uid, cid, power):
        return {"uid": uid, "id": cid, "power": power, "cost": 0, "rested": False, "face_up": True, "don": 0,
                "sick": False, "silenced": False}

    def state(phase, actor, leader_power=5000, defender=None):
        return {"turn": 3, "turn_player": 0, "actor": actor, "phase": phase, "counter_amount": 0, "effect": None,
                "attacker": 1 if phase != "PlayerTurn_Action" else None, "defender": defender, "shown": [],
                "action_choices": [], "power_on_owners_turn": True,
                "players": [{"leader": card(1, "OP17-039", leader_power), "characters": []},
                            {"leader": card(-1, "OP09-042", 5000), "characters": [card(-2, "ST25-002", 6000)]}]}

    moves = [{"by": "ai", "step": 0, "actor": 0, "state": state("PlayerTurn_Action", 0), "log": [],
              "actions": [{"kind": "attack", "card": 1}, {"kind": "end_turn"}], "chosen": 0},
             {"by": "ai", "step": 1, "actor": 0, "state": state("Attack_SelectingTarget", 0), "log": [],
              "actions": [{"kind": "click", "card": -1}, {"kind": "click", "card": -2}], "chosen": 1}]
    if power_at_counters is not None:
        moves.append({"by": "human", "step": 2, "actor": 1, "log": [], "chosen": 0,
                      "state": state("Attack_WaitOnCounters", 1, leader_power=power_at_counters, defender=-2),
                      "actions": [{"kind": "button", "button": "ResolveAttack"}]})
    return HumanGameRecord(game=1, human_seat=1, first=0, decks={0: "rocks", 1: "buggy_user"}, winner=0, reason="win",
                           moves=moves)


def test_an_attack_its_own_when_attacking_boost_lifts_to_the_target_is_not_into_higher_power():
    # Zach: with Newgate on the field Rocks can attack 5000 into 6000 and take +3000 (5000 -> 8000)
    assert count_misplays([_attack_record(8000)], AI)["attack_into_higher_power"] == 0
    assert count_misplays([_attack_record(5000)], AI)["attack_into_higher_power"] == 1
    assert count_misplays([_attack_record(None)], AI)["attack_into_higher_power"] == 1


def _counter_record(battles):
    """Buggy's leader (seat 1) attacks Rocks's leader (seat 0) once per entry of `battles`: (attacker power, Rocks's
    events played in order, life lost). Each event's +2000 goes on the leader; the last "take the hit" step is forced,
    so it is not recorded (as in real games). Life afterwards tells whether the hit landed."""
    from optcg_ai.imitation import HumanGameRecord

    def card(uid, cid, power):
        return {"uid": uid, "id": cid, "power": power, "cost": 0, "rested": False, "face_up": True, "don": 0,
                "sick": False, "silenced": False, "counter": 0}

    def state(phase, actor, attack, defence, life, effect=None, attacker=-1, defender=1, hand=()):
        return {"turn": turn, "turn_player": 1, "actor": actor, "phase": phase, "counter_amount": 0, "effect": effect,
                "attacker": attacker, "defender": defender, "shown": [], "action_choices": [],
                "power_on_owners_turn": True,
                "players": [{"leader": card(1, "OP17-039", defence), "characters": [], "hand": list(hand),
                             "life": [card(100 + k, "OP17-045", 4000) for k in range(life)]},
                            {"leader": card(-1, "OP09-042", attack), "characters": [], "hand": [], "life": []}]}

    moves, life, step = [], 4, 0
    for turn, (attack, events, lost) in enumerate(battles, start=2):  # one battle per turn (an attacker attacks once)
        defence = 5000
        hand = [card(30 + k, "OP17-055", 0) for k in range(len(events))]
        for k in range(len(events)):
            st = state("Attack_WaitOnCounters", 0, attack, defence, life, hand=hand[k:])
            moves.append({"by": "ai", "step": step, "actor": 0, "state": st, "log": [], "chosen": 1,
                          "actions": [{"kind": "button", "button": "ResolveAttack"}, {"kind": "click", "card": 30 + k}]})
            st = state("Attack_WaitOnCounters", 0, attack, defence, life, effect={"card": 30 + k, "step": 0, "targets": []},
                       hand=hand[k + 1:])
            moves.append({"by": "ai", "step": step + 1, "actor": 0, "state": st, "log": [], "chosen": 1,
                          "actions": [{"kind": "button", "button": "SelectFriendlyTargets"}, {"kind": "click", "card": 1}]})
            defence += 2000
            step += 2
        life -= lost
        st = state("PlayerTurn_Action", 1, attack, 5000, life, attacker=None, defender=None)
        moves.append({"by": "human", "step": step, "actor": 1, "state": st, "log": [], "chosen": 0,
                      "actions": [{"kind": "end_turn"}]})
        step += 1
    return HumanGameRecord(game=1, human_seat=1, first=1, decks={0: "rocks", 1: "buggy_user"}, winner=1, reason="win",
                           moves=moves)


def test_counters_are_judged_by_whether_the_hit_landed():
    # 7000 into 5000 saved by one event; 8000 into 5000 with one event (7000) hit anyway; 5000 into 5000 with two
    # events, the second played at 7000 against 5000 (Zach's 9k on a 5k swing)
    c = count_misplays([_counter_record([(7000, ["e"], 0), (8000, ["e"], 1), (5000, ["e", "e"], 0)])], AI)
    assert (c["counter_cant_save"], c["battles_countered"]) == (1, 3)
    assert (c["counter_after_safe"], c["counters_played"]) == (1, 4)


def record_with_final_battle(atk=6000, dfn=5000, counter=0, rocks_life=0, rocks_lost=True, counters=None,
                             rocks_decides=True, then_turn_ends=False):
    """Rocks (seat 0) vs Buggy (seat 1). Buggy's leader attacks Rocks's leader on turn 5. Rocks's counter decisions
    come from `counters`, a list of (defender power, counter_amount) at each of its decisions (default one:
    `dfn`, `counter`); with `rocks_decides=False` only Buggy's own decision is recorded. The winner is Buggy
    when `rocks_lost`, else Rocks."""
    from optcg_ai.imitation import HumanGameRecord

    def card(uid, cid, power):
        return {"uid": uid, "id": cid, "power": power, "cost": 0, "rested": False, "face_up": True, "don": 0,
                "sick": False, "silenced": False, "counter": 0}

    def state(phase, actor, defence=5000, counter_amount=0, attacker=-1, defender=1):
        return {"turn": 5, "turn_player": 1, "actor": actor, "phase": phase, "counter_amount": counter_amount,
                "effect": None, "attacker": attacker, "defender": defender, "shown": [], "action_choices": [],
                "power_on_owners_turn": True,
                "players": [{"leader": card(1, "OP17-039", defence), "characters": [], "hand": [],
                             "life": [card(100 + k, "OP17-045", 4000) for k in range(rocks_life)]},
                            {"leader": card(-1, "OP09-042", atk), "characters": [], "hand": [], "life": []}]}

    moves = [{"by": "human", "step": 0, "actor": 1, "state": state("PlayerTurn_Action", 1, attacker=None, defender=None),
              "log": [], "chosen": 0, "actions": [{"kind": "attack", "card": -1}]}]
    if rocks_decides:
        for k, (d, c) in enumerate(counters or [(dfn, counter)]):
            moves.append({"by": "ai", "step": 1 + k, "actor": 0, "state": state("Attack_WaitOnCounters", 0, d, c),
                          "log": [], "chosen": 0,
                          "actions": [{"kind": "button", "button": "ResolveAttack"}, {"kind": "click", "card": 30}]})
    if then_turn_ends:  # the battle was saved: play goes on, the game ends some other way
        moves.append({"by": "human", "step": 50, "actor": 1, "log": [], "chosen": 0, "actions": [{"kind": "end_turn"}],
                      "state": state("PlayerTurn_Action", 1, attacker=None, defender=None)})
    return HumanGameRecord(game=1, human_seat=1, first=1, decks={0: "rocks", 1: "buggy_user"},
                           winner=1 if rocks_lost else 0, reason="win", moves=moves)


def test_a_final_hit_loss_is_counted_with_its_shortfall():
    rec = record_with_final_battle(atk=6000, dfn=5000, counter=0, rocks_life=0, rocks_lost=True)
    assert count_misplays([rec], AI)["final_hit_losses"] == 1
    assert final_hit_shortfalls([rec], AI) == [2000]


def test_a_win_or_a_saved_hit_is_not_counted():
    won = record_with_final_battle(rocks_lost=False)
    assert count_misplays([won], AI)["final_hit_losses"] == 0
    assert final_hit_shortfalls([won], AI) == []


def test_a_loss_with_the_hit_not_at_zero_life_is_not_counted():
    rec = record_with_final_battle(rocks_life=2, rocks_lost=True)  # lost some other way (deck-out, concede)
    assert count_misplays([rec], AI)["final_hit_losses"] == 0
    assert final_hit_shortfalls([rec], AI) == []


def test_a_final_battle_without_a_counter_decision_is_not_counted():
    rec = record_with_final_battle(rocks_decides=False)
    assert count_misplays([rec], AI)["final_hit_losses"] == 0
    assert final_hit_shortfalls([rec], AI) == []


def test_the_shortfall_is_read_at_the_last_counter_decision():
    # 9000 attacker; Rocks at 5000, then 7000 after one counter (counter_amount 2000): 9000 - (7000 + 2000) + 1000
    rec = record_with_final_battle(atk=9000, counters=[(5000, 0), (7000, 2000)])
    assert count_misplays([rec], AI)["final_hit_losses"] == 1  # one loss, not one per decision
    assert final_hit_shortfalls([rec], AI) == [1000]


def test_final_hit_shortfalls_come_one_per_loss_in_record_order():
    recs = [record_with_final_battle(atk=6000), record_with_final_battle(rocks_lost=False),
            record_with_final_battle(atk=8000, dfn=5000, counter=1000)]
    assert count_misplays(recs, AI)["final_hit_losses"] == 2
    assert final_hit_shortfalls(recs, AI) == [2000, 3000]


def test_a_saved_battle_at_zero_life_then_a_loss_another_way_is_not_counted():
    # 6000 into 5000 + 2000 counter: saved. Rocks is still at 0 life and loses later (deck-out, concede, a fatal hit
    # it had no counter step in), so this battle is not the final hit
    rec = record_with_final_battle(atk=6000, counters=[(7000, 0)], then_turn_ends=True)
    assert count_misplays([rec], AI)["final_hit_losses"] == 0
    assert final_hit_shortfalls([rec], AI) == []


def test_a_saved_battle_is_not_counted_even_as_the_last_move_of_the_record():
    rec = record_with_final_battle(atk=6000, counters=[(7000, 0)])  # shortfall -> 6000 - 7000 + 1000 = 0: not short
    assert count_misplays([rec], AI)["final_hit_losses"] == 0
    assert final_hit_shortfalls([rec], AI) == []
