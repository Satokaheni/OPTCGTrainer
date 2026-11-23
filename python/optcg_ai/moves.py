"""The moves the AI is offered at a decision: the bridge's legal moves minus ones that can't help.

- attach: DON attached to a card that can't attack right now (rested because it already attacked, played this turn
  without Rush, or kept from attacking). On its owner's turn a DON adds +1000 power, which only matters in a battle
  the card attacks in, and it can still be attached right before the card attacks.
- counters: a counter once the attack is already stopped (the defender's power plus counters is above the
  attacker's: ties go to the attacker), or when every counter in hand together can't stop it.
- boosts: a "+N power during this battle" boost picked for one of its own cards that is neither attacking nor being
  attacked.
- attacks: an attack weaker than everything it could hit (the opponent's leader and rested characters), unless the
  attacker has a [When Attacking] effect, a card on its field boosts it when it attacks (Newgate's +3000 for the
  leader), or it gains something from being rested (Captain John). Then a target with more power than the attacker
  while one it can beat is there, unless its attack can come out stronger than the pick shows (Shiki's -3000 after
  the pick, Newgate's +3000): the leader's draw and John's rest come whatever it hits.

Each cut holds only while no card in the game gives the cut move another use: a [DON!! x] condition or anything else
about DON, an effect that checks a card's power, a [Counter] that does more than add power, one that counts trashed
cards or Events, or one that cares whether a card attacked. `cuts_for` checks both decks; Rocks vs Buggy has none.
"""
from __future__ import annotations

import re
from collections.abc import Iterable
from dataclasses import dataclass
from functools import lru_cache

from optcg_ai.cards import Deck


@dataclass(frozen=True)
class Cuts:
    attach: bool = False
    counters: bool = False
    boosts: bool = False
    attacks: bool = False


# Paying a cost by resting DON uses DON in the cost area, never attached ones; any other mention of DON may care.
_REST_DON_COST = re.compile(r"rest \d+ of your DON!! cards?", re.IGNORECASE)
_POWER_CHECK = re.compile(r"\d+ power or (?:less|more)|power of \d+", re.IGNORECASE)
_COUNTS_EVENTS_OR_TRASH = re.compile(r"for every|activate[sd]? an? Event|Events? in your trash|or more cards in your trash",
                                     re.IGNORECASE)
_CARES_IF_ATTACKED = re.compile(r"attacked this turn|ha(?:s|ve) attacked", re.IGNORECASE)
_TIMING_TAG = r"\[(?:Main|Counter|Trigger|On Play|Activate: Main|When Attacking|On K\.O\.|On Block|Your Turn|" \
              r"Opponent's Turn|On Your Opponent's Attack|End of Your Turn|Once Per Turn|DON!! x\d+)\]"
_COUNTER_PART = re.compile(r"\[Counter\](.*?)(?=" + _TIMING_TAG + r"|$)", re.DOTALL)
_PURE_BOOST = re.compile(r"^\s*Up to 1 of your [^.]*? gains \+(\d+) power during this battle\.\s*$")
_BATTLE_BOOST = re.compile(r"gains \+\d+ power during this battle")
_BOOSTS_LEADER = re.compile(r"When your Leader[^.]*? attacks")
_BOOSTS_CHARACTERS = re.compile(r"When (?:your|a) Characters?[^.]*? attack")
_RESTED = re.compile(r"\brested\b", re.IGNORECASE)


@lru_cache(maxsize=1)
def _texts() -> dict[str, str]:
    from optcg_ai.cardtext import load_card_text
    return {cid: t.effect + " " + t.trigger for cid, t in load_card_text().items()}


def _event_counter(cid: str) -> int | None:
    """What a [Counter] event adds to the defender: its +N, or None when its counter does anything else. 0 for cards
    without a [Counter] part (Characters, whose counter value the bridge sends)."""
    parts = _COUNTER_PART.findall(_texts().get(cid, ""))
    if not parts:
        return 0
    boosts = [_PURE_BOOST.match(p) for p in parts]
    return sum(int(b.group(1)) for b in boosts) if all(boosts) else None


@lru_cache(maxsize=None)
def _cuts_for_ids(ids: frozenset[str]) -> Cuts:
    texts = _texts()
    if any(cid not in texts for cid in ids):
        return Cuts()  # no official text to check
    all_text = [texts[cid] for cid in ids]
    no_power_checks = not any(_POWER_CHECK.search(t) for t in all_text)
    return Cuts(
        attach=no_power_checks and not any("DON!!" in _REST_DON_COST.sub("", t) for t in all_text),
        counters=no_power_checks and not any(_COUNTS_EVENTS_OR_TRASH.search(t) for t in all_text)
        and all(_event_counter(cid) is not None for cid in ids),
        boosts=no_power_checks,
        attacks=not any(_CARES_IF_ATTACKED.search(t) for t in all_text),
    )


def cuts_for(decks: Iterable[Deck]) -> Cuts:
    """The cuts that hold for a game between these decks."""
    return _cuts_for_ids(frozenset(cid for d in decks for cid in (d.leader, *d.cards)))


def cards_by_uid(state: dict) -> dict[int, dict]:
    """Every card the state shows, by uid (field, hand, trash, life, search results and effect choices)."""
    out = {}
    for p in state["players"]:
        if p.get("leader"):
            out[p["leader"]["uid"]] = p["leader"]
        for zone in ("characters", "stage", "hand", "trash", "life"):
            for c in p.get(zone) or []:
                out[c["uid"]] = c
    for c in (state.get("shown") or []) + (state.get("action_choices") or []):
        if isinstance(c, dict) and "uid" in c:
            out[c["uid"]] = c
    return out


def _boosted_when_attacking(state: dict, seat: int, c: dict) -> bool:
    """A card on its field boosts it when it attacks (Newgate's +3000 for the leader)."""
    me = state["players"][seat]
    boost = _BOOSTS_LEADER if c["uid"] == (me.get("leader") or {}).get("uid") else _BOOSTS_CHARACTERS
    field = ([me["leader"]] if me.get("leader") else []) + list(me.get("characters") or [])
    return any(boost.search(_texts().get(f["id"], "")) for f in field if not f.get("silenced"))


def _attacks_for_effect(state: dict, seat: int, c: dict) -> bool:
    """An attack by this card is worth making even when it can't win: it has a [When Attacking] effect (the Rocks
    leader's draw), it gains something from being rested (Captain John), or it is boosted when it attacks."""
    text = _texts().get(c["id"], "")
    return "[When Attacking]" in text or bool(_RESTED.search(text)) or _boosted_when_attacking(state, seat, c)


def _changes_the_battle(state: dict, seat: int, c: dict) -> bool:
    """Its attack can come out stronger than the target pick shows: a [When Attacking] effect about power (Shiki's
    -3000) or a boost when it attacks."""
    text = _texts().get(c["id"], "")
    return ("[When Attacking]" in text and "power" in text) or _boosted_when_attacking(state, seat, c)


def _hopeless_attackers(state: dict, seat: int, can_attack: set, cards: dict[int, dict]) -> set:
    opp = state["players"][1 - seat]
    targets = ([opp["leader"]] if opp.get("leader") else []) + [c for c in opp.get("characters") or [] if c["rested"]]
    if not targets:
        return set()
    floor = min(t["power"] for t in targets)
    return {uid for uid in can_attack
            if (c := cards.get(uid)) is not None and c["power"] < floor and not _attacks_for_effect(state, seat, c)}


def _counter_value(c: dict) -> int | None:
    event = _event_counter(c["id"])
    if event != 0:
        return event
    return c.get("counter")  # None in games saved before the bridge sent it


def offered(state: dict, actions: list[dict], cuts: Cuts) -> list[int]:
    """Indices of the moves to offer, in the bridge's order (never none)."""
    keep = [True] * len(actions)
    if cuts == Cuts():
        return list(range(len(actions)))
    seat = state.get("actor")
    cards = cards_by_uid(state)
    # judged on the bridge's own list: a weak card whose attack is cut can still be given DON to make it a real one
    can_attack = {a.get("card") for a in actions if a["kind"] == "attack"}
    if cuts.attach:
        for i, a in enumerate(actions):
            if a["kind"] == "attach" and a.get("target") not in can_attack:
                keep[i] = False
    if cuts.attacks and can_attack and seat is not None:
        hopeless = _hopeless_attackers(state, seat, can_attack, cards)
        for i, a in enumerate(actions):
            if a["kind"] == "attack" and a.get("card") in hopeless:
                keep[i] = False
    attacker = cards.get(state.get("attacker"))
    if (cuts.attacks and seat is not None and attacker is not None and state.get("phase") == "Attack_SelectingTarget"
            and not state.get("effect") and state.get("turn_player") == seat
            and not _changes_the_battle(state, seat, attacker)):
        targets = {i: cards[a["card"]] for i, a in enumerate(actions) if a["kind"] == "click" and a.get("card") in cards}
        unbeatable = [i for i, t in targets.items() if t["power"] > attacker["power"]]
        if len(unbeatable) < len(targets):  # with none it can beat, its attack was kept for its effect: any will do
            for i in unbeatable:
                keep[i] = False
    defender = cards.get(state.get("defender"))
    if attacker is not None and defender is not None and seat is not None:
        effect = cards.get((state.get("effect") or {}).get("card"))
        if cuts.boosts and effect is not None and _BATTLE_BOOST.search(_texts().get(effect["id"], "")):
            me = state["players"][seat]
            own = {c["uid"] for c in ([me["leader"]] if me.get("leader") else []) + list(me.get("characters") or [])}
            for i, a in enumerate(actions):
                if a["kind"] == "click" and a.get("card") in own - {attacker["uid"], defender["uid"]}:
                    keep[i] = False
        if cuts.counters and effect is None and state.get("phase") == "Attack_WaitOnCounters":
            hand = {c["uid"]: c for c in state["players"][seat].get("hand") or []}
            moves = [i for i, a in enumerate(actions) if a["kind"] == "click" and a.get("card") in hand]
            total = defender["power"] + state.get("counter_amount", 0)
            values = [_counter_value(hand[actions[i]["card"]]) for i in moves]
            stopped = total > attacker["power"]
            hopeless = None not in values and total + sum(values) <= attacker["power"]
            if stopped or hopeless:
                for i in moves:
                    keep[i] = False
    out = [i for i, k in enumerate(keep) if k]
    return out or list(range(len(actions)))
