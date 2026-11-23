"""The decisions in an OPTCGSim replay log: at each, the board in the bridge's state format, the moves the bridge would
offer there (rebuilt from the board and the card data), and the move taken.

The log names actions only after the fact, so each decision is placed just before the first line its move caused. See
docs/superpowers/plans/2026-11-16-ranked-examples.md for the kinds and how each is read.

    for d in find_decisions(lines, defs): d.seat, d.kind, d.state, d.actions, d.chosen, d.pos"""
from __future__ import annotations

import re
from dataclasses import dataclass

from optcg_ai.cards import _keywords
from optcg_ai.logboard import CHARS, DECK, DON_AREA, DON_ATTACHED, HAND, LEADER, LIFE, STAGE, TRASH, LogBoard, \
    _b64, _link

KINDS = ("main", "target", "block", "counter", "mulligan", "trigger")
_PHASE_KIND = {"PlayerTurn_Action": "main", "Attack_SelectingTarget": "target", "Attack_WaitOnBlocker": "block",
               "Attack_WaitOnCounters": "counter", "Start_WaitOnMulliganChoice": "mulligan",
               "Life_ActivateTrigger": "trigger"}
COUNTER_KEYS = ("Log.Counter", "Log.UseCounter", "Log.EventCounter")
_NAMES_BATTLE_ONLY = {"Log.Attack", "Log.Blocker"}  # name the battle's cards but write no field lines after them
CHARACTER, EVENT, STAGE_CARD = 1, 2, 3  # cardType
# Lines that are main-phase moves of their own, or the game's own steps: never the start of an ability
_END_OF_TURN = {"Log.RestoreAttack", "Log.RestoreSilence", "Log.RestoreCost"}  # logged after the end-turn choice
_NOT_ABILITY = {"Log.Deploy", "Log.AttachDonMulti", "Log.EndTurn", "Log.Attack", "Log.DrawCard", "Log.DrawDon",
                "Log.CombatResult", "Log.LeaderHit", "Log.AttackFail", "Log.Destroyed", "Log.Mulligan",
                "Log.CantPlayAnyCharactersToField", "Log.RestoreAttack", "Log.RestoreSilence", "Log.Concede",
                "Log.TopDeckToBottom", "Log.TopDeckToTop", *COUNTER_KEYS,
                "Log.DrawFromTrash", "Log.TrashCard"}  # these two name the card they move, not their source


def _button(name: str) -> dict:
    return {"kind": "button", "button": name, "choice": -1}


def _set(v) -> bool:
    """A card-data field that holds something (a condition, when it is one of a passive's)."""
    if isinstance(v, dict):
        return any(_set(x) for x in v.values())
    if isinstance(v, list):
        return bool(v)
    return v not in (False, 0, "", None, -1)


_NOT_CONDITIONS = {"Passive", "Description", "OncePerTurn"}


@dataclass
class Decision:
    seat: int  # 0 or 1 (the log's owner 1 or 2)
    kind: str  # one of KINDS
    state: dict  # the board, bridge format, with the decision's phase, actor, attacker, defender, counter amount
    actions: list[dict] | None  # the moves the bridge would offer; None when they can't be rebuilt
    chosen: int | None  # the move taken, an index into actions; None when it isn't among them
    pos: int  # lines[:pos] were read into the board


def saved_kind(state: dict) -> str | None:
    """The kind of a decision the bridge saved, or None when it is one this module doesn't read (an effect choice,
    a pending-effect order, a deploy swap, a main-phase move by the player who isn't taking the turn)."""
    if state.get("effect") or state.get("action_choices"):
        return None
    kind = _PHASE_KIND.get(state.get("phase"))
    if kind == "main" and state.get("actor") != state.get("turn_player"):
        return None
    return kind


# ---- the log's lines, parsed once

@dataclass(frozen=True)
class _Move:
    owner: int
    card: str
    oz: int
    os: int
    dz: int
    ds: int
    rested: int
    inst: int
    pd: int = 0  # power change from printed

    @property
    def in_place(self) -> bool:  # a field update: same zone, same slot
        return self.oz == self.dz and self.os == self.ds


@dataclass(frozen=True)
class _Sem:
    owner: int
    key: str
    s1: str
    s2: str
    i1: int


@dataclass(frozen=True)
class _Defender:
    owner: int  # the defending card's owner
    inst: int
    mode: str  # "redirect": the attack's target; "block": a blocker


@dataclass(frozen=True)
class _Combat:
    owner: int  # the attacker's owner
    attacker: int
    target: int


_CHK, _OTHER = "CHK", "OTHER"
# The board printouts the sim writes as a turn ends ("[P1] Hand: [...]"; "[] Hand: ..." in his solo games)
_SNAPSHOT = re.compile(r"^\[(P[12]|You|Opponent|)\] (Hand|Board|Trash|Life): ")


def _int(s: str) -> int:
    return int(s) if s.lstrip("-").isdigit() else -999


def _parse(line: str):
    if not line.startswith("RZ1|"):
        return None  # text
    f = line.split("|")
    if f[1].isdigit() and len(f) >= 14:
        return _Move(int(f[2]), f[3], int(f[4]), int(f[5]), int(f[6]), int(f[7]), int(f[10]), int(f[13]), int(f[11]))
    if f[1] == "SEM" and len(f) >= 9:
        return _Sem(_int(f[3]), _b64(f[4]), _b64(f[5]), _b64(f[6]), _int(f[7]))
    if f[1] == "DEFENDER" and len(f) >= 6:
        return _Defender(_int(f[3]), _int(f[4]), f[5])
    if f[1] == "COMBAT" and len(f) >= 6:
        return _Combat(_int(f[3]), _int(f[4]), _int(f[5]))
    return _CHK if f[1] == "CHK" else _OTHER


@dataclass
class _Battle:
    attacker: int  # instances
    defender: int
    seat: int  # the defending owner (1 or 2)
    stage: str = "block"  # block -> counter -> damage
    amount: int = 0  # counter power added so far


class _Finder:
    def __init__(self, lines: list[str], defs: dict[str, dict]):
        self.lines, self.defs = lines, defs
        self.recs = [_parse(line) for line in lines]
        self.snaps = {i for i, line in enumerate(lines) if _SNAPSHOT.match(line)}
        self.lb = LogBoard(defs)
        self.out: list[Decision] = []
        self.mulliganed: set[int] = set()
        self.attacker: int | None = None  # resting to attack, its target not picked yet
        self.target: int | None = None  # the picked target, until Log.Attack
        self.battle: _Battle | None = None
        self.trigger: tuple[int, int] | None = None  # (owner, instance) of a life card waiting on its trigger
        self.main: int | None = None  # the owner whose main phase is open (from its DrawDon to its EndTurn)
        self.disabled: set[int] = set()  # instances kept from attacking
        # Effects on a card named only by id: {instance: True} when one card matches, {each copy: None} when several do
        self.unblockable: dict[int, bool | None] = {}  # attackers granted [Unblockable] this turn
        self.cant_rest: dict[int, bool | None] = {}  # "cannot be rested" until its owner's next turn ends
        self.used: set[tuple[int, int]] = set()  # (instance, action) once-per-turn abilities used this turn
        self.locked: set[int] = set()  # owners who can't play Characters this turn
        self.acting: set[str] = set()  # card ids whose effects belong to the main move being resolved
        self.acting_inst: set[int] = set()  # and that move's own card, when it has one
        self.first_key = ""  # the first effect line of the ability being resolved
        self.ability_until = -1  # the line of the effect that the last ability decision was read for
        self.deploy_read = False  # the play's decision was read at its DON, before its Deploy line
        self.drag_left = 0  # DON of the current drag still to come
        self.drag_skip = False  # the drag's first DON was read at its line
        self.end_read = False  # the end-turn decision was read before the end-of-turn lines
        self.drawing = 0  # cards of the turn's draw still to come (logged after its Log.DrawCard line)
        self.hand_trashed: set[int] = set()  # owners a card of whose hand an effect trashed this turn
        self.last_hand_trash: tuple[int, str] | None = None  # (owner, card id) of the latest hand-to-trash move

    def run(self) -> list[Decision]:
        for i, line in enumerate(self.lines):
            self._before(i, self.recs[i])
            self.lb.feed(line)
            self._after(self.recs[i])
        return self.out

    # ---- helpers

    def _uid(self, inst: int) -> int:
        return inst if self.lb.cards[inst].owner == 1 else -inst

    def _state(self, phase: str, owner: int, counter_amount: int = 0) -> dict:
        st = self.lb.state()
        st.update(phase=phase, actor=owner - 1, counter_amount=counter_amount)
        if self.battle:
            st.update(attacker=self._uid(self.battle.attacker), defender=self._uid(self.battle.defender))
        elif self.attacker is not None:
            st.update(attacker=self._uid(self.attacker))
        return st

    def _emit(self, i: int, kind: str, owner: int, state: dict, actions: list[dict] | None, taken: dict | None) -> None:
        chosen = actions.index(taken) if actions is not None and taken in actions else None
        self.out.append(Decision(owner - 1, kind, state, actions, chosen, i))

    def _next(self, i: int):
        """The next line after i that isn't a count check or text."""
        for rec in self.recs[i + 1:]:
            if rec is not None and rec is not _CHK:
                return rec
        return None

    def _keywords(self, inst: int) -> set[str]:
        return _keywords(self.defs.get(self.lb.cards[inst].id) or {})

    def _field(self, owner: int, zone: int) -> list[int]:
        return [i for i in self.lb.zones[owner][zone] if i is not None]

    # ---- reading

    def _before(self, i: int, rec) -> None:
        if self.trigger and rec is not None and rec is not _CHK and not (
                isinstance(rec, _Move) and rec.in_place and rec.dz in (LEADER, CHARS, STAGE)):  # field updates
            self._trigger(i, rec)
        if self.main is not None and self._idle():
            self._main(i, rec)
        if isinstance(rec, _Move):
            if self.lb.turn == 0:
                self._mulligan(i, rec)
            self._resting(i, rec)
        elif isinstance(rec, (_Defender, _Combat)) and self.attacker is not None and self.target is None:
            self._target(i, rec)
        if self.battle and self.battle.stage == "block":
            self._block(i, rec)
        if self.battle and self.battle.stage == "counter" and (
                isinstance(rec, _Sem) and (rec.key in COUNTER_KEYS or rec.key == "Log.CombatResult")
                or self._resolves(i, rec)):
            self._counter(i, rec)

    def _after(self, rec) -> None:
        if isinstance(rec, _Sem):
            if rec.key == "Log.Attack" and self.attacker is not None and self.target is not None:
                self.battle = _Battle(self.attacker, self.target, 3 - rec.owner)
                self.attacker = self.target = None
            elif rec.key == "Log.CombatResult" and self.battle:
                self.battle.stage = "damage"
                self.acting = set()  # the attack's own effects are over
            elif rec.key == "Log.EndTurn":
                self.battle, self.end_read = None, False
                self.main = self.lb.turn_player if self.lb.turn else None  # its main phase follows its draws
                self.used.clear()
                self.locked.clear()
                self.hand_trashed.clear()
                self.unblockable.clear()
                self.cant_rest = {c: v for c, v in self.cant_rest.items() if self.lb.cards[c].owner != rec.owner}
            elif rec.key in ("Log.ActionTrashCard", "Log.TrashCard") and self.last_hand_trash \
                    and _link(rec.s2) == self.last_hand_trash[1]:
                self.hand_trashed.add(self.last_hand_trash[0])  # trashed from the hand by an effect
            elif rec.key == "Log.DrawCard":
                self.drawing = max(rec.i1, 0)
            elif rec.key == "Log.DrawDon" and self.lb.turn and rec.owner == self.lb.turn_player:
                self.main = rec.owner
            elif rec.key == "Log.Deploy":
                self.deploy_read = False
                self.acting |= self._on_play(_link(rec.s1))
            elif rec.key == "Log.ActionDeploy":
                self.acting |= self._on_play(_link(rec.s2))
            elif rec.key == "Log.CantPlayAnyCharactersToField":
                self.locked.add(rec.owner)
            elif rec.key == "Log.DisableAttack":
                hit = self._on_field(3 - rec.owner, _link(rec.s2), lambda c: c not in self.disabled)
                if hit is not None:
                    self.disabled.add(hit)
            elif rec.key == "Log.ActionGrantUnblockable":
                self._mark(self.unblockable, (rec.owner, 3 - rec.owner), _link(rec.s2))
            elif rec.key == "Log.DisableRest":
                self._mark(self.cant_rest, (3 - rec.owner,), _link(rec.s2))
            elif rec.key == "Log.RestoreAttack":
                hit = self._on_field(rec.owner, _link(rec.s1), lambda c: c in self.disabled)
                self.disabled.discard(hit)
        if isinstance(rec, _Sem):
            self.last_hand_trash = None
        elif isinstance(rec, _Move):
            if rec.oz == HAND and rec.dz == TRASH:
                self.last_hand_trash = (rec.owner, rec.card)
            if rec.oz != rec.dz:
                self.disabled.discard(rec.inst)
                self.unblockable.pop(rec.inst, None)
                self.cant_rest.pop(rec.inst, None)
            if rec.oz == LIFE and rec.dz == HAND and self.battle and self.battle.stage == "damage" \
                    and "Trigger" in self._keywords(rec.inst):
                self.trigger = (rec.owner, rec.inst)

    def _mulligan(self, i: int, m: _Move) -> None:
        keep, back = m.oz == DECK and m.dz == LIFE, m.oz == HAND and m.dz == DECK
        if m.owner in self.mulliganed or not (keep or back) or len(self.lb.zones[m.owner][HAND]) != 5:
            return
        self.mulliganed.add(m.owner)
        actions = [_button("StartingHand_Keep"), _button("StartingHand_Mulligan")]
        self._emit(i, "mulligan", m.owner, self._state("Start_WaitOnMulliganChoice", m.owner), actions,
                   actions[0] if keep else actions[1])

    def _resting(self, i: int, m: _Move) -> None:
        """The turn player's leader or character resting right before an attack's target line: it attacks."""
        if not (m.in_place and m.dz in (LEADER, CHARS) and m.rested and m.owner == self.lb.turn_player):
            return
        c = self.lb.cards.get(m.inst)
        nxt = self._next(i)
        if c is None or c.rested or not ((isinstance(nxt, _Defender) and nxt.mode == "redirect")
                                         or (isinstance(nxt, _Combat) and nxt.owner == m.owner)):
            return
        if self.main == m.owner and self._idle():
            self._main_decision(i, m.owner, {"kind": "attack", "card": self._uid(m.inst)}, {c.id})
        self.battle, self.attacker, self.target = None, m.inst, None

    # ---- the main phase

    def _idle(self) -> bool:
        """No attack, battle step or trigger is under way: the turn player's next main-phase move can come."""
        return self.trigger is None and self.attacker is None and (self.battle is None or self.battle.stage == "damage")

    def _mark(self, marks: dict, owners: tuple, card_id: str) -> None:
        """Mark the leader or character with this id, on the first of these owners' fields that has one; with several
        copies there, each is marked as maybe (None)."""
        for owner in owners:
            hits = [c for z in (LEADER, CHARS) for c in self._field(owner, z) if self.lb.cards[c].id == card_id]
            if hits:
                for c in hits:
                    marks[c] = True if len(hits) == 1 else (marks.get(c) or None)
                return

    def _on_field(self, owner: int, card_id: str, want) -> int | None:
        hits = [c for z in (LEADER, CHARS) for c in self._field(owner, z) if self.lb.cards[c].id == card_id and want(c)]
        return hits[0] if hits else None

    def _main_decision(self, i: int, owner: int, taken: dict | None, acting: set[str]) -> None:
        self.battle = None
        self._emit(i, "main", owner, self._state("PlayerTurn_Action", owner), self._main_moves(owner), taken)
        self.acting = set(acting)
        card = (taken or {}).get("card")
        self.acting_inst = {abs(card)} if card is not None else set()
        if taken and taken["kind"] == "ability":  # a once-per-turn ability is not offered again this turn
            inst, k = abs(taken["card"]), taken["choice"]
            if ((self.defs.get(self.lb.cards[inst].id) or {}).get("actionV3s") or [])[k].get("proc", {}).get("OncePerTurn"):
                self.used.add((inst, k))

    def _turn_ends(self, i: int) -> bool:
        """From line i come only what ending the turn logs before its own line (restores, the board printouts, buffs
        running out), then the turn player's Log.EndTurn."""
        j = i
        while j < len(self.recs) and (self.recs[j] is None or self.recs[j] is _CHK
                                      or (isinstance(self.recs[j], _Move) and self.recs[j].in_place)
                                      or (isinstance(self.recs[j], _Sem) and self.recs[j].key in _END_OF_TURN)):
            j += 1
        end = self.recs[j] if j < len(self.recs) else None
        return isinstance(end, _Sem) and end.key == "Log.EndTurn" and end.owner == self.main

    def _main(self, i: int, rec) -> None:
        tp = self.main
        if not self.end_read and ((rec is None and i in self.snaps) or (
                isinstance(rec, _Sem) and rec.owner == tp and rec.key in _END_OF_TURN)) and self._turn_ends(i):
            self._main_decision(i, tp, {"kind": "end_turn"}, set())
            self.end_read = True
            return
        if isinstance(rec, _Sem) and rec.owner == tp:
            if rec.key == "Log.EndTurn" and not self.end_read:
                self._main_decision(i, tp, {"kind": "end_turn"}, set())
            elif rec.key == "Log.AttachDonMulti":
                don = next((m for m in self.recs[i + 1:] if isinstance(m, _Move) and m.dz == DON_ATTACHED), None)
                self._main_decision(i, tp, self._attach(don), set())
                self.drag_left, self.drag_skip = max(rec.i1, 1) - 1, True
            elif rec.key == "Log.Deploy" and not self.deploy_read:
                self._main_decision(i, tp, self._played(i), self._on_play(_link(rec.s1)))
            elif rec.key not in _NOT_ABILITY and i > self.ability_until:
                self._ability(i, i, rec)
            return
        if not isinstance(rec, _Move) or rec.owner != tp:
            return
        if self.drawing and rec.oz == DECK and rec.dz == HAND:
            self.drawing -= 1  # the turn's own draw
            return
        if rec.oz == DON_AREA and rec.dz == DON_ATTACHED:
            if self.drag_skip:
                self.drag_skip = False
            elif self.drag_left > 0:
                self.drag_left -= 1
                self._main_decision(i, tp, self._attach(rec), set())
            return
        if rec.in_place and rec.dz == DON_AREA and rec.rested and not self.deploy_read:
            j = self._skip(i, lambda m: m.in_place and m.dz == DON_AREA and m.rested)
            while j < len(self.recs) and isinstance(self.recs[j], _Sem) and self.recs[j].key == "Log.TrashCard":
                j = self._skip(j + 1, lambda m: False)  # the Character a play onto a full field swaps out
            sem = self.recs[j] if j < len(self.recs) else None
            if isinstance(sem, _Sem) and sem.key == "Log.Deploy" and sem.owner == tp:
                self._main_decision(i, tp, self._played(j), self._on_play(_link(sem.s1)))
                self.deploy_read = True
            return
        if i > self.ability_until and self._before_effect(rec):
            j = self._skip(i, self._before_effect)
            sem = self.recs[j] if j < len(self.recs) else None
            if isinstance(sem, _Sem) and sem.owner == tp and sem.key not in _NOT_ABILITY:
                self._ability(i, j, sem)
            elif rec.oz == HAND and rec.dz == TRASH and self._main_actions(rec.inst) \
                    and self.lb.cards[rec.inst].id not in self.acting \
                    and not (isinstance(sem, _Sem) and sem.key == "Log.ActionTrashCard"):
                # an Event played for nothing: it goes to the trash and no line of its own follows
                self._main_decision(i, tp, self._ability_move(rec.inst), {self.lb.cards[rec.inst].id})
                self.ability_until = j - 1

    def _on_play(self, card_id: str) -> set[str]:
        """A played card whose effects right after are its [On Play]; one without an [On Play] can only be using its
        ability."""
        acts = (self.defs.get(card_id) or {}).get("actionV3s") or []
        return {card_id} if any((a.get("proc") or {}).get("OnPlay") for a in acts) else set()

    def _skip(self, i: int, allowed) -> int:
        """The first line from i that is neither text, a count check nor an allowed move."""
        j = i
        while j < len(self.recs) and (self.recs[j] is None or self.recs[j] is _CHK
                                      or (isinstance(self.recs[j], _Move) and allowed(self.recs[j]))):
            j += 1
        return j

    def _before_effect(self, m: _Move) -> bool:
        """A move an effect logs before its own line: a draw, a card trashed from hand or the field (the effect's own
        source among them), or attached DON going back to the DON area with its card."""
        return m.owner == self.main and ((m.oz == DECK and m.dz == HAND) or (m.dz == TRASH and m.oz in (HAND, CHARS, STAGE))
                                         or (m.oz == DON_ATTACHED and m.dz == DON_AREA))

    def _ability(self, i: int, j: int, sem: _Sem) -> None:
        """An effect line of the turn player's whose source has a main-phase ability, and that nothing under way
        explains: that ability was used, and its first line (i) is where it was chosen."""
        source = _link(sem.s1)
        if not source:
            return
        owner = self.main
        cands = [c for c in self._zone_cards(owner, (HAND,)) if self.lb.cards[c].id == source
                 and (self.defs.get(source) or {}).get("cardType") == EVENT] + \
                [c for c in self._zone_cards(owner, (LEADER, CHARS, STAGE)) if self.lb.cards[c].id == source]
        cands = [c for c in cands if self._main_actions(c)]
        if source in self.acting and sem.key != "Log.RestDon":  # resting DON always pays for a new use
            # the move under way explains it, unless its ability starts over from another copy that can use it now
            me = self.lb.state()["players"][owner - 1]
            cands = [c for c in cands if sem.key == self.first_key and c not in self.acting_inst and any(
                self._can_use(c, k, me["don_active"], len(me["hand"])) for k in self._main_actions(c))]
        if not cands:
            return
        user = cands[0] if len(cands) == 1 else self._user(cands, i)
        self._main_decision(i, owner, self._ability_move(user) if user is not None else None, {source})
        self.ability_until, self.first_key = j, sem.key
        if user is None:
            self.acting_inst = set()

    def _user(self, cands: list[int], i: int) -> int | None:
        """Of several copies, the one whose cost shows within the next lines: it rests, or goes to the trash."""
        for rec in self.recs[i:i + 24]:
            if isinstance(rec, _Move) and rec.inst in cands and ((rec.in_place and rec.rested) or rec.dz == TRASH):
                return rec.inst
        return None

    def _ability_move(self, inst: int) -> dict | None:
        """The ability move for this card, when it has exactly one."""
        acts = self._main_actions(inst)
        return {"kind": "ability", "card": self._uid(inst), "choice": acts[0]} if len(acts) == 1 else None

    def _main_actions(self, inst: int) -> list[int]:
        """Indices of the card's main-phase abilities ([Activate: Main], or an Event's [Main])."""
        return [k for k, a in enumerate((self.defs.get(self.lb.cards[inst].id) or {}).get("actionV3s") or [])
                if (a.get("proc") or {}).get("ActivateMain")]

    def _zone_cards(self, owner: int, zones) -> list[int]:
        return [c for z in zones for c in self._field(owner, z)]

    def _played(self, sem_at: int) -> dict | None:
        card = next((m for m in self.recs[sem_at + 1:] if isinstance(m, _Move) and m.oz == HAND
                     and m.dz in (CHARS, STAGE)), None)
        return {"kind": "deploy", "card": self._uid(card.inst)} if card and card.inst in self.lb.cards else None

    def _attach(self, don: _Move | None) -> dict | None:
        if don is None:
            return None
        parent = self.lb._parent(don.owner, don.ds // 100)
        return {"kind": "attach", "target": self._uid(parent)} if parent is not None else None

    def _main_moves(self, owner: int) -> list[dict] | None:
        """The bridge's main-phase moves (bridge/ActionEnumerator.cs MainPhase): per hand card, then the leader, each
        character and the stage, its play, abilities and attack; then one attach per leader or character while any
        DON is active; then end turn. None when one of them hangs on something this module doesn't read."""
        st = self.lb.state()
        me = st["players"][owner - 1]
        active, hand_n = me["don_active"], len(me["hand"])
        out: list[dict] = []
        for c in me["hand"]:
            inst, d = abs(c["uid"]), self.defs.get(c["id"]) or {}
            kind = d.get("cardType")
            if kind in (CHARACTER, STAGE_CARD) and not (kind == CHARACTER and owner in self.locked):
                cost = self._hand_cost(inst, c["cost"])
                if cost is None:
                    return None
                if cost <= active:
                    out.append({"kind": "deploy", "card": c["uid"]})
            if kind == EVENT:
                for k in self._main_actions(inst):
                    ok = self._can_use(inst, k, active, hand_n)
                    if ok is None:
                        return None
                    if ok:
                        out.append({"kind": "ability", "card": c["uid"], "choice": k})
        for zone in (LEADER, CHARS, STAGE):
            for inst in self._field(owner, zone):
                for k in self._main_actions(inst):
                    ok = self._can_use(inst, k, active, hand_n)
                    if ok is None:
                        return None
                    if ok:
                        out.append({"kind": "ability", "card": self._uid(inst), "choice": k})
                if zone != STAGE:
                    can = self._can_attack(inst)
                    if can is None:
                        return None
                    if can:
                        out.append({"kind": "attack", "card": self._uid(inst)})
        if active > 0:
            out += [{"kind": "attach", "target": self._uid(c)} for c in self._zone_cards(owner, (LEADER, CHARS))]
        return out + [{"kind": "end_turn"}]

    def _hand_cost(self, inst: int, cost: int) -> int | None:
        """A hand card's cost to play: the board's cost plus its passive hand cost changes that are on."""
        for a in (self.defs.get(self.lb.cards[inst].id) or {}).get("actionV3s") or []:
            proc, step = a.get("proc") or {}, (a.get("steps") or [{}])[0]
            change = (step.get("effect") or {}).get("HandCostChange", 0)
            if not (proc.get("Passive") and change):
                continue
            conds = [k for k, v in proc.items() if _set(v) and k not in _NOT_CONDITIONS]
            if conds == ["MyHandTrashed"]:
                cost += change if self.lb.cards[inst].owner in self.hand_trashed else 0
            elif conds:
                return None
            else:
                cost += change
        return max(cost, 0)

    def _can_use(self, inst: int, k: int, active: int, hand_n: int) -> bool | None:
        """Whether the bridge offers this main-phase ability now (the sim's own use check, as far as read here)."""
        c = self.lb.cards[inst]
        a = ((self.defs.get(c.id) or {}).get("actionV3s") or [])[k]
        proc = a.get("proc") or {}
        if c.silenced and (self.defs.get(c.id) or {}).get("cardType") != EVENT:
            return False
        if proc.get("OncePerTurn") and (inst, k) in self.used:
            return False
        if proc.get("Active") and c.rested:
            return False
        for key, v in proc.items():
            if key in _NOT_CONDITIONS or key in ("ActivateMain", "Active") or not _set(v):
                continue
            if key == "AvailableDon":
                ok = active >= v
            elif key == "DonXOrMore":
                p = self.lb.state()["players"][c.owner - 1]
                ok = p["don_active"] + p["don_rested"] + sum(
                    1 for x in self.lb.attached.values() if self.lb.cards[x].owner == c.owner) >= v
            else:
                ok = self._condition(c.owner, inst, key, v, proc)
            if not ok:
                return ok
        step = (a.get("steps") or [{}])[0]
        effect, details = step.get("effect") or {}, step.get("details") or {}
        if effect.get("DonTap", 0) > active or (effect.get("RestSelf") and c.rested):
            return False
        for key, v in details.items():
            if key == "Required" or not _set(v):
                continue
            if key == "FullTargetsRequired":  # the bridge's FirstStepRuns: its targets must all be there
                specs = step.get("target") or []
                for t in v:
                    spec = specs[t] if 0 <= t < len(specs) else {}
                    keys = {k for k, x in spec.items() if _set(x)}
                    if not (spec.get("HandCard") and spec.get("FriendlyOnly") and keys <= {"HandCard", "FriendlyOnly",
                                                                                          "TargetCount"}):
                        return None
                    others = hand_n - (inst in self.lb.zones[c.owner][HAND])
                    if others < max(spec.get("TargetCount", 1), 1):
                        return False
            elif key == "HandXOrMore":
                if hand_n < v:
                    return False
            else:
                return None
        return True

    def _can_attack(self, inst: int) -> bool | None:
        """The sim's Attack button (FindPossibleCardActions): active, not sick unless it has Rush, from turn 2, and
        nothing keeps it from attacking; then the bridge needs a target it can reach."""
        c = self.lb.cards[inst]
        if c.rested or inst in self.disabled or self.lb.turn < 2 or self.cant_rest.get(inst, False):
            return False
        if inst in self.cant_rest:  # a copy of the card named
            return None
        stop = self._cant_attack(inst)
        if stop is None or stop:
            return None if stop is None else False
        if c.sick:
            rush = self._has(inst, "Rush")
            rush_chars = self._has(inst, "RushCharacters")
            if rush is None or rush_chars is None:
                return None
            if not (rush or rush_chars):
                return False
        targets = self._targets(inst)
        return None if targets is None else bool(targets)

    def _cant_attack(self, inst: int) -> bool | None:
        """Its own "cannot attack", or a field card's "these Characters cannot attack" (the sim's CardCantAttack)."""
        own = self._has(inst, "PassiveCantAttack")
        if own is None or own:
            return own
        if inst not in self.lb.zones[self.lb.cards[inst].owner][CHARS]:
            return False
        unknown = False
        for seat in (1, 2):
            for src in self._field(seat, CHARS):
                for a in (self.defs.get(self.lb.cards[src].id) or {}).get("actionV3s") or []:
                    step = (a.get("steps") or [{}])[0]
                    if not ((a.get("proc") or {}).get("Passive") and (step.get("effect") or {}).get("FieldCantAttack")):
                        continue
                    on = self._in_effect(src, a)
                    hit = self._matches(src, step.get("target") or [], inst) if on else False
                    if on is None or hit is None:
                        unknown = True
                    elif hit:
                        return True
        return None if unknown else False

    def _matches(self, source: int, specs: list[dict], inst: int) -> bool | None:
        """Whether the card fits one of an effect's target specs (as far as read here: on the field, whose side,
        cost range); None for a spec with anything else in it."""
        c, src = self.lb.cards[inst], self.lb.cards[source]
        cost = (self.defs.get(c.id) or {}).get("cardCost", 0) + c.cd
        for spec in specs:
            ok = True
            for key, v in spec.items():
                if not _set(v):
                    continue
                if key == "DeployedCharacter":
                    ok &= inst in self.lb.zones[c.owner][CHARS]
                elif key == "CostOrLess":
                    ok &= cost <= v
                elif key == "CostOrMore":
                    ok &= cost >= v
                elif key == "FriendlyOnly":
                    ok &= c.owner == src.owner
                elif key == "EnemyOnly":
                    ok &= c.owner != src.owner
                else:
                    return None
            if ok:
                return True
        return False

    def _has(self, inst: int, key: str) -> bool | None:
        """Whether the card has this effect now, from its passives (the sim's V3PassiveInEffect) and old-style card
        actions; None when it hangs on a condition this module doesn't read."""
        d = self.defs.get(self.lb.cards[inst].id) or {}
        found: bool | None = False
        for a in d.get("actionV3s") or []:
            if (a.get("proc") or {}).get("Passive") and ((a.get("steps") or [{}])[0].get("effect") or {}).get(key):
                r = self._in_effect(inst, a)
                if r:
                    return True
                found = None if r is None else found
        for a in d.get("cardActions") or []:
            if (a.get("actionEffect") or {}).get(key):
                trig = a.get("actionTrigger") or {}
                if any(_set(v) for k, v in trig.items() if k not in ("Passive", "DonX")):
                    found = None
                elif not self.lb.cards[inst].silenced and self._don_on(inst) >= trig.get("DonX", 0):
                    return True
        return found

    def _in_effect(self, inst: int, action: dict) -> bool | None:
        c = self.lb.cards[inst]
        if c.silenced:
            return False
        proc = action.get("proc") or {}
        for key, v in proc.items():
            if key in _NOT_CONDITIONS or not _set(v):
                continue
            ok = self._condition(c.owner, inst, key, v, proc)
            if not ok:
                return ok
        details = (action.get("steps") or [{}])[0].get("details") or {}
        for key, v in details.items():
            if not _set(v):
                continue
            if key != "LeaderCategoryRequired":
                return None
            if not self._leader_has(c.owner, v):
                return False
        return True

    def _condition(self, owner: int, inst: int, key: str, v, proc: dict) -> bool | None:
        if key == "DonX":
            return self._don_on(inst) >= v
        if key == "YourTurn":
            return self.lb.turn_player == owner
        if key == "OpponentTurn":
            return self.lb.turn_player != owner
        if key == "Rested":
            return self.lb.cards[inst].rested
        if key == "LeaderCategoryRequired":
            return self._leader_has(owner, v)
        if key == "LeaderNameRequired":
            lead = self._field(owner, LEADER)
            return bool(lead) and (self.defs.get(self.lb.cards[lead[0]].id) or {}).get("characterName") in v
        if key == "AllyBaseCostOrMore":
            n = sum(1 for c in self._field(owner, CHARS)
                    if (self.defs.get(self.lb.cards[c].id) or {}).get("cardCost", 0) >= v)
            return n >= max(1, proc.get("AllyCostCount", 0))
        if key == "AllyCostCount":
            return True  # read with AllyBaseCostOrMore
        if key == "SelfAttachedDon":
            return sum(1 for p in self.lb.attached.values() if self.lb.cards[p].owner == owner) >= v
        return None

    def _leader_has(self, owner: int, categories: list) -> bool:
        lead = self._field(owner, LEADER)
        have = set((self.defs.get(self.lb.cards[lead[0]].id) or {}).get("cardCategories") or []) if lead else set()
        return bool(have & set(categories))

    def _don_on(self, inst: int) -> int:
        return sum(1 for p in self.lb.attached.values() if p == inst)

    def _targets(self, attacker: int) -> list[int] | None:
        """What the attacker can hit (the sim's HandleMouseClickCardAttackTarget): the leader, unless it is attacking
        on a Rush that only reaches Characters; rested characters, or all of them with Can Attack Active; and while a
        rested "opponent can only attack this name" Character is out, only Characters of that name."""
        a = self.lb.cards[attacker]
        opp = 3 - a.owner
        rush = self._has(attacker, "Rush") if a.sick else True
        active_too = self._has(attacker, "CanAttackActive")
        only_me = [(c, self._has(c, "OpponentCanOnlyAttackMyName")) for c in self._field(opp, CHARS)]
        if rush is None or active_too is None or any(r is None for _, r in only_me):
            return None
        out = self._field(opp, LEADER) if rush else []  # a sick attacker without Rush has [Rush: Character]
        out += [t for t in self._field(opp, CHARS) if active_too or self.lb.cards[t].rested]
        only = {self._name(c) for c, r in only_me if r}
        if only:
            out = [t for t in out if t not in self.lb.zones[opp][LEADER] and self._name(t) in only]
        return out

    def _name(self, inst: int) -> str:
        return (self.defs.get(self.lb.cards[inst].id) or {}).get("characterName", self.lb.cards[inst].id)

    def _target(self, i: int, rec) -> None:
        owner = self.lb.cards[self.attacker].owner
        targets = self._targets(self.attacker)
        actions = None if targets is None else [{"kind": "click", "card": self._uid(t)} for t in targets]
        picked = rec.inst if isinstance(rec, _Defender) else rec.target
        self.target = picked
        self._emit(i, "target", owner, self._state("Attack_SelectingTarget", owner), actions,
                   {"kind": "click", "card": self._uid(picked)} if picked in self.lb.cards else None)

    def _block(self, i: int, rec) -> None:
        b = self.battle
        blocking = None
        if self._resolves(i, rec):
            pass  # resolved without a block
        elif isinstance(rec, _Move) and rec.in_place and rec.owner == b.seat and rec.dz == CHARS and rec.rested:
            nxt = self._next(i)
            if not (isinstance(nxt, _Defender) and nxt.mode == "block" and nxt.inst == rec.inst):
                return
            blocking = rec.inst
        elif isinstance(rec, _Defender) and rec.mode == "block":
            blocking = rec.inst
        elif not (isinstance(rec, _Sem) and (rec.key in COUNTER_KEYS or rec.key == "Log.CombatResult")):
            return
        through = self.unblockable.get(b.attacker, False) or self._has(b.attacker, "Unblockable")
        if b.attacker in self.unblockable and not through:
            through = None
        able = [] if through else \
            [(c, None if c in self.cant_rest and self.cant_rest[c] is None else self._has(c, "Blocker"))
             for c in self._field(b.seat, CHARS)
             if c != b.defender and not self.lb.cards[c].rested and not self.cant_rest.get(c, False)]
        blockers = [c for c, r in able if r]
        unknown = through is None or any(r is None for _, r in able)
        if blocking is not None and blocking not in blockers:
            blockers.append(blocking)  # it blocked, so it could
        if blockers or unknown:
            actions = None if unknown else \
                [_button("NoBlocker")] + [{"kind": "click", "card": self._uid(c)} for c in blockers]
            taken = _button("NoBlocker") if blocking is None else {"kind": "click", "card": self._uid(blocking)}
            self._emit(i, "block", b.seat, self._state("Attack_WaitOnBlocker", b.seat), actions, taken)
        if blocking is not None:
            b.defender = blocking
        b.stage = "counter"

    def _resolves(self, i: int, rec) -> bool:
        """Whether line i is the first line the battle's resolution wrote, when that comes before Log.CombatResult: in
        the field lines that run up to the result, an update of the attacker or defender that lowers its power (the
        battle's boosts end) or the defender leaving the field. The live sim still shows the boost and the defender
        when the choice to stop countering is made. An effect line's own update of a card it names comes right after
        that line and belongs to the effect."""
        b = self.battle
        if not isinstance(rec, _Move) or rec.inst not in (b.attacker, b.defender):
            return False
        if rec.in_place:
            if rec.pd >= self.lb.cards[rec.inst].pd:
                return False
        elif not (rec.inst == b.defender and rec.oz == CHARS and rec.dz != CHARS):
            return False
        j = i + 1
        while j < len(self.recs) and (self.recs[j] is _CHK or isinstance(self.recs[j], _Move)):
            j += 1
        if not (j < len(self.recs) and isinstance(self.recs[j], _Sem) and self.recs[j].key == "Log.CombatResult"):
            return False
        k = i - 1
        while k >= 0 and (self.recs[k] is None or self.recs[k] is _CHK):
            k -= 1
        prev = self.recs[k] if k >= 0 else None
        own = isinstance(prev, _Sem) and prev.key not in _NAMES_BATTLE_ONLY and \
            self.lb.cards[rec.inst].id in (_link(prev.s1), _link(prev.s2))
        return not own

    def _counter(self, i: int, rec) -> None:
        """A counter is logged when it is used (its line, then the card leaving the hand), so each is a decision on
        the board before its line, with the amount the earlier ones added; ResolveAttack comes before the result, or
        before the first line of the resolution when that comes first (_resolves)."""
        b = self.battle
        st = self._state("Attack_WaitOnCounters", b.seat, b.amount)
        me = st["players"][b.seat - 1]
        can = [c["uid"] for c in me["hand"] if c["counter"] > 0
               or ("CounterEvent" in _keywords(self.defs.get(c["id"]) or {}) and c["cost"] <= me["don_active"])]
        actions = [_button("ResolveAttack")] + [{"kind": "click", "card": u} for u in can]
        taken = actions[0]
        if isinstance(rec, _Sem) and rec.key in COUNTER_KEYS:
            card = next((m for m in self.recs[i + 1:] if isinstance(m, _Move) and m.owner == b.seat and m.oz == HAND),
                        None)
            taken = {"kind": "click", "card": self._uid(card.inst)} if card and card.inst in self.lb.cards else None
            b.amount += max(rec.i1, 0)
        else:
            b.stage = "damage"
        self._emit(i, "counter", b.seat, st, actions, taken)

    def _trigger(self, i: int, rec) -> None:
        owner, inst = self.trigger
        self.trigger = None
        actions = [_button("NoTrigger"), _button("Trigger")]
        used = isinstance(rec, _Sem) and rec.key == "Log.UseTrigger" and rec.owner == owner
        self._emit(i, "trigger", owner, self._state("Life_ActivateTrigger", owner), actions, actions[used])


def find_decisions(lines: list[str], defs: dict[str, dict]) -> list[Decision]:
    return _Finder(lines, defs).run()
