"""Zach's DON drags, rebuilt as one attach per DON.

The AI gives DON one at a time, and the bridge records his one-DON attaches. When he drags several DON onto a card at
once, the bridge can't match that to one listed move and records nothing, so that DON never reaches Buggy or the you
bot. The game's log still says what happened ("[You] Attach 3 Don to Buggy [...] (3 Total)"), and the next decision's
board shows the result. Taking the DON back off one at a time gives the board before each one, and the moves the
bridge would have offered there are rebuilt from the ones it offered after the drag, by the bridge's own order
(bridge/ActionEnumerator.cs MainPhase): plays from hand, then the leader's and each character's moves, then DON, then
end turn. A move missing after the drag comes back only when the drag's DON paid for it."""
from __future__ import annotations

import base64
import copy
import re
from dataclasses import dataclass

DRAG_LINE = re.compile(r'^\[You\] Attach (\d+) Don to .*?<link="([^"]+)">.*\((\d+) Total\)\s*$')
LOCK_LINE = "[You] Can't Play Characters to Field!"  # Alvida: no more Characters this turn
_ATTACH_SEM = base64.b64encode(b"Log.AttachDonMulti").decode()
_REST_DON = re.compile(r"\[Activate: Main\][^\[]*?rest (\d+) of your DON!! cards?", re.IGNORECASE)


@dataclass(frozen=True)
class Drag:
    count: int  # DON given at once
    card_id: str
    total: int  # DON on that card afterwards


@dataclass(frozen=True)
class MainPhaseRules:
    """What the saved games show about main-phase moves: which cards are played with Deploy, which hand cards are
    played as an ability (an Event's [Main]), and how many active DON a field ability rests to run."""
    deployable: frozenset[str]
    hand_abilities: frozenset[tuple[str, int]]
    field_ability_don: dict[tuple[str, int], int]


def _bookkeeping(line: str) -> bool:
    """A line that comes with every attach: a DON card moving, a checksum, the attach's own structured line."""
    if not line.startswith("RZ1|"):
        return False
    parts = line.split("|")
    return parts[1] == "CHK" or (parts[1] == "SEM" and len(parts) > 4 and parts[4] == _ATTACH_SEM) \
        or (len(parts) > 3 and parts[3] == "Don")


def trailing_drags(log: list[str]) -> list[Drag] | None:
    """His attaches at the end of a move's log, in order. None when one of his attaches is followed by anything else:
    the board after it is then not the board after the attaches alone."""
    start = len(log)
    while start > 0 and (_bookkeeping(log[start - 1]) or DRAG_LINE.match(log[start - 1])):
        start -= 1
    if any(DRAG_LINE.match(line) for line in log[:start]):
        return None
    return [Drag(int(m[1]), m[2], int(m[3])) for m in map(DRAG_LINE.match, log[start:]) if m]


def _field(p: dict) -> list[dict]:
    return ([p["leader"]] if p.get("leader") else []) + list(p.get("characters") or [])


def _offered(state: dict, after: list[dict], active_after: int, rules: MainPhaseRules, locked: bool) -> list[dict]:
    """The moves the bridge offers on this board, rebuilt from those it offered after the drag. `locked`: he can't
    play Characters this turn, so no play comes back."""
    me = state["players"][state["turn_player"]]
    active = me["don_active"]
    pays = lambda need: active_after < need <= active  # missing after the drag only for want of its DON
    by_card: dict[int, list[dict]] = {}
    rest = []
    for a in after:
        if a["kind"] in ("deploy", "ability", "attack") and "card" in a:
            by_card.setdefault(a["card"], []).append(a)
        elif a["kind"] not in ("attach", "end_turn"):
            rest.append(a)
    out = []
    for h in me.get("hand") or []:
        mine = by_card.get(h["uid"], [])
        deploys = [a for a in mine if a["kind"] == "deploy"]
        if not deploys and not locked and h["id"] in rules.deployable and pays(h["cost"]):
            deploys = [{"kind": "deploy", "card": h["uid"]}]
        abilities = {a["choice"]: a for a in mine if a["kind"] == "ability"}
        for cid, choice in rules.hand_abilities:
            if cid == h["id"] and choice not in abilities and pays(h["cost"]):
                abilities[choice] = {"kind": "ability", "card": h["uid"], "choice": choice}
        out += deploys + [abilities[k] for k in sorted(abilities)]
    for c in _field(me) + list(me.get("stage") or []):
        mine = by_card.get(c["uid"], [])
        abilities = {a["choice"]: a for a in mine if a["kind"] == "ability"}
        for (cid, choice), need in rules.field_ability_don.items():
            if cid == c["id"] and choice not in abilities and not c.get("rested") and pays(need):
                abilities[choice] = {"kind": "ability", "card": c["uid"], "choice": choice}
        out += [a for a in mine if a["kind"] != "ability"] + [abilities[k] for k in sorted(abilities)]
    out += rest
    if active > 0:
        out += [{"kind": "attach", "target": c["uid"]} for c in _field(me)]
    return out + [a for a in after if a["kind"] == "end_turn"]


def rebuild_drags(state: dict, actions: list[dict], drags: list[Drag],
                  rules: MainPhaseRules, locked: bool = False) -> list[tuple[dict, list[dict], int]] | None:
    """For each DON of the drags, in play order: the board before it, the moves offered there, and which of them gives
    that DON. `state` and `actions` are the decision right after the drags; `locked`: he can't play Characters this
    turn. None when a drag's card can't be told
    apart from another copy, or its counts don't fit the board."""
    cur = copy.deepcopy(state)
    me = cur["players"][cur["turn_player"]]
    singles = []
    for d in reversed(drags):
        targets = [c for c in _field(me) if c["id"] == d.card_id and c["don"] == d.total]
        if len(targets) != 1 or d.count > d.total:
            return None
        card = targets[0]
        for _ in range(d.count):
            card["don"] -= 1
            card["power"] -= 1000  # attached DON counts on its owner's turn, and drags happen on his
            me["don_active"] += 1
            singles.append((copy.deepcopy(cur), card["uid"]))
    active_after = state["players"][state["turn_player"]]["don_active"]
    out = []
    for board, uid in reversed(singles):
        offered = _offered(board, actions, active_after, rules, locked)
        out.append((board, offered, offered.index({"kind": "attach", "target": uid})))
    return out


def learn_rules(records, texts: dict) -> MainPhaseRules:
    """Main-phase facts from every saved game: the cards ever played with Deploy, the hand cards ever played as an
    ability, and for field abilities, the DON their text rests ("You may rest 3 of your DON!! cards")."""
    deployable, hand_abilities, field_abilities = set(), set(), set()
    for rec in records:
        for m in rec.moves:
            st = m["state"]
            if st.get("phase") != "PlayerTurn_Action" or st.get("actor") is None:
                continue
            p = st["players"][st["actor"]]
            hand = {c["uid"]: c["id"] for c in p.get("hand") or []}
            field = {c["uid"]: c["id"] for c in _field(p) + list(p.get("stage") or [])}
            for a in m["actions"]:
                if a["kind"] == "deploy" and a.get("card") in hand:
                    deployable.add(hand[a["card"]])
                elif a["kind"] == "ability" and a.get("card") in hand:
                    hand_abilities.add((hand[a["card"]], a["choice"]))
                elif a["kind"] == "ability" and a.get("card") in field:
                    field_abilities.add((field[a["card"]], a["choice"]))
    field_ability_don = {}
    for cid, choice in field_abilities:
        t = texts.get(cid)
        costs = _REST_DON.findall(t.effect) if t else []
        if len(costs) == 1:
            field_ability_don[(cid, choice)] = int(costs[0])
    return MainPhaseRules(frozenset(deployable), frozenset(hand_abilities), field_ability_don)


def _target_id(m: dict) -> str | None:
    uid = m["actions"][m["chosen"]].get("target")
    p = m["state"]["players"][m["state"]["turn_player"]]
    return next((c["id"] for c in _field(p) if c["uid"] == uid), None)


def with_drags(moves: list[dict], rules: MainPhaseRules) -> list[dict]:
    """The moves in order, each of his main-phase moves preceded by the attaches rebuilt from the drags just before
    it (marked "rebuilt"). The move's log goes to the first rebuilt one, so the reveal tracker reads each line once."""
    out = []
    prev = None
    lock_turn = None
    for m in moves:
        st = m["state"]
        if LOCK_LINE in m["log"]:
            lock_turn = st.get("turn")
        drags = trailing_drags(m["log"]) if m["by"] == "human" and st.get("phase") == "PlayerTurn_Action" \
            and st.get("actor") == st.get("turn_player") else None
        if drags and prev is not None and prev["by"] == "human" and prev["actions"][prev["chosen"]]["kind"] == "attach":
            # his last decision was a one-DON attach: its line is the first one here
            drags = drags[1:] if drags[0].count == 1 and drags[0].card_id == _target_id(prev) else None
        rebuilt = rebuild_drags(st, m["actions"], drags, rules, locked=lock_turn == st.get("turn")) if drags else None
        if rebuilt:
            for i, (board, offered, chosen) in enumerate(rebuilt):
                out.append({"by": "human", "step": m["step"], "actor": m["actor"], "state": board,
                            "log": m["log"] if i == 0 else [], "actions": offered, "chosen": chosen,
                            "rebuilt": True})
            out.append({**m, "log": []})
        else:
            out.append(m)
        prev = m
    return out
