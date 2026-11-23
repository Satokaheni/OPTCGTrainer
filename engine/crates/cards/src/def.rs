use std::collections::{BTreeSet, HashMap};
use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::Value;

use crate::text::{CardText, TextLine};
use crate::v3::{self, convert};

/// Index into [`CardDb`]: the identity of a card kind inside the engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CardIdx(pub u16);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CardKind {
    Leader,
    Character,
    Event,
    Stage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Color {
    Red,
    Green,
    Blue,
    Purple,
    Black,
    Yellow,
}

#[derive(Clone, Debug)]
pub struct CardDef {
    pub id: String,
    pub name: String,
    pub kind: CardKind,
    pub cost: i8,
    pub power: i32,
    pub counter: i32,
    pub life: u8,
    pub colors: Vec<Color>,
    pub categories: Vec<u16>,
    /// `strikeType` first, then each of `extraStrikeTypes` not already listed.
    pub attributes: Vec<u8>,
    pub extra_names: Vec<String>,
    pub actions: Vec<v3::Action>,
    /// The card has old-format `cardActions` and no V3 actions.
    pub legacy_only: bool,
    /// Settings this card uses that no typed field consumes. Non-empty means the card is refused.
    pub unsupported: BTreeSet<String>,
    pub text: Option<CardText>,
    /// Its effect data has been checked against its official text (`verified.txt`). A synthetic
    /// test card has no official text: its data is its definition, so it counts as checked.
    pub text_checked: bool,
}

#[derive(Debug)]
pub enum LoadError {
    Io { path: String, source: io::Error },
    Parse { source: String, line: usize, message: String },
    DuplicateId(String),
    TooManyCards(usize),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Io { path, source } => write!(f, "cannot read {path}: {source}"),
            LoadError::Parse { source, line, message } => write!(f, "{source} line {line}: {message}"),
            LoadError::DuplicateId(id) => write!(f, "card id {id:?} appears twice in the dump"),
            LoadError::TooManyCards(n) => write!(f, "{n} cards do not fit a CardIdx"),
        }
    }
}

impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            LoadError::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Every card, parsed once. Nothing downstream touches raw JSON.
pub struct CardDb {
    defs: Vec<CardDef>,
    by_id: HashMap<String, CardIdx>,
    version: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DumpEntry {
    #[serde(rename = "cardDefinition")]
    def: RawDef,
    #[serde(rename = "cardImage", default)]
    _image: IgnoredAny,
    #[serde(rename = "references", default)]
    _references: IgnoredAny,
}

// Unknown keys are refused so a new card-level mechanic cannot slip in unnoticed.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawDef {
    #[serde(rename = "cardID", default)]
    _card_id: IgnoredAny,
    #[serde(rename = "blockNumberOverride", default)]
    _block_number_override: IgnoredAny,
    #[serde(rename = "cardType")]
    card_type: u8,
    #[serde(rename = "characterName", default)]
    name: String,
    #[serde(rename = "strikeType", default)]
    strike_type: u8,
    #[serde(rename = "cardLife", default)]
    life: u8,
    #[serde(rename = "cardPower", default)]
    power: i32,
    #[serde(rename = "cardCounter", default)]
    counter: i32,
    #[serde(rename = "cardCategories", default)]
    categories: Vec<u16>,
    #[serde(rename = "cardCost", default)]
    cost: i8,
    #[serde(rename = "cardColors", default)]
    colors: Vec<u8>,
    #[serde(rename = "extraNames", default)]
    extra_names: Vec<String>,
    #[serde(rename = "extraStrikeTypes", default)]
    extra_strike_types: Vec<u8>,
    #[serde(rename = "cardActions", default)]
    legacy_actions: Vec<IgnoredAny>,
    #[serde(rename = "actionV3s", default)]
    actions: Vec<Value>,
}

fn kind_of(n: u8) -> Option<CardKind> {
    Some(match n {
        0 => CardKind::Leader,
        1 => CardKind::Character,
        2 => CardKind::Event,
        3 => CardKind::Stage,
        _ => return None,
    })
}

fn color_of(n: u8) -> Option<Color> {
    Some(match n {
        0 => Color::Red,
        1 => Color::Green,
        2 => Color::Blue,
        3 => Color::Purple,
        4 => Color::Black,
        5 => Color::Yellow,
        _ => return None,
    })
}

fn utf8<'a>(path: &Path, bytes: &'a [u8]) -> Result<&'a str, LoadError> {
    std::str::from_utf8(bytes)
        .map_err(|e| LoadError::Parse { source: path.display().to_string(), line: 0, message: e.to_string() })
}

const FNV_BASIS: u64 = 0xcbf2_9ce4_8422_2325;

fn fnv1a(hash: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(hash, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3))
}

fn parse_card(dump_name: &str, n: usize, line: &str) -> Result<CardDef, LoadError> {
    let fail = |message: String| LoadError::Parse { source: dump_name.to_owned(), line: n + 1, message };
    let (id, json) = line.split_once('\t').ok_or_else(|| fail("no tab after the card id".into()))?;
    let raw: DumpEntry = serde_json::from_str(json).map_err(|e| fail(e.to_string()))?;
    let raw = raw.def;
    let kind = kind_of(raw.card_type).ok_or_else(|| fail(format!("cardType {}", raw.card_type)))?;
    let colors = raw
        .colors
        .iter()
        .map(|&c| color_of(c).ok_or_else(|| fail(format!("cardColors {c}"))))
        .collect::<Result<Vec<_>, _>>()?;

    let mut attributes = vec![raw.strike_type];
    for t in raw.extra_strike_types {
        if !attributes.contains(&t) {
            attributes.push(t);
        }
    }

    let mut unsupported = BTreeSet::new();
    let mut actions = Vec::with_capacity(raw.actions.len());
    for raw_action in &raw.actions {
        let (action, missing) = convert(raw_action);
        actions.push(action);
        unsupported.extend(missing);
    }
    if !raw.legacy_actions.is_empty() {
        unsupported.insert("legacy.cardActions".to_owned());
    }
    Ok(CardDef {
        id: id.to_owned(),
        name: raw.name,
        kind,
        cost: raw.cost,
        power: raw.power,
        counter: raw.counter,
        life: raw.life,
        colors,
        categories: raw.categories,
        attributes,
        extra_names: raw.extra_names,
        legacy_only: !raw.legacy_actions.is_empty() && actions.is_empty(),
        actions,
        unsupported,
        text: None,
        text_checked: false,
    })
}

/// Parses every line on all cores. Results keep line order.
fn parse_cards(dump_name: &str, dump: &str) -> Vec<Result<CardDef, LoadError>> {
    let lines: Vec<(usize, &str)> = dump.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()).collect();
    let workers = std::thread::available_parallelism().map_or(1, usize::from);
    let chunk = lines.len().div_ceil(workers).max(1);
    std::thread::scope(|scope| {
        let handles: Vec<_> = lines
            .chunks(chunk)
            .map(|part| scope.spawn(move || part.iter().map(|&(n, l)| parse_card(dump_name, n, l)).collect::<Vec<_>>()))
            .collect();
        handles.into_iter().flat_map(|h| h.join().expect("card parser panicked")).collect()
    })
}

const VERIFIED: &str = include_str!("../verified.txt");

fn listed_as_checked(id: &str) -> bool {
    VERIFIED.lines().map(str::trim).any(|l| l == id)
}

impl CardDb {
    /// Reads `cards_dump.jsonl` (`ID<TAB>json` lines) and `card_text.jsonl`.
    pub fn load(dump: &Path, text: &Path) -> Result<CardDb, LoadError> {
        let read = |p: &Path| {
            fs::read(p).map_err(|source| LoadError::Io { path: p.display().to_string(), source })
        };
        let (dump_bytes, text_bytes) = (read(dump)?, read(text)?);
        let (db, hash) = std::thread::scope(|scope| {
            let hash = scope.spawn(|| fnv1a(fnv1a(FNV_BASIS, &dump_bytes), &text_bytes));
            let db = CardDb::from_sources(
                &dump.display().to_string(),
                utf8(dump, &dump_bytes)?,
                &text.display().to_string(),
                utf8(text, &text_bytes)?,
                false,
            );
            Ok::<_, LoadError>((db?, hash.join().expect("hasher panicked")))
        })?;
        Ok(CardDb { version: format!("{hash:016x}"), ..db })
    }

    /// `synthetic`: inline test cards, which have no official text to be checked against.
    pub(crate) fn from_sources(
        dump_name: &str,
        dump: &str,
        text_name: &str,
        text: &str,
        synthetic: bool,
    ) -> Result<CardDb, LoadError> {
        let mut texts: HashMap<String, CardText> = HashMap::new();
        for (n, line) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
            let t: TextLine = serde_json::from_str(line).map_err(|e| LoadError::Parse {
                source: text_name.to_owned(),
                line: n + 1,
                message: e.to_string(),
            })?;
            texts.insert(t.id, t.text);
        }

        let mut defs = Vec::new();
        let mut by_id = HashMap::new();
        for def in parse_cards(dump_name, dump) {
            let mut def = def?;
            let idx = CardIdx(u16::try_from(defs.len()).map_err(|_| LoadError::TooManyCards(defs.len() + 1))?);
            if by_id.insert(def.id.clone(), idx).is_some() {
                return Err(LoadError::DuplicateId(def.id));
            }
            def.text = texts.remove(&def.id);
            def.text_checked = synthetic || listed_as_checked(&def.id);
            defs.push(def);
        }
        Ok(CardDb { defs, by_id, version: String::new() })
    }

    pub fn idx(&self, id: &str) -> Option<CardIdx> {
        self.by_id.get(id).copied()
    }

    pub fn def(&self, i: CardIdx) -> &CardDef {
        &self.defs[usize::from(i.0)]
    }

    pub fn len(&self) -> usize {
        self.defs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.defs.is_empty()
    }

    /// FNV-1a hash of the dump and text bytes, in hex.
    pub fn version(&self) -> String {
        self.version.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_card_level_key_is_a_load_error() {
        let err = |dump: &str| CardDb::from_sources("<d>", dump, "<t>", "", true).err().map(|e| e.to_string());
        let known = "T-001\t{\"cardDefinition\":{\"cardType\":1,\"cardID\":\"T-001\",\"blockNumberOverride\":0},\"cardImage\":null,\"references\":{}}\n";
        assert_eq!(err(known), None);
        let in_def = "T-001\t{\"cardDefinition\":{\"cardType\":1,\"newMechanic\":3}}\n";
        assert!(err(in_def).unwrap().contains("newMechanic"));
        let on_entry = "T-001\t{\"cardDefinition\":{\"cardType\":1},\"surprise\":1}\n";
        assert!(err(on_entry).unwrap().contains("surprise"));
    }
}
