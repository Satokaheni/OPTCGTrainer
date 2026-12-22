use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::Path;

use crate::def::{CardDb, CardIdx, CardKind};

const DECK_SIZE: usize = 50;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Deck {
    pub name: String,
    pub leader: CardIdx,
    /// The 50 non-leader cards in decklist order.
    pub cards: Vec<CardIdx>,
}

#[derive(Debug)]
pub enum DeckError {
    Io(String),
    BadLine { line: usize, text: String },
    UnknownCard(String),
    NotALeader(String),
    WrongSize(usize),
}

impl fmt::Display for DeckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeckError::Io(e) => write!(f, "cannot read the deck: {e}"),
            DeckError::BadLine { line, text } => write!(f, "deck line {line} is not NxCARDID: {text:?}"),
            DeckError::UnknownCard(id) => write!(f, "deck names unknown card {id}"),
            DeckError::NotALeader(id) => write!(f, "the first deck line must be one Leader, not {id}"),
            DeckError::WrongSize(n) => write!(f, "deck has {n} cards besides the leader, expected {DECK_SIZE}"),
        }
    }
}

impl std::error::Error for DeckError {}

/// Reads a deck file of `NxCARDID` lines, leader first. The deck is named after the file.
pub fn load_deck(path: &Path, db: &CardDb) -> Result<Deck, DeckError> {
    let text = fs::read_to_string(path).map_err(|e| DeckError::Io(format!("{}: {e}", path.display())))?;
    let name = path.file_stem().map_or_else(String::new, |s| s.to_string_lossy().into_owned());
    Ok(Deck { name, ..parse_deck(&text, db)? })
}

/// Reads `NxCARDID` lines, leader first, into an unnamed deck. A line starting with `/` is a
/// comment, as in the sim.
pub fn parse_deck(text: &str, db: &CardDb) -> Result<Deck, DeckError> {
    let mut entries = Vec::new();
    for (n, line) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('/')) {
        let bad = || DeckError::BadLine { line: n + 1, text: line.to_owned() };
        let (count, id) = line.trim().split_once('x').ok_or_else(bad)?;
        let count: usize = count.parse().map_err(|_| bad())?;
        let idx = db.idx(id).ok_or_else(|| DeckError::UnknownCard(id.to_owned()))?;
        entries.push((count, idx));
    }

    let &(leader_count, leader) = entries.first().ok_or(DeckError::WrongSize(0))?;
    if leader_count != 1 || db.def(leader).kind != CardKind::Leader {
        return Err(DeckError::NotALeader(db.def(leader).id.clone()));
    }
    let cards: Vec<CardIdx> = entries[1..]
        .iter()
        .flat_map(|&(count, idx)| std::iter::repeat_n(idx, count))
        .collect();
    if cards.len() != DECK_SIZE {
        return Err(DeckError::WrongSize(cards.len()));
    }
    Ok(Deck { name: String::new(), leader, cards })
}

/// The cards of a refused deck, each with the settings the engine cannot run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unsupported {
    pub cards: BTreeMap<String, BTreeSet<String>>,
}

impl fmt::Display for Unsupported {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (card, settings) in &self.cards {
            let list: Vec<&str> = settings.iter().map(String::as_str).collect();
            writeln!(f, "{card}: {}", list.join(", "))?;
        }
        Ok(())
    }
}

impl std::error::Error for Unsupported {}

/// Why a card whose settings all run is still refused: its set's tested list doesn't have it, so no
/// recorded sim game that uses it has been replayed in the engine.
pub const NOT_TESTED: &str = "not tested against the sim yet";

/// Refuses every card with a setting the engine doesn't run, and every card with effect data that
/// isn't on its set's tested list. A card with no effect data has no rule of its own to test.
pub fn check_deck(deck: &Deck, db: &CardDb) -> Result<(), Unsupported> {
    refusals(deck, db, true)
}

/// `check_deck` without the tested list: only the settings the engine doesn't run. The replay test
/// uses it, because a card earns its place on the list by being replayed.
pub fn check_pieces(deck: &Deck, db: &CardDb) -> Result<(), Unsupported> {
    refusals(deck, db, false)
}

fn refusals(deck: &Deck, db: &CardDb, tested_only: bool) -> Result<(), Unsupported> {
    let cards: BTreeMap<_, _> = std::iter::once(deck.leader)
        .chain(deck.cards.iter().copied())
        .map(|idx| db.def(idx))
        .filter_map(|def| {
            let mut missing = def.unsupported.clone();
            if tested_only && !def.actions.is_empty() && !def.tested {
                missing.insert(NOT_TESTED.to_owned());
            }
            (!missing.is_empty()).then(|| (def.id.clone(), missing))
        })
        .collect();
    if cards.is_empty() { Ok(()) } else { Err(Unsupported { cards }) }
}
