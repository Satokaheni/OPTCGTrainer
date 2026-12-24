use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::Value;

use crate::by_text;
use crate::legacy;
use crate::rules::Rules;
use crate::sets::{OLD_SET, tested_ids};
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
    /// The card's name in print, which the engine compares and shows ([`crate::names`]).
    pub name: String,
    /// The name the sim's data spells for it: one printed name may have several.
    pub data_name: String,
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
    /// The sim's `blockNumberOverride`: the card's block when it isn't its set's, else 0.
    pub block_override: u16,
    pub actions: Vec<v3::Action>,
    /// A card that follows its printed text where the sim's data says something else
    /// ([`crate::by_text`]): the sim's own actions, converted. `None` for every other card.
    pub sim_actions: Option<Vec<v3::Action>>,
    /// A card whose types or attributes follow its printed text: the sim's own. `None` for every other.
    pub sim_card: Option<SimCard>,
    /// The names its targets ask for, spelled as the sim's data has them, before the printed names replaced
    /// them ([`crate::names`]). Only targets that name a card are listed.
    pub sim_names: Vec<SimNames>,
    /// The card has old-format `cardActions` and no V3 actions.
    pub legacy_only: bool,
    /// The card has old-format `cardActions`, translated by [`crate::legacy`] when it is pinned.
    pub legacy: bool,
    /// Settings this card uses that no typed field consumes. Non-empty means the card is refused.
    pub unsupported: BTreeSet<String>,
    pub text: Option<CardText>,
    /// Its id is on its set's tested list: recorded sim games that use it replay in the engine. A
    /// synthetic test card has no sim to be tested against, so it counts as tested.
    pub tested: bool,
}

/// The types and attributes the sim's data gives a card that follows its printed text instead.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimCard {
    pub categories: Vec<u16>,
    pub attributes: Vec<u8>,
}

/// What one target of an ability asks for by name, in the sim's own spelling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimNames {
    pub action: usize,
    pub step: usize,
    pub target: usize,
    pub only: Vec<String>,
    pub not: Vec<String>,
    pub overrides: Vec<String>,
}

#[derive(Debug)]
pub enum LoadError {
    Io { path: String, source: io::Error },
    Write { path: String, source: io::Error },
    Parse { source: String, line: usize, message: String },
    DuplicateId(String),
    TooManyCards(usize),
    /// No card set has this name.
    NoSuchSet(String),
    /// No card set has a tested list, so none is the current one.
    NoCurrentSet,
    /// Not a sim version such as `1.46a`.
    BadSetName(String),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Io { path, source } => write!(f, "cannot read {path}: {source}"),
            LoadError::Write { path, source } => write!(f, "cannot write {path}: {source}"),
            LoadError::Parse { source, line, message } => write!(f, "{source} line {line}: {message}"),
            LoadError::DuplicateId(id) => write!(f, "card id {id:?} appears twice in the dump"),
            LoadError::TooManyCards(n) => write!(f, "{n} cards do not fit a CardIdx"),
            LoadError::NoSuchSet(name) => write!(f, "there is no card set {name:?}"),
            LoadError::NoCurrentSet => write!(f, "no card set has a tested list (engine/cards/tested-<set>.txt)"),
            LoadError::BadSetName(name) => write!(f, "{name:?} is not a sim version such as 1.46a"),
        }
    }
}

impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            LoadError::Io { source, .. } | LoadError::Write { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Every card, parsed once. Nothing downstream touches raw JSON.
pub struct CardDb {
    defs: Vec<CardDef>,
    by_id: HashMap<String, CardIdx>,
    version: String,
    set: String,
    rules: Rules,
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
    block_override: u16,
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
    legacy_actions: Vec<Value>,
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

fn read(path: &Path) -> Result<Vec<u8>, LoadError> {
    fs::read(path).map_err(|source| LoadError::Io { path: path.display().to_string(), source })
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

    let attributes_of = |strike_type: u8, extra: &[u8]| {
        let mut attributes = vec![strike_type];
        for &t in extra {
            if !attributes.contains(&t) {
                attributes.push(t);
            }
        }
        attributes
    };
    let mut attributes = attributes_of(raw.strike_type, &raw.extra_strike_types);
    let mut categories = raw.categories.clone();

    let legacy_only = !raw.legacy_actions.is_empty();
    let mut unsupported = BTreeSet::new();
    let mut actions = Vec::with_capacity(raw.actions.len());
    let mut sim_actions = None;
    let by_text = by_text::lines();
    let corrected = if by_text.has(id) {
        let entry: Value = serde_json::from_str(json).map_err(|e| fail(e.to_string()))?;
        Some(by_text.apply(id, &entry["cardDefinition"]))
    } else {
        None
    };
    for raw_action in corrected.as_ref().map_or(&raw.actions, |c| &c.actions) {
        let (action, missing) = convert(raw_action);
        actions.push(action);
        unsupported.extend(missing);
    }
    let mut sim_card = None;
    if let Some(corrected) = corrected {
        unsupported.extend(corrected.refused);
        if let Some(card) = &corrected.card {
            sim_card = Some(SimCard { categories: categories.clone(), attributes: attributes.clone() });
            let list = |key: &str| -> Vec<u64> { card[key].as_array().map(|l| l.iter().filter_map(Value::as_u64).collect()).unwrap_or_default() };
            categories = list("cardCategories").into_iter().filter_map(|n| u16::try_from(n).ok()).collect();
            let extra: Vec<u8> = list("extraStrikeTypes").into_iter().filter_map(|n| u8::try_from(n).ok()).collect();
            attributes = attributes_of(card["strikeType"].as_u64().and_then(|n| u8::try_from(n).ok()).unwrap_or(raw.strike_type), &extra);
        }
        if let Some(sim) = corrected.sim {
            let mut converted = Vec::with_capacity(sim.len());
            for raw_action in &sim {
                let (action, missing) = convert(raw_action);
                converted.push(action);
                unsupported.extend(missing);
            }
            sim_actions = Some(converted);
        }
    }
    if !raw.legacy_actions.is_empty() {
        let translated = legacy::translate(raw.card_type, raw.cost, &raw.legacy_actions);
        let pinned = legacy::pins().holds(id, &translated);
        for raw_action in &translated.actions {
            let (action, missing) = convert(raw_action);
            if pinned {
                actions.push(action);
            }
            unsupported.extend(missing);
        }
        if !raw.actions.is_empty() {
            // A card with both formats would play both.
            unsupported.insert("legacy.bothFormats".to_owned());
        }
        if !pinned || !raw.actions.is_empty() {
            unsupported.insert("legacy.cardActions".to_owned());
            unsupported.extend(translated.unread);
        }
    }
    Ok(CardDef {
        id: id.to_owned(),
        data_name: raw.name.clone(),
        name: raw.name,
        kind,
        cost: raw.cost,
        power: raw.power,
        counter: raw.counter,
        life: raw.life,
        colors,
        categories,
        attributes,
        extra_names: raw.extra_names,
        block_override: raw.block_override,
        sim_actions,
        sim_card,
        sim_names: Vec::new(),
        legacy_only: legacy_only && actions.is_empty(),
        legacy: legacy_only,
        actions,
        unsupported,
        text: None,
        tested: false,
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

/// The tested list of the set `1.44a`, for [`CardDb::load`], which has no folder to look in.
pub(crate) const OLD_TESTED: &str = include_str!("../../../cards/tested-1.44a.txt");

/// Which cards count as tested.
#[derive(Clone, Copy)]
pub(crate) enum Tested<'a> {
    /// Every card: inline test cards.
    #[cfg_attr(not(any(test, feature = "testing")), allow(dead_code))]
    All,
    /// The ids of a tested list's text.
    List(&'a str),
}

impl CardDb {
    /// Reads `cards_dump.jsonl` (`ID<TAB>json` lines) and `card_text.jsonl`: the set `1.44a`, with
    /// no deck rules and the tested list `1.44a` had when this was built.
    pub fn load(dump: &Path, text: &Path) -> Result<CardDb, LoadError> {
        CardDb::load_old(dump, text, OLD_TESTED)
    }

    /// `load` with the text of a tested list, one card id per line.
    pub fn load_old(dump: &Path, text: &Path, tested: &str) -> Result<CardDb, LoadError> {
        CardDb::load_files(OLD_SET, dump, Some(text), Rules::default(), tested)
    }

    /// Reads a set's `cards.jsonl` and `rules.json`, with the text of its tested list (empty when
    /// it has none). A set has no card text, so its version is the hash of `cards.jsonl` alone.
    pub fn load_set(name: &str, cards: &Path, rules: &Path, tested: &str) -> Result<CardDb, LoadError> {
        let json = read(rules)?;
        let rules = Rules::parse(utf8(rules, &json)?).map_err(|message| LoadError::Parse {
            source: rules.display().to_string(),
            line: 0,
            message,
        })?;
        CardDb::load_files(name, cards, None, rules, tested)
    }

    /// The version of a card list: the hash of its bytes, in hex. With card text the hash goes on
    /// over the text's bytes, which an empty text leaves as they were.
    pub fn version_of(dump: &[u8], text: &[u8]) -> String {
        format!("{:016x}", fnv1a(fnv1a(FNV_BASIS, dump), text))
    }

    fn load_files(set: &str, dump: &Path, text: Option<&Path>, rules: Rules, tested: &str) -> Result<CardDb, LoadError> {
        let dump_bytes = read(dump)?;
        let text_bytes = text.map(read).transpose()?.unwrap_or_default();
        let text_name = text.map_or_else(|| "<no text>".to_owned(), |t| t.display().to_string());
        let (db, version) = std::thread::scope(|scope| {
            let version = scope.spawn(|| CardDb::version_of(&dump_bytes, &text_bytes));
            let db = CardDb::from_sources(
                &dump.display().to_string(),
                utf8(dump, &dump_bytes)?,
                &text_name,
                utf8(text.unwrap_or(dump), &text_bytes)?,
                Tested::List(tested),
            );
            Ok::<_, LoadError>((db?, version.join().expect("hasher panicked")))
        })?;
        Ok(CardDb { version, set: set.to_owned(), rules, ..db })
    }

    pub(crate) fn from_sources(
        dump_name: &str,
        dump: &str,
        text_name: &str,
        text: &str,
        tested: Tested<'_>,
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

        let listed: HashSet<&str> = match tested {
            Tested::All => HashSet::new(),
            Tested::List(list) => tested_ids(list).into_iter().collect(),
        };
        let mut defs = Vec::new();
        let mut by_id = HashMap::new();
        for def in parse_cards(dump_name, dump) {
            let mut def = def?;
            let idx = CardIdx(u16::try_from(defs.len()).map_err(|_| LoadError::TooManyCards(defs.len() + 1))?);
            if by_id.insert(def.id.clone(), idx).is_some() {
                return Err(LoadError::DuplicateId(def.id));
            }
            def.text = texts.remove(&def.id);
            def.tested = matches!(tested, Tested::All) || listed.contains(def.id.as_str());
            defs.push(def);
        }
        crate::names::print_names(&mut defs);
        Ok(CardDb { defs, by_id, version: String::new(), set: String::new(), rules: Rules::default() })
    }

    /// The same cards as the sim has them: every card that follows its printed text
    /// ([`CardDef::sim_actions`]) plays the sim's own actions. Card numbers stay the same.
    pub fn as_the_sim(&self) -> CardDb {
        let defs = self
            .defs
            .iter()
            .map(|d| match &d.sim_actions {
                Some(sim) => CardDef { actions: sim.clone(), sim_actions: None, ..d.clone() },
                None => d.clone(),
            })
            .map(|d| match &d.sim_card {
                Some(sim) => CardDef { categories: sim.categories.clone(), attributes: sim.attributes.clone(), sim_card: None, ..d },
                None => d,
            })
            .collect();
        CardDb { defs, by_id: self.by_id.clone(), version: self.version.clone(), set: self.set.clone(), rules: self.rules.clone() }
    }

    /// Marks cards as read from the sim's older format, as a pinned translation does, for tests that
    /// need an older card the pinned file doesn't hold.
    #[cfg(any(test, feature = "testing"))]
    pub(crate) fn mark_legacy(&mut self, ids: &[&str]) {
        for d in self.defs.iter_mut().filter(|d| ids.contains(&d.id.as_str())) {
            d.legacy = true;
        }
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

    /// The name of the card set this was loaded from, empty for inline test cards.
    pub fn set_name(&self) -> &str {
        &self.set
    }

    /// The deck rules of the set, empty for the set `1.44a`.
    pub fn rules(&self) -> &Rules {
        &self.rules
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_card_level_key_is_a_load_error() {
        let err = |dump: &str| CardDb::from_sources("<d>", dump, "<t>", "", Tested::All).err().map(|e| e.to_string());
        let known = "T-001\t{\"cardDefinition\":{\"cardType\":1,\"cardID\":\"T-001\",\"blockNumberOverride\":0},\"cardImage\":null,\"references\":{}}\n";
        assert_eq!(err(known), None);
        let in_def = "T-001\t{\"cardDefinition\":{\"cardType\":1,\"newMechanic\":3}}\n";
        assert!(err(in_def).unwrap().contains("newMechanic"));
        let on_entry = "T-001\t{\"cardDefinition\":{\"cardType\":1},\"surprise\":1}\n";
        assert!(err(on_entry).unwrap().contains("surprise"));
    }
}
