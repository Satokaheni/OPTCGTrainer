"""Turn a SeatView plus its legal actions into tensors.

The state is a set of card tokens (one per visible card, or per card id with a count for pools, trash and
known hand cards), each tagged with its zone. Actions point at tokens by index.
"""
from __future__ import annotations

from collections import Counter
from dataclasses import dataclass, fields

import numpy as np
import torch

from optcg_ai.cards import F_CARD, CardDB
from optcg_ai.enums import BUTTON_TYPES, GAMEPLAY_STATES
from optcg_ai.infofilter import CardView, SeatView

ZONES = ["MY_LEADER", "MY_CHAR", "MY_STAGE", "MY_HAND", "MY_TRASH", "MY_LIFE_UP", "MY_POOL",
         "OPP_LEADER", "OPP_CHAR", "OPP_STAGE", "OPP_KNOWN_HAND", "OPP_TRASH", "OPP_LIFE_UP", "OPP_POOL",
         "SHOWN", "ACTION_CHOICE"]
ACTION_KINDS = ["button", "click", "deploy", "ability", "attack", "attach", "end_turn"]
F_TOK_V1 = 8  # the rocks_v1 networks read only these columns
F_TOK_V2 = 12  # + battle marks: attacking, being attacked, source of the resolving effect, one of its targets
# + version 3: a shown card's place in a put-back ((i+1)/4, placed ones first) and whether it goes on top; and on a pool
# card, the copies its deck is known to hold (/4), and how near the top the nearest and the farthest are (1 = top)
F_TOK = 17
N_CHOICE = 16
_BUTTON_INDEX = {name: i + 1 for i, name in enumerate(BUTTON_TYPES)}  # 0 = not a button
_PHASE_INDEX = {name: i for i, name in enumerate(GAMEPLAY_STATES)}
F_SCALAR = 20 + len(GAMEPLAY_STATES)


@dataclass
class Encoded:
    tok_card: torch.Tensor    # [T] long, CardDB index
    tok_zone: torch.Tensor    # [T] long, index into ZONES
    tok_feat: torch.Tensor    # [T, F_TOK]
    tok_static: torch.Tensor  # [T, F_CARD] printed card features
    scalars: torch.Tensor     # [F_SCALAR]
    act_kind: torch.Tensor    # [A] long
    act_button: torch.Tensor  # [A] long
    act_choice: torch.Tensor  # [A] long
    act_src: torch.Tensor     # [A] long, token index or -1
    act_tgt: torch.Tensor     # [A] long, token index or -1


@dataclass
class Batch:
    tok_card: torch.Tensor
    tok_zone: torch.Tensor
    tok_feat: torch.Tensor
    tok_static: torch.Tensor
    tok_mask: torch.Tensor    # [B, T] True where a real token
    scalars: torch.Tensor
    act_kind: torch.Tensor
    act_button: torch.Tensor
    act_choice: torch.Tensor
    act_src: torch.Tensor
    act_tgt: torch.Tensor
    act_mask: torch.Tensor    # [B, A] True where a real action

    def to(self, device) -> Batch:
        return Batch(**{f.name: getattr(self, f.name).to(device) for f in fields(self)})


class _Tokens:
    def __init__(self, db: CardDB, marks: tuple[int | None, int | None, int | None, set[int]] = (None, None, None, set())):
        self.db = db
        self.attacker, self.defender, self.source, self.targets = marks
        self.card: list[int] = []
        self.zone: list[int] = []
        self.feat: list[list[float]] = []
        self.static: list[np.ndarray] = []
        self.by_uid: dict[int, int] = {}

    def card_view(self, zone: str, v: CardView, place: float = 0.0, to_top: bool = False) -> None:
        self.by_uid[v.uid] = len(self.card)
        self._add(zone, v.card_id, [v.power / 10000, v.cost / 10, float(v.rested), v.don / 10,
                                    float(v.sick), float(v.silenced), 0.25, 0.0,
                                    float(v.uid == self.attacker), float(v.uid == self.defender),
                                    float(v.uid == self.source), float(v.uid in self.targets),
                                    place, float(to_top), 0.0, 0.0, 0.0])

    def counted(self, zone: str, counts: Counter, pool: bool, in_deck: dict[str, list[int]] | None = None) -> None:
        for card_id in sorted(counts):
            depths = (in_deck or {}).get(card_id)
            deck = [len(depths) / 4, max(0.0, 1 - min(depths) / 50), max(0.0, 1 - max(depths) / 50)] if depths \
                else [0.0, 0.0, 0.0]
            self._add(zone, card_id, [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, counts[card_id] / 4, float(pool), 0.0, 0.0, 0.0, 0.0,
                                      0.0, 0.0, *deck])

    def _add(self, zone: str, card_id: str, feat: list[float]) -> None:
        self.card.append(self.db.index(card_id))
        self.zone.append(ZONES.index(zone))
        self.feat.append(feat)
        self.static.append(self.db.features(card_id))


def encode(view: SeatView, actions: list[dict], db: CardDB) -> Encoded:
    return encode_with_index(view, actions, db)[0]


def encode_with_index(view: SeatView, actions: list[dict], db: CardDB) -> tuple[Encoded, dict[int, int]]:
    """The encoding plus which token each visible card (by uid) became."""
    uid = lambda c: c.uid if c is not None else None
    t = _Tokens(db, (uid(view.attacker), uid(view.defender), uid(view.effect_source),
                     {c.uid for c in view.effect_targets}))
    for zone, side in (("MY", view.me), ("OPP", view.opp)):
        if side.leader:
            t.card_view(f"{zone}_LEADER", side.leader)
        for v in side.characters:
            t.card_view(f"{zone}_CHAR", v)
        for v in side.stage:
            t.card_view(f"{zone}_STAGE", v)
        t.counted(f"{zone}_TRASH", Counter(side.trash), pool=False)
        t.counted(f"{zone}_LIFE_UP", Counter(side.life_face_up), pool=False)
    for v in view.my_hand:
        t.card_view("MY_HAND", v)
    t.counted("OPP_KNOWN_HAND", view.opp_known_hand, pool=False)
    t.counted("MY_POOL", view.my_pool, pool=True, in_deck=view.my_deck_known)
    t.counted("OPP_POOL", view.opp_pool, pool=True, in_deck=view.opp_deck_known)
    for i, v in enumerate(view.shown):
        t.card_view("SHOWN", v, place=(i + 1) / 4 if i < view.placed else 0.0, to_top=view.to_top)
    for v in view.action_choices:
        t.card_view("ACTION_CHOICE", v)

    me, opp = view.me, view.opp
    scalars = np.zeros(F_SCALAR, dtype=np.float32)
    scalars[:20] = [
        view.turn / 20, float(view.my_turn), float(view.in_effect),
        me.life_count / 5, opp.life_count / 5, len(view.my_hand) / 10, opp.hand_count / 10,
        me.deck_count / 50, opp.deck_count / 50,
        me.don_active / 10, me.don_rested / 10, me.don_deck / 10,
        opp.don_active / 10, opp.don_rested / 10, opp.don_deck / 10,
        view.counter_amount / 10000,
        (view.attacker.power / 10000) if view.attacker else 0.0,
        (view.defender.power / 10000) if view.defender else 0.0,
        float(view.attacker is not None and view.attacker.uid in {c.uid for c in me.characters + ([me.leader] if me.leader else [])}),
        float(view.defender is not None),
    ]
    if view.phase in _PHASE_INDEX:
        scalars[20 + _PHASE_INDEX[view.phase]] = 1.0

    def ptr(uid):
        return t.by_uid.get(uid, -1) if uid is not None else -1

    return Encoded(
        tok_card=torch.tensor(t.card, dtype=torch.long),
        tok_zone=torch.tensor(t.zone, dtype=torch.long),
        tok_feat=torch.tensor(t.feat, dtype=torch.float32).reshape(-1, F_TOK),
        tok_static=torch.from_numpy(np.stack(t.static)) if t.static else torch.zeros(0, F_CARD),
        scalars=torch.from_numpy(scalars),
        act_kind=torch.tensor([ACTION_KINDS.index(a["kind"]) for a in actions], dtype=torch.long),
        act_button=torch.tensor([_BUTTON_INDEX.get(a.get("button", ""), 0) for a in actions], dtype=torch.long),
        act_choice=torch.tensor([min(max(a.get("choice", -1) + 1, 0), N_CHOICE - 1) for a in actions], dtype=torch.long),
        act_src=torch.tensor([ptr(a.get("card")) for a in actions], dtype=torch.long),
        act_tgt=torch.tensor([ptr(a.get("target")) for a in actions], dtype=torch.long),
    ), dict(t.by_uid)


def collate(items: list[Encoded]) -> Batch:
    """Pad a list of decisions to one batch; masks mark the real tokens and actions."""
    B = len(items)
    T = max(e.tok_card.shape[0] for e in items)
    A = max(e.act_kind.shape[0] for e in items)

    def pad(name, size, fill, trailing=()):
        ref = getattr(items[0], name)
        out = torch.full((B, size, *trailing), fill, dtype=ref.dtype)
        for i, e in enumerate(items):
            v = getattr(e, name)
            out[i, : v.shape[0]] = v
        return out

    tok_mask = torch.zeros(B, T, dtype=torch.bool)
    act_mask = torch.zeros(B, A, dtype=torch.bool)
    for i, e in enumerate(items):
        tok_mask[i, : e.tok_card.shape[0]] = True
        act_mask[i, : e.act_kind.shape[0]] = True
    return Batch(
        tok_card=pad("tok_card", T, 0), tok_zone=pad("tok_zone", T, 0),
        tok_feat=pad("tok_feat", T, 0.0, (F_TOK,)), tok_static=pad("tok_static", T, 0.0, (F_CARD,)),
        tok_mask=tok_mask, scalars=torch.stack([e.scalars for e in items]),
        act_kind=pad("act_kind", A, 0), act_button=pad("act_button", A, 0), act_choice=pad("act_choice", A, 0),
        act_src=pad("act_src", A, -1), act_tgt=pad("act_tgt", A, -1), act_mask=act_mask,
    )
