"""Apply the information rules: turn the sim's omniscient state into what one seat may know.

The seat sees the whole board, both trashes, hand sizes, face-up life, both decklists (as counts), and
opponent hand cards that are known (see RevealTracker). Of the decks' order, only the cards it saw go in
(decks_known.py): its own put-backs, and cards sent from a face-up zone into a deck. Never: the opponent's other
hand cards, any other deck order, or any face-down life, including its own.
"""
from __future__ import annotations

from collections import Counter
from dataclasses import dataclass, field

from optcg_ai.cards import Deck
from optcg_ai.reveals import RevealTracker


@dataclass(frozen=True)
class CardView:
    uid: int
    card_id: str
    power: int
    cost: int
    rested: bool
    don: int
    sick: bool
    silenced: bool

    @staticmethod
    def of(c: dict) -> CardView:
        return CardView(uid=c["uid"], card_id=c["id"], power=c["power"], cost=c["cost"], rested=c["rested"],
                        don=c["don"], sick=c["sick"], silenced=c["silenced"])


@dataclass
class SideView:
    leader: CardView | None
    characters: list[CardView]
    stage: list[CardView]
    trash: list[str]
    life_count: int
    life_face_up: list[str]
    hand_count: int
    deck_count: int
    don_active: int
    don_rested: int
    don_deck: int


@dataclass
class SeatView:
    seat: int
    phase: str
    turn: int
    my_turn: bool
    counter_amount: int
    me: SideView
    opp: SideView
    my_hand: list[CardView]
    opp_known_hand: Counter
    my_pool: Counter
    opp_pool: Counter
    shown: list[CardView]
    action_choices: list[CardView]  # "which pending effect first" options, actor only
    attacker: CardView | None
    defender: CardView | None
    in_effect: bool
    my_leader_id: str
    opp_leader_id: str
    uid_index: dict[int, CardView] = field(default_factory=dict)
    # The card whose effect is resolving, and the cards that effect is aimed at (only the ones this seat can see).
    effect_source: CardView | None = None
    effect_targets: list[CardView] = field(default_factory=list)
    # Cards each deck is known (to this seat) to hold: card id -> depths, 0 = the top (decks_known.py).
    my_deck_known: dict[str, list[int]] = field(default_factory=dict)
    opp_deck_known: dict[str, list[int]] = field(default_factory=dict)
    # At a put-back (the actor's own): how many of the shown cards are already placed, first ones first, and whether
    # they go on top of the deck (else the bottom).
    placed: int = 0
    to_top: bool = False


def _side(p: dict, index: dict[int, CardView]) -> SideView:
    def public(cards: list[dict]) -> list[CardView]:
        views = [CardView.of(c) for c in cards]
        index.update({v.uid: v for v in views})
        return views

    leader = public([p["leader"]])[0] if p.get("leader") else None
    for c in p["trash"]:
        index[c["uid"]] = CardView.of(c)
    face_up_life = [c for c in p["life"] if c["face_up"]]
    for c in face_up_life:
        index[c["uid"]] = CardView.of(c)
    return SideView(
        leader=leader, characters=public(p["characters"]), stage=public(p["stage"]),
        trash=[c["id"] for c in p["trash"]], life_count=len(p["life"]),
        life_face_up=[c["id"] for c in face_up_life], hand_count=len(p["hand"]), deck_count=len(p["deck"]),
        don_active=p["don_active"], don_rested=p["don_rested"], don_deck=p["don_deck"],
    )


def _seen(p: dict) -> Counter:
    """Cards of one player that are visible to both players: field, trash and face-up life."""
    ids = [c["id"] for c in p["characters"] + p["stage"] + p["trash"]]
    ids += [c["id"] for c in p["life"] if c["face_up"]]
    return Counter(ids)


def build_view(state: dict, seat: int, tracker: RevealTracker, decks: dict[int, Deck]) -> SeatView:
    """What `seat` may know about the game in `state` (the bridge's omniscient snapshot)."""
    me_raw, opp_raw = state["players"][seat], state["players"][1 - seat]
    index: dict[int, CardView] = {}
    me, opp = _side(me_raw, index), _side(opp_raw, index)

    my_hand = [CardView.of(c) for c in me_raw["hand"]]
    index.update({v.uid: v for v in my_hand})

    shown: list[CardView] = []
    choices: list[CardView] = []
    if state["actor"] == seat:
        # Search / reveal results are shown to the player resolving them, and the pending-effect options
        # are that player's own effects.
        shown = [CardView.of(c) for c in state["shown"]]
        choices = [CardView.of(c) for c in state["action_choices"]]
        index.update({v.uid: v for v in shown + choices})

    known = tracker.known_in_hand(1 - seat)
    real_opp_hand = Counter(c["id"] for c in opp_raw["hand"])
    opp_known = known & real_opp_hand  # never claim more than is actually there

    my_pool = decks[seat].cards - Counter(c["id"] for c in me_raw["hand"]) - _seen(me_raw)
    opp_pool = decks[1 - seat].cards - _seen(opp_raw) - opp_known

    effect = state.get("effect") or {}
    tracker.sync(state)

    def deck_known(owner: int, pool: Counter) -> dict[str, list[int]]:
        out: dict[str, list[int]] = {}
        for card, depth in tracker.decks.known(owner, seat):
            if card in pool:  # a card can only be known in the deck if it is one not seen elsewhere
                out.setdefault(card, []).append(depth)
        return out

    def lookup(uid):
        return index.get(uid) if uid is not None else None

    return SeatView(
        seat=seat, phase=state["phase"], turn=state["turn"], my_turn=state["turn_player"] == seat,
        counter_amount=state["counter_amount"], me=me, opp=opp, my_hand=my_hand, opp_known_hand=opp_known,
        my_pool=my_pool, opp_pool=opp_pool, shown=shown, action_choices=choices,
        attacker=lookup(state.get("attacker")), defender=lookup(state.get("defender")),
        in_effect=state.get("effect") is not None,
        my_leader_id=me.leader.card_id if me.leader else "", opp_leader_id=opp.leader.card_id if opp.leader else "",
        uid_index=index,
        effect_source=lookup(effect.get("card")),
        effect_targets=[v for v in (lookup(u) for u in effect.get("targets") or []) if v is not None],
        my_deck_known=deck_known(seat, my_pool), opp_deck_known=deck_known(1 - seat, opp_pool),
        placed=int(state.get("placed") or 0) if shown else 0, to_top=bool(state.get("to_top")) if shown else False,
    )
