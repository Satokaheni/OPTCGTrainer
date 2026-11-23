mod deck;
mod def;
mod repo;
mod settings;
mod text;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
pub mod v3;

pub use deck::{Deck, DeckError, NO_OFFICIAL_TEXT, NOT_TEXT_CHECKED, Unsupported, check_deck, load_deck, parse_deck};
pub use repo::repo_path;
pub use def::{CardDb, CardDef, CardIdx, CardKind, Color, LoadError};
pub use settings::settings_of;
pub use text::CardText;
pub use v3::convert;
