use std::sync::Arc;

use optcg_cards::{CardDb, Deck, Unsupported, check_deck};

use crate::ids::{Seat, Uid, ZoneKind};
use crate::phase::Step;
use crate::rng::Rng;
use crate::state::{DonCounts, Game, Placed, TableSetup};

pub(crate) const OPENING_HAND: usize = 5;
const DON_DECK: u8 = 10;

/// Shuffles both decks (CR 5-2-1-2), places the leaders (CR 5-2-1-3) and deals the opening hands
/// (CR 5-2-1-6), then waits for `first`'s mulligan choice. Neither leader in E1 has a "start of the
/// game" effect (CR 5-2-1-5-1).
///
/// It doesn't check the decks: a refused card plays only its typed settings. Only tests, with the
/// `testing` feature, mean that; everything else uses [`Game::new`].
#[cfg(any(test, feature = "testing"))]
pub fn new_game_unchecked(db: Arc<CardDb>, decks: [Deck; 2], first: Seat, seed: u64) -> Game {
    deal(db, decks, first, seed)
}

fn deal(db: Arc<CardDb>, decks: [Deck; 2], first: Seat, seed: u64) -> Game {
    let mut cards = Vec::with_capacity(2 * 51);
    for seat in Seat::BOTH {
        let sign = if seat == Seat::P0 { 1 } else { -1 };
        let deck = &decks[seat.index()];
        cards.push(Placed {
            uid: sign,
            card: deck.leader,
            owner: seat,
            zone: ZoneKind::Leader,
        });
        for (i, &card) in deck.cards.iter().enumerate() {
            let uid = sign * 10 * (i as Uid + 1);
            cards.push(Placed {
                uid,
                card,
                owner: seat,
                zone: ZoneKind::Deck,
            });
        }
    }
    let setup = TableSetup {
        db,
        decks,
        don: [DonCounts {
            deck: DON_DECK,
            active: 0,
            rested: 0,
        }; 2],
        rng: Rng::new(seed),
        turn: 0,
        turn_player: first,
        step: Step::Mulligan { seat: first },
    };
    let mut g = Game::from_table(setup, cards);
    for seat in Seat::BOTH {
        g.shuffle_zone(seat, ZoneKind::Deck);
    }
    for seat in Seat::BOTH {
        for _ in 0..OPENING_HAND {
            g.draw(seat).expect("a 50-card deck deals an opening hand");
        }
    }
    // Life comes off the top of the deck only after both players have had their chance to
    // redraw (CR 5-2-1-6, 5-2-1-7), so it is placed when the mulligans finish.
    g
}

impl Game {
    /// A game for two decks the engine can play: refuses any card with a setting it doesn't run.
    pub fn new(
        db: Arc<CardDb>,
        decks: [Deck; 2],
        first: Seat,
        seed: u64,
    ) -> Result<Game, Unsupported> {
        for deck in &decks {
            check_deck(deck, &db)?;
        }
        Ok(deal(db, decks, first, seed))
    }
}
