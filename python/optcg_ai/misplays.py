"""The misplays Zach listed after his first batch, counted over recorded games (his, or AI-vs-AI ones the report
records in the same format), plus how a player treats Alvida (EB05-021), the Buggy deck's key card.

Each count looks at the chosen move of one seat per game (`seat_of(record)`):
- don_after_attack: DON attached, on its own turn, to a card that is rested (it already attacked);
- don_on_new_character: DON attached to a character (not the leader) played this turn, which can't attack yet;
- attack_into_higher_power: an attack whose target, picked next, has more power than the attacker, unless the
  attacker's own boosts have closed the gap by the time counters are chosen (Rocks attacks 5000 into 6000 with
  Newgate on the field and takes his +3000);
- counter_cant_save: battles it played counters in (counter cards or [Counter] events) and still took the hit: its
  leader lost life or the attacked character left the field;
- counter_after_safe: counters played when the attack was already stopped (the defender's power plus counters above
  the attacker's; ties go to the attacker);
- boost_outside_battle: during an effect that says "during this battle", picking one of its own field cards that is
  neither attacking nor being attacked (Linlin's +1000 on the leader while a character is attacked);
- removal_into_active_kyo: during an effect that removes characters, picking an opponent character while the
  opponent has an active (not negated) Kyo, OP17-045, which protects them from removal.
- final_hit_losses: games it lost to a hit on its leader at 0 life, after a counter decision of its own in that
  battle (`final_hit_shortfalls` says by how much each was short).
Each has its denominator: attaches, attacks, battles_countered, counters_played, battle_boosts, removals.
"""
from __future__ import annotations

import re
from collections import Counter
from functools import lru_cache
from typing import Callable

from optcg_ai.cardtext import load_card_text
from optcg_ai.imitation import HumanGameRecord
from optcg_ai.model import mean_top_prob
from optcg_ai.moves import cards_by_uid as _cards

ALVIDA = "EB05-021"
KYO = "OP17-045"
# "K.O. up to 1 ...", "place ... at the bottom of the owner's deck", "return ... to the owner's hand"; not the
# "[On K.O.]" timing tag or "cannot be K.O.'d"
_REMOVAL = re.compile(r"(?<!\[on )\bk\.o\. (?:up to|all|\d)|bottom of the owner's deck|to the owner's hand")
_VERBS = ("Discard", "Trash", "Deploy", "Reveal and Draw", "Add", "Bottom")


@lru_cache(maxsize=1)
def _effects() -> dict[str, str]:
    return {cid: (t.effect + " " + t.trigger).lower() for cid, t in load_card_text().items()}


def _removes(text: str) -> bool:
    """Does this (lower-cased) card text remove characters from the field?"""
    return bool(_REMOVAL.search(text))


def _field(state: dict, seat: int) -> set[int]:
    p = state["players"][seat]
    return ({p["leader"]["uid"]} if p.get("leader") else set()) | {c["uid"] for c in p.get("characters") or []}


def count_misplays(records: list[HumanGameRecord], seat_of: Callable[[HumanGameRecord], int]) -> Counter:
    effects = _effects()
    out: Counter = Counter()
    for rec in records:
        seat = seat_of(rec)
        moves = sorted(rec.moves, key=lambda m: m["step"])
        countered: dict[tuple, int] = {}  # (turn, attacker, defender) -> its first counter decision
        for i, m in enumerate(moves):
            if m["actor"] != seat:
                continue
            st = m["state"]
            a = m["actions"][m["chosen"]]
            cards = _cards(st)
            leader = st["players"][seat].get("leader") or {}
            if a["kind"] == "attach" and st["turn_player"] == seat:
                out["attaches"] += 1
                t = cards.get(a.get("target"))
                if t and t["rested"]:
                    out["don_after_attack"] += 1
                elif t and t.get("sick") and t["uid"] != leader.get("uid"):
                    out["don_on_new_character"] += 1
            if a["kind"] == "attack":
                out["attacks"] += 1
                atk = cards.get(a.get("card"))
                nxt = next((n for n in moves[i + 1:i + 4]
                            if n["actor"] == seat and n["state"]["phase"] == "Attack_SelectingTarget"), None)
                tgt = _cards(nxt["state"]).get(nxt["actions"][nxt["chosen"]].get("card")) if nxt else None
                if atk and tgt and atk["power"] < tgt["power"] and not _boosted_past(moves[i + 1:], atk, tgt):
                    out["attack_into_higher_power"] += 1
            hand = {c["uid"] for c in st["players"][seat].get("hand") or []}
            if (st["phase"] == "Attack_WaitOnCounters" and not st.get("effect") and a["kind"] == "click"
                    and a.get("card") in hand):
                atk, dfn = cards.get(st.get("attacker")), cards.get(st.get("defender"))
                if atk and dfn:
                    out["counters_played"] += 1
                    out["counter_after_safe"] += dfn["power"] + st["counter_amount"] > atk["power"]
                    countered.setdefault((st["turn"], atk["uid"], dfn["uid"]), i)
            effect = st.get("effect") or {}
            source = cards.get(effect.get("card"))
            text = effects.get(source["id"], "") if source else ""
            pick = a.get("card") if a["kind"] == "click" else None
            if pick is None or not text:
                continue
            in_battle = st.get("attacker") is not None and st.get("defender") is not None
            if "during this battle" in text and in_battle and pick in _field(st, seat):
                out["battle_boosts"] += 1
                if pick not in (st.get("attacker"), st.get("defender")):
                    out["boost_outside_battle"] += 1
            opp = 1 - seat
            opp_chars = {c["uid"] for c in st["players"][opp].get("characters") or []}
            if _removes(text) and pick in opp_chars:
                out["removals"] += 1
                if any(c["id"] == KYO and not c["silenced"] for c in st["players"][opp].get("characters") or []):
                    out["removal_into_active_kyo"] += 1
        for (_, attacker, defender), i in countered.items():
            out["battles_countered"] += 1
            out["counter_cant_save"] += _hit_landed(moves, i, seat, attacker, defender)
        out["final_hit_losses"] += _final_hit_shortfall(rec, moves, seat) is not None
    return out


def _final_hit_shortfall(rec: HumanGameRecord, moves: list[dict], seat: int) -> int | None:
    """If the seat lost to a hit on its leader at 0 life that it had a counter decision in: the smallest counter that
    would have saved it, read at its last such decision. Else None. The final battle is the last counter step (either
    seat's move) whose defender is the seat's leader; the hit landed at 0 life if the seat's life is empty there."""
    if rec.winner == seat:
        return None
    steps = [m for m in moves if m["state"]["phase"] == "Attack_WaitOnCounters"
             and m["state"].get("defender") == ((m["state"]["players"][seat].get("leader") or {}).get("uid"))]
    if not steps:
        return None
    last = steps[-1]["state"]
    battle = (last["turn"], last.get("attacker"), last.get("defender"))
    if last["players"][seat].get("life"):
        return None
    mine = [m for m in steps if m["actor"] == seat and not m["state"].get("effect")
            and (m["state"]["turn"], m["state"].get("attacker"), m["state"].get("defender")) == battle]
    if not mine:
        return None
    st = mine[-1]["state"]
    cards = _cards(st)
    atk, dfn = cards.get(st["attacker"]), cards.get(st["defender"])
    if not (atk and dfn):
        return None
    # The hit must have landed. At 0 life the leader's life can't drop, so `_hit_landed` is true only when the record
    # ends in this battle (no state follows it); a saved battle with more play after it is not the final hit.
    if not _hit_landed(moves, next(k for k, m in enumerate(moves) if m is mine[-1]), seat, atk["uid"], dfn["uid"]):
        return None
    short = atk["power"] - (dfn["power"] + st["counter_amount"]) + 1000
    return short if short > 0 else None  # one rule for the count and the list, so they can't disagree


def final_hit_shortfalls(records: list[HumanGameRecord], seat_of: Callable[[HumanGameRecord], int]) -> list[int]:
    """One number per final-hit loss (see `count_misplays`), in record order: attacker power - (defender power +
    counter amount) + 1000, at the seat's last counter decision of the battle. The smallest counter that would have saved it."""
    found = (_final_hit_shortfall(r, sorted(r.moves, key=lambda m: m["step"]), seat_of(r)) for r in records)
    return [s for s in found if s is not None]


def _hit_landed(moves: list[dict], i: int, seat: int, attacker: int, defender: int) -> bool:
    """Did this battle's hit land? Judged at the first state after its counter step (the last "take the hit" step is
    often forced, so not recorded): the defending leader has less life, or the attacked character is gone. A game
    that ends in the battle counts as a hit."""
    before = moves[i]["state"]["players"][seat]
    after = next((m["state"] for m in moves[i + 1:]
                  if m["state"]["phase"] != "Attack_WaitOnCounters" or m["state"].get("attacker") != attacker), None)
    if after is None:
        return True
    now = after["players"][seat]
    if (before.get("leader") or {}).get("uid") == defender:
        return len(now.get("life") or []) < len(before.get("life") or [])
    return defender not in {c["uid"] for c in now.get("characters") or []}


def _boosted_past(later: list[dict], atk: dict, tgt: dict) -> bool:
    """At this attack's first counter step (either seat's move), has the attacker at least the target's power?"""
    step = next((n for n in later[:30] if n["state"]["phase"] == "Attack_WaitOnCounters"
                 and n["state"].get("attacker") == atk["uid"]), None)
    if step is None:
        return False
    cards = _cards(step["state"])
    a, t = cards.get(atk["uid"]), cards.get(tgt["uid"])
    return bool(a and t and a["power"] >= t["power"])


def _what_the_pick_did(next_move: dict | None, seat: int) -> str:
    """From the log lines that follow a pick (the next move's log): Deploy, Reveal and Draw, Discard, Trash, ..."""
    if next_move is None:
        return "other"
    prefix = "[You]" if seat == 0 else "[Opponent]"
    lines = [line for line in next_move["log"] if line.startswith(prefix)]
    return next((v for line in lines for v in _VERBS if v in line), "other")


def alvida_checks(records: list[HumanGameRecord], seat_of: Callable[[HumanGameRecord], int]) -> dict[str, int]:
    """offered/taken: Alvida was an option in a pick that then searched it out or played a card, and was the pick;
    in_hand_at_discard/discarded: the same for picks that then discarded or trashed a card."""
    out = {"offered": 0, "taken": 0, "in_hand_at_discard": 0, "discarded": 0}
    for rec in records:
        seat = seat_of(rec)
        moves = sorted(rec.moves, key=lambda m: m["step"])
        for i, m in enumerate(moves):
            if m["actor"] != seat or len(m["actions"]) < 2:
                continue
            cards = _cards(m["state"])
            alv = [k for k, a in enumerate(m["actions"])
                   if a["kind"] in ("deploy", "click") and (cards.get(a.get("card")) or {}).get("id") == ALVIDA]
            if not alv:
                continue
            verb = _what_the_pick_did(moves[i + 1] if i + 1 < len(moves) else None, seat)
            if verb in ("Reveal and Draw", "Deploy"):
                out["offered"] += 1
                out["taken"] += m["chosen"] in alv
            elif verb in ("Discard", "Trash"):
                out["in_hand_at_discard"] += 1
                out["discarded"] += m["chosen"] in alv
    return out


def sureness(net, examples: list) -> float | None:
    """How sure a network is on these decisions: its average chance on its favourite move (ones with a real choice)."""
    return mean_top_prob(net, [e for e, _ in examples if e.act_kind.shape[0] > 1])


def chance_on_his_alvida_picks(net, records: list[HumanGameRecord], db, decks) -> float | None:
    """The network's average chance on Alvida where he took her (from a search or a play). These are decisions the
    Buggy AI is pulled toward in training, so a high number may be memory, not understanding. Each decision is
    encoded in step order from his own seat, whatever order the record keeps its moves in."""
    import torch
    from optcg_ai.encode import collate, encode
    from optcg_ai.imitation import offered_moves
    from optcg_ai.infofilter import build_view
    from optcg_ai.moves import cuts_for
    from optcg_ai.reveals import RevealTracker
    picks = []
    for rec in records:
        moves = sorted(rec.moves, key=lambda m: m["step"])
        tracker = RevealTracker()
        seat_decks = {seat: decks[name] for seat, name in rec.decks.items()}
        cuts = cuts_for(seat_decks.values())
        for i, m in enumerate(moves):
            tracker.feed(m["log"])
            actions, chosen = offered_moves(m, cuts)  # as the AI is offered the decision
            if m["by"] != "human" or len(actions) < 2:
                continue
            cards = _cards(m["state"])
            alv = [j for j, a in enumerate(actions)
                   if a["kind"] in ("deploy", "click") and (cards.get(a.get("card")) or {}).get("id") == ALVIDA]
            verb = _what_the_pick_did(moves[i + 1] if i + 1 < len(moves) else None, rec.human_seat)
            if alv and chosen in alv and verb in ("Reveal and Draw", "Deploy"):
                picks.append((encode(build_view(m["state"], rec.human_seat, tracker, seat_decks), actions, db), alv))
    if not picks:
        return None
    net.eval()
    with torch.no_grad():
        total = sum(torch.softmax(net(collate([enc]))[0][0], 0)[alv].sum().item() for enc, alv in picks)
    return total / len(picks)
