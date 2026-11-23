//! The deck list: each `*.txt` in the decks folder, offered, or refused with a plain reason.

use std::collections::BTreeSet;
use std::fmt;
use std::path::Path;

use optcg_cards::{CardDb, DeckError, Unsupported, check_deck, parse_deck};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeckFile {
    pub name: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeckChoice {
    pub file: DeckFile,
    /// Why the engine won't play this deck. `None` means it can.
    pub refusal: Option<String>,
}

/// Why a deck can't start a game.
pub(crate) enum Refusal {
    /// The text isn't a deck.
    Unreadable(DeckError),
    /// Some of its cards aren't playable yet. `distinct` counts its different card ids, leader
    /// included.
    Cards {
        refused: Unsupported,
        distinct: usize,
    },
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::Unreadable(error) => write!(f, "{error}"),
            Refusal::Cards { refused, distinct } => write!(
                f,
                "{} of {distinct} different cards can't be played yet",
                refused.cards.len()
            ),
        }
    }
}

/// Reads the deck text and runs the engine's own playability check on it.
pub(crate) fn vet(text: &str, db: &CardDb) -> Result<(), Refusal> {
    let deck = parse_deck(text, db).map_err(Refusal::Unreadable)?;
    check_deck(&deck, db).map_err(|refused| {
        let distinct = std::iter::once(deck.leader)
            .chain(deck.cards.iter().copied())
            .collect::<BTreeSet<_>>()
            .len();
        Refusal::Cards { refused, distinct }
    })
}

/// Every `*.txt` in `decks_dir`, sorted by name. A missing folder has no decks.
pub fn deck_choices(decks_dir: &Path, db: &CardDb) -> Vec<DeckChoice> {
    let Ok(entries) = std::fs::read_dir(decks_dir) else {
        return Vec::new();
    };
    let mut choices: Vec<DeckChoice> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "txt"))
        .map(|path| {
            let name = path
                .file_stem()
                .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
            match std::fs::read_to_string(&path) {
                Ok(text) => {
                    let refusal = vet(&text, db).err().map(|r| r.to_string());
                    DeckChoice {
                        file: DeckFile { name, text },
                        refusal,
                    }
                }
                Err(e) => DeckChoice {
                    file: DeckFile {
                        name,
                        text: String::new(),
                    },
                    refusal: Some(DeckError::Io(format!("{}: {e}", path.display())).to_string()),
                },
            }
        })
        .collect();
    choices.sort_by(|a, b| a.file.name.cmp(&b.file.name));
    choices
}
