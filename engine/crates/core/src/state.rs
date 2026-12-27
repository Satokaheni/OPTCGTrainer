use std::sync::Arc;

use optcg_cards::{CardDb, CardIdx, Deck};

use crate::actions::Decision;
use crate::effects::Effects;
use crate::effects::history::TurnFlags;
use crate::ids::{Seat, Uid, ZoneKind};
use crate::knowledge::Knowledge;
use crate::phase::{Phase, Step};
use crate::rng::Rng;
use crate::rules::checks::Outcome;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardState {
    pub uid: Uid,
    pub card: CardIdx,
    pub owner: Seat,
    pub rested: bool,
    pub face_up: bool,
    /// DON!! cards given to this card.
    pub don: u8,
    pub sick: bool,
    /// Played this turn, for "this Character was played on this turn": set when it is played and
    /// cleared when its owner's turn begins, as `sick` is, but a card that may attack at once
    /// still has it (the sim's `bFirstTurn`, which `GainRush` leaves set while it clears
    /// `bSummonSick`, 20611).
    pub first_turn: bool,
    /// Its effects are negated: until the end of the turn (CR 6-6-1-3), or until the end of its
    /// owner's turn when `silenced_to_end` is set too. The sim keeps the two as separate marks and
    /// reads either as negated (`LiveCard.Silenced` 161), which is how a table shows it.
    pub silenced: bool,
    /// The negation lasts until the end of its owner's turn, not of this one (the sim's
    /// `bSilencedToOwnersEnd`).
    pub silenced_to_end: bool,
    /// Added to its cost until the end of the turn (the sim's `iCostChange`).
    pub cost_change: i8,
    /// Added to its cost until the end of the next turn that isn't its owner's (the sim's
    /// `iCostChangeToOppEnd`, which `GetCardCost` 29973 adds to the printed cost).
    pub cost_to_opp_end: i8,
    /// It can't be rested until the end of its owner's turn (the sim's `bCantRest`, which
    /// `CheckEndOfTurnActions` 24768 clears at the end of its owner's turn and never earlier).
    pub cant_rest: bool,
    /// How far an effect moved its base power from the printed one, 0 for none, until the next turn
    /// begins (the sim's `cardBasePowerChange`).
    pub base_power_change: i32,
    /// It has [Banish] until the next turn begins (the sim's `bBanish`).
    pub banish: bool,
    /// It has [Double Attack] until the next turn begins (the sim's `bDoubleAttack`).
    pub double_attack: bool,
    /// It can also attack active Characters of the opponent's until the next turn begins (the sim's
    /// `bCanAttackActive`, cleared with the other two at every turn change and when it leaves the field).
    pub can_attack_active: bool,
    /// It has [Blocker] until the end of the next turn that isn't its owner's (the sim's
    /// `bBlockerToOppTurnEnd`).
    pub blocker_to_opp_end: bool,
    /// Power added until the end of the next turn that isn't its owner's (the sim's
    /// `cardPowerToOppTurnEnd`, 10024), on top of what the card has this turn and this battle.
    pub power_to_opp_end: i32,
    /// Power added until the end of its owner's turn, whoever's effect gave it (the sim's
    /// `cardPowerToOwnersTurnEnd`, 10035, cleared at 24857 when its owner's turn ends).
    ///
    /// Not built, for no card can show it yet: EB03-055 Robin deals damage to the opponent in the opponent's own turn,
    /// so a [Trigger] "until the end of your next turn" then runs in its owner's turn, and the sim would end that gift
    /// with that same turn (24857 clears at the end of the owner's turn it is given in). The wave's own [Trigger]s
    /// (OP07-018, OP07-099, ST10-016) run in the attacker's turn and last through the owner's next one, as the card says.
    /// `DealDamage` isn't typed; when it is, this case needs a "later" mark of its own.
    pub power_to_owners_end: i32,
    /// It has no [Blocker] whatever else it has, until the next turn begins (the sim's
    /// `bLoseBlocker`, cleared with the other once-per-turn marks, 8219).
    pub lose_blocker: bool,
    /// On a Leader: its owner's [On Play] effects don't activate until the end of its owner's turn
    /// (the sim's `bNoOnPlayToTurnEnd`).
    pub no_on_play: bool,
    /// Power added until the end of the turn.
    pub power_this_turn: i32,
    /// Power added until the end of the battle (CR 7-1-5-3).
    pub power_this_battle: i32,
    /// Can't attack until the end of its owner's turn (the sim's `bCantAttack`).
    pub cant_attack: bool,
    /// Can't be blocked until the end of the turn.
    pub unblockable: bool,
    /// Can't be blocked until the end of the battle (ours: "your opponent cannot activate [Blocker]
    /// during this battle", OP06-055 Garp).
    pub unblockable_battle: bool,
    /// It stays as it is in its owner's next Refresh Phase, and then the mark ends (the sim's
    /// `bSkipNextActive`).
    pub frozen: bool,
    /// Bit `i`: action `i` ran a step this turn while the card was on the field, which is what the
    /// sim's [Once Per Turn] check reads (`SetCardAbilityUsed`).
    pub used: u16,
    /// Bit `i`: action `i` was queued as an [End of Your Turn] effect in the End Phase now under
    /// way, so that looking again at what the turn's end waits for never queues it twice.
    pub end_queued: u16,
    /// The card is one of the cards its owner looks at while an effect resolves (a deck's top
    /// cards, nobody else sees which is which): the other seat knows names among them as a group.
    pub looked: bool,
    /// Indexed by [`Seat::index`].
    pub known: [Knowledge; 2],
}

impl CardState {
    fn new(uid: Uid, card: CardIdx, owner: Seat) -> CardState {
        CardState {
            uid,
            card,
            owner,
            rested: false,
            face_up: false,
            don: 0,
            sick: false,
            first_turn: false,
            silenced: false,
            silenced_to_end: false,
            cost_change: 0,
            cost_to_opp_end: 0,
            cant_rest: false,
            base_power_change: 0,
            banish: false,
            double_attack: false,
            can_attack_active: false,
            blocker_to_opp_end: false,
            power_to_opp_end: 0,
            power_to_owners_end: 0,
            lose_blocker: false,
            no_on_play: false,
            power_this_turn: 0,
            power_this_battle: 0,
            cant_attack: false,
            unblockable: false,
            unblockable_battle: false,
            frozen: false,
            used: 0,
            end_queued: 0,
            looked: false,
            known: [Knowledge::NONE; 2],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DonCounts {
    pub deck: u8,
    pub active: u8,
    pub rested: u8,
}

/// How many of a player's DON!! in the cost area are held: they stay as they are in the owner's
/// next Refresh Phase (the sim's `bSkipNextActive`). Each is part of `active` or `rested`. Two DON!!
/// of one kind are told apart by nothing else, so single DON!! cards are not kept.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeldDon {
    pub active: u8,
    pub rested: u8,
}

/// Which end of a zone a card goes to: `First` is the top of a deck or life, the left of a hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    First,
    Last,
}

/// The whole table. A card's zone is whichever zone list holds its uid; only [`Game::move_card`]
/// changes zone lists, so a card is always in exactly one zone of its owner.
#[derive(Clone)]
pub struct Game {
    pub(crate) db: Arc<CardDb>,
    /// "If you have a [name]" skips a Character at negative power that doesn't share the asker's name,
    /// as the sim does (D053). Only the replay's copy on the sim's reading sets it.
    pub(crate) sim_names: bool,
    pub(crate) decks: Arc<[Deck; 2]>,
    /// Each uid's card, indexed like `cards`, fixed for the whole game, real or copied. Anyone with
    /// the decklists can decode a uid through the numbering scheme, so a copy hides a card by
    /// moving it, never by giving its uid another card.
    pub(crate) canon: Arc<[CardIdx]>,
    /// Sorted by uid. Cards are never created or destroyed after setup, so a binary search over
    /// this list is the uid → slot map.
    pub(crate) cards: Vec<CardState>,
    /// `zones[seat][zone]`, top or left first.
    pub(crate) zones: [[Vec<Uid>; 7]; 2],
    pub(crate) don: [DonCounts; 2],
    pub(crate) held: [HeldDon; 2],
    pub(crate) rng: Rng,
    pub(crate) turn: u32,
    pub(crate) turn_player: Seat,
    /// What the game waits for. The one place the flow of a turn is kept.
    pub(crate) step: Step,
    /// The choice `step` offers, rebuilt after every move and every relabel.
    pub(crate) decision: Decision,
    pub(crate) counter_amount: i32,
    pub(crate) effects: Effects,
    /// Indexed by [`Seat::index`]: what each player did or may not do this turn.
    pub(crate) history: [TurnFlags; 2],
    /// A put-back of the look list stays open with one card left, waiting for Finalize, as the
    /// sim's does. Off, the last pick finishes it. Set by [`Game::set_wait_for_finalize`].
    pub(crate) wait_for_finalize: bool,
    /// Whether the steps that acted are recorded in `acted`, which the replay test reads to see
    /// what a card's effects did. Set by [`Game::set_track_acts`]; it changes nothing a seat sees.
    pub(crate) track_acts: bool,
    pub(crate) acted: Vec<ActedStep>,
}

/// One step of a card's effect that acted: the step could run, and it took at least one card when
/// it takes cards. A card is named by its data, never by a uid, so a relabel can't change it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActedStep {
    pub card: CardIdx,
    /// Index into the card's V3 actions.
    pub action: u8,
    pub step: u8,
}

/// One card of a table to build: where it sits is its list position among the placements of its
/// owner and zone (top or left first).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Placed {
    pub uid: Uid,
    pub card: CardIdx,
    pub owner: Seat,
    pub zone: ZoneKind,
}

/// Everything [`Game::from_table`] needs besides the cards.
pub(crate) struct TableSetup {
    pub db: Arc<CardDb>,
    pub decks: [Deck; 2],
    pub don: [DonCounts; 2],
    pub rng: Rng,
    pub turn: u32,
    pub turn_player: Seat,
    pub step: Step,
}

impl Game {
    /// The only way to make a `Game`. Knowledge comes from each card's zone and nothing else: open
    /// areas are known to both seats, a hand to its owner, a deck and face-down Life to nobody. So
    /// a game built here satisfies the table's invariants whoever builds it (setup, a test
    /// scenario, a table imported from a recording).
    ///
    /// Panics when `cards` aren't each owner's leader and decklist, since a seat copy deals from
    /// the decklist.
    pub(crate) fn from_table(setup: TableSetup, mut cards: Vec<Placed>) -> Game {
        let TableSetup {
            db,
            decks,
            don,
            rng,
            turn,
            turn_player,
            step,
        } = setup;
        let mut zones: [[Vec<Uid>; 7]; 2] = Default::default();
        let mut states = Vec::with_capacity(cards.len());
        for p in &cards {
            zones[p.owner.index()][p.zone.index()].push(p.uid);
            let mut c = CardState::new(p.uid, p.card, p.owner);
            c.face_up = p.zone.is_open();
            c.known = if p.zone.is_open() {
                [Knowledge::FULL; 2]
            } else if p.zone == ZoneKind::Hand {
                let mut k = [Knowledge::NONE; 2];
                k[p.owner.index()] = Knowledge::FULL;
                k
            } else {
                [Knowledge::NONE; 2]
            };
            states.push(c);
        }
        for owner in Seat::BOTH {
            let mut have: Vec<CardIdx> = cards
                .iter()
                .filter(|p| p.owner == owner)
                .map(|p| p.card)
                .collect();
            let deck = &decks[owner.index()];
            let mut want: Vec<CardIdx> = std::iter::once(deck.leader)
                .chain(deck.cards.iter().copied())
                .collect();
            have.sort_unstable();
            want.sort_unstable();
            assert_eq!(
                have, want,
                "{owner:?}'s cards are their leader and decklist"
            );
        }
        cards.sort_unstable_by_key(|p| p.uid);
        states.sort_unstable_by_key(|c| c.uid);
        let mut g = Game {
            db,
            sim_names: false,
            decks: Arc::new(decks),
            canon: cards.iter().map(|p| p.card).collect(),
            cards: states,
            zones,
            don,
            held: Default::default(),
            rng,
            turn,
            turn_player,
            step,
            decision: Decision::new(turn_player, step.phase()),
            counter_amount: 0,
            effects: Effects::new(),
            history: Default::default(),
            wait_for_finalize: false,
            track_acts: false,
            acted: Vec::new(),
        };
        g.decision = g.decide();
        g
    }

    /// Top or left first.
    pub fn zone(&self, seat: Seat, z: ZoneKind) -> Vec<(Uid, CardIdx)> {
        self.zone_uids(seat, z)
            .iter()
            .map(|&uid| (uid, self.card(uid).card))
            .collect()
    }

    /// Puts `seat`'s trash in `order` when it holds exactly those cards, and says whether it did. A
    /// replay adopts the sim's order of the cards an old-format effect put there.
    pub fn adopt_trash_order(&mut self, seat: Seat, order: &[Uid]) -> bool {
        let trash = &mut self.zones[seat.index()][ZoneKind::Trash.index()];
        let (mut have, mut want) = (trash.clone(), order.to_vec());
        have.sort_unstable();
        want.sort_unstable();
        if have != want {
            return false;
        }
        trash.clear();
        trash.extend_from_slice(order);
        true
    }

    pub fn card(&self, uid: Uid) -> &CardState {
        &self.cards[self.slot(uid)]
    }

    /// The card data this game is played with.
    pub fn db(&self) -> &Arc<CardDb> {
        &self.db
    }

    /// Plays on with other card data, whose card numbers are the same ([`CardDb::as_the_sim`]).
    pub fn set_db(&mut self, db: Arc<CardDb>) {
        self.db = db;
    }

    /// Plays on with the sim's reading of "if you have a [name]" for a Character at negative power (D053).
    pub fn set_sim_names(&mut self, on: bool) {
        self.sim_names = on;
    }

    pub fn don(&self, seat: Seat) -> DonCounts {
        self.don[seat.index()]
    }

    /// How many DON!! `seat` has on their field: the cost area, rested or not, and the cards DON!!
    /// are given to (sim `DonOnField` 9310: the 10 less the DON!! deck).
    pub fn don_on_field(&self, seat: Seat) -> u8 {
        10 - self.don[seat.index()].deck
    }

    /// The held ones among `seat`'s active and rested DON!!.
    pub fn held_don(&self, seat: Seat) -> HeldDon {
        self.held[seat.index()]
    }

    pub fn turn(&self) -> u32 {
        self.turn
    }

    pub fn turn_player(&self) -> Seat {
        self.turn_player
    }

    pub fn phase(&self) -> Phase {
        self.step.phase()
    }

    /// The sim's name for the state the game waits in. The first damage of a [Double Attack] asks its
    /// [Trigger], and resolves what it started, in `Life_DoubleTriggering` (`BeginTriggerPhase` 28702 with
    /// the first hit of two); the second damage's [Trigger] is asked in `Life_ActivateTrigger`.
    pub fn sim_phase_name(&self) -> &'static str {
        match self.step {
            Step::LifeTrigger { again: true, .. } | Step::TriggerResolving { again: true, .. } => "Life_DoubleTriggering",
            step => step.phase().sim_name(),
        }
    }

    pub fn outcome(&self) -> Option<Outcome> {
        match self.step {
            Step::Over(outcome) => Some(outcome),
            _ => None,
        }
    }

    /// The random source future shuffles in this game draw from.
    pub fn rng(&self) -> &Rng {
        &self.rng
    }

    pub(crate) fn zone_uids(&self, seat: Seat, z: ZoneKind) -> &[Uid] {
        &self.zones[seat.index()][z.index()]
    }

    pub(crate) fn slot(&self, uid: Uid) -> usize {
        slot_of(&self.cards, uid)
    }

    pub(crate) fn card_mut(&mut self, uid: Uid) -> &mut CardState {
        let slot = self.slot(uid);
        &mut self.cards[slot]
    }

    /// The card with this uid, or `None` for a uid no card has.
    pub(crate) fn find(&self, uid: Uid) -> Option<&CardState> {
        self.cards
            .binary_search_by_key(&uid, |c| c.uid)
            .ok()
            .map(|i| &self.cards[i])
    }

    pub(crate) fn zone_of(&self, uid: Uid) -> ZoneKind {
        self.zone_of_opt(uid)
            .unwrap_or_else(|| panic!("uid {uid} is in none of its owner's zones"))
    }

    /// `None` only for a revealed [Trigger] card while it resolves (CR 10-1-5-3).
    pub(crate) fn zone_of_opt(&self, uid: Uid) -> Option<ZoneKind> {
        let owner = self.card(uid).owner;
        ZoneKind::ALL
            .into_iter()
            .find(|&z| self.zone_uids(owner, z).contains(&uid))
    }

    /// Moving into an open area makes the card known to both seats and its owner sees cards
    /// entering their hand. A card leaving a hand, a deck or the Life cards changes what the other
    /// seat knows of what stays there by the one rule of [`Game::pool_after_leave`]. Callers that
    /// hide an order (CR 3-1-8) or show a card (CR 11-2, [`Game::show_hand_cards`]) adjust
    /// knowledge through that module, not themselves.
    ///
    /// DON!! given to the card return to its owner's cost area, rested (CR 6-5-5-4).
    ///
    /// Returns the zone the card left.
    pub(crate) fn move_card(&mut self, uid: Uid, to: ZoneKind, at: Place) -> ZoneKind {
        self.move_card_with(uid, to, at, false)
    }

    /// [`Game::move_card`] for a card that both seats know and go on knowing (`shown`), which
    /// [`Game::pool_after_leave_shown`] tells.
    pub(crate) fn move_card_with(&mut self, uid: Uid, to: ZoneKind, at: Place, shown: bool) -> ZoneKind {
        self.move_card_up(uid, to, at, shown, false)
    }

    /// [`Game::move_card_with`] for a card that goes into the Life cards `face_up` (CR 3-10-2-1: a
    /// face-up Life card counts as a card of an open area). `land` leaves a Life card face down, so
    /// the flag and what both seats know are set before the pools are told: the pool the card left
    /// loses one known copy of its own name only, as for a card that moves into an open area.
    pub(crate) fn move_card_up(&mut self, uid: Uid, to: ZoneKind, at: Place, shown: bool, face_up: bool) -> ZoneKind {
        let before = self.pool_before_leave(uid);
        let from = self.lift(uid);
        self.land(uid, to, at);
        if face_up {
            let c = self.card_mut(uid);
            c.face_up = true;
            c.known = [Knowledge::FULL; 2];
        }
        if let Some(before) = before {
            if shown || face_up {
                self.pool_after_leave_shown(uid, before, to);
            } else {
                self.pool_after_leave(uid, before, to);
            }
        }
        from
    }

    /// Takes a card out of its zone into no area, as a revealed [Trigger] is while it resolves
    /// (CR 10-1-5-3). [`Game::land`] puts it somewhere. Returns the zone it left.
    pub(crate) fn lift(&mut self, uid: Uid) -> ZoneKind {
        let owner = self.card(uid).owner;
        let found = self.zones[owner.index()]
            .iter_mut()
            .zip(ZoneKind::ALL)
            .find_map(|(z, kind)| z.iter().position(|&u| u == uid).map(|i| (z, i, kind)));
        let (from_zone, i, from) =
            found.unwrap_or_else(|| panic!("uid {uid} is in none of its owner's zones"));
        from_zone.remove(i);
        from
    }

    /// Puts a card that is in no area into `to` as a new card (CR 3-1-6).
    pub(crate) fn land(&mut self, uid: Uid, to: ZoneKind, at: Place) {
        let owner = self.card(uid).owner;
        let dest = &mut self.zones[owner.index()][to.index()];
        match at {
            Place::First => dest.insert(0, uid),
            Place::Last => dest.push(uid),
        }
        let slot = self.slot(uid);
        let c = &mut self.cards[slot];
        // CR 6-5-5-4: DON!! given to a card go back to the cost area, rested, on any move.
        self.don[owner.index()].rested += std::mem::take(&mut c.don);
        c.rested = false;
        c.sick = false;
        c.first_turn = false;
        c.silenced = false;
        c.silenced_to_end = false;
        c.cost_change = 0;
        c.cost_to_opp_end = 0;
        c.cant_rest = false;
        c.base_power_change = 0;
        c.banish = false;
        c.double_attack = false;
        c.can_attack_active = false;
        c.blocker_to_opp_end = false;
        c.power_to_opp_end = 0;
        c.power_to_owners_end = 0;
        c.lose_blocker = false;
        c.no_on_play = false;
        c.power_this_turn = 0;
        c.power_this_battle = 0;
        c.cant_attack = false;
        c.unblockable = false;
        c.unblockable_battle = false;
        c.frozen = false;
        c.used = 0;
        c.end_queued = 0;
        c.looked = false;
        c.face_up = to.is_open();
        if to.is_open() {
            c.known = [Knowledge::FULL; 2];
        } else if to == ZoneKind::Hand {
            c.known[owner.index()] = Knowledge::FULL;
        }
    }

    /// CR 3-2-4. Nobody knows any card of a shuffled zone afterwards, its owner included.
    pub(crate) fn shuffle_zone(&mut self, seat: Seat, z: ZoneKind) {
        let zone = &mut self.zones[seat.index()][z.index()];
        self.rng.shuffle(zone);
        for &uid in zone.iter() {
            let slot = slot_of(&self.cards, uid);
            self.cards[slot].known = [Knowledge::NONE; 2];
        }
    }

    /// The drawn card's uid, or `None` when the deck is empty.
    pub(crate) fn draw(&mut self, seat: Seat) -> Option<Uid> {
        let top = *self.zone_uids(seat, ZoneKind::Deck).first()?;
        self.move_card(top, ZoneKind::Hand, Place::Last);
        Some(top)
    }

    /// Renames cards: the card with uid `u` becomes the card with uid `to[self.slot(u)]`, where `to`
    /// is a permutation within each owner's cards. Each uid keeps its canonical card and each place
    /// keeps its state (knowledge, rested, DON!!), so this swaps which cards sit where.
    ///
    /// The one place that rewrites uids. Any state added later that names a card by uid (pending
    /// effects, shown cards, events) must be mapped here, so that it keeps pointing at the same
    /// place rather than following the card. A derived field (the decision) is rebuilt at the end.
    /// The destructuring below has no `..`, so a new field on
    /// `Game` or `CardState` doesn't compile until it is listed here.
    pub(crate) fn relabel(&mut self, to: &[Uid]) {
        let Game {
            db: _,
            sim_names: _,
            decks: _,
            canon,
            cards,
            zones,
            don: _,
            held: _,
            rng: _,
            turn: _,
            turn_player: _,
            step,
            decision: _,
            counter_amount: _,
            effects,
            history: _,
            wait_for_finalize: _,
            track_acts: _,
            acted: _,
        } = self;
        let old = std::mem::take(cards);
        let slot_to = |uid: Uid| to[slot_of(&old, uid)];
        for uid in zones.iter_mut().flatten().flatten() {
            *uid = slot_to(*uid);
        }
        *step = step.map_uids(slot_to);
        effects.map_uids(slot_to);
        // The place at slot `i` now holds uid `to[i]`, so the card that ends up in slot `j` is the
        // place whose new uid is slot `j`'s uid.
        let mut came_from = vec![usize::MAX; old.len()];
        for (i, &uid) in to.iter().enumerate() {
            came_from[slot_of(&old, uid)] = i;
        }
        *cards = old
            .iter()
            .zip(canon.iter())
            .zip(&came_from)
            .map(|((slot, &card), &i)| {
                let CardState {
                    uid: _,
                    card: _,
                    owner,
                    rested,
                    face_up,
                    don,
                    sick,
                    first_turn,
                    silenced,
                    silenced_to_end,
                    cost_change,
                    cost_to_opp_end,
                    cant_rest,
                    base_power_change,
                    banish,
                    double_attack,
                    can_attack_active,
                    blocker_to_opp_end,
                    power_to_opp_end,
                    power_to_owners_end,
                    lose_blocker,
                    no_on_play,
                    power_this_turn,
                    power_this_battle,
                    cant_attack,
                    unblockable,
                    unblockable_battle,
                    frozen,
                    used,
                    end_queued,
                    looked,
                    known,
                } = &old[i];
                debug_assert_eq!(slot.owner, *owner, "relabel stays within one owner's cards");
                CardState {
                    uid: slot.uid,
                    card,
                    owner: *owner,
                    rested: *rested,
                    face_up: *face_up,
                    don: *don,
                    sick: *sick,
                    first_turn: *first_turn,
                    silenced: *silenced,
                    silenced_to_end: *silenced_to_end,
                    cost_change: *cost_change,
                    cost_to_opp_end: *cost_to_opp_end,
                    cant_rest: *cant_rest,
                    base_power_change: *base_power_change,
                    banish: *banish,
                    double_attack: *double_attack,
                    can_attack_active: *can_attack_active,
                    blocker_to_opp_end: *blocker_to_opp_end,
                    power_to_opp_end: *power_to_opp_end,
                    power_to_owners_end: *power_to_owners_end,
                    lose_blocker: *lose_blocker,
                    no_on_play: *no_on_play,
                    power_this_turn: *power_this_turn,
                    power_this_battle: *power_this_battle,
                    cant_attack: *cant_attack,
                    unblockable: *unblockable,
                    unblockable_battle: *unblockable_battle,
                    frozen: *frozen,
                    used: *used,
                    end_queued: *end_queued,
                    looked: *looked,
                    known: *known,
                }
            })
            .collect();
        // The choice names cards and was built from the cards that sat in those places, so it is
        // rebuilt for the cards that sit there now rather than mapped.
        self.decision = self.decide();
    }

    #[cfg(test)]
    pub(crate) fn assert_invariants(&self) {
        for (c, &card) in self.cards.iter().zip(self.canon.iter()) {
            assert_eq!(c.card, card, "uid {} holds its canonical card", c.uid);
        }
        assert_eq!(self.canon.len(), self.cards.len());
        let mut seen = Vec::new();
        for owner in Seat::BOTH {
            for z in ZoneKind::ALL {
                for &uid in self.zone_uids(owner, z) {
                    let c = self.card(uid);
                    assert_eq!(c.owner, owner, "uid {uid} sits in its owner's zones");
                    if z.is_open() || (z == ZoneKind::Life && c.face_up) {
                        assert_eq!(
                            c.known,
                            [Knowledge::FULL; 2],
                            "open card {uid} is known to both seats"
                        );
                    }
                    if z == ZoneKind::Hand {
                        assert!(
                            c.known[owner.index()].identity,
                            "hand card {uid} is known to its owner"
                        );
                    }
                    if !matches!(z, ZoneKind::Leader | ZoneKind::Characters) {
                        assert!(
                            c.power_this_turn == 0
                                && c.power_this_battle == 0
                                && !c.cant_attack
                                && !c.unblockable
                                && !c.unblockable_battle
                                && !c.silenced_to_end
                                && c.cost_change == 0
                                && c.cost_to_opp_end == 0
                                && !c.cant_rest
                                && c.base_power_change == 0
                                && !c.banish
                                && !c.double_attack
                                && !c.can_attack_active
                                && !c.blocker_to_opp_end
                                && c.power_to_opp_end == 0
                                && c.power_to_owners_end == 0
                                && !c.lose_blocker
                                && !c.no_on_play,
                            "only cards on the field carry effects on them: {uid}"
                        );
                    }
                    seen.push(uid);
                }
            }
        }
        if let Step::TriggerResolving { card, .. } = self.step
            && self.zone_of_opt(card).is_none()
        {
            assert_eq!(
                self.card(card).known,
                [Knowledge::FULL; 2],
                "a revealed Trigger"
            );
            seen.push(card);
        }
        // A [Trigger] used from the hand after effect damage is in no area while its effect runs (CR 10-1-5-3), and stays
        // there when the game ends inside it (review of fix round 3, N1). Nothing else.
        for &card in &self.effects.loose_triggers {
            if self.zone_of_opt(card).is_none() && (self.hand_trigger_runs(card) || self.outcome().is_some()) {
                assert_eq!(self.card(card).known, [Knowledge::FULL; 2], "a revealed Trigger used from the hand");
                seen.push(card);
            }
        }
        seen.sort_unstable();
        let all: Vec<Uid> = self.cards.iter().map(|c| c.uid).collect();
        assert_eq!(
            seen, all,
            "every card is in exactly one zone, or is a resolving Trigger"
        );
        for owner in Seat::BOTH {
            let d = self.don(owner);
            let given: u8 = [ZoneKind::Leader, ZoneKind::Characters]
                .iter()
                .flat_map(|&z| self.zone_uids(owner, z))
                .map(|&uid| self.card(uid).don)
                .sum();
            assert_eq!(
                d.deck + d.active + d.rested + given,
                10,
                "{owner:?} has 10 DON!!"
            );
            for c in self.cards.iter().filter(|c| c.owner == owner && c.don > 0) {
                assert!(
                    matches!(self.zone_of(c.uid), ZoneKind::Leader | ZoneKind::Characters),
                    "uid {}",
                    c.uid
                );
            }
        }
        assert!(self.zone_uids(self.turn_player, ZoneKind::Characters).len() <= 5);
        assert!(
            self.zone_uids(self.turn_player.other(), ZoneKind::Characters)
                .len()
                <= 5
        );
        for owner in Seat::BOTH {
            assert!(self.zone_uids(owner, ZoneKind::Stage).len() <= 1);
        }
        if let Step::DeploySwap { card } = self.step {
            let c = self.card(card);
            assert_eq!(self.zone_of(card), ZoneKind::Hand);
            assert_eq!(c.owner, self.turn_player);
            assert_eq!(
                c.known,
                [Knowledge::FULL; 2],
                "the card to play was revealed"
            );
        }
        let on_field = |uid: Uid, seat: Seat| {
            matches!(self.zone_of(uid), ZoneKind::Leader | ZoneKind::Characters)
                && self.card(uid).owner == seat
        };
        let (me, opp) = (self.turn_player, self.turn_player.other());
        // While effects resolve, the battle's cards may have moved; the battle ends once they're done.
        let quiet = self.effects.active.is_none() && self.effects.pending.is_empty();
        match self.step {
            Step::AttackTarget { attacker } => {
                assert!(on_field(attacker, me) && self.card(attacker).rested);
            }
            Step::Blocker { attacker, target } | Step::BeforeBlocker { attacker, target }
                if quiet =>
            {
                assert!(on_field(attacker, me) && self.card(attacker).rested);
                assert!(on_field(target, opp));
            }
            Step::Counter { attacker, defender } if quiet => {
                assert!(on_field(attacker, me) && self.card(attacker).rested);
                assert!(on_field(defender, opp));
            }
            Step::LifeTrigger {
                attacker,
                defender,
                card,
                again,
            } => {
                // The second damage of [Double Attack] is dealt though the first [Trigger] took the
                // attacker off the field; a first damage never has.
                if again || on_field(attacker, me) {
                    assert!(on_field(attacker, me) && self.card(attacker).rested);
                }
                assert_eq!(
                    self.zone_of(defender),
                    ZoneKind::Leader,
                    "Life is taken by a Leader hit"
                );
                let owner = self.card(card).owner;
                assert_eq!(self.card(defender).owner, owner);
                assert_eq!(self.zone_uids(owner, ZoneKind::Life)[0], card, "the top");
                assert_eq!(owner, opp, "the player attacked takes the damage");
                assert!(self.card(card).known[owner.index()].identity);
            }
            _ => {}
        }
        assert!(
            !matches!(self.step, Step::BeforeBlocker { .. }) || !quiet,
            "the sim's before-blocker state lasts only while effects wait"
        );
        // The attack's damage waits with its counters until "would take damage" is answered.
        if !matches!(self.step, Step::Counter { .. } | Step::DamageWaits { .. }) {
            assert_eq!(self.counter_amount, 0, "counters last one battle");
        }
        for s in &self.effects.saves {
            // A damage waits for the Leader it would hit, every other move for a Character on the field.
            let zone = if s.removal.is_damage() { ZoneKind::Leader } else { ZoneKind::Characters };
            assert!(self.in_zone(s.card, zone), "a move waits only for a card still where it would leave: {s:?}");
            let waiting = self
                .effects
                .pending
                .iter()
                .any(|p| self.covers(p.source, p.action, s));
            let resolving = self
                .effects
                .active
                .as_ref()
                .is_some_and(|a| self.covers_move(a.source, a.action, s));
            assert!(
                waiting || resolving,
                "a waiting move has a replacement that may still save it: {s:?}"
            );
        }
        assert_eq!(
            self.decision,
            self.decide(),
            "the stored decision is current"
        );
    }
}

fn slot_of(cards: &[CardState], uid: Uid) -> usize {
    cards
        .binary_search_by_key(&uid, |c| c.uid)
        .unwrap_or_else(|_| panic!("no card has uid {uid}"))
}

#[cfg(test)]
mod tests {
    use optcg_cards::load_deck;
    use optcg_cards::repo_path;
    use optcg_cards::testing::real_db;

    use super::{Game, Place};
    use crate::ids::{Seat, Uid, ZoneKind};
    use crate::knowledge::{CardCounts, Knowledge, counts};
    use crate::setup::new_game_unchecked;

    fn game() -> Game {
        let db = real_db();
        let load = |f: &str| load_deck(&repo_path(f), &db).expect("deck loads");
        let decks = [load("decks/rocks.txt"), load("decks/buggy_user.txt")];
        new_game_unchecked(db.clone(), decks, Seat::P0, 2)
    }

    #[test]
    fn shuffle_forgets_every_card_for_both_seats() {
        let mut g = game();
        let top = g.zone_uids(Seat::P0, ZoneKind::Deck)[0];
        let slot = g.slot(top);
        g.cards[slot].known = [Knowledge::FULL; 2];
        let from_hand = g.zone_uids(Seat::P0, ZoneKind::Hand)[0];
        g.move_card(from_hand, ZoneKind::Deck, Place::First);
        assert_eq!(
            g.card(from_hand).known[0],
            Knowledge::FULL,
            "I know the card I put on top"
        );

        let mut before = g.zone_uids(Seat::P0, ZoneKind::Deck).to_vec();
        g.shuffle_zone(Seat::P0, ZoneKind::Deck);
        let mut after = g.zone_uids(Seat::P0, ZoneKind::Deck).to_vec();
        assert_ne!(after, before, "46 cards change order");
        for &uid in &after {
            assert_eq!(
                g.card(uid).known,
                [Knowledge::NONE; 2],
                "uid {uid} after the shuffle"
            );
        }
        before.sort_unstable();
        after.sort_unstable();
        assert_eq!(after, before);
        g.assert_invariants();
    }

    #[test]
    fn moves_update_who_knows_the_card() {
        let mut g = game();
        let drawn = g.draw(Seat::P1).expect("deck has cards");
        assert_eq!(
            g.card(drawn).known,
            [Knowledge::NONE, Knowledge::FULL],
            "only the drawer sees a draw"
        );

        let to_life = g.zone_uids(Seat::P1, ZoneKind::Deck)[0];
        g.move_card(to_life, ZoneKind::Life, Place::First);
        assert_eq!(
            g.card(to_life).known,
            [Knowledge::NONE; 2],
            "face-down life is seen by nobody"
        );
        assert!(!g.card(to_life).face_up);

        g.move_card(drawn, ZoneKind::Trash, Place::Last);
        assert_eq!(
            g.card(drawn).known,
            [Knowledge::FULL; 2],
            "the trash is open"
        );
        assert!(g.card(drawn).face_up);
        g.move_card(drawn, ZoneKind::Hand, Place::Last);
        assert_eq!(
            g.card(drawn).known,
            [Knowledge::FULL; 2],
            "a card seen in the trash stays known in hand"
        );
        assert!(!g.card(drawn).face_up);
        g.assert_invariants();
    }

    /// P1's hand: a and b are card X, c is Y, d is Z, e is W. P0 knows a, b and c by identity.
    fn hand_with_known_cards() -> (Game, [Uid; 5]) {
        let mut g = game();
        let hand = g.zone_uids(Seat::P1, ZoneKind::Hand).to_vec();
        let mut ids = g.decks[1].cards.clone();
        ids.sort_unstable();
        ids.dedup();
        let mut canon = g.canon.to_vec();
        let [a, b, c, d, e]: [Uid; 5] = hand[..5].try_into().expect("a five card hand");
        for (u, card, p0) in [
            (a, ids[0], true),
            (b, ids[0], true),
            (c, ids[1], true),
            (d, ids[2], false),
            (e, ids[3], false),
        ] {
            let slot = g.slot(u);
            g.cards[slot].card = card;
            canon[slot] = card;
            g.cards[slot].known = [
                if p0 { Knowledge::FULL } else { Knowledge::NONE },
                Knowledge::FULL,
            ];
        }
        g.canon = canon.into();
        (g, [a, b, c, d, e])
    }

    fn p0_knows(g: &Game, uid: Uid) -> bool {
        g.card(uid).known[0].identity
    }

    fn p0_known_in_p1_hand(g: &Game) -> CardCounts {
        counts(
            g.zone_uids(Seat::P1, ZoneKind::Hand)
                .iter()
                .map(|&u| g.card(u))
                .filter(|c| c.known[0].identity)
                .map(|c| c.card),
        )
    }

    #[test]
    fn a_hidden_hand_leave_forgets_one_of_each_known_card() {
        let (mut g, [a, b, c, d, _]) = hand_with_known_cards();
        g.move_card(a, ZoneKind::Deck, Place::Last);
        assert!(!p0_knows(&g, a));
        assert!(p0_knows(&g, b));
        assert!(!p0_knows(&g, c));
        assert!(!p0_knows(&g, d));
        assert_eq!(p0_known_in_p1_hand(&g).values().sum::<u8>(), 1);
        for u in [a, b, c, d] {
            assert_eq!(g.card(u).known[1], Knowledge::FULL, "P1 still knows {u}");
        }
    }

    #[test]
    fn which_card_leaves_does_not_change_what_is_known() {
        let (mut g, [a, _, _, d, _]) = hand_with_known_cards();
        let x = g.card(a).card;
        g.move_card(d, ZoneKind::Deck, Place::Last);
        assert_eq!(p0_known_in_p1_hand(&g), counts([x]));
        let (mut g2, [a, ..]) = hand_with_known_cards();
        g2.move_card(a, ZoneKind::Deck, Place::Last);
        assert_eq!(p0_known_in_p1_hand(&g2), counts([x]));
    }

    #[test]
    fn a_face_down_life_leave_follows_the_same_rule() {
        let (mut g, [a, b, c, d, _]) = hand_with_known_cards();
        g.move_card(a, ZoneKind::Life, Place::First);
        assert!(!p0_knows(&g, a));
        assert!(p0_knows(&g, b));
        assert!(!p0_knows(&g, c));
        assert!(!p0_knows(&g, d));
        assert_eq!(p0_known_in_p1_hand(&g).values().sum::<u8>(), 1);
    }

    #[test]
    fn an_open_leave_forgets_nothing_else() {
        let (mut g, [a, b, c, _, _]) = hand_with_known_cards();
        g.move_card(a, ZoneKind::Trash, Place::Last);
        assert!(p0_knows(&g, a));
        assert!(p0_knows(&g, b));
        assert!(p0_knows(&g, c));
    }

    #[test]
    fn a_seat_copy_after_a_hidden_leave_redeals_the_forgotten_cards() {
        let (mut g, [a, b, ..]) = hand_with_known_cards();
        let x = g.card(a).card;
        g.move_card(a, ZoneKind::Deck, Place::Last);
        let copy = g.seat_copy(Seat::P0, 7);
        let kept: Vec<Uid> = copy
            .zone_uids(Seat::P1, ZoneKind::Hand)
            .iter()
            .copied()
            .filter(|&u| copy.card(u).known[0].identity)
            .collect();
        assert_eq!(kept, vec![b]);
        assert_eq!(copy.card(b).card, x);
        let view = g.view(Seat::P0);
        assert_eq!(view.opp_known_hand.values().sum::<u8>(), 1);
    }

    /// `hand_with_known_cards` with `b` unknown to P0: P0 knows one X (`a`) of P1's two, and `c`.
    fn hand_with_two_like_cards() -> (Game, [Uid; 5]) {
        let (mut g, ids) = hand_with_known_cards();
        let slot = g.slot(ids[1]);
        g.cards[slot].known[0] = Knowledge::NONE;
        (g, ids)
    }

    /// A card of P1's hand played, trashed, put in a deck or in the Life cards shows its identity
    /// (open areas) or not, but P0 can't tell which of two like copies went: P0 keeps one known
    /// copy of X less, whichever copy it was. Only the open areas name the identity, so only X loses
    /// one; a hidden leave loses one of each (the rule above).
    #[test]
    fn a_hand_card_leaving_for_an_open_area_costs_one_known_copy_of_its_identity() {
        for to in [ZoneKind::Trash, ZoneKind::Characters, ZoneKind::Stage] {
            for leaver in [1usize, 0] {
                let (mut g, ids) = hand_with_two_like_cards();
                let x = g.card(ids[0]).card;
                let y = g.card(ids[2]).card;
                g.move_card(ids[leaver], to, Place::Last);
                assert_eq!(
                    p0_known_in_p1_hand(&g),
                    counts([y]),
                    "{to:?}, leaver {leaver}: the known X is gone from the hand, the known Y stays"
                );
                assert!(p0_knows(&g, ids[leaver]), "{to:?}: the played card is open to both");
                assert_eq!(g.card(ids[0]).card, x);
            }
        }
    }

    #[test]
    fn a_hand_card_leaving_for_a_hidden_area_costs_one_known_copy_of_each_identity() {
        for to in [ZoneKind::Deck, ZoneKind::Life] {
            for leaver in [1usize, 0] {
                let (mut g, ids) = hand_with_two_like_cards();
                g.move_card(ids[leaver], to, Place::Last);
                assert_eq!(p0_known_in_p1_hand(&g), CardCounts::new(), "{to:?}, leaver {leaver}");
            }
        }
    }

    /// Through the rules: P1 deploys the unknown copy while P0 knows the other.
    #[test]
    fn deploying_one_of_two_like_cards_leaves_p0_knowing_none_of_that_card() {
        let (mut g, ids) = hand_with_two_like_cards();
        g.turn_player = Seat::P1;
        g.don[1] = super::DonCounts { deck: 0, active: 10, rested: 0 };
        g.step = crate::phase::Step::Main;
        g.decision = g.decide();
        let y = g.card(ids[2]).card;
        g.apply(&crate::actions::Action::Deploy(ids[1])).expect("the card can be played");
        assert_eq!(p0_known_in_p1_hand(&g), counts([y]));
    }

    #[test]
    fn a_seat_copy_after_an_open_leave_does_not_know_more_either() {
        let (mut g, ids) = hand_with_two_like_cards();
        g.move_card(ids[1], ZoneKind::Trash, Place::Last);
        let copy = g.seat_copy(Seat::P0, 11);
        let kept: Vec<Uid> = copy
            .zone_uids(Seat::P1, ZoneKind::Hand)
            .iter()
            .copied()
            .filter(|&u| copy.card(u).known[0].identity)
            .collect();
        assert_eq!(kept, vec![ids[2]]);
        assert_eq!(g.view(Seat::P0).opp_known_hand.values().sum::<u8>(), 1);
        assert_eq!(copy.view(Seat::P0).opp_known_hand, g.view(Seat::P0).opp_known_hand);
    }

    /// P1 (the bot's seat in play) holds two like cards and has a full field, P0 watches.
    fn full_field_with_two_like_cards() -> (Game, [Uid; 2]) {
        use crate::testing::{Scenario, uid, vanilla_db};
        let mut g = Scenario::new(vanilla_db(), ["L1", "L2"])
            .turn(3, Seat::P1)
            .deck(Seat::P0, &["C1"; 8])
            .deck(Seat::P1, &["C1"; 8])
            .life(Seat::P0, &["C1"; 2])
            .life(Seat::P1, &["C1"; 2])
            .don(Seat::P1, 10, 0, 0)
            .field(Seat::P1, &["C2"; 5])
            .hand(Seat::P1, &["C3", "C3"])
            .build();
        let hand = g.zone_uids(Seat::P1, ZoneKind::Hand).to_vec();
        assert_eq!(hand.len(), 2, "{:?}", g.zone_uids(Seat::P1, ZoneKind::Hand));
        let _ = uid;
        let slot = g.slot(hand[0]);
        g.cards[slot].known[0] = Knowledge::FULL;
        (g, [hand[0], hand[1]])
    }

    /// C1: a Character played into a full field is shown before the Character to trash is chosen.
    /// The shown copy takes the place of the known one: two copies are never "known" of two.
    #[test]
    fn a_shown_copy_takes_the_place_of_a_known_one_and_leaves_with_it() {
        use crate::actions::Action;
        for played in [1usize, 0] {
            let (mut g, hand) = full_field_with_two_like_cards();
            assert_eq!(p0_known_in_p1_hand(&g).values().sum::<u8>(), 1);
            g.apply(&Action::Deploy(hand[played])).expect("the card is played");
            assert_eq!(
                p0_known_in_p1_hand(&g).values().sum::<u8>(),
                1,
                "{played}: shown while room is made, the other copy is no second known one"
            );
            let target = g.zone_uids(Seat::P1, ZoneKind::Characters)[0];
            g.apply(&Action::Pick(target)).expect("a Character is trashed");
            assert!(g.zone_uids(Seat::P1, ZoneKind::Characters).contains(&hand[played]));
            assert_eq!(
                p0_known_in_p1_hand(&g),
                CardCounts::new(),
                "{played}: one of two was played, and P0 can't tell which: none stays known"
            );
        }
    }

    /// The rule for shown cards, directly: the larger of what was known and what is shown now.
    #[test]
    fn shown_cards_make_the_larger_of_the_known_and_the_shown_count() {
        let (mut g, ids) = hand_with_known_cards();
        let x = g.card(ids[0]).card;
        let mut ev = Vec::new();
        g.show_hand_cards(&[ids[0]], &mut ev);
        assert_eq!(p0_known_in_p1_hand(&g).get(&x), Some(&2), "two were known, one is shown: still two");
        let (mut g, ids) = hand_with_two_like_cards();
        g.show_hand_cards(&[ids[1]], &mut ev);
        assert_eq!(p0_known_in_p1_hand(&g).get(&x), Some(&1), "the shown copy takes the known one's place");
        assert!(p0_knows(&g, ids[1]) && !p0_knows(&g, ids[0]));
        let (mut g, ids) = hand_with_two_like_cards();
        let slot = g.slot(ids[0]);
        g.cards[slot].known[0] = Knowledge::NONE;
        g.show_hand_cards(&[ids[0], ids[1]], &mut ev);
        assert_eq!(p0_known_in_p1_hand(&g).get(&x), Some(&2), "two shown at once are two");
    }

    /// C2: P0 knows a card of P1's deck by name and not by place. Whatever card leaves the deck
    /// unseen, P0 can't tell whether it was that one.
    fn deck_with_a_named_card() -> (Game, Vec<Uid>) {
        let mut g = game();
        let deck = g.zone_uids(Seat::P1, ZoneKind::Deck).to_vec();
        let slot = g.slot(deck[5]);
        g.cards[slot].known[0] = Knowledge { identity: true, position: false };
        (g, deck)
    }

    fn p0_named(g: &Game, zone: ZoneKind) -> Vec<Uid> {
        g.zone_uids(Seat::P1, zone)
            .iter()
            .copied()
            .filter(|&u| g.card(u).known[0].identity)
            .collect()
    }

    #[test]
    fn a_card_known_by_name_only_is_forgotten_when_any_card_leaves_the_deck_unseen() {
        for (leaver, to) in [(0usize, ZoneKind::Hand), (5, ZoneKind::Hand), (0, ZoneKind::Life), (5, ZoneKind::Life)] {
            let (mut g, deck) = deck_with_a_named_card();
            g.move_card(deck[leaver], to, Place::Last);
            assert!(!g.card(deck[leaver]).known[0].identity, "{leaver} to {to:?}: the card that went is unknown to P0");
            assert_eq!(p0_named(&g, ZoneKind::Deck), Vec::<Uid>::new(), "{leaver} to {to:?}: none stays named");
            assert!(p0_named(&g, to).is_empty(), "{leaver} to {to:?}: nothing named arrives");
            assert_eq!(g.view(Seat::P0).opp_known_hand, CardCounts::new(), "the board shows nothing of it");
        }
    }

    #[test]
    fn a_card_known_by_name_and_place_stays_known_wherever_it_goes_and_the_others_stay() {
        let (mut g, deck) = deck_with_a_named_card();
        let slot = g.slot(deck[0]);
        g.cards[slot].known[0] = Knowledge::FULL;
        g.move_card(deck[0], ZoneKind::Hand, Place::Last);
        assert!(g.card(deck[0]).known[0].identity, "the watched card is known in the hand");
        assert_eq!(p0_named(&g, ZoneKind::Deck), vec![deck[5]], "a card known by name only is not touched");
        assert_eq!(g.view(Seat::P0).opp_known_hand.values().sum::<u8>(), 1);
        let (mut g, deck) = deck_with_a_named_card();
        let slot = g.slot(deck[5]);
        g.cards[slot].known[0] = Knowledge::FULL;
        g.move_card(deck[3], ZoneKind::Hand, Place::Last);
        assert!(g.card(deck[5]).known[0].position, "a card known by place isn't touched");
    }

    #[test]
    fn a_seat_copy_after_a_named_card_left_unseen_deals_from_the_same_knowledge() {
        let (mut g, deck) = deck_with_a_named_card();
        g.move_card(deck[0], ZoneKind::Hand, Place::Last);
        let copy = g.seat_copy(Seat::P0, 3);
        assert!(p0_named(&copy, ZoneKind::Deck).is_empty() && p0_named(&copy, ZoneKind::Hand).is_empty());
        assert_eq!(copy.view(Seat::P0).opp_known_hand, g.view(Seat::P0).opp_known_hand);
    }

    /// C1, the Event path: an Event used from the hand is shown, and the other copy that was known
    /// is no second known one (`reveal_from_hand` is what [Main] and [Counter] go through).
    #[test]
    fn an_event_used_from_the_hand_takes_the_place_of_a_known_copy() {
        let (mut g, ids) = hand_with_two_like_cards();
        let x = g.card(ids[0]).card;
        g.reveal_from_hand(ids[1], &mut Vec::new());
        assert_eq!(p0_known_in_p1_hand(&g).get(&x), Some(&1));
        g.move_card(ids[1], ZoneKind::Trash, Place::Last);
        assert_eq!(p0_known_in_p1_hand(&g).get(&x), None, "it is in the trash and none is known in the hand");
    }

    /// P1's deck for the rules of the deck: the cards from the top, with the card ids made as
    /// `ids` say (0 is any card, 1 is another, 2 a third), and P0's knowledge of them as `marks`:
    /// `N` known by name only, `P` by name and place, `-` not at all.
    fn deck_of(ids: &[usize], marks: &str) -> (Game, Vec<Uid>) {
        let mut g = game();
        let deck = g.zone_uids(Seat::P1, ZoneKind::Deck).to_vec();
        let mut cards = g.decks[1].cards.clone();
        cards.sort_unstable();
        cards.dedup();
        let mut canon = g.canon.to_vec();
        for (k, (&i, m)) in ids.iter().zip(marks.chars()).enumerate() {
            let slot = g.slot(deck[k]);
            g.cards[slot].card = cards[i];
            canon[slot] = cards[i];
            g.cards[slot].known[0] = match m {
                'N' => Knowledge { identity: true, position: false },
                'P' => Knowledge::FULL,
                _ => Knowledge::NONE,
            };
        }
        g.canon = canon.into();
        (g, deck)
    }

    fn p0_names(g: &Game) -> Vec<Uid> {
        g.zone_uids(Seat::P1, ZoneKind::Deck)
            .iter()
            .copied()
            .filter(|&u| g.card(u).known[0].identity && !g.card(u).known[0].position)
            .collect()
    }

    /// Rule 1: a card taken from the top for everybody to see goes with the cost of what it shows.
    #[test]
    fn a_card_trashed_from_a_deck_costs_one_name_of_its_own_identity() {
        // Top card 0 (unknown) is trashed. Names: one of card 0's identity, one of another.
        let (mut g, d) = deck_of(&[0, 0, 1, 2], "-NNP");
        g.move_card(d[0], ZoneKind::Trash, Place::Last);
        assert_eq!(p0_names(&g), vec![d[2]], "the name of its own identity is spent, the other stays");
        assert!(g.card(d[3]).known[0].position, "a card known by place stays");
        // The twin: the like copy that was named is the one trashed.
        let (mut g, d) = deck_of(&[0, 0, 1, 2], "-NNP");
        g.move_card(d[1], ZoneKind::Trash, Place::Last);
        assert_eq!(p0_names(&g), vec![d[2]]);
    }

    #[test]
    fn a_card_known_by_place_at_the_top_that_goes_costs_no_name() {
        let (mut g, d) = deck_of(&[0, 0, 1], "PNN");
        g.move_card(d[0], ZoneKind::Trash, Place::Last);
        assert_eq!(p0_names(&g), vec![d[1], d[2]]);
        let (mut g, d) = deck_of(&[0, 0, 1], "PNN");
        g.move_card(d[0], ZoneKind::Hand, Place::Last);
        assert_eq!(p0_names(&g), vec![d[1], d[2]], "drawn: the card watched is that card");
        assert!(g.card(d[0]).known[0].identity);
    }

    /// Rule 2: a look at the top cards. The other seat knew the first one by place.
    #[test]
    fn a_look_makes_the_cards_the_other_seat_knew_by_place_known_by_name_in_the_group() {
        let (mut g, d) = deck_of(&[0, 0, 1, 2], "P--P");
        g.begin_look(Seat::P1, &d[..3]);
        assert_eq!(g.card(d[0]).known[0], Knowledge { identity: true, position: false }, "by name, in the group");
        assert!(g.card(d[3]).known[0].position, "a card outside the group isn't touched");
        let (mut g, d) = deck_of(&[0, 1], "P-");
        g.begin_look(Seat::P1, &d[..1]);
        assert!(g.card(d[0]).known[0].position, "a group of one card keeps its place");
    }

    #[test]
    fn a_card_taken_from_a_look_costs_a_name_of_the_group_whichever_copy_it_was() {
        for taken in [0usize, 1] {
            // Cards 0 and 1 are like cards, 0 known by place before the look; 2 is another card.
            let (mut g, d) = deck_of(&[0, 0, 1, 2], "P--N");
            g.begin_look(Seat::P1, &d[..3]);
            let mut ev = Vec::new();
            g.show_cards(&[d[taken]], &mut ev);
            g.move_card(d[taken], ZoneKind::Hand, Place::Last);
            assert!(
                !g.card(d[1 - taken]).known[0].identity,
                "taken {taken}: the like card left in the group is no longer known"
            );
            assert!(g.card(d[3]).known[0].identity, "taken {taken}: a name outside the group is not spent by it... (it may be the one that left, so it costs one)");
        }
    }

    #[test]
    fn a_card_taken_unseen_from_a_look_costs_one_name_of_each_identity_of_the_group() {
        let (mut g, d) = deck_of(&[0, 1, 2, 2], "PNN-");
        g.begin_look(Seat::P1, &d[..3]);
        g.move_card(d[2], ZoneKind::Hand, Place::Last);
        assert!(!g.card(d[0]).known[0].identity && !g.card(d[1]).known[0].identity, "one of each is lost in the group");
        assert!(!g.card(d[2]).known[0].identity, "the card that left is unknown");
    }

    #[test]
    fn names_of_a_look_are_not_spent_by_a_card_outside_the_group() {
        let (mut g, d) = deck_of(&[0, 1, 2, 2], "PN--");
        g.begin_look(Seat::P1, &d[..2]);
        g.move_card(d[3], ZoneKind::Hand, Place::Last);
        assert!(g.card(d[0]).known[0].identity && g.card(d[1]).known[0].identity, "the group keeps its names");
    }

    /// Rule 3: the top card revealed and left there is known by place from then on, and a named copy
    /// of it gives way, as in a hand: the larger of the known and the shown, not the sum.
    #[test]
    fn a_revealed_card_takes_the_place_of_a_named_copy() {
        let (mut g, d) = deck_of(&[0, 0, 1], "-N-");
        let mut ev = Vec::new();
        g.show_cards(&[d[0]], &mut ev);
        assert_eq!(g.card(d[0]).known[0], Knowledge::FULL);
        assert!(!g.card(d[1]).known[0].identity, "the named copy gives way to the shown one");
        assert_eq!(ev.len(), 1);
        let (mut g, d) = deck_of(&[0, 0, 0], "-NN");
        g.show_cards(&[d[0]], &mut Vec::new());
        assert_eq!(p0_names(&g).len(), 1, "two names, one shown: one name is left");
    }

    /// When the look is over, its cards are the deck's cards again: a draw costs their names too.
    #[test]
    fn a_finished_look_leaves_no_group_behind() {
        let (mut g, d) = deck_of(&[0, 1, 2, 2], "NN--");
        g.begin_look(Seat::P1, &d[..2]);
        g.end_look();
        g.move_card(d[2], ZoneKind::Hand, Place::Last);
        assert!(p0_names(&g).is_empty(), "one of each name is spent by a card drawn unseen");
    }
}
