use std::collections::BTreeMap;

use optcg_cards::CardIdx;

use crate::events::Event;
use crate::ids::{Seat, Uid, ZoneKind};
use crate::state::Game;

/// What one seat knows about one card.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Knowledge {
    /// Which card it is.
    pub identity: bool,
    /// Where it sits in its zone, such as a card the seat put on top of its own deck.
    pub position: bool,
}

impl Knowledge {
    pub const NONE: Knowledge = Knowledge {
        identity: false,
        position: false,
    };
    pub const FULL: Knowledge = Knowledge {
        identity: true,
        position: true,
    };
}

pub type CardCounts = BTreeMap<CardIdx, u8>;

pub fn counts(cards: impl IntoIterator<Item = CardIdx>) -> CardCounts {
    let mut m = CardCounts::new();
    for c in cards {
        *m.entry(c).or_default() += 1;
    }
    m
}

impl Game {
    /// `owner`'s leader and decklist minus every card of theirs whose identity `seat` knows, in
    /// decklist order. Built from the decklist, never from the hidden cards themselves, so it is a
    /// function of `seat`'s knowledge alone.
    pub(crate) fn unaccounted(&self, owner: Seat, seat: Seat) -> Vec<CardIdx> {
        let mut known = counts(
            self.cards
                .iter()
                .filter(|c| c.owner == owner && c.known[seat.index()].identity)
                .map(|c| c.card),
        );
        let deck = &self.decks[owner.index()];
        std::iter::once(deck.leader)
            .chain(deck.cards.iter().copied())
            .filter(|c| match known.get_mut(c) {
                Some(n) if *n > 0 => {
                    *n -= 1;
                    false
                }
                _ => true,
            })
            .collect()
    }
}

/// Which cards of a zone a count of names is about: the cards of a look that is under way (a group
/// the other seat can't tell apart inside) or all the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pool {
    Rest,
    Group,
}

/// How the hidden pools a card is about to leave looked to the other seat before it left.
pub(crate) struct PoolBefore {
    zone: ZoneKind,
    /// The identities the other seat knows by name only in each pool the card belongs to, with how
    /// many. For a hand that is every card it knows; for a deck or the Life cards, the cards it
    /// knows by name and not by place (CR 3-1-8).
    named: Vec<(Pool, CardCounts)>,
    /// The card that leaves is known by name and by place: the other seat watches it go.
    placed: bool,
}

impl Game {
    /// Whether `seat` knows the identity of this card of its owner's `zone` but not its place: in
    /// a hand, a known card; in a deck or the Life cards, a card known by name only.
    fn named_in(&self, uid: Uid, zone: ZoneKind, seat: usize) -> bool {
        let k = self.card(uid).known[seat];
        k.identity && (zone == ZoneKind::Hand || !k.position)
    }

    fn pool_members(&self, owner: Seat, zone: ZoneKind, pool: Pool) -> Vec<Uid> {
        self.zone_uids(owner, zone)
            .iter()
            .copied()
            .filter(|&u| (pool == Pool::Group) == self.card(u).looked)
            .collect()
    }

    /// The pools a card counts in: the group of a look it is part of and the others (a card of the
    /// group may be one of the others' names too, so what leaves the group costs those as well).
    fn pools_of(&self, uid: Uid) -> Vec<Pool> {
        if self.card(uid).looked { vec![Pool::Group, Pool::Rest] } else { vec![Pool::Rest] }
    }

    fn named_counts(&self, owner: Seat, zone: ZoneKind, pool: Pool) -> CardCounts {
        let seat = owner.other().index();
        counts(
            self.pool_members(owner, zone, pool)
                .into_iter()
                .filter(|&u| self.named_in(u, zone, seat))
                .map(|u| self.card(u).card),
        )
    }

    /// Makes the other seat know `keep` copies of each identity by name among `owner`'s cards of
    /// the pool, not counting the cards `apart` (just shown): the ones it knew before stay known, the
    /// rest become unknown.
    fn keep_named(&mut self, owner: Seat, zone: ZoneKind, pool: Pool, mut keep: CardCounts, apart: &[Uid]) {
        let seat = owner.other().index();
        // The marks of like cards are interchangeable, so which of them carries a name is chosen
        // here once, and the card whose effect is resolving comes first: the words of its effect
        // name it whichever other like card left.
        let source = self.effects.active.as_ref().map(|a| a.source);
        let mut members = self.pool_members(owner, zone, pool);
        members.sort_by_key(|&u| Some(u) != source);
        for u in members {
            if apart.contains(&u) || !self.named_in(u, zone, seat) {
                continue;
            }
            let slot = self.slot(u);
            match keep.get_mut(&self.cards[slot].card) {
                Some(n) if *n > 0 => *n -= 1,
                _ => self.cards[slot].known[seat] = Knowledge::NONE,
            }
        }
    }

    /// The one rule for cards the other seat sees in a hand, a deck or the Life cards. Cards of
    /// `uids` (of one area) are shown to both seats at one moment (an Event used, a card put forward
    /// to be played while room is made, a card an effect reveals, the top card revealed): of each
    /// identity the other seat knows as many copies of the pool as it knew before or as are shown
    /// now, whichever is more. A shown copy nobody had seen takes the place of a known one, it
    /// doesn't add to it; two shown at once are two. A shown card of a deck is known by place from
    /// then on. A `Revealed` event is told for every card shown, marked already or not: what is
    /// told may depend only on what everybody sees, and the other seat can't tell which of two like
    /// cards was marked.
    pub(crate) fn show_cards(&mut self, uids: &[Uid], ev: &mut Vec<Event>) {
        let shown: Vec<Uid> = uids
            .iter()
            .copied()
            .filter(|&u| matches!(self.zone_of_opt(u), Some(ZoneKind::Hand | ZoneKind::Deck | ZoneKind::Life)))
            .collect();
        let Some(&first) = shown.first() else { return };
        let owner = self.card(first).owner;
        let zone = self.zone_of_opt(first).expect("an area");
        let now = counts(shown.iter().map(|&u| self.card(u).card));
        let mut kept = Vec::new();
        for pool in self.pools_of(first) {
            let mut keep = self.named_counts(owner, zone, pool);
            for (c, n) in &now {
                let k = keep.entry(*c).or_default();
                *k = (*k).max(*n);
            }
            for &u in &shown {
                if let Some(k) = keep.get_mut(&self.card(u).card) {
                    *k = k.saturating_sub(1);
                }
            }
            kept.push((pool, keep));
        }
        for &u in &shown {
            ev.push(Event::Revealed { uid: u });
            self.card_mut(u).known = [Knowledge::FULL; 2];
        }
        for (pool, keep) in kept {
            self.keep_named(owner, zone, pool, keep, &shown);
        }
    }

    /// The cards a seat sees in a hand. See [`Game::show_cards`].
    pub(crate) fn show_hand_cards(&mut self, uids: &[Uid], ev: &mut Vec<Event>) {
        self.show_cards(uids, ev);
    }

    /// What the other seat knows of the pools `uid` is about to leave, if it is in a hand, a deck or
    /// the Life cards.
    pub(crate) fn pool_before_leave(&self, uid: Uid) -> Option<PoolBefore> {
        let zone = self.zone_of_opt(uid)?;
        if !matches!(zone, ZoneKind::Hand | ZoneKind::Deck | ZoneKind::Life) {
            return None;
        }
        let owner = self.card(uid).owner;
        let k = self.card(uid).known[owner.other().index()];
        Some(PoolBefore {
            zone,
            named: self.pools_of(uid).into_iter().map(|p| (p, self.named_counts(owner, zone, p))).collect(),
            placed: zone != ZoneKind::Hand && k.identity && k.position,
        })
    }

    /// The one rule for what the other seat keeps of a pool after a card left it for `to`. It can't
    /// tell which card went, so what stays known may not depend on that:
    /// - a card that left unseen (to a hidden area, or drawn) costs one known copy of each identity,
    ///   and the card that went is unknown to it;
    /// - a card that left for an open area, shown before or not, costs one known copy of its own
    ///   identity (its identity is what the other seat sees);
    /// - a card known by name and place stays known wherever it goes, and the others stay as they
    ///   were (what [`Game::show_cards`] did to the names when it was shown is all it costs).
    pub(crate) fn pool_after_leave(&mut self, uid: Uid, before: PoolBefore, to: ZoneKind) {
        self.leave_pool(uid, before, to, to.is_open());
    }

    /// [`Game::pool_after_leave`] for a card both seats know and go on knowing as it moves to a
    /// hidden area: it is told like a move into an open one, so the pool loses one known copy of
    /// its own identity and the card keeps what both know of it (ST22-001: the card revealed from
    /// the hand and put on top of the deck).
    pub(crate) fn pool_after_leave_shown(&mut self, uid: Uid, before: PoolBefore, to: ZoneKind) {
        self.leave_pool(uid, before, to, true);
    }

    fn leave_pool(&mut self, uid: Uid, before: PoolBefore, to: ZoneKind, open: bool) {
        let PoolBefore { zone, named, placed } = before;
        if to == zone || placed {
            return;
        }
        let owner = self.card(uid).owner;
        let leaver = self.card(uid).card;
        if !open {
            let slot = self.slot(uid);
            self.cards[slot].known[owner.other().index()] = Knowledge::NONE;
        }
        for (pool, counts) in named {
            let keep: CardCounts = counts
                .into_iter()
                .map(|(c, n)| (c, if !open || c == leaver { n.saturating_sub(1) } else { n }))
                .collect();
            self.keep_named(owner, zone, pool, keep, &[]);
        }
    }

    /// A look at the top `group` cards of `owner`'s deck begins and only `owner` sees them: which
    /// of them is taken, and in which order the rest goes back, nobody else sees. So the other seat
    /// knows the ones it knew by place by name only, inside the group. A group of one card keeps its
    /// place.
    pub(crate) fn begin_look(&mut self, owner: Seat, group: &[Uid]) {
        if group.len() < 2 {
            return;
        }
        let seat = owner.other().index();
        for &u in group {
            let c = self.card_mut(u);
            c.looked = true;
            c.known[seat].position = false;
        }
    }

    /// The look is over: what the other seat knows by name of its cards is then known of the deck
    /// whole.
    pub(crate) fn end_look(&mut self) {
        for c in &mut self.cards {
            c.looked = false;
        }
    }
}
