use std::collections::BTreeMap;

use optcg_cards::CardIdx;

use crate::ids::Seat;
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
