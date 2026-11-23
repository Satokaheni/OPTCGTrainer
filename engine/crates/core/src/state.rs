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
    /// Its effects are negated until the end of the turn (CR 6-6-1-3).
    pub silenced: bool,
    /// Power added until the end of the turn.
    pub power_this_turn: i32,
    /// Power added until the end of the battle (CR 7-1-5-3).
    pub power_this_battle: i32,
    /// Can't attack until the end of its owner's turn (the sim's `bCantAttack`).
    pub cant_attack: bool,
    /// Can't be blocked until the end of the turn.
    pub unblockable: bool,
    /// Bit `i`: action `i` ran a step this turn while the card was on the field, which is what the
    /// sim's [Once Per Turn] check reads (`SetCardAbilityUsed`).
    pub used: u16,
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
            silenced: false,
            power_this_turn: 0,
            power_this_battle: 0,
            cant_attack: false,
            unblockable: false,
            used: 0,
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
            decks: Arc::new(decks),
            canon: cards.iter().map(|p| p.card).collect(),
            cards: states,
            zones,
            don,
            rng,
            turn,
            turn_player,
            step,
            decision: Decision::new(turn_player, step.phase()),
            counter_amount: 0,
            effects: Effects::new(),
            history: Default::default(),
            wait_for_finalize: false,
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

    pub fn card(&self, uid: Uid) -> &CardState {
        &self.cards[self.slot(uid)]
    }

    /// The card data this game is played with.
    pub fn db(&self) -> &Arc<CardDb> {
        &self.db
    }

    pub fn don(&self, seat: Seat) -> DonCounts {
        self.don[seat.index()]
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
    /// entering their hand. Moving into any other secret area keeps what each seat knew: callers
    /// that hide an order (CR 3-1-8) or reveal a card (CR 11-2) adjust knowledge themselves.
    ///
    /// DON!! given to the card return to its owner's cost area, rested (CR 6-5-5-4).
    ///
    /// Returns the zone the card left.
    pub(crate) fn move_card(&mut self, uid: Uid, to: ZoneKind, at: Place) -> ZoneKind {
        let from = self.lift(uid);
        self.land(uid, to, at);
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
        c.silenced = false;
        c.power_this_turn = 0;
        c.power_this_battle = 0;
        c.cant_attack = false;
        c.unblockable = false;
        c.used = 0;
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
            decks: _,
            canon,
            cards,
            zones,
            don: _,
            rng: _,
            turn: _,
            turn_player: _,
            step,
            decision: _,
            counter_amount: _,
            effects,
            history: _,
            wait_for_finalize: _,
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
                    silenced,
                    power_this_turn,
                    power_this_battle,
                    cant_attack,
                    unblockable,
                    used,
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
                    silenced: *silenced,
                    power_this_turn: *power_this_turn,
                    power_this_battle: *power_this_battle,
                    cant_attack: *cant_attack,
                    unblockable: *unblockable,
                    used: *used,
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
                                && !c.unblockable,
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
        seen.sort_unstable();
        let all: Vec<Uid> = self.cards.iter().map(|c| c.uid).collect();
        assert_eq!(
            seen, all,
            "every card is in exactly one zone, or is the resolving Trigger"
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
            } => {
                assert!(on_field(attacker, me) && self.card(attacker).rested);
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
        if !matches!(self.step, Step::Counter { .. }) {
            assert_eq!(self.counter_amount, 0, "counters last one battle");
        }
        for s in &self.effects.saves {
            assert!(
                self.in_zone(s.card, ZoneKind::Characters),
                "a move waits only for a Character still on the field: {s:?}"
            );
            let replacements = self
                .effects
                .pending
                .iter()
                .map(|p| (p.source, p.action))
                .chain(self.effects.active.as_ref().map(|a| (a.source, a.action)));
            assert!(
                replacements
                    .into_iter()
                    .any(|(src, i)| self.covers(src, i, s)),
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
    use crate::ids::{Seat, ZoneKind};
    use crate::knowledge::Knowledge;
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
}
