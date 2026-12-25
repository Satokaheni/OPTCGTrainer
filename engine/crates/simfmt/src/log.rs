//! The sim's log lines for what the engine just did, in the shapes the Python side reads:
//! RZ1 move records (`reveals.py::RevealTracker`) and a few English lines (the reveal text, and
//! the Deploy, Discard and Attach lines that `misplays.py` and the gap filler read).
//!
//! What the engine's events can't say is left out or approximated, and the Python readers never
//! use it: the slot numbers, DON!! slots and the instance id field. Not written at all: the
//! `RZ1|SEM` and `RZ1|CHK` lines, and English lines for effects other than the ones named above.
//! [`log_lines_tracked`] adds the records of changes in place on the field, which the sim writes
//! from a whole field state, not from a move.

use std::collections::BTreeMap;

use optcg_cards::CardKind;
use optcg_core::import::card_db;
use optcg_core::{DonSpot, Event, Game, Seat, Uid, ZoneKind};

const DON_DECK: u8 = 4;
const DON_COST: u8 = 5;
const DON_ATTACHED: u8 = 9;
/// A Leader's slot as the parent of attached DON!! (`EncodeDonEquippedSlot`).
const LEADER_PARENT: usize = 99;

/// The lines for `events`, which `g` is the table after. `seq` numbers the move records.
///
/// Apart from the top-deck reveals the sim always logs, a line is never written for a reveal that
/// isn't of a card going to hand: the tracker reads any "reveal" as a card in hand being seen, so
/// a card revealed for a Deploy swap, a look that leaves it on the deck, or a [Trigger] would mark
/// a card in the hand as known.
pub fn log_lines(g: &Game, events: &[Event], seq: &mut u32) -> Vec<String> {
    let mut w = Writer::new(g, events, seq, None);
    let mut i = 0;
    while i < events.len() {
        i += w.event(i);
    }
    w.reveal_texts_left();
    w.out
}

/// A field card as the sim last recorded it: area code, slot, rested, power and cost changes.
type FieldState = (u8, usize, bool, i32, i32);

/// What the sim's log has recorded so far that later records depend on.
///
/// - Each card on the field and each seat's rested DON!! (`_replayFieldStates`): the sim records a
///   field card again whenever its place, rest, power or cost changes, and a DON!! as it stands up
///   (`ReplaySync_FlushFieldState`, 1.45a 34239), before each line of text and after each move.
/// - A hit [Trigger] card: the sim records it going to hand before the question (D008), and from
///   hand to the trash as it is used (D010), so the engine's own later moves of it aren't recorded.
///
/// The reveal tracker counts every record, so its windows need them all.
#[derive(Clone, Debug, Default)]
pub struct LogMemory {
    cards: BTreeMap<Uid, FieldState>,
    don_rested: [usize; 2],
    trigger: Option<(Uid, ZoneKind)>,
    /// The trash slot the used [Trigger] card was recorded at.
    trigger_slot: usize,
}

impl LogMemory {
    /// The field of `g` as already recorded.
    pub fn new(g: &Game) -> LogMemory {
        let mut f = LogMemory::default();
        for seat in Seat::BOTH {
            for (uid, state) in field_states(g, seat) {
                f.cards.insert(uid, state);
            }
            f.don_rested[seat.index()] = usize::from(g.don(seat).rested);
        }
        f
    }
}

impl LogMemory {
    /// This memory for `copy`, a seat copy of the game it was kept for. The hit [Trigger] card of
    /// a prompt the copy's seat can't see is another card there.
    pub fn for_seat_copy(&self, copy: &Game) -> LogMemory {
        let mut m = self.clone();
        if let (Some((_, to)), Some(card)) = (m.trigger, copy.trigger_question()) {
            m.trigger = Some((card, to));
        }
        m
    }
}

/// [`log_lines`], plus the records the sim writes for changes in place on the field since
/// `memory` was last brought up to date.
pub fn log_lines_tracked(
    g: &Game,
    events: &[Event],
    seq: &mut u32,
    memory: &mut LogMemory,
) -> Vec<String> {
    let mut w = Writer::new(g, events, seq, Some(memory));
    let mut i = 0;
    while i < events.len() {
        i += w.event(i);
    }
    w.reveal_texts_left();
    w.trigger_to_hand();
    w.flush();
    w.out
}

/// Whether a passive of the card reads the size of its owner's hand ("if you have 5 or more cards in your hand",
/// OP12-043 Kuzan): its cost or power can change when cards are drawn.
pub fn cost_follows_the_hand(def: &optcg_cards::CardDef) -> bool {
    def.actions.iter().any(|a| a.proc.passive && (a.proc.hand_x_or_more > 0 || a.proc.hand_x_or_less > 0))
}

/// Each card on `seat`'s field, Leader then Characters then Stage, with its state as recorded.
fn field_states(g: &Game, seat: Seat) -> Vec<(Uid, FieldState)> {
    let mut out = Vec::new();
    for z in [ZoneKind::Leader, ZoneKind::Characters, ZoneKind::Stage] {
        for (slot, (uid, _)) in g.zone(seat, z).into_iter().enumerate() {
            let c = g.card(uid);
            let (power, cost) = power_cost_change(g, uid, z);
            out.push((uid, (zone_code(z), slot, c.rested, power, cost)));
        }
    }
    out
}

/// The power and cost a card on the field has over its printed values, without given DON!!
/// (`ReplaySync_ComputePowerCostDelta`). Zero elsewhere, and for a Stage.
fn power_cost_change(g: &Game, uid: Uid, z: ZoneKind) -> (i32, i32) {
    if !matches!(z, ZoneKind::Characters | ZoneKind::Leader) {
        return (0, 0);
    }
    let c = g.card(uid);
    let def = card_db(g).def(c.card);
    let given = if c.owner == g.turn_player() {
        1000 * i32::from(c.don)
    } else {
        0
    };
    (
        g.power(uid) - given - def.power,
        i32::from(g.cost(uid)) - i32::from(def.cost),
    )
}

fn zone_code(z: ZoneKind) -> u8 {
    match z {
        ZoneKind::Deck => 0,
        ZoneKind::Hand => 1,
        ZoneKind::Characters => 2,
        ZoneKind::Life => 3,
        ZoneKind::Trash => 6,
        ZoneKind::Stage => 7,
        ZoneKind::Leader => 8,
    }
}

fn who(seat: Seat) -> &'static str {
    if seat == Seat::P0 {
        "[You]"
    } else {
        "[Opponent]"
    }
}

struct Writer<'a> {
    g: &'a Game,
    events: &'a [Event],
    seq: &'a mut u32,
    out: Vec<String>,
    /// Per seat: cards the batch takes off the deck, and how many are done.
    deck_out: [usize; 2],
    deck_done: [usize; 2],
    /// Per seat: the "Drew card" events of the batch and how many are written. A change of cost that stands only
    /// once the cards are drawn (a passive that counts the hand, OP12-043 Kuzan) is recorded right after the draw
    /// (`ReplaySync_FlushFieldState` runs after the record, run 6 game 113 at 63).
    draws: [usize; 2],
    draws_done: [usize; 2],
    /// Per seat: DON!! the batch gives to cards, and how many are done.
    attach_total: [usize; 2],
    attach_done: [usize; 2],
    /// DON!! given to each target so far in the batch.
    attached: Vec<(Uid, usize)>,
    /// "Reveal and Draw" lines waiting for the record of their card going to hand.
    reveal_texts: Vec<(Uid, String)>,
    memory: Option<&'a mut LogMemory>,
    /// The zone the next move went to, when the card moves again later in the batch and stands
    /// elsewhere by now.
    went_to: Option<ZoneKind>,
    /// A Life card an effect takes to the hand or trashes, with the place it lay at counted from the
    /// bottom: the record of its move starts there (`DrawFromLife` 26990, `DrawFromBottomLife` 26963,
    /// `TrashSelfLife` 15228).
    taken_from: Option<(Uid, usize)>,
}

impl<'a> Writer<'a> {
    fn new(
        g: &'a Game,
        events: &'a [Event],
        seq: &'a mut u32,
        memory: Option<&'a mut LogMemory>,
    ) -> Writer<'a> {
        let owner = |uid: Uid| g.card(uid).owner.index();
        let mut deck_out = [0; 2];
        let mut draws = [0; 2];
        let mut attach_total = [0; 2];
        for e in events {
            match *e {
                Event::Drew { seat, .. } => {
                    deck_out[seat.index()] += 1;
                    draws[seat.index()] += 1;
                }
                Event::Moved {
                    uid,
                    from: ZoneKind::Deck,
                    ..
                } => deck_out[owner(uid)] += 1,
                Event::DonAttached { target, n } => attach_total[owner(target)] += usize::from(n),
                _ => {}
            }
        }
        Writer {
            g,
            events,
            seq,
            out: Vec::new(),
            deck_out,
            deck_done: [0; 2],
            draws,
            draws_done: [0; 2],
            attach_total,
            attach_done: [0; 2],
            attached: Vec::new(),
            reveal_texts: Vec::new(),
            memory,
            went_to: None,
            taken_from: None,
        }
    }

    /// The hit [Trigger] card's move the sim has already recorded: from Life to hand when the
    /// [Trigger] is declined, from Life to the trash after it is used. Forgets the card then.
    fn recorded_trigger(&mut self, uid: Uid, from: ZoneKind, to: ZoneKind) -> bool {
        let Some(memory) = self.memory.as_deref_mut() else {
            return false;
        };
        let done = from == ZoneKind::Life && memory.trigger == Some((uid, to));
        if done {
            memory.trigger = None;
        }
        done
    }

    /// The trash slot of the used [Trigger] card `uid` that is leaving Life for somewhere else than
    /// the trash, and the memory forgets it.
    fn trigger_leaves_trash(&mut self, uid: Uid, from: ZoneKind) -> Option<usize> {
        let memory = self.memory.as_deref_mut()?;
        if from != ZoneKind::Life || memory.trigger != Some((uid, ZoneKind::Trash)) {
            return None;
        }
        memory.trigger = None;
        Some(memory.trigger_slot)
    }

    /// The sim's record of the hit [Trigger] card going to hand as its owner is asked (D008).
    fn trigger_to_hand(&mut self) {
        let Some(card) = self.g.trigger_question() else {
            return;
        };
        let damaged = self
            .events
            .iter()
            .any(|e| matches!(e, Event::Damaged { .. }));
        let Some(memory) = self
            .memory
            .as_deref_mut()
            .filter(|m| damaged && m.trigger.is_none())
        else {
            return;
        };
        memory.trigger = Some((card, ZoneKind::Hand));
        let c = self.g.card(card);
        let slot = self.zone_len(c.owner, ZoneKind::Hand);
        self.trigger_record(
            card,
            (ZoneKind::Life, self.zone_len(c.owner, ZoneKind::Life) - 1),
            (ZoneKind::Hand, slot),
        );
    }

    /// The sim's record of the [Trigger] card going from hand to the trash as it is used (D010).
    fn trigger_to_trash(&mut self, uid: Uid) {
        let owner = self.g.card(uid).owner;
        let slot = self.zone_len(owner, ZoneKind::Trash);
        let Some(memory) = self
            .memory
            .as_deref_mut()
            .filter(|m| m.trigger == Some((uid, ZoneKind::Hand)))
        else {
            return;
        };
        memory.trigger = Some((uid, ZoneKind::Trash));
        memory.trigger_slot = slot;
        self.trigger_record(
            uid,
            (ZoneKind::Hand, self.zone_len(owner, ZoneKind::Hand)),
            (ZoneKind::Trash, slot),
        );
    }

    /// Going to hand, the hit card is seen by its owner only.
    fn trigger_record(
        &mut self,
        uid: Uid,
        (oz, os): (ZoneKind, usize),
        (dz, ds): (ZoneKind, usize),
    ) {
        let c = self.g.card(uid);
        let id = card_db(self.g).def(c.card).id.clone();
        let zero = || "0".to_owned();
        let seen = |s: Seat| u8::from(dz != ZoneKind::Hand || s == c.owner || c.face_up).to_string();
        self.record([
            (c.owner.index() + 1).to_string(),
            id,
            zone_code(oz).to_string(),
            os.to_string(),
            zone_code(dz).to_string(),
            ds.to_string(),
            seen(Seat::P0),
            seen(Seat::P1),
            zero(),
            zero(),
            zero(),
            uid.to_string(),
        ]);
    }

    /// A line of text. The sim brings its field records up to date before each one.
    fn text(&mut self, line: String) {
        self.flush();
        self.out.push(line);
    }

    /// The records for what changed in place on the field since it was last recorded: per seat,
    /// the Leader, Characters and Stage, then the DON!! that stood up.
    fn flush(&mut self) {
        let Some(fields) = self.memory.as_deref_mut() else {
            return;
        };
        let g = self.g;
        let mut changed = Vec::new();
        let mut on_field = Vec::new();
        let mut stood: [usize; 2] = [0; 2];
        for seat in Seat::BOTH {
            let drawing = self.draws_done[seat.index()] < self.draws[seat.index()];
            for (uid, mut now) in field_states(g, seat) {
                on_field.push(uid);
                // Cards still to be drawn: what the hand's size does to a cost isn't there yet. Only a card whose own
                // passive counts the hand is held back, so a cost another thing changed isn't moved. (A power is not
                // held back: a gift that ends with the turn changes it at the refresh, before the draw.)
                if drawing
                    && cost_follows_the_hand(card_db(g).def(g.card(uid).card))
                    && let Some(was) = fields.cards.get(&uid).filter(|w| w.0 == now.0 && w.2 == now.2)
                {
                    now.4 = was.4;
                }
                match fields.cards.insert(uid, now) {
                    // The slot alone is no change: the sim sets the card's new slot before it compares the
                    // states (`ReplaySync_FlushZone` 35591, `value.slot = i`), so a Character that moves left
                    // when another leaves writes no record (run 7 game 246 at 74).
                    Some(was) if was.2 != now.2 || was.0 != now.0 || was.3 != now.3 || was.4 != now.4 => {
                        changed.push((seat, uid, now));
                    }
                    None if now.0 == zone_code(ZoneKind::Leader) => changed.push((seat, uid, now)),
                    _ => {}
                }
            }
            let s = seat.index();
            let rested = usize::from(g.don(seat).rested);
            stood[s] = fields.don_rested[s].saturating_sub(rested);
            fields.don_rested[s] = rested;
        }
        fields.cards.retain(|uid, _| on_field.contains(uid));
        for seat in Seat::BOTH {
            for &(_, uid, (zone, slot, rested, power, cost)) in
                changed.iter().filter(|c| c.0 == seat)
            {
                let c = g.card(uid);
                let def = card_db(g).def(c.card);
                self.record([
                    (c.owner.index() + 1).to_string(),
                    def.id.clone(),
                    zone.to_string(),
                    slot.to_string(),
                    zone.to_string(),
                    slot.to_string(),
                    "1".to_owned(),
                    "1".to_owned(),
                    u8::from(rested).to_string(),
                    power.to_string(),
                    cost.to_string(),
                    uid.to_string(),
                ]);
            }
            for k in 0..stood[seat.index()] {
                self.don_record(seat, DON_COST, k, DON_COST, k, false);
            }
        }
    }

    /// Writes the lines for event `i`, and returns how many events it used.
    fn event(&mut self, i: usize) -> usize {
        match self.events[i] {
            Event::Drew { uid, .. } => {
                let line = format!("[] Drew card from deck: {}", self.name_link(uid));
                self.text(line);
                let owner = self.g.card(uid).owner;
                self.card_move(uid, ZoneKind::Deck, None, Seat::BOTH.map(|s| s == owner));
                self.draws_done[owner.index()] += 1;
                self.flush();
                1
            }
            Event::Moved {
                uid,
                from,
                to,
                visible_to,
            } => {
                if self.recorded_trigger(uid, from, to) {
                    return 1;
                }
                // A used [Trigger] card that adds itself to the hand or the deck leaves the trash
                // the sim put it in (D010), where `DrawFromTrash` takes it from.
                if let Some(slot) = self.trigger_leaves_trash(uid, from) {
                    self.card_move_at(uid, (ZoneKind::Trash, Some(slot)), Some(to), visible_to);
                    return 1;
                }
                let used = match self.events.get(i + 1) {
                    Some(&Event::Countered { uid: u, amount }) if u == uid => {
                        let owner = self.g.card(uid).owner;
                        let line = format!(
                            "{} Discard {} for Counter {amount}",
                            who(owner),
                            self.name_link(uid)
                        );
                        self.text(line);
                        2
                    }
                    _ => 1,
                };
                let moves_again = self.events[i + used..]
                    .iter()
                    .any(|e| matches!(*e, Event::Moved { uid: u, .. } | Event::Played { uid: u, .. } if u == uid));
                self.went_to = moves_again.then_some(to);
                self.card_move(uid, from, None, visible_to);
                used
            }
            Event::Played { uid, from } => {
                let owner = self.g.card(uid).owner;
                let line = format!("{} Deploy {}", who(owner), self.name_link(uid));
                self.text(line);
                // A [Trigger] card that plays itself: the sim has moved it to the trash by now
                // (D010) and plays it from there (`MoveTrashCardToDeploy` 26102), so Life is left
                // once, and the memory of this [Trigger] is done with.
                if self.recorded_trigger(uid, from, ZoneKind::Trash) {
                    let slot = self.zone_len(owner, ZoneKind::Trash);
                    self.card_move_at(uid, (ZoneKind::Trash, Some(slot)), Some(ZoneKind::Characters), [true; 2]);
                } else {
                    self.card_move(uid, from, Some(ZoneKind::Characters), [true; 2]);
                }
                1
            }
            Event::DonAdded { seat, n } => {
                self.don_added(seat, n);
                1
            }
            Event::DonRested { seat, n } => {
                self.don_rested(seat, n);
                1
            }
            Event::DonReturned { seat, n } => {
                self.don_returned(seat, n);
                1
            }
            Event::RestedDonAdded { seat, n } => {
                self.rested_don_added(seat, n);
                1
            }
            Event::DonActivated { seat, n } => {
                for k in 0..usize::from(n) {
                    self.don_record(seat, DON_COST, k, DON_COST, k, false);
                }
                1
            }
            Event::DonToDeck { spot } => {
                self.don_to_deck(spot);
                1
            }
            Event::RestedDonAttached { target, .. } => self.rested_don_attached(i, target),
            Event::DonAttached { target, .. } => self.don_attached(i, target),
            Event::Revealed { uid } => {
                self.trigger_to_trash(uid);
                self.revealed(i, uid);
                1
            }
            Event::LifeTaken { by, uid, top, slot } => {
                let line = format!(
                    "{} {}: Takes {} Life",
                    who(self.g.card(uid).owner),
                    self.name_link(by),
                    if top { "Top" } else { "Bottom" }
                );
                self.text(line);
                self.taken_from = Some((uid, usize::from(slot)));
                1
            }
            Event::LifeTrashed { by, seat, uid, slot } => {
                // The actor is the owner of the effect: TrashOppLife trashes the other player's Life card.
                let actor = self.g.card(by).owner;
                let what = if actor == seat { "Trashes Top Life" } else { "Trashes Opponent's Top Life" };
                let line = format!("{} {}: {what}", who(actor), self.name_link(by));
                self.text(line);
                if let Some(uid) = uid {
                    self.taken_from = Some((uid, usize::from(slot)));
                }
                1
            }
            Event::LifeFlipped { by, uid, place, of } => {
                if place == 0 {
                    let line = format!("{} {}: Flip {of} Life Face Up", who(self.g.card(uid).owner), self.name_link(by));
                    self.text(line);
                }
                self.life_flipped(uid);
                1
            }
            // Written with the move it belongs to, or by the sim as no line the readers use.
            Event::Countered { .. }
            | Event::Rested { .. }
            | Event::RestedByEffect { .. }
            | Event::Activated { .. }
            | Event::Frozen { .. }
            | Event::DonFrozen { .. }
            | Event::GainedRush { .. }
            | Event::Refreshed { .. }
            | Event::Mulligan { .. }
            | Event::Attacked { .. }
            | Event::Blocked { .. }
            | Event::DefenderChanged { .. }
            | Event::PowersCompared { .. }
            | Event::KOd { .. }
            | Event::Damaged { .. }
            | Event::BattleEnded
            | Event::TurnStarted { .. }
            | Event::EffectStarted { .. }
            | Event::EffectEnded { .. }
            | Event::PriceUnpaid { .. }
            | Event::ConditionUnmet { .. }
            | Event::PhaseChanged(_)
            | Event::GameOver(_) => 1,
        }
    }

    fn name_link(&self, uid: Uid) -> String {
        let def = card_db(self.g).def(self.g.card(uid).card);
        // The sim's own line, with the name its data spells (the engine's `name` is the printed one).
        format!(
            "{} [<mark><link=\"{}\">{}</link></mark>]",
            def.data_name, def.id, def.id
        )
    }

    /// Where `uid` is now, with its slot as the sim numbers it: a deck or a Life pile from the
    /// bottom up, every other area from the left.
    fn locate(&self, uid: Uid) -> Option<(ZoneKind, usize)> {
        let owner = self.g.card(uid).owner;
        ZoneKind::ALL.into_iter().find_map(|z| {
            let list = self.g.zone(owner, z);
            let pos = list.iter().position(|&(u, _)| u == uid)?;
            let from_bottom = matches!(z, ZoneKind::Deck | ZoneKind::Life);
            Some((
                z,
                if from_bottom {
                    list.len() - 1 - pos
                } else {
                    pos
                },
            ))
        })
    }

    /// The record of a Life card turned face up: from its slot to the same slot, seen by both
    /// (`ReplaySync_EmitCurrentZoneState` 35636).
    fn life_flipped(&mut self, uid: Uid) {
        let Some((ZoneKind::Life, slot)) = self.locate(uid) else {
            return;
        };
        let c = self.g.card(uid);
        let id = card_db(self.g).def(c.card).id.clone();
        let (life, slot, one, zero) = (zone_code(ZoneKind::Life).to_string(), slot.to_string(), "1".to_owned(), "0".to_owned());
        self.record([
            (c.owner.index() + 1).to_string(),
            id,
            life.clone(),
            slot.clone(),
            life,
            slot,
            one.clone(),
            one,
            zero.clone(),
            zero.clone(),
            zero,
            uid.to_string(),
        ]);
    }

    fn zone_len(&self, seat: Seat, z: ZoneKind) -> usize {
        self.g.zone(seat, z).len()
    }

    fn record(&mut self, fields: [String; 12]) {
        *self.seq += 1;
        self.out
            .push(format!("RZ1|{}|{}", self.seq, fields.join("|")));
        let Some(memory) = self.memory.as_deref_mut() else {
            return;
        };
        let num = |i: usize| fields[i].parse::<i64>().unwrap_or(0);
        let (dz, rested) = (num(4) as u8, fields[8] == "1");
        if fields[1] == "Don" {
            let seat = (num(0) - 1).clamp(0, 1) as usize;
            if dz == DON_COST && rested {
                memory.don_rested[seat] += 1;
            }
        } else if [ZoneKind::Leader, ZoneKind::Characters, ZoneKind::Stage]
            .map(zone_code)
            .contains(&dz)
        {
            let state = (dz, num(5) as usize, rested, num(9) as i32, num(10) as i32);
            memory.cards.insert(num(11) as Uid, state);
        }
    }

    /// One card's move into the area it is in now. `to` names the area to expect when the card
    /// moved on again later in the batch, so its record still reads as the move that was made.
    /// `seen[seat]`: that seat saw which card went to a hand, as a two-player log's flags say.
    fn card_move(&mut self, uid: Uid, from: ZoneKind, to: Option<ZoneKind>, seen: [bool; 2]) {
        self.card_move_at(uid, (from, None), to, seen);
    }

    /// [`Self::card_move`] from a place the writer knows: `from` with its slot when it is not the
    /// first of the zone (a deck's is worked out).
    fn card_move_at(
        &mut self,
        uid: Uid,
        (from, from_slot): (ZoneKind, Option<usize>),
        to: Option<ZoneKind>,
        seen: [bool; 2],
    ) {
        let g = self.g;
        let c = g.card(uid);
        let def = card_db(g).def(c.card);
        let (dz, ds) = match (self.went_to.take().map(|z| (z, 0)).or_else(|| self.locate(uid)), to) {
            (Some((z, slot)), _) => (z, slot),
            (None, Some(z)) => (z, 0),
            (None, None) => (ZoneKind::Trash, 0),
        };
        // The card left the top of its deck: the slot above what is left, less the cards the batch
        // takes after it.
        let os = if from == ZoneKind::Deck {
            let s = c.owner.index();
            let at =
                self.zone_len(c.owner, ZoneKind::Deck) + self.deck_out[s] - 1 - self.deck_done[s];
            self.deck_done[s] += 1;
            at
        } else {
            let taken = self.taken_from.take_if(|&mut (u, _)| u == uid).map(|(_, slot)| slot);
            from_slot.or(taken).unwrap_or(0)
        };
        let (vp, ve) = match dz {
            ZoneKind::Deck => (0, 0),
            // A card that lies face up is seen by both players (`ReplaySync_ComputeVisibility`).
            ZoneKind::Life if c.face_up => (1, 1),
            ZoneKind::Life if c.owner == Seat::P0 => (1, 0),
            ZoneKind::Life => (0, 1),
            ZoneKind::Hand => {
                // The reveal text already tells the tracker; flagging the move too would have a
                // tracker that trusts the flags count the card twice, and the spare count could
                // mark the next hidden draw of the same card as seen.
                let by_text = self
                    .events
                    .iter()
                    .any(|e| matches!(*e, Event::Revealed { uid: u } if u == uid));
                let seen = seen.map(|s| s && !by_text);
                let owner = c.owner.index();
                (u8::from(seen[0] || owner == 0), u8::from(seen[1] || owner == 1))
            }
            _ => (1, 1),
        };
        let (power, cost) = if matches!(dz, ZoneKind::Characters | ZoneKind::Leader) {
            let given = if c.owner == g.turn_player() {
                1000 * i32::from(c.don)
            } else {
                0
            };
            (
                g.power(uid) - given - def.power,
                i32::from(g.cost(uid)) - i32::from(def.cost),
            )
        } else {
            (0, 0)
        };
        self.record([
            (c.owner.index() + 1).to_string(),
            def.id.clone(),
            zone_code(from).to_string(),
            os.to_string(),
            zone_code(dz).to_string(),
            ds.to_string(),
            vp.to_string(),
            ve.to_string(),
            u8::from(c.rested).to_string(),
            power.to_string(),
            cost.to_string(),
            uid.to_string(),
        ]);
        if dz == ZoneKind::Hand
            && let Some(at) = self.reveal_texts.iter().position(|(u, _)| *u == uid)
        {
            let (_, line) = self.reveal_texts.remove(at);
            // Not `text`, which writes what changed on the field first: the reveal tracker links the
            // line to its draw only within 3 records.
            self.out.push(line);
        }
    }

    /// The "Reveal and Draw" lines whose card the batch never recorded going to hand.
    fn reveal_texts_left(&mut self) {
        for (_, line) in std::mem::take(&mut self.reveal_texts) {
            self.text(line);
        }
    }

    fn don_record(&mut self, seat: Seat, oz: u8, os: usize, dz: u8, ds: usize, tapped: bool) {
        self.record([
            (seat.index() + 1).to_string(),
            "Don".to_owned(),
            oz.to_string(),
            os.to_string(),
            dz.to_string(),
            ds.to_string(),
            "1".to_owned(),
            "1".to_owned(),
            u8::from(tapped).to_string(),
            "0".to_owned(),
            "0".to_owned(),
            "0".to_owned(),
        ]);
    }

    fn cost_area(&self, seat: Seat) -> (usize, usize) {
        let d = self.g.don(seat);
        (usize::from(d.active), usize::from(d.rested))
    }

    fn don_added(&mut self, seat: Seat, n: u8) {
        let n = usize::from(n);
        let (active, rested) = self.cost_area(seat);
        let deck_after = usize::from(self.g.don(seat).deck);
        for k in 0..n {
            self.don_record(
                seat,
                DON_DECK,
                deck_after + n - 1 - k,
                DON_COST,
                active + rested - n + k,
                false,
            );
        }
    }

    /// DON!! from the DON!! deck to the front of the cost area, rested, each one in front of the
    /// last (`DrawRestedDon_Internal` 23534: `Insert(0)`).
    fn rested_don_added(&mut self, seat: Seat, n: u8) {
        let n = usize::from(n);
        let deck_after = usize::from(self.g.don(seat).deck);
        for k in 0..n {
            self.don_record(seat, DON_DECK, deck_after + n - 1 - k, DON_COST, 0, true);
        }
    }

    /// A rested DON!! under `target`. It goes in as active (`ResetCardEffects` 12214), and the sim
    /// writes no line the readers use for it, so the move is all there is. The place it left is
    /// the front of the cost area, where the rested DON!! lie.
    fn rested_don_attached(&mut self, i: usize, target: Uid) -> usize {
        let same = |e: &Event| matches!(*e, Event::RestedDonAttached { target: t, .. } if t == target);
        let given = self.events.iter().filter(|e| same(e)).count()
            + self
                .events
                .iter()
                .map(|e| match *e {
                    Event::DonAttached { target: t, n } if t == target => usize::from(n),
                    _ => 0,
                })
                .sum::<usize>();
        let earlier = self.events[..i].iter().filter(|e| same(e)).count();
        let before = usize::from(self.g.card(target).don).saturating_sub(given);
        let parent = match self.locate(target) {
            Some((ZoneKind::Characters, slot)) => slot,
            _ => LEADER_PARENT,
        };
        let seat = self.g.card(target).owner;
        self.don_record(seat, DON_COST, 0, DON_ATTACHED, parent * 100 + before + earlier, false);
        // The DON!! was one of the rested ones of the cost area, and its record is this one: the
        // sim writes no second record for a DON!! that "stands up".
        if let Some(memory) = self.memory.as_deref_mut() {
            memory.don_rested[seat.index()] = memory.don_rested[seat.index()].saturating_sub(1);
        }
        1
    }

    /// DON!! rest in place, front of the cost area first.
    fn don_rested(&mut self, seat: Seat, n: u8) {
        let n = usize::from(n);
        let (_, rested) = self.cost_area(seat);
        for k in 0..n {
            let slot = rested.saturating_sub(n) + k;
            self.don_record(seat, DON_COST, slot, DON_COST, slot, true);
        }
    }

    /// A DON!! that a pick sent back to the DON!! deck, to the end of it (`ReturnDon_Internal`
    /// 23556, `ReturnDonFromCard` 9587).
    fn don_to_deck(&mut self, spot: DonSpot) {
        let (seat, (oz, os)) = match spot {
            DonSpot::Active { seat, .. } | DonSpot::Rested { seat, .. } => {
                let (active, rested) = self.cost_area(seat);
                (seat, (DON_COST, active + rested))
            }
            DonSpot::Given(uid) => {
                let parent = match self.locate(uid) {
                    Some((ZoneKind::Characters, slot)) => slot,
                    _ => LEADER_PARENT,
                };
                let held = usize::from(self.g.card(uid).don);
                (self.g.card(uid).owner, (DON_ATTACHED, parent * 100 + held))
            }
        };
        let deck = usize::from(self.g.don(seat).deck).saturating_sub(1);
        self.don_record(seat, oz, os, DON_DECK, deck, false);
    }

    fn don_returned(&mut self, seat: Seat, n: u8) {
        let n = usize::from(n);
        let (active, rested) = self.cost_area(seat);
        for k in 0..n {
            let slot = (active + rested).saturating_sub(n) + k;
            self.don_record(seat, DON_ATTACHED, 0, DON_COST, slot, true);
        }
    }

    /// Gives DON!! to `target`: one line for a run of attaches to the same card, as the sim
    /// writes one line for a multi-attach, then a record for each DON!!.
    fn don_attached(&mut self, i: usize, target: Uid) -> usize {
        let mut used = 0;
        let mut n = 0usize;
        while let Some(&Event::DonAttached { target: t, n: m }) = self.events.get(i + used) {
            if t != target {
                break;
            }
            n += usize::from(m);
            used += 1;
        }
        let g = self.g;
        let c = g.card(target);
        let seat = c.owner;
        let s = seat.index();
        let all: usize = self
            .attached
            .iter()
            .filter(|(t, _)| *t == target)
            .map(|&(_, k)| k)
            .sum();
        let later: usize = self.events[i + used..]
            .iter()
            .filter_map(|e| match *e {
                Event::DonAttached { target: t, n } if t == target => Some(usize::from(n)),
                _ => None,
            })
            .sum();
        let before = usize::from(c.don).saturating_sub(all + n + later);
        let first = before + all;
        let line = format!(
            "{} Attach {n} Don to {} ({} Total)",
            who(seat),
            self.name_link(target),
            first + n
        );
        self.text(line);
        let parent = match self.locate(target) {
            Some((ZoneKind::Characters, slot)) => slot,
            _ => LEADER_PARENT,
        };
        let (active, rested) = self.cost_area(seat);
        let active_before = active + self.attach_total[s] - self.attach_done[s];
        for k in 0..n {
            self.don_record(
                seat,
                DON_COST,
                rested + active_before - 1 - k,
                DON_ATTACHED,
                parent * 100 + first + k,
                false,
            );
        }
        self.attach_done[s] += n;
        self.attached.push((target, n));
        used
    }

    /// Reveal text for a card an effect shows. The source is the effect that began last in the
    /// batch, or the one running now.
    ///
    /// An effect that reveals the top of the deck to the opponent as its look starts is logged as
    /// "SOURCE revealed: CARD" whatever happens to the card (`StartV3TopDeck` 28236,
    /// `Log.ActionReveal`), before the card moves. Any other reveal reads "SOURCE: Reveal and Draw
    /// CARD", and only for a card going to hand. The sim draws the card first and logs the line
    /// after its record (`Log.DrawFromTopDeck`, the SendToHand step at 2364), so the line waits
    /// for the move. Both name the card after the word "reveal", which is all the reveal tracker
    /// looks at: it links the text to the last hand entry of that card within 3 records, whichever
    /// seat's, so in a mirror match a line too early names the other seat's copy. A card of the
    /// hand that an effect with `RevealCard` shows reads "SOURCE revealed: CARD" too (1609), with no
    /// record: the hand slot's record is written on the other player's client, and a solo game
    /// has none.
    fn revealed(&mut self, i: usize, uid: Uid) {
        let source = self.events[..i]
            .iter()
            .rev()
            .find_map(|e| match *e {
                Event::EffectStarted { uid, action } => Some((uid, action)),
                _ => None,
            })
            .or_else(|| self.g.effect().map(|e| (e.card, e.action)));
        let top_deck = source.is_some_and(|(card, action)| {
            card_db(self.g).def(self.g.card(card).card).actions[usize::from(action)]
                .steps
                .iter()
                .any(|s| s.effect.reveal_top_deck_to_opponent)
        });
        let shows_hand = source.is_some_and(|(card, action)| {
            card_db(self.g).def(self.g.card(card).card).actions[usize::from(action)]
                .steps
                .iter()
                .any(|s| s.effect.reveal_card)
        });
        let source = source.map_or(uid, |(card, _)| card);
        let seat = self.g.card(source).owner;
        // An Event is shown from the hand as it is used, before its own effect starts: the sim
        // names only the cards a `RevealCard` step chose (1609) or the top card, never the Event itself.
        let is_event = card_db(self.g).def(self.g.card(source).card).kind == CardKind::Event;
        let shows_itself = uid == source && (shows_hand && !top_deck || top_deck && is_event);
        let to_hand = self
            .events
            .iter()
            .any(|e| matches!(*e, Event::Drew { uid: u, .. } | Event::Moved { uid: u, to: ZoneKind::Hand, .. } if u == uid));
        if shows_itself && top_deck || !top_deck && !to_hand && (!shows_hand || shows_itself) {
            return;
        }
        // A card of the hand that stays there writes a line and no record: the sim's record of
        // the hand slot is written on the other player's client only, which a solo game lacks.
        let says_revealed = top_deck || shows_hand && !to_hand;
        if top_deck && let Some((ZoneKind::Deck, slot)) = self.locate(uid) {
            let c = self.g.card(uid);
            let id = card_db(self.g).def(c.card).id.clone();
            let owner = (c.owner.index() + 1).to_string();
            let (deck, slot) = (zone_code(ZoneKind::Deck).to_string(), slot.to_string());
            let zero = || "0".to_owned();
            self.record([
                owner,
                id,
                deck.clone(),
                slot.clone(),
                deck,
                slot,
                zero(),
                zero(),
                zero(),
                zero(),
                zero(),
                uid.to_string(),
            ]);
        }
        let (source_link, card_link) = (self.name_link(source), self.name_link(uid));
        let line = if says_revealed {
            format!("{} {source_link} revealed: {card_link}", who(seat))
        } else {
            format!(
                "{} {source_link}: <b>Reveal and Draw {card_link}</b>",
                who(seat)
            )
        };
        if says_revealed {
            self.text(line);
        } else {
            self.reveal_texts.push((uid, line));
        }
    }
}
