"""The board, rebuilt from an OPTCGSim replay log's RZ1 lines, in the bridge's state format.

The sim writes one line per card move (RZ1|seq|owner|card|oz|os|dz|ds|vp|ve|rested|powDelta|costDelta|instance),
a count check after each (RZ1|CHK|...), and a line naming each action (RZ1|SEM|...). Before every action line it
re-writes any field card whose rested flag, power or cost changed, so the board read here is exact at each action.
Cards are kept by the sim's own instance number. Deck and DON deck cards no line has named yet are placeholders
that hold their position. See docs/superpowers/plans/2026-11-15-log-board-reader.md for the line formats.

    lb = LogBoard(defs)          # card id -> cardDefinition (data/cards_dump.jsonl)
    for line in log: lb.feed(line)
    state = lb.state()           # same keys as the bridge's StateWriter; decision fields left neutral"""
from __future__ import annotations

import base64
import re
from dataclasses import dataclass

DECK, HAND, CHARS, LIFE, DON_DECK, DON_AREA, TRASH, STAGE, LEADER, DON_ATTACHED = range(10)
FIELD = (LEADER, CHARS, STAGE, DON_AREA)
CHK_ZONES = (DECK, HAND, CHARS, LIFE, DON_DECK, DON_AREA, TRASH, STAGE, LEADER)  # the CHK line's order
LEADER_PARENT = 99
# Hand counters the printed value leaves out: "If you only have Characters without a Counter, this card in your
# hand has a +2000 Counter." Other conditional counters show their printed value.
COUNTER_IF_NO_COUNTERS = {"OP17-118": 2000}
UNSEEN = None
LINK = re.compile(r'link="([^"]+)"')


@dataclass
class _Card:
    inst: int
    owner: int
    id: str = ""
    rested: bool = False
    pd: int = 0  # power change from printed, attached DON left out
    cd: int = 0  # cost change from printed
    vp: int = 1  # seat 1 can see it
    ve: int = 1  # seat 2 can see it
    sick: bool = False
    silenced: bool = False


def _link(name: str) -> str:
    m = LINK.search(name)
    return m.group(1) if m else ""


def _b64(s: str) -> str:
    try:
        return base64.b64decode(s).decode("utf-8", "replace")
    except ValueError:
        return ""


class LogBoard:
    def __init__(self, defs: dict[str, dict]):
        self.defs = defs
        self.cards: dict[int, _Card] = {}
        self.zones: dict[int, dict[int, list]] = {s: {z: [] for z in CHK_ZONES} for s in (1, 2)}
        self.attached: dict[int, int] = {}  # DON instance -> the card it is attached to
        self.turn = 0  # rounds: both players' first turns are turn 1; 0 until the first player's first DON
        self.turn_player = 1  # seat 1 or 2 (seat 1 until the game starts, as the sim shows it)
        self._ends = 0
        self.problems: list[str] = []
        self._filled: set[tuple[int, int]] = set()
        self.ambiguous = 0  # silences that named a card with more than one copy on the field
        self._ply_leader: dict[int, str] = {}  # seat -> leader id from its RZ1|PLY line

    # ---- reading lines

    def feed(self, line: str) -> None:
        if not line.startswith("RZ1|"):
            return
        f = line.split("|")
        if f[1] == "PLY" and len(f) >= 5 and f[4]:
            self._name_leader(int(f[2]), f[4])
        elif f[1].isdigit() and len(f) >= 14:
            self._move(f)
        elif f[1] == "CHK" and len(f) >= 14:
            self._check(f)
        elif f[1] == "SEM" and len(f) >= 9:
            self._semantic(int(f[3]), _b64(f[4]), _b64(f[5]), _b64(f[6]))

    def _move(self, f: list[str]) -> None:
        owner, card = int(f[2]), f[3]
        oz, os_, dz, ds = int(f[4]), int(f[5]), int(f[6]), int(f[7])
        vp, ve, rested, pd, cd, inst = (int(x) for x in f[8:14])
        c = self.cards.get(inst)
        if c is None:
            c = self.cards[inst] = _Card(inst, owner)
            zone = self.zones[owner].get(oz, [])
            if oz == dz and os_ == ds:  # named where it lies (a revealed deck card, or the leader's first line)
                if 0 <= os_ < len(zone) and zone[os_] is UNSEEN:
                    del zone[os_]
            else:
                self._take_placeholder(owner, oz, os_, f[1])
        else:
            self._remove(inst)
        c.owner = owner
        if card:
            c.id = card
        elif dz == LEADER and not c.id:
            c.id = self._ply_leader.get(owner, "")
        c.vp, c.ve, c.rested, c.pd, c.cd = vp, ve, bool(rested), pd, cd
        if dz == CHARS and oz != CHARS:  # summoning sick until its owner's next turn begins
            c.sick = True
        elif dz != CHARS:
            c.sick = False
        if dz != oz or dz not in (CHARS, LEADER):  # a card that changes zone starts unsilenced
            c.silenced = False
        if dz == DON_ATTACHED:
            parent = self._parent(owner, ds // 100)
            if parent is None:
                self.problems.append(f"seq {f[1]}: DON attached to slot {ds} that holds no card")
            else:
                self.attached[inst] = parent
            return
        zone = self.zones[owner][dz]
        zone.insert(min(ds, len(zone)), inst)

    def _take_placeholder(self, owner: int, oz: int, os_: int, seq: str) -> None:
        if oz == DON_ATTACHED:
            return
        zone = self.zones[owner][oz]
        if not zone and oz in (DECK, DON_DECK) and (owner, oz) not in self._filled:
            return  # the deck is still being loaded; the count check right after fills in the rest
        if 0 <= os_ < len(zone) and zone[os_] is UNSEEN:
            del zone[os_]
        elif UNSEEN in zone:
            zone.remove(UNSEEN)
            self.problems.append(f"seq {seq}: first-seen card not at a placeholder (zone {oz} slot {os_})")
        else:
            self.problems.append(f"seq {seq}: first-seen card from zone {oz} slot {os_} with no placeholder")

    def _remove(self, inst: int) -> None:
        if self.attached.pop(inst, None) is not None:
            return
        for zones in self.zones.values():
            for zone in zones.values():
                if inst in zone:
                    zone.remove(inst)
                    return

    def _parent(self, owner: int, slot: int) -> int | None:
        zone = self.zones[owner][LEADER] if slot == LEADER_PARENT else self.zones[owner][CHARS]
        i = 0 if slot == LEADER_PARENT else slot
        return zone[i] if 0 <= i < len(zone) and zone[i] is not UNSEEN else None

    def _check(self, f: list[str]) -> None:
        owner, counts = int(f[3]), [int(x) for x in f[4:14]]
        for zone, want in zip(CHK_ZONES, counts):
            have = len(self.zones[owner][zone])
            if have < want and zone in (DECK, DON_DECK):
                if (owner, zone) in self._filled:
                    self.problems.append(f"seq {f[2]}: seat {owner} zone {zone} short by {want - have}")
                self.zones[owner][zone].extend([UNSEEN] * (want - have))
                self._filled.add((owner, zone))
            elif have > want and zone == DON_DECK and self.turn == 0 and \
                    self.zones[owner][zone].count(UNSEEN) >= have - want:
                for _ in range(have - want):  # a leader that plays with fewer DON, set at setup
                    self.zones[owner][zone].remove(UNSEEN)
            elif have != want:
                self.problems.append(f"seq {f[2]}: seat {owner} zone {zone} has {have}, the sim says {want}")
            elif want and zone in (DECK, DON_DECK):
                self._filled.add((owner, zone))
        attached = sum(1 for p in self.attached.values() if self.cards[p].owner == owner)
        if attached != counts[9]:
            self.problems.append(f"seq {f[2]}: seat {owner} has {attached} DON attached, the sim says {counts[9]}")

    def _semantic(self, owner: int, key: str, s1: str, s2: str) -> None:
        if key == "Log.DrawDon" and self.turn == 0:  # the first player's turn 1 starts with its one DON
            self.turn, self.turn_player, self._ends = 1, owner, 0
        elif key == "Log.EndTurn":
            self._ends += 1
            self.turn_player = 3 - self.turn_player
            self._untap(self.turn_player)
            if self.turn:
                self.turn = 1 + self._ends // 2
        elif key == "Log.AnotherTurn":  # the same player takes another turn: untap, no turn count
            self._untap(self.turn_player)
        elif key in ("Log.GrantRush", "Log.GainRush"):
            target = self._on_field(_link(s2 if key == "Log.GrantRush" else s1), owner, sick=True)
            if target:
                target.sick = False
        elif key in ("Log.SilenceCard", "Log.SilenceCardToEnd"):
            target = self._on_field(_link(s2), 3 - owner, silenced=False, count=True)
            if target:
                target.silenced = True
        elif key == "Log.RestoreSilence":
            target = self._on_field(_link(s1), 3 - owner, silenced=True, count=True)
            if target:
                target.silenced = False

    def _untap(self, seat: int) -> None:
        for i in self.zones[seat][CHARS]:
            self.cards[i].sick = False

    def _name_leader(self, seat: int, card_id: str) -> None:
        """A PLY line names the seat's leader; in ranked logs seat 2's leader line comes before it, unnamed."""
        self._ply_leader[seat] = card_id
        for i in self.zones[seat][LEADER]:
            if i is not UNSEEN and not self.cards[i].id:
                self.cards[i].id = card_id

    def _on_field(self, card_id: str, first_seat: int, count: bool = False, **want) -> _Card | None:
        """The leader or character with this id and the wanted flags (silenced=..., sick=...), looking at
        first_seat's field first. With count, more than one match is counted in `ambiguous`."""
        found = [self.cards[i] for seat in (first_seat, 3 - first_seat) for zone in (LEADER, CHARS)
                 for i in self.zones[seat][zone] if i is not UNSEEN and self.cards[i].id == card_id
                 and all(getattr(self.cards[i], k) == v for k, v in want.items())]
        self.ambiguous += count and len(found) > 1
        return found[0] if found else None

    # ---- the board

    def _printed(self, card_id: str) -> dict:
        return self.defs.get(card_id) or {}

    def _card(self, inst, seat: int, zone: int) -> dict:
        if inst is UNSEEN:
            return {"uid": 0, "id": "", "power": 0, "cost": 0, "rested": False, "face_up": False, "don": 0,
                    "sick": False, "silenced": False}
        c = self.cards[inst]
        d = self._printed(c.id)
        power, cost = d.get("cardPower", 0), d.get("cardCost", 0)
        don = sum(1 for p in self.attached.values() if p == inst)
        if zone in FIELD:
            power += c.pd + (1000 * don if c.owner == self.turn_player else 0)
            cost += c.cd
        if zone in (HAND, LIFE):
            face_up = bool(c.ve if c.owner == 1 else c.vp)
        else:
            face_up = zone != DECK
        return {"uid": inst if seat == 1 else -inst, "id": c.id, "power": power, "cost": cost, "rested": c.rested,
                "face_up": face_up, "don": don, "sick": c.sick, "silenced": c.silenced}

    def _player(self, seat: int) -> dict:
        z = self.zones[seat]
        cards = lambda zone: [self._card(i, seat, zone) for i in z[zone]]
        hand = cards(HAND)
        chars = cards(CHARS)  # at least one Character, and none with a Counter (as the sim reads it)
        no_counters = bool(chars) and all(not self._printed(c["id"]).get("cardCounter") for c in chars)
        for h in hand:
            h["counter"] = self._printed(h["id"]).get("cardCounter", 0)
            if h["id"] in COUNTER_IF_NO_COUNTERS and no_counters:
                h["counter"] = COUNTER_IF_NO_COUNTERS[h["id"]]
        don_area = [self.cards[i] for i in z[DON_AREA] if i is not UNSEEN]
        return {
            "leader": self._card(z[LEADER][0], seat, LEADER) if z[LEADER] else None,
            "characters": cards(CHARS), "stage": cards(STAGE), "hand": hand, "life": cards(LIFE),
            "trash": cards(TRASH), "deck": cards(DECK), "don_deck": len(z[DON_DECK]),
            "don_active": sum(1 for c in don_area if not c.rested), "don_rested": sum(1 for c in don_area if c.rested),
        }

    def state(self) -> dict:
        tp = self.turn_player - 1
        return {"turn": self.turn, "turn_player": tp, "actor": tp, "phase": None, "counter_amount": 0,
                "power_on_owners_turn": True, "effect": None, "attacker": None, "defender": None, "shown": [],
                "action_choices": [], "players": [self._player(1), self._player(2)]}
