//! Cards that follow their printed text where the sim's data says something else.
//!
//! `engine/cards/by-text.jsonl` holds one line per card: the settings of its abilities to change,
//! the words each change stands for, and a hash of the card's data as the sim wrote it. The sim's
//! own files are never changed. [`Lines::apply`] changes a card's raw actions as the line says, and
//! only when the card's data still hashes to the line's, so a new version of the sim can't have a
//! correction applied to a card it changed. Everything else (an ability, step, target or button
//! added, removed or moved) is refused, because the recordings name them by number.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use serde::Deserialize;
use serde_json::Value;

use crate::legacy::without_defaults;

/// The corrections the engine is built with.
const FILE: &str = include_str!("../../../cards/by-text.jsonl");

/// The corrections of [`FILE`], parsed once.
pub fn lines() -> &'static Lines {
    static LINES: OnceLock<Lines> = OnceLock::new();
    LINES.get_or_init(|| Lines::parse(FILE).expect("engine/cards/by-text.jsonl is valid"))
}

/// One change to one setting.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Change {
    /// The ability, then `proc.<Field>`, or `steps.<n>.details.<Field>`, `steps.<n>.effect.<Field>`,
    /// `steps.<n>.target.<k>.<Field>` or `steps.<n>.effect.Choices.<k>.<Field>`, as dotted names. Or
    /// `steps.+` with a whole step as `to`, which is put after the last step of the ability (the only
    /// place a step may be added). Or
    /// `card.<Field>` for a setting of the card itself: `cardCategories` (its types) or `strikeType`
    /// and `extraStrikeTypes` (its attributes).
    pub at: String,
    pub to: Value,
    /// The words of the card this stands for.
    pub words: String,
}

/// The correction of one card, for one version of its data.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Line {
    pub id: String,
    /// [`definition_hash`] of the card's data. A card whose data hashes to something else is refused.
    pub data: String,
    /// Empty says the data is right as it is.
    pub set: Vec<Change>,
    pub source: String,
}

#[derive(Debug, Default)]
pub struct Lines(BTreeMap<String, Vec<Line>>);

/// What one card's raw actions became.
#[derive(Debug, PartialEq)]
pub struct Applied {
    /// The actions the engine plays: the sim's, with the line's changes.
    pub actions: Vec<Value>,
    /// The sim's own actions, for a card whose line changes something in them.
    pub sim: Option<Vec<Value>>,
    /// The card's own settings, as the line leaves them, for a line that changes one (`card.<Field>`).
    pub card: Option<Value>,
    /// Why the card is refused, as `byText.<what>`.
    pub refused: BTreeSet<String>,
}

/// The hash of a card's `cardDefinition`, in hex: FNV-1a over its non-default settings as sorted
/// JSON, so that a setting a later sim writes with its default changes nothing.
pub fn definition_hash(definition: &Value) -> String {
    let text = without_defaults(definition).to_string();
    let h = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3));
    format!("{h:016x}")
}

impl Lines {
    /// Reads the file's lines. An empty text corrects nothing.
    pub fn parse(text: &str) -> Result<Lines, String> {
        let mut by_id: BTreeMap<String, Vec<Line>> = BTreeMap::new();
        for (n, line) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
            let line: Line = serde_json::from_str(line).map_err(|e| format!("line {}: {e}", n + 1))?;
            let same = by_id.entry(line.id.clone()).or_default();
            if same.iter().any(|l| l.data == line.data) {
                return Err(format!("line {}: {} has two lines for one version of its data", n + 1, line.id));
            }
            same.push(line);
        }
        Ok(Lines(by_id))
    }

    /// Every line, by card id.
    pub fn all(&self) -> impl Iterator<Item = &Line> {
        self.0.values().flatten()
    }

    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(String::as_str)
    }

    /// Whether the file has a line for this card, whatever its data.
    pub fn has(&self, id: &str) -> bool {
        self.0.contains_key(id)
    }

    /// The card's raw actions with its line applied. `definition` is its whole `cardDefinition`.
    /// A card with no line comes back as it is, `sim` empty.
    pub fn apply(&self, id: &str, definition: &Value) -> Applied {
        let actions = definition.get("actionV3s").and_then(Value::as_array).cloned().unwrap_or_default();
        let Some(lines) = self.0.get(id) else {
            return Applied { actions, sim: None, card: None, refused: BTreeSet::new() };
        };
        let hash = definition_hash(definition);
        let Some(line) = lines.iter().find(|l| l.data == hash) else {
            return Applied { actions, sim: None, card: None, refused: BTreeSet::from(["byText.dataChanged".to_owned()]) };
        };
        if line.set.is_empty() {
            return Applied { actions, sim: None, card: None, refused: BTreeSet::new() };
        }
        let mut changed = actions.clone();
        let mut card = definition.clone();
        let (mut in_actions, mut in_card) = (false, false);
        let mut refused = BTreeSet::new();
        for change in &line.set {
            let done = match change.at.strip_prefix("card.") {
                Some(field) => {
                    in_card = true;
                    set_field(&mut card, field, &change.to)
                }
                None => {
                    in_actions = true;
                    set(&mut changed, &change.at, &change.to)
                }
            };
            if done.is_none() {
                refused.insert("byText.badPath".to_owned());
            }
        }
        Applied { actions: changed, sim: in_actions.then_some(actions), card: in_card.then_some(card), refused }
    }
}

/// Puts `to` in the card's own setting `field`. `None` when the card has none such or it holds that value.
fn set_field(card: &mut Value, field: &str, to: &Value) -> Option<()> {
    if !matches!(field, "cardCategories" | "strikeType" | "extraStrikeTypes") {
        return None;
    }
    let map = card.as_object_mut()?;
    let unchanged = match map.get(field) {
        Some(now) => now == to,
        None => is_empty_value(to),
    };
    if unchanged {
        return None;
    }
    map.insert(field.to_owned(), to.clone());
    Some(())
}

/// Puts `to` at `at`. `None` when the place isn't there or already holds that value.
fn set(actions: &mut [Value], at: &str, to: &Value) -> Option<()> {
    let mut parts = at.split('.');
    let ability = parts.next()?.parse::<usize>().ok()?;
    let rest: Vec<&str> = parts.collect();
    let (field, path) = rest.split_last()?;
    let mut at = actions.get_mut(ability)?;
    for part in path {
        at = match at {
            Value::Array(list) => list.get_mut(part.parse::<usize>().ok()?)?,
            Value::Object(map) => map.get_mut(*part)?,
            _ => return None,
        };
    }
    if *field == "+" {
        // A step added at the end of its ability: no number moves.
        return match at {
            Value::Array(steps) if path.last() == Some(&"steps") => {
                steps.push(to.clone());
                Some(())
            }
            _ => None,
        };
    }
    let map = at.as_object_mut()?;
    let unchanged = match map.get(*field) {
        Some(now) => now == to,
        None => is_empty_value(to),
    };
    if unchanged {
        return None;
    }
    map.insert((*field).to_owned(), to.clone());
    Some(())
}

fn is_empty_value(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Bool(b) => !b,
        Value::Number(n) => n.as_f64() == Some(0.0),
        Value::String(s) => s.is_empty(),
        Value::Array(a) => a.is_empty(),
        Value::Object(o) => o.is_empty(),
    }
}
