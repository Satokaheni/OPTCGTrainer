pub mod by_text;
mod deck;
mod def;
pub mod legacy;
mod legal;
pub mod names;
mod repo;
mod rules;
mod sets;
mod settings;
mod text;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
pub mod v3;

pub use deck::{Deck, DeckError, NOT_TESTED, Unsupported, check_deck, check_pieces, load_deck, parse_deck};
pub use repo::repo_path;
pub use legal::{DeckFormat, DeckList, banned, fits_leader, idle_under, problems};
pub use def::{CardDb, CardDef, CardIdx, CardKind, Color, LoadError, SimCard, SimNames};
pub use rules::{Format, Rules};
pub use sets::{Added, CardSet, CardSets, OLD_SET, newest_version, tested_ids};
pub use settings::settings_of;
pub use text::CardText;
pub use v3::convert;
