"""Zach's put-back orders, rebuilt as the decisions the AI makes at a put-back.

When Mr.3, Cross Guild or Streusen puts looked-at cards back, he drags them into order and presses Finalize; the bridge
records only the Finalize. The sim's move records right after it (`RZ1|...|card|0|os|0|ds|...`, deck to deck) show the
order he set: to the bottom, the card moved first is the one he put first (it ends highest, reached first); to the top,
the card moved last is (it ends on top). Rebuilt like the AI's own put-back (bridge: pick the card that goes next, or
Finalize to keep the rest as laid out): one pick per card until the rest are already in his order, then his Finalize,
each on the board as it would look then (placed cards first, `placed` and `to_top` set)."""
from __future__ import annotations

import base64
import copy

_DIRECTION = {base64.b64encode(n.encode()).decode(): n for n in ("Log.TopDeckToBottom", "Log.TopDeckToTop")}


def _direction(log: list[str], owner: int) -> str | None:
    found = None
    for line in log:
        f = line.split("|")
        if line.startswith("RZ1|SEM|") and len(f) > 4 and f[3] == str(owner) and f[4] in _DIRECTION:
            found = _DIRECTION[f[4]]
    return found


def _moved(log: list[str], owner: int) -> list[str]:
    """The owner's deck-to-deck moves at the start of this log, in order."""
    out = []
    for line in log:
        f = line.split("|")
        if not (line.startswith("RZ1|") and f[1].isdigit() and len(f) >= 8 and f[2] == str(owner)):
            continue
        if f[4] != "0" or f[6] != "0":
            break
        out.append(f[3])
    return out


def _rebuild(m: dict, nxt: dict | None) -> list[dict] | None:
    if m["by"] != "human" or nxt is None:
        return None
    finalize = [i for i, a in enumerate(m["actions"]) if a.get("button") == "FinalizeTopDeck"]
    state = m["state"]
    shown = state.get("shown") or []
    if finalize != [m["chosen"]] or len(shown) < 2:
        return None
    owner = state["actor"] + 1
    direction = _direction(m["log"], owner)
    moved = _moved(nxt["log"], owner)
    if direction is None or len(moved) != len(shown):
        return None
    order_ids = moved if direction == "Log.TopDeckToBottom" else moved[::-1]
    pool, order = list(shown), []
    for cid in order_ids:
        card = next((c for c in pool if c["id"] == cid), None)
        if card is None:
            return None
        pool.remove(card)
        order.append(card)
    fin = m["actions"][m["chosen"]]
    out, rest, k = [], list(shown), 0
    while True:
        board = copy.deepcopy(state)
        board["shown"] = order[:k] + rest
        board["placed"], board["to_top"] = k, direction == "Log.TopDeckToTop"
        actions = [fin] + ([{"kind": "click", "card": c["uid"]} for c in rest] if len(rest) >= 2 else [])
        done = len(rest) < 2 or [c["id"] for c in rest] == [c["id"] for c in order[k:]]
        chosen = 0 if done else 1 + rest.index(order[k])
        out.append({"by": "human", "step": m["step"], "actor": m["actor"], "state": board,
                    "log": m["log"] if k == 0 else [], "actions": actions, "chosen": chosen, "rebuilt": True})
        if done:
            return out
        rest.remove(order[k])
        k += 1


def with_put_backs(moves: list[dict]) -> list[dict]:
    """The moves in order, each of his put-back Finalizes replaced by the picks and Finalize rebuilt from it."""
    out = []
    for i, m in enumerate(moves):
        rebuilt = _rebuild(m, moves[i + 1] if i + 1 < len(moves) else None)
        out.extend(rebuilt or [m])
    return out
