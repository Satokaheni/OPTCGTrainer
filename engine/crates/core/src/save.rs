//! A game as its seed and the options chosen, which replays to the same game: the shuffles, the
//! Life cards and the draw order all come from `seed`, so a record can't change them (Zach's rule).

use std::fmt;
use std::sync::Arc;

use optcg_cards::{CardDb, DeckError, Unsupported, parse_deck};
use serde::{Deserialize, Serialize};

use crate::ids::Seat;
use crate::state::Game;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedGame {
    pub engine_version: String,
    /// `CardDb::version()` when the game was played. Other card data may play another game.
    pub cards_version: String,
    pub seed: u64,
    #[serde(with = "seat_as_number")]
    pub first: Seat,
    /// Each seat's deck file text, in `NxCARDID` lines with the leader first.
    pub decks: [String; 2],
    /// The index into each decision's options that was played, in order.
    pub choices: Vec<u32>,
}

#[derive(Debug)]
pub enum ReplayError {
    /// The card data differs from the saved game's.
    VersionMismatch {
        saved: String,
        current: String,
    },
    /// The engine differs from the one that saved the game: other rules may play another game.
    EngineVersion {
        saved: String,
        current: String,
    },
    Deck {
        seat: usize,
        error: DeckError,
    },
    Unsupported(Unsupported),
    /// The record's choice isn't one of the decision's options, or the game refused it. `options`
    /// is 0 when the game was already over.
    BadChoice {
        step: usize,
        choice: u32,
        options: usize,
        refused: Option<String>,
    },
}

impl fmt::Display for ReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReplayError::VersionMismatch { saved, current } => write!(
                f,
                "this game was saved with card data {saved}, and the card data now is {current}"
            ),
            ReplayError::EngineVersion { saved, current } => write!(
                f,
                "this game was saved with engine {saved}, and the engine now is {current}"
            ),
            ReplayError::Deck { seat, error } => write!(f, "seat {seat} deck: {error}"),
            ReplayError::Unsupported(u) => write!(f, "the engine can't play these cards:\n{u}"),
            ReplayError::BadChoice {
                step,
                choice,
                options: 0,
                refused: None,
            } => {
                write!(
                    f,
                    "decision {step}: the game was already over, but the record chose {choice}"
                )
            }
            ReplayError::BadChoice {
                step,
                choice,
                options,
                refused: None,
            } => {
                write!(
                    f,
                    "decision {step}: the record chose option {choice} of {options}"
                )
            }
            ReplayError::BadChoice {
                step,
                choice,
                refused: Some(why),
                ..
            } => {
                write!(f, "decision {step}: the game refused the record's option {choice}: {why}")
            }
        }
    }
}

impl std::error::Error for ReplayError {}

impl SavedGame {
    /// A record with no choices yet. `replay` of it is the game as dealt.
    pub fn new(db: &CardDb, decks: [String; 2], first: Seat, seed: u64) -> SavedGame {
        SavedGame {
            engine_version: env!("CARGO_PKG_VERSION").to_owned(),
            cards_version: db.version(),
            seed,
            first,
            decks,
            choices: Vec::new(),
        }
    }

    /// Plays the record from the deal and returns the game where it stops.
    pub fn replay(&self, db: Arc<CardDb>) -> Result<Game, ReplayError> {
        if self.engine_version != env!("CARGO_PKG_VERSION") {
            return Err(ReplayError::EngineVersion {
                saved: self.engine_version.clone(),
                current: env!("CARGO_PKG_VERSION").to_owned(),
            });
        }
        if self.cards_version != db.version() {
            return Err(ReplayError::VersionMismatch {
                saved: self.cards_version.clone(),
                current: db.version(),
            });
        }
        let deck = |seat: usize| {
            parse_deck(&self.decks[seat], &db).map_err(|error| ReplayError::Deck { seat, error })
        };
        let decks = [deck(0)?, deck(1)?];
        let mut game =
            Game::new(db, decks, self.first, self.seed).map_err(ReplayError::Unsupported)?;
        play(&mut game, &self.choices)?;
        Ok(game)
    }
}

/// Plays `choices`, each an index into the decision's options, and stops at the first one that
/// isn't an option or that the game refuses.
fn play(game: &mut Game, choices: &[u32]) -> Result<(), ReplayError> {
    for (step, &choice) in choices.iter().enumerate() {
        let options = &game.decision().options;
        let Some(&action) = options.get(choice as usize) else {
            return Err(ReplayError::BadChoice {
                step,
                choice,
                options: options.len(),
                refused: None,
            });
        };
        let options = options.len();
        game.apply(&action).map_err(|e| ReplayError::BadChoice {
            step,
            choice,
            options,
            refused: Some(e.to_string()),
        })?;
    }
    Ok(())
}

mod seat_as_number {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use crate::ids::Seat;

    pub fn serialize<S: Serializer>(seat: &Seat, s: S) -> Result<S::Ok, S::Error> {
        (seat.index() as u8).serialize(s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Seat, D::Error> {
        match u8::deserialize(d)? {
            0 => Ok(Seat::P0),
            1 => Ok(Seat::P1),
            n => Err(serde::de::Error::custom(format!(
                "seat must be 0 or 1, not {n}"
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::Action;
    use crate::phase::Step;
    use crate::rules::checks::{EndReason, Outcome};
    use crate::testing::{vanilla_db, vanilla_decks};

    #[test]
    fn a_choice_the_game_refuses_is_a_bad_choice_not_a_panic() {
        let db = vanilla_db();
        let decks = vanilla_decks(&db);
        let mut game = Game::new(db, decks, Seat::P0, 1).expect("vanilla cards play");
        game.step = Step::Over(Outcome {
            winner: None,
            reason: EndReason::Concede,
        });
        game.decision.options = vec![Action::EndTurn];
        assert!(matches!(
            play(&mut game, &[0]),
            Err(ReplayError::BadChoice {
                step: 0,
                choice: 0,
                options: 1,
                refused: Some(_)
            })
        ));
    }
}
