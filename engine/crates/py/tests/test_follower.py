import copy
import math
import re

import pytest

from conftest import read_deck, recording, recordings, saved_games
from optcg_engine import (DeckRefused, Follower, FollowStatus, IllegalMove,
                          TableRefused, seat_view)


def decision(move):
    """A saved move as the bridge sends it: without its pick."""
    return {k: v for k, v in move.items() if k != "chosen"}


def pick(move):
    return move["actions"][move["chosen"]]


def follower_of(db, rec, start=None):
    d0, d1 = (read_deck(rec["decks"][s]) for s in "01")
    start = start or decision(rec["moves"][0])
    return Follower(db, d0, d1, rec["first"], start, human_seat=rec["human_seat"])


def saved(game):
    return next(g for g in saved_games() if g["game"] == game)


def has_no_effect(move):
    s = move["state"]
    return s["effect"] is None and not s["shown"] and not s["action_choices"]


def broken_at_decision_33(db):
    """Game 1000006 followed to decision 33 with a card of the actor's hand changed there."""
    rec = saved(1000006)
    moves, k = rec["moves"], 33
    f = follower_of(db, rec)
    f.apply(pick(moves[0]))
    for m in moves[1:k]:
        assert f.sync(decision(m)).ok
        f.apply(pick(m))
    changed = decision(moves[k])
    changed["state"] = copy.deepcopy(changed["state"])
    changed["state"]["players"][changed["actor"]]["hand"][0]["id"] = "OP17-040"
    return f, rec, k, f.sync(changed)


def test_all_24_saved_games_stay_followed_and_copyable(db):
    games = saved_games()
    assert len(games) == 24
    copies = 0
    for rec in games:
        f = follower_of(db, rec)
        for k, m in enumerate(rec["moves"]):
            if k > 0:
                status = f.sync(decision(m))
                assert status.ok, f"game {rec['game']} decision {k}: {status}"
            if m["actor"] != rec["human_seat"]:
                if k > 0:
                    assert status.at_decision, f"game {rec['game']} decision {k}: {status}"
                d = f.seat_copy(m["actor"], 1000 + k).decision()
                assert (d["actor"], d["actions"]) == (m["actor"], m["actions"]), (rec["game"], k)
                copies += 1
            f.apply(pick(m))
    assert copies > 1000


def test_a_forced_break_then_restart_through_python(db):
    f, rec, k, status = broken_at_decision_33(db)
    moves = rec["moves"]
    assert isinstance(status, FollowStatus)
    assert not status.ok and not status.at_decision
    assert status.difference.startswith(f"decision {k}"), status.difference
    with pytest.raises(RuntimeError, match="broken"):
        f.apply(pick(moves[k]))

    d = next(j for j in range(k + 1, len(moves)) if has_no_effect(moves[j]))
    for m in moves[k + 1:d]:
        assert not f.sync(decision(m)).ok
        with pytest.raises(RuntimeError):
            f.apply(pick(m))
    status = f.restart(decision(moves[d]))
    assert isinstance(status, FollowStatus) and status.ok and status.at_decision, status
    assert repr(f.status()) == repr(status)
    copy = f.seat_copy(moves[d]["actor"], 5).decision()
    assert (copy["actor"], copy["actions"]) == (moves[d]["actor"], moves[d]["actions"])
    f.apply(pick(moves[d]))

    def turn(j):
        s = moves[j]["state"]
        return s["turn"], s["turn_player"]

    rest = []
    for j in range(d + 1, len(moves)):
        if turn(j) != turn(k):
            break
        rest.append(j)
    assert len(rest) >= 3
    for j in rest:
        status = f.sync(decision(moves[j]))
        assert status.ok and status.at_decision, (j, status)
        f.apply(pick(moves[j]))


def with_bogus_click(move):
    bad = decision(move)
    bad["actions"] = bad["actions"] + [{"kind": "no_such_click"}]
    return bad


def test_the_constructor_finds_a_break_in_its_start(db):
    rec = saved(1000006)
    good = follower_of(db, rec)
    assert good.status().ok and good.status().at_decision
    assert good.seat_copy(rec["moves"][0]["actor"], 1).decision()["actions"] == rec["moves"][0]["actions"]
    f = follower_of(db, rec, with_bogus_click(rec["moves"][0]))
    status = f.status()
    assert not status.ok and status.difference and not status.at_decision, status
    with pytest.raises(RuntimeError, match="broken"):
        f.seat_copy(rec["moves"][0]["actor"], 1)


def test_a_restart_that_finds_a_break_says_so(db):
    f, rec, k, _ = broken_at_decision_33(db)
    moves = rec["moves"]
    d = next(j for j in range(k + 1, len(moves)) if has_no_effect(moves[j]))
    status = f.restart(with_bogus_click(moves[d]))
    assert not status.ok and status.difference and not status.at_decision, status
    assert not f.status().ok
    with pytest.raises(RuntimeError, match="broken"):
        f.seat_copy(moves[d]["actor"], 1)
    assert f.restart(decision(moves[d])).ok
    assert f.seat_copy(moves[d]["actor"], 1).decision()["actions"] == moves[d]["actions"]


def test_a_refused_restart_keeps_the_status(db):
    rec = saved(1000006)
    f = follower_of(db, rec)
    before = repr(f.status())
    mid = next(m for m in rec["moves"] if m["state"]["effect"] is not None)
    with pytest.raises(TableRefused):
        f.restart(decision(mid))
    assert repr(f.status()) == before


def test_restart_refuses_a_mid_effect_table(db):
    rec = saved(1000006)
    f = follower_of(db, rec)
    mid = next(m for m in rec["moves"] if m["state"]["effect"] is not None)
    with pytest.raises(TableRefused, match="an effect is resolving"):
        f.restart(decision(mid))
    f.apply(pick(rec["moves"][0]))
    assert f.sync(decision(rec["moves"][1])).ok


def test_seat_copy_is_refused_while_broken(db):
    f, rec, k, status = broken_at_decision_33(db)
    assert not status.ok
    for seat in (0, 1):
        with pytest.raises(RuntimeError, match="broken"):
            f.seat_copy(seat, 1)


def test_seat_copy_is_refused_when_the_engine_is_not_at_the_decision(db):
    for rec in recordings():
        moves = rec["moves"]
        human = rec.get("human_seat")
        f = Follower(db, read_deck(rec["decks"]["0"]), read_deck(rec["decks"]["1"]),
                     rec["first"], decision(moves[0]), human_seat=human)
        f.apply(pick(moves[0]))
        for m in moves[1:]:
            status = f.sync(decision(m))
            if not status.ok:
                break
            if not status.at_decision:
                with pytest.raises(RuntimeError, match="not at"):
                    f.seat_copy(m["actor"], 1)
                return
            f.apply(pick(m))
    raise AssertionError("no decision only the sim asks in the recordings")


def test_apply_takes_only_a_sim_action(db):
    rec = saved(1000000)
    f = follower_of(db, rec)
    with pytest.raises(IllegalMove):
        f.apply({"kind": "no_such_action"})
    f.apply(pick(rec["moves"][0]))


def test_a_refused_deck_names_its_cards(db):
    rec = saved(1000000)
    d0, d1 = (read_deck(rec["decks"][s]) for s in "01")
    lines = d1.splitlines()
    bad = "OP01-006"
    assert bad not in d1
    lines[1] = lines[1].split("x", 1)[0] + "x" + bad
    with pytest.raises(DeckRefused) as e:
        Follower(db, d0, "\n".join(lines) + "\n", rec["first"], decision(rec["moves"][0]),
                 human_seat=rec["human_seat"])
    assert list(e.value.cards) == [bad]
    # OP01-006 has an older-format ability the translator doesn't cover: that is the reason named, not the tested list.
    assert e.value.cards[bad] == ["legacy.cardActions"]


def test_full_table_is_the_followed_table(db):
    rec = saved(1000000)
    f = follower_of(db, rec)
    table, start = f.full_table(), rec["moves"][0]["state"]
    for seat in (0, 1):
        assert [c["id"] for c in table["players"][seat]["hand"]] == \
            [c["id"] for c in start["players"][seat]["hand"]]
    other = f.seat_copy(0, 4).decision()["state"]
    assert [c["id"] for c in other["players"][1]["hand"]] != \
        [c["id"] for c in start["players"][1]["hand"]]


def test_a_followed_games_seat_copy_hides_the_other_hand(db):
    rec = saved(1000000)
    human = rec["human_seat"]
    ai = 1 - human
    f = follower_of(db, rec)
    f.apply(pick(rec["moves"][0]))
    for m in rec["moves"][1:]:
        assert f.sync(decision(m)).ok
        if m["actor"] == ai and m["state"]["turn"] >= 5:
            break
        f.apply(pick(m))
    else:
        raise AssertionError("no late decision of the AI seat")

    real = sorted(c["id"] for c in f.full_table()["players"][human]["hand"])
    assert len(real) >= 4
    view = seat_view(f.seat_copy(ai, 0), ai)
    known, pool = view["opp_known_hand"], view["opp_pool"]
    unseen = view["opp"]["hand_count"] - sum(known.values())
    n = sum(pool.values())
    assert unseen > 0
    seeds = 200
    same, totals = 0, {}
    for s in range(seeds):
        hand = [c["id"] for c in f.seat_copy(ai, s).decision()["state"]["players"][human]["hand"]]
        same += sorted(hand) == real
        for card in pool:
            totals[card] = totals.get(card, 0) + hand.count(card) - known.get(card, 0)
    assert same < seeds // 2, f"the real hand came back in {same} of {seeds} copies"
    for card, k in sorted(pool.items(), key=lambda kv: -kv[1])[:3]:
        p = k / n
        mean = unseen * p
        var = unseen * p * (1 - p) * (n - unseen) / (n - 1)
        assert abs(totals[card] / seeds - mean) <= 4 * math.sqrt(var / seeds), card


# The tables `restart` takes: the first player's mulligan, the main phase, the attack target, the
# block step and the counter step, with no effect, no shown cards and no waiting action choices.
RESTART_PHASES = ("PlayerTurn_Action", "Attack_SelectingTarget", "Attack_WaitOnBlocker",
                  "Attack_WaitOnCounters")


def restartable(move, first):
    s = move["state"]
    if s["effect"] is not None or s["shown"] or s["action_choices"]:
        return False
    if s["phase"] == "Start_WaitOnMulliganChoice":
        return move["actor"] == first
    return s["phase"] in RESTART_PHASES


def refused_without_effect(move, first):
    """A table with no effect resolving that `restart` still refuses."""
    return move["state"]["effect"] is None and not restartable(move, first)


def broken_at(db, rec, k):
    """`rec` followed to decision `k`, with a card of the actor's hand changed there."""
    moves = rec["moves"]
    f = follower_of(db, rec)
    f.apply(pick(moves[0]))
    for m in moves[1:k]:
        assert f.sync(decision(m)).ok
        f.apply(pick(m))
    changed = decision(moves[k])
    changed["state"] = copy.deepcopy(changed["state"])
    changed["state"]["players"][changed["actor"]]["hand"][0]["id"] = "OP17-040"
    status = f.sync(changed)
    assert not status.ok
    return f, status


def test_sync_then_restart_after_a_refused_table_follows_to_the_end(db):
    rec = saved(1000002)
    moves, first = rec["moves"], rec["first"]
    k = 42
    refused = next(j for j in range(k + 1, len(moves)) if refused_without_effect(moves[j], first))
    assert moves[refused]["state"]["phase"] == "Life_ActivateTrigger"
    d = next(j for j in range(refused + 1, len(moves)) if restartable(moves[j], first))
    f, _ = broken_at(db, rec, k)
    for j in range(k + 1, refused):
        assert not f.sync(decision(moves[j])).ok
        with pytest.raises(RuntimeError):
            f.apply(pick(moves[j]))
    assert not f.sync(decision(moves[refused])).ok
    with pytest.raises(TableRefused, match="Life_ActivateTrigger"):
        f.restart(decision(moves[refused]))
    assert not f.status().ok
    for j in range(refused + 1, d):
        assert not f.sync(decision(moves[j])).ok
    assert not f.sync(decision(moves[d])).ok
    status = f.restart(decision(moves[d]))
    assert status.ok and status.at_decision, status
    f.apply(pick(moves[d]))
    for j in range(d + 1, len(moves)):
        status = f.sync(decision(moves[j]))
        assert status.ok, (j, status)
        if moves[j]["actor"] != rec["human_seat"]:
            assert status.at_decision, (j, status)
        f.apply(pick(moves[j]))


def test_syncing_a_decision_again_after_its_restart_breaks_the_follow(db):
    rec = saved(1000002)
    moves, first = rec["moves"], rec["first"]
    d = next(j for j in range(43, len(moves)) if restartable(moves[j], first))
    f, _ = broken_at(db, rec, 42)
    for j in range(43, d):
        f.sync(decision(moves[j]))
    assert f.restart(decision(moves[d])).ok
    assert not f.sync(decision(moves[d])).ok


def test_a_blocker_step_with_waiting_effects_is_refused_by_what_it_is(db):
    rec = saved(1000002)
    moves, first = rec["moves"], rec["first"]
    waiting = next(m for m in moves
                   if m["state"]["phase"] == "Attack_WaitOnBlocker" and m["state"]["effect"] is None
                   and m["state"]["action_choices"])
    f = follower_of(db, rec)
    with pytest.raises(TableRefused, match="waiting") as e:
        f.restart(decision(waiting))
    assert "resolving" not in str(e.value)


def test_restart_refuses_a_second_mulligan_and_a_deploy_swap(db):
    rec = next(g for g in saved_games()
               if any(m["state"]["phase"] == "Action_SelectingDeploySwap" for m in g["moves"]))
    swap = next(m for m in rec["moves"] if m["state"]["phase"] == "Action_SelectingDeploySwap"
                and m["state"]["effect"] is None)
    f = follower_of(db, rec)
    with pytest.raises(TableRefused, match="Action_SelectingDeploySwap"):
        f.restart(decision(swap))
    mulligans = [m for m in rec["moves"] if m["state"]["phase"] == "Start_WaitOnMulliganChoice"]
    second = next(m for m in mulligans if m["actor"] != rec["first"])
    with pytest.raises(TableRefused, match="mulligan"):
        f.restart(decision(second))


def test_a_refused_apply_breaks_the_follow_at_the_next_sync(db):
    rec = saved(1000006)
    moves = rec["moves"]
    f = follower_of(db, rec)
    with pytest.raises(IllegalMove):
        f.apply({"kind": "no_such_click"})
    status = f.sync(decision(moves[1]))
    assert not status.ok and "no pick" in status.difference, status


def test_the_follow_leaving_the_rules_is_in_the_status(db):
    rec = recording(42)
    d0, d1 = (read_deck(rec["decks"][s]) for s in "01")
    moves = rec["moves"]
    f = Follower(db, d0, d1, rec["first"], decision(moves[0]), human_seat=rec["human_seat"])
    assert f.status().left_rules is None
    f.apply(pick(moves[0]))
    for j, m in enumerate(moves[1:], 1):
        status = f.sync(decision(m))
        if not status.ok:
            break
        assert status.left_rules is None
        f.apply(pick(m))
    assert j == 216 and not status.ok
    assert status.left_rules == "D020"
    assert "D020" in status.difference and "left the rules" in status.difference
    assert "left_rules='D020'" in repr(status)
    assert repr(f.status()) == repr(status)


def test_a_status_prints_python_values(db):
    f, status = broken_at(db, saved(1000006), 33)
    text = repr(status)
    assert "Some(" not in text and "None" in text
    assert re.search(r"difference='decision 33", text), text
    assert "excused=[]" in text and "left_rules=None" in text
    good = repr(follower_of(db, saved(1000006)).status())
    assert good == "FollowStatus(ok=True, excused=[], difference=None, left_rules=None, at_decision=True)"


def record_seqs(lines):
    return [int(m.group(1)) for m in (re.match(r"RZ1\|(\d+)\|", l) for l in lines) if m]


def test_a_followers_seat_copy_continues_the_record_numbers(db):
    rec = saved(1000002)
    ai = 1 - rec["human_seat"]
    f = follower_of(db, rec)
    f.apply(pick(rec["moves"][0]))
    firsts = []
    for k, m in enumerate(rec["moves"][1:], 1):
        assert f.sync(decision(m)).ok
        if m["actor"] == ai and k >= 40:
            c = f.seat_copy(ai, 3)
            c.decision()
            c.apply(m["chosen"])
            if c.winner() is None:
                seqs = record_seqs(c.decision()["log"])
                if seqs:
                    firsts.append(seqs[0])
        f.apply(pick(m))
    assert firsts and min(firsts) > 40, firsts


def zone_moves(lines):
    """(from, to) of each card-move record."""
    out = []
    for l in lines:
        f = l.split("|")
        if f[0] == "RZ1" and len(f) > 5 and f[1].isdigit():
            out.append((f[4], f[5]))
    return out


def test_a_seat_copy_at_a_trigger_prompt_logs_the_trigger_as_the_sim_does(db):
    rec = saved(1000002)
    moves = rec["moves"]
    k = next(j for j, m in enumerate(moves)
             if m["state"]["phase"] == "Life_ActivateTrigger" and m["state"]["effect"] is None
             and moves[j]["actions"][moves[j]["chosen"]].get("button") == "Trigger")
    f = follower_of(db, rec)
    f.apply(pick(moves[0]))
    for m in moves[1:k]:
        assert f.sync(decision(m)).ok
        f.apply(pick(m))
    status = f.sync(decision(moves[k]))
    assert status.ok and status.at_decision, status
    c = f.seat_copy(1 - moves[k]["actor"], 7)
    d = c.decision()
    assert d["actions"] == moves[k]["actions"]
    c.apply(moves[k]["chosen"])
    after = c.decision()["log"]
    recorded = zone_moves(moves[k + 1]["log"])
    assert recorded and recorded[0] == ("1", "6"), recorded
    assert zone_moves(after)[:1] == recorded[:1], (zone_moves(after), recorded)



def test_seat_view_says_it_is_full_information_for_a_full_game():
    assert "full-information" in seat_view.__doc__ and "FullGame" in seat_view.__doc__


def test_restart_says_which_tables_it_takes():
    doc = Follower.restart.__doc__
    for part in ("TableRefused", "Life_ActivateTrigger", "sync", "mulligan"):
        assert part in doc, part
