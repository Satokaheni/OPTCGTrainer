//! The sim's older card format, `cardActions`, translated into the newer one, `actionV3s`.
//!
//! An old action has no steps and no targets: one action is one pick loop, and what a setting
//! means depends on the others in the same action. [`translate`] writes the newer JSON that the
//! sim's author wrote by hand for the same words on later cards, and [`crate::v3::convert`] then
//! reads it as it reads any card. A setting this file doesn't read is named in
//! [`Translated::unread`], and the card is refused.
//!
//! The rules win where the old format breaks them: a price is paid before the pick (CR 8-3-1), a
//! [Counter] boost may go to any of the player's own Leader or Characters, and a player is asked
//! which of two effects comes first. A translation also plays only when it equals the one pinned
//! in `engine/cards/legacy-1.46b.json` (see [`Pins`]).

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use serde_json::{Map, Value, json};

/// The translated actions of one card, in the order of the old ones: old action `i` stays ability
/// `i`, which the recordings' `choice` and the once-per-turn mark depend on.
#[derive(Debug, PartialEq)]
pub struct Translated {
    pub actions: Vec<Value>,
    /// Every non-default setting nothing read, as `legacy.<name>`.
    pub unread: BTreeSet<String>,
    /// A hash of the card's own data (type, cost and every setting of every old action as the dump
    /// has it), which the pin holds too: the translation reads a setting and may drop it.
    pub data: String,
}

/// The value without its default settings, so that a setting a later sim writes with its default
/// changes nothing.
pub(crate) fn without_defaults(v: &Value) -> Value {
    match v {
        Value::Object(o) => Value::Object(o.iter().map(|(k, x)| (k.clone(), without_defaults(x))).filter(|(_, x)| !is_default(x)).collect()),
        Value::Array(a) => Value::Array(a.iter().map(without_defaults).collect()),
        other => other.clone(),
    }
}

/// The hash of a card's old data, in hex (FNV-1a over the non-default settings as sorted JSON).
pub fn data_hash(card_type: u8, cost: i8, raw: &[Value]) -> String {
    let raw: Vec<Value> = raw.iter().map(without_defaults).collect();
    let text = json!([card_type, cost, raw]).to_string();
    let h = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3));
    format!("{h:016x}")
}

/// The pinned file of a sim version: each card's translation, reviewed against its words.
pub(crate) const PINNED_1_46B: &str = include_str!("../../../cards/legacy-1.46b.json");

/// The pins of [`PINNED_1_46B`], parsed once.
pub(crate) fn pins() -> &'static Pins {
    static PINS: OnceLock<Pins> = OnceLock::new();
    PINS.get_or_init(|| Pins::parse(PINNED_1_46B).expect("engine/cards/legacy-1.46b.json is valid"))
}

/// The card id of each pinned translation.
#[derive(Debug, Default)]
pub struct Pins(BTreeMap<String, (Vec<Value>, String)>);

impl Pins {
    /// Reads the file's `cards` object. An empty text pins nothing.
    pub fn parse(text: &str) -> Result<Pins, String> {
        if text.trim().is_empty() {
            return Ok(Pins::default());
        }
        let file: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let cards = file.get("cards").and_then(Value::as_object).ok_or("no `cards` object")?;
        let mut pins = BTreeMap::new();
        for (id, entry) in cards {
            let actions = entry.get("actions").and_then(Value::as_array).ok_or_else(|| format!("{id}: no `actions`"))?;
            let data = entry.get("data").and_then(Value::as_str).ok_or_else(|| format!("{id}: no `data` hash"))?;
            pins.insert(id.clone(), (actions.clone(), data.to_owned()));
        }
        Ok(Pins(pins))
    }

    /// Whether this translation is the one pinned for `id`.
    pub fn holds(&self, id: &str, t: &Translated) -> bool {
        t.unread.is_empty() && self.0.get(id).is_some_and(|(actions, data)| *actions == t.actions && *data == t.data)
    }

    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(String::as_str)
    }
}

/// The non-default settings of one old section, with the names that were read.
struct Settings {
    map: Map<String, Value>,
    read: RefCell<BTreeSet<String>>,
    /// Settings read in a combination this file doesn't translate.
    refused: RefCell<BTreeSet<String>>,
}

fn is_default(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Bool(b) => !b,
        Value::Number(n) => n.as_f64() == Some(0.0),
        Value::String(s) => s.is_empty(),
        Value::Array(a) => a.is_empty(),
        Value::Object(o) => o.is_empty(),
    }
}

impl Settings {
    fn new(section: Option<&Value>) -> Settings {
        let map = section
            .and_then(Value::as_object)
            .map(|o| o.iter().filter(|(_, v)| !is_default(v)).map(|(k, v)| (k.clone(), v.clone())).collect())
            .unwrap_or_default();
        Settings { map, read: RefCell::default(), refused: RefCell::default() }
    }

    fn get(&self, k: &str) -> Option<&Value> {
        self.read.borrow_mut().insert(k.to_owned());
        self.map.get(k)
    }

    fn has(&self, k: &str) -> bool {
        self.get(k).is_some()
    }

    /// A setting that is a flag or a count of one. Any other count has no word in the translation.
    fn one(&self, k: &str) -> bool {
        match self.get(k) {
            None => false,
            Some(v) if *v == json!(true) || *v == json!(1) => true,
            Some(_) => {
                self.refuse(k);
                true
            }
        }
    }

    fn int(&self, k: &str) -> Option<i64> {
        self.get(k).and_then(Value::as_i64)
    }

    fn refuse(&self, k: &str) {
        self.refused.borrow_mut().insert(k.to_owned());
    }

    fn unread(&self) -> impl Iterator<Item = String> + '_ {
        let refused = self.refused.borrow().clone();
        self.map
            .keys()
            .filter(|k| !self.read.borrow().contains(*k) || refused.contains(*k))
            .map(|k| format!("legacy.{k}"))
            .collect::<Vec<_>>()
            .into_iter()
    }
}

fn step(details: Value, target: Vec<Value>, effect: Value) -> Value {
    json!({"details": details, "target": target, "effect": effect})
}

/// A price that is a pick: the card must be picked, and the step must be done in full.
fn price() -> Map<String, Value> {
    let mut d = Map::new();
    d.insert("Required".into(), json!(true));
    d.insert("FullTargetsRequired".into(), json!([0]));
    d
}

fn with(mut m: Map<String, Value>, k: &str, v: Value) -> Value {
    m.insert(k.to_owned(), v);
    Value::Object(m)
}

fn no_cancel() -> Value {
    json!({"NoCancel": true})
}

/// Translates the old actions of a card of `card_type` (the dump's `cardType`) and printed `cost`.
pub fn translate(card_type: u8, cost: i8, raw: &[Value]) -> Translated {
    let mut unread = BTreeSet::new();
    let actions = raw.iter().map(|a| action(card_type, cost, a, &mut unread)).collect();
    Translated { actions, unread, data: data_hash(card_type, cost, raw) }
}

fn action(card_type: u8, cost: i8, raw: &Value, unread: &mut BTreeSet<String>) -> Value {
    let t = Settings::new(raw.get("actionTrigger"));
    let e = Settings::new(raw.get("actionEffect"));
    if let Some(o) = raw.as_object() {
        for (k, v) in o {
            if !matches!(k.as_str(), "actionDescEng" | "actionTrigger" | "actionEffect") && !is_default(v) {
                unread.insert(format!("legacy.{k}"));
            }
        }
    }
    let out = build(card_type == 2, cost, &t, &e);
    unread.extend(t.unread());
    unread.extend(e.unread());
    out
}

/// Conditions that the newer format reads at the start of the ability, and the triggers.
const PROC_NUMBERS: [(&str, &str); 5] = [
    ("DonX", "DonX"),
    ("HandX", "HandXOrLess"),
    ("LifeLessThan", "LifeXOrLess"),
    ("TrashCount", "TrashXOrMore"),
    ("RequiresLeaderType", "LeaderCategoryRequired"),
];
const PROC_FLAGS: [&str; 8] = ["Passive", "ActivateMain", "OncePerTurn", "OnAttack", "Counter", "OnPlay", "Trigger", "OnKO"];

fn build(event: bool, cost: i8, t: &Settings, e: &Settings) -> Value {
    let mut proc = Map::new();
    for k in PROC_FLAGS {
        if t.has(k) {
            proc.insert(k.to_owned(), json!(true));
        }
    }
    for (old, new) in PROC_NUMBERS {
        if let Some(v) = t.get(old) {
            proc.insert(new.to_owned(), v.clone());
        }
    }
    t.has("Mandatory");

    let mut steps: Vec<Value> = Vec::new();

    if e.has("Blocker") {
        // [Blocker] is a passive whether or not the old data says so (OP05-086 has only a condition).
        if ["ActivateMain", "OnAttack", "Counter", "OnPlay", "Trigger", "OnKO"].iter().any(|k| proc.contains_key(*k)) {
            e.refuse("Blocker");
        }
        proc.insert("Passive".into(), json!(true));
        steps.push(step(json!({}), vec![], json!({"Blocker": true})));
        return json!({"proc": proc, "steps": steps});
    }

    let trigger = t.has("Trigger");
    let mut first = Map::new();
    if event || trigger {
        first.insert("TrashSelf".into(), json!(true));
    }
    if event && !trigger && cost != 0 {
        first.insert("DonTap".into(), json!(cost));
    }
    if !first.is_empty() {
        steps.push(step(json!({}), vec![], Value::Object(first)));
    }

    if let Some(n) = t.int("DonMinus") {
        let tg = json!({"DonAreaCard": true, "AttachedDon": true, "FriendlyOnly": true});
        steps.push(step(Value::Object(price()), vec![tg], json!({"DonMinus": n})));
    }

    // What the card pays without picking: rest itself, DON!!, or trash itself. Only [Activate: Main]
    // is translated, as the newer cards have it: the DON!! is a condition of the ability, and the
    // step has no `Required` because nothing in it can fail once the ability is offered.
    let mut own = Map::new();
    if t.has("SelfTap") {
        own.insert("RestSelf".into(), json!(true));
        proc.insert("Active".into(), json!(true));
    }
    if let Some(n) = t.int("DonTap") {
        own.insert("DonTap".into(), json!(n));
        proc.insert("AvailableDon".into(), json!(n));
    }
    if t.has("TrashSelf") {
        own.insert("TrashSelf".into(), json!(true));
    }
    if !own.is_empty() && !proc.contains_key("ActivateMain") {
        for k in ["SelfTap", "DonTap", "TrashSelf"] {
            t.refuse(k);
        }
    }
    if let Some(n) = t.int("TrashX") {
        let tg = json!({"TargetCount": n, "HandCard": true, "FriendlyOnly": true});
        let mut eff = own;
        eff.insert("TrashCard".into(), json!(true));
        steps.push(step(Value::Object(price()), vec![tg], Value::Object(eff)));
        own = Map::new();
    }
    if !own.is_empty() {
        steps.push(step(json!({}), vec![], Value::Object(own)));
    }
    if let Some(n) = t.int("SelfTapCharacters") {
        let tg = json!({"TargetCount": n, "DeployedCharacter": true, "FriendlyOnly": true, "ActiveOnly": true, "NotSelf": true});
        steps.push(step(Value::Object(price()), vec![tg], json!({"Rest": true})));
    }

    // the filter of the pick
    let mut filter = Map::new();
    for (old, new) in [
        ("CostOrLess", "CostOrLess"),
        ("OnlyCategories", "OnlyCategories"),
        ("OnlyColors", "OnlyColors"),
        ("OnlyTypes", "OnlyTypes"),
        ("NotNames", "NotNames"),
        ("OnlyRested", "RestedOnly"),
    ] {
        if let Some(v) = e.get(old) {
            filter.insert(new.to_owned(), v.clone());
        }
    }
    let pick = |base: &[(&str, Value)], extra: &[(&str, Value)]| -> Value {
        let mut m: Map<String, Value> = base.iter().map(|(k, v)| ((*k).to_owned(), v.clone())).collect();
        m.extend(filter.clone());
        m.extend(extra.iter().map(|(k, v)| ((*k).to_owned(), v.clone())));
        Value::Object(m)
    };
    let foe = |extra: &[(&str, Value)]| {
        pick(&[("TargetCount", json!(1)), ("DeployedCharacter", json!(true)), ("EnemyOnly", json!(true))], extra)
    };
    let any = || pick(&[("TargetCount", json!(1)), ("DeployedCharacter", json!(true))], &[]);
    // The draw comes after the price in both orders, as the text says; only the sim's order differs.
    e.has("DrawAfterTrash");

    if let Some(n) = e.int("DrawCards") {
        steps.push(step(json!({}), vec![], json!({"DrawCards": n})));
    }
    if let Some(n) = e.int("BuffCombat") {
        let tg = if event {
            vec![json!({"TargetCount": 1, "DeployedCharacter": true, "Leader": true, "FriendlyOnly": true})]
        } else {
            vec![json!({"AutoSelf": true})]
        };
        steps.push(step(no_cancel(), tg, json!({"BuffCombatPower": n})));
    }
    if let Some(n) = e.int("BuffAny") {
        let mut tg = pick(&[("TargetCount", json!(1)), ("DeployedCharacter", json!(true)), ("FriendlyOnly", json!(true))], &[]);
        if filter.get("OnlyTypes") != Some(&json!([1])) {
            tg["Leader"] = json!(true);
        }
        steps.push(step(no_cancel(), vec![tg], json!({"BuffPower": n})));
    }
    if let Some(n) = e.int("BuffOpponentCharacter") {
        steps.push(step(no_cancel(), vec![foe(&[])], json!({"BuffPower": n})));
    }
    if let Some(n) = e.int("BuffOpponent") {
        steps.push(step(no_cancel(), vec![foe(&[("Leader", json!(true))])], json!({"BuffPower": n})));
    }
    if let Some(n) = e.int("ChangeOpponentCost") {
        steps.push(step(no_cancel(), vec![foe(&[])], json!({"ChangeCost": n})));
    }
    if e.one("RestOpponentCharacter") {
        steps.push(step(no_cancel(), vec![foe(&[("ActiveOnly", json!(true))])], json!({"Rest": true})));
    }
    let mut ko = Vec::new();
    if let Some(n) = e.int("KOCostOrLess") {
        ko.push(("CostOrLess", json!(n)));
    }
    if let Some(n) = e.int("KOPowerOrLess") {
        ko.push(("PowerXOrLess", json!(n)));
    }
    if !ko.is_empty() {
        steps.push(step(no_cancel(), vec![foe(&ko)], json!({"KOCard": true})));
    }
    if e.one("ReturnAnyCharacter") {
        steps.push(step(no_cancel(), vec![any()], json!({"SendToHand": true})));
    }
    if e.one("PlaceAnyCharacterOnDeckBottom") {
        steps.push(step(no_cancel(), vec![any()], json!({"SendToDeckBottom": true})));
    }
    if e.one("OpponentCharacterCantAttack") {
        steps.push(step(no_cancel(), vec![foe(&[])], json!({"CantAttack": true})));
    }
    for (old, kind) in [("GainRestedDon", "RestedDon"), ("GainActiveDon", "ActiveDon")] {
        if let Some(n) = e.int(old) {
            // "Add up to 1": the player may add none, as the newer cards ask. The sim adds it at once.
            let at = steps.len();
            let choices = json!([
                {"ButtonText": format!("Choice.0{kind}"), "JumpToStep": at + 2},
                {"ButtonText": format!("Choice.1{kind}"), "JumpToStep": at + 1}
            ]);
            steps.push(step(no_cancel(), vec![], json!({"Choices": choices})));
            steps.push(step(json!({}), vec![], json!({old: n})));
            steps.push(step(json!({}), vec![], json!({})));
        }
    }
    if let Some(n) = e.int("TopDeck") {
        steps.push(step(json!({}), vec![], json!({"StartTopDeck": n})));
        if e.one("HandTopDeck") {
            let tg = pick(&[("TargetCount", json!(1)), ("TopDeckCard", json!(true)), ("FriendlyOnly", json!(true))], &[]);
            steps.push(step(no_cancel(), vec![tg], json!({"SendToHand": true})));
        }
        if e.one("TopDeckTopOrBottom") {
            let k = steps.len();
            steps.push(step(no_cancel(), vec![], json!({"Choices": [
                {"ButtonText": "ButtonChoiceType.TopDeckToBottom", "JumpToStep": k + 1},
                {"ButtonText": "ButtonChoiceType.TopDeckToTop", "JumpToStep": k + 2}
            ]})));
            steps.push(step(json!({"NoCancel": true, "EndAfterStep": true}), vec![], json!({"TopDeckToDeckBottom": true})));
            steps.push(step(no_cancel(), vec![], json!({"TopDeckToDeckTop": true})));
        } else {
            steps.push(step(no_cancel(), vec![], json!({"TopDeckToDeckBottom": true})));
        }
    }
    if e.one("DeployCharacter") {
        let tg = pick(&[("TargetCount", json!(1)), ("HandCard", json!(true)), ("FriendlyOnly", json!(true))], &[("OnlyTypes", json!([1]))]);
        steps.push(step(no_cancel(), vec![tg], json!({"DeployCharacter": true})));
    }
    if e.one("Deploy") {
        steps.push(step(json!({}), vec![], json!({"DeploySelf": true})));
    }
    if let Some(n) = e.int("TrashCards") {
        let tg = json!({"TargetCount": n, "HandCard": true, "FriendlyOnly": true});
        steps.push(step(with(price(), "NoCancel", json!(true)), vec![tg], json!({"TrashCard": true})));
    }
    json!({"proc": proc, "steps": steps})
}
