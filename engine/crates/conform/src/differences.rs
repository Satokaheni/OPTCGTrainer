//! The differences from the sim that Zach's engine keeps on purpose, and what each excuses.
//!
//! `known_differences.json` and the `## Dxxx` headings of `differences.md` list the same ids, and
//! every entry that excuses anything has exactly one matcher here. A matcher is shown one thing
//! the replay found different (a [`Site`]) and says whether its entry excuses that and nothing else.
//! Each matcher is as narrow as its entry's text, and a test shows it refuses a near miss.

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::path::Path;

use optcg_cards::CardDb;
use optcg_core::effects::ORDER_BASE;
use optcg_core::{Action, EndReason, Outcome, Seat, Uid};
use optcg_simfmt::normalize;
use serde::Deserialize;
use serde_json::Value;

use crate::load::RecordedGame;

#[derive(Clone, Debug, Deserialize)]
pub struct Entry {
    pub id: String,
    pub kind: String,
    pub title: String,
    #[serde(default)]
    pub cards: Vec<String>,
    pub source: String,
    pub date: String,
    pub status: String,
}

/// The card whose effect the engine is resolving now.
#[derive(Clone, Debug)]
pub struct EngineEffect {
    pub card: Uid,
    pub card_id: String,
}

/// The step that just put cards at the bottom of a deck, which D003 reads the order of.
#[derive(Clone, Debug)]
pub struct Ordering {
    /// The id of the card whose effect placed them.
    pub source_id: String,
    pub placed: Vec<(Uid, Seat)>,
}

/// What a matcher is asked about.
pub enum Site<'a> {
    /// The recording lists `action` and the engine doesn't offer it.
    RecordedExtra { action: &'a Value },
    /// The engine offers a move whose recorded form is `action`. An entry that says the engine must
    /// never offer a move in some situation fails the replay here.
    Forbidden { action: &'a Value },
    /// The seat filter dropped the arranging picks of a deck-bottom prompt, as the bridge lists
    /// only Finalize there.
    OrderingPicksDropped,
    /// The tables differ.
    Table,
    /// An entry may leave this out of the table comparison, before the rest is compared.
    LeftOut(LeftOut),
    /// The engine asks a question the recordings never contain; an entry that says so answers it.
    EngineOnlyDecision,
    /// The recording asks a question the engine doesn't; an entry that says so skips it.
    RecordedOnly,
    /// The recorded pick can't be applied; the table after it is the same, if it is skipped.
    NoEffectPick,
    /// The game ended with a different winner than the recording says.
    Outcome { recorded_winner: Option<Seat> },
    /// Anything at all at this decision.
    WholeDecision,
}

/// What an entry may leave out of the table comparison, so that another entry may still excuse
/// what is left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeftOut {
    /// D015: the sick mark of cards outside the Leader and Character areas.
    OffFieldSick,
    /// D019: power the engine's cards have until the end of the battle.
    BattleBoosts,
}

impl LeftOut {
    pub const ALL: [LeftOut; 2] = [LeftOut::OffFieldSick, LeftOut::BattleBoosts];

    /// The engine's table without it, as the recording has it.
    pub fn adjust(self, ctx: &MatchCtx) -> Value {
        match self {
            LeftOut::OffFieldSick => with_recorded_off_field_sick(ctx.recorded_table, ctx.engine_table),
            LeftOut::BattleBoosts => without_battle_boosts(ctx.engine_table, ctx.battle_boosts),
        }
    }
}

pub struct MatchCtx<'a> {
    pub db: &'a CardDb,
    pub rec: &'a RecordedGame,
    /// The recorded decision being compared.
    pub index: usize,
    /// Both tables as `normalize` leaves them.
    pub recorded_table: &'a Value,
    pub engine_table: &'a Value,
    /// Every option the engine offers here, before the seat filter.
    pub engine_options: &'a [Action],
    pub engine_effect: Option<&'a EngineEffect>,
    /// The [Trigger] card whose effect the engine is using, in no area, whatever effect asks now.
    pub resolving_trigger: Option<&'a EngineEffect>,
    /// The engine's result, once the game is over.
    pub outcome: Option<Outcome>,
    pub ordering: Option<&'a Ordering>,
    /// The engine's cards with power until the end of the battle, and how much.
    pub battle_boosts: &'a [(Uid, i32)],
    pub site: Site<'a>,
}

pub type Matcher = fn(&MatchCtx) -> bool;

/// One matcher per entry that excuses anything. Entries of kind `reading` excuse nothing and have
/// none.
pub const MATCHERS: &[(&str, Matcher)] = &[
    ("D001", d001),
    ("D002", d002),
    ("D003", d003),
    ("D004", d004),
    ("D006", d006),
    ("D007", d007),
    ("D008", d008),
    ("D010", d010),
    ("D011", d011),
    ("D012", d012),
    ("D013", d013),
    ("D015", d015),
    ("D016", d016),
    ("D018", d018),
    ("D019", d019),
    ("D020", d020),
    ("D021", d021),
    ("D022", d022),
];

#[derive(Debug)]
pub enum DiffError {
    Io(String),
    Json(String),
    DuplicateId(String),
    /// The ids in the JSON and the `## Dxxx` headings of the markdown differ.
    Headings {
        only_json: Vec<String>,
        only_md: Vec<String>,
    },
    /// Entries that excuse something and have no matcher.
    MissingMatcher(Vec<String>),
    /// Matchers whose id isn't in the JSON.
    OrphanMatcher(Vec<String>),
    /// Matchers for readings, which excuse nothing.
    MatcherOnReading(Vec<String>),
}

impl fmt::Display for DiffError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DiffError::Io(e) => write!(f, "can't read the differences: {e}"),
            DiffError::Json(e) => write!(f, "known_differences.json is not valid: {e}"),
            DiffError::DuplicateId(id) => write!(f, "{id} is listed twice in known_differences.json"),
            DiffError::Headings { only_json, only_md } => write!(
                f,
                "known_differences.json and differences.md disagree: only in the JSON {only_json:?}, only in the markdown {only_md:?}"
            ),
            DiffError::MissingMatcher(ids) => write!(f, "no matcher for {ids:?}: they would excuse nothing"),
            DiffError::OrphanMatcher(ids) => write!(f, "matchers for {ids:?} have no entry in known_differences.json"),
            DiffError::MatcherOnReading(ids) => write!(f, "{ids:?} are readings, which excuse nothing, but have a matcher"),
        }
    }
}

impl std::error::Error for DiffError {}

impl fmt::Debug for Differences {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ids: Vec<&str> = self.entries.iter().map(|e| e.id.as_str()).collect();
        write!(f, "Differences({ids:?})")
    }
}

pub struct Differences {
    entries: Vec<Entry>,
    matchers: Vec<(&'static str, Matcher)>,
}

impl Differences {
    /// Loads `known_differences.json` and checks it against `differences.md` beside it.
    pub fn load(json: &Path) -> Result<Differences, DiffError> {
        let text = fs::read_to_string(json).map_err(|e| DiffError::Io(format!("{}: {e}", json.display())))?;
        let md_path = json.with_file_name("differences.md");
        let md = fs::read_to_string(&md_path).map_err(|e| DiffError::Io(format!("{}: {e}", md_path.display())))?;
        let entries: Vec<Value> = serde_json::from_str(&text).map_err(|e| DiffError::Json(e.to_string()))?;
        Differences::from_parts(entries, &md, MATCHERS.to_vec())
    }

    pub fn from_parts(
        entries: Vec<Value>,
        md: &str,
        matchers: Vec<(&'static str, Matcher)>,
    ) -> Result<Differences, DiffError> {
        let entries: Vec<Entry> = entries
            .into_iter()
            .map(|v| serde_json::from_value(v).map_err(|e| DiffError::Json(e.to_string())))
            .collect::<Result<_, _>>()?;
        let mut json_ids = BTreeSet::new();
        for e in &entries {
            if !json_ids.insert(e.id.clone()) {
                return Err(DiffError::DuplicateId(e.id.clone()));
            }
        }
        let md_ids = headings(md);
        if json_ids != md_ids {
            return Err(DiffError::Headings {
                only_json: json_ids.difference(&md_ids).cloned().collect(),
                only_md: md_ids.difference(&json_ids).cloned().collect(),
            });
        }
        let readings: BTreeSet<&str> =
            entries.iter().filter(|e| e.kind == "reading").map(|e| e.id.as_str()).collect();
        let matcher_ids: BTreeSet<&str> = matchers.iter().map(|(id, _)| *id).collect();
        if matcher_ids.len() != matchers.len() {
            return Err(DiffError::OrphanMatcher(vec!["a matcher id used twice".to_owned()]));
        }
        let orphans: Vec<String> =
            matcher_ids.iter().filter(|id| !json_ids.contains(**id)).map(|s| (*s).to_owned()).collect();
        if !orphans.is_empty() {
            return Err(DiffError::OrphanMatcher(orphans));
        }
        let on_reading: Vec<String> =
            matcher_ids.iter().filter(|id| readings.contains(**id)).map(|s| (*s).to_owned()).collect();
        if !on_reading.is_empty() {
            return Err(DiffError::MatcherOnReading(on_reading));
        }
        let missing: Vec<String> = entries
            .iter()
            .filter(|e| e.kind != "reading" && !matcher_ids.contains(e.id.as_str()))
            .map(|e| e.id.clone())
            .collect();
        if !missing.is_empty() {
            return Err(DiffError::MissingMatcher(missing));
        }
        Ok(Differences { entries, matchers })
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn entry(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == id)
    }

    /// The id of the first entry whose matcher excuses what `ctx` shows.
    pub fn excuse(&self, ctx: &MatchCtx) -> Option<&'static str> {
        self.matchers.iter().find(|(_, m)| m(ctx)).map(|(id, _)| *id)
    }

    /// An entry that ends the replay of a game where it applies: `left_rules`, and D012, whose
    /// text says the replay stops there.
    pub fn stops_game(&self, id: &str) -> bool {
        id == "D012" || self.entry(id).is_some_and(|e| e.kind == "left_rules")
    }

    /// The entry that skips recorded decisions the engine never reaches, and how many. An order
    /// question listing only replacements goes with the prompt its pick starts, if that prompt is
    /// skipped.
    pub fn skip_recorded(&self, ctx: &MatchCtx) -> Option<(&'static str, usize)> {
        if let Some((clicked, listed)) = order_click(&ctx.rec.moves[ctx.index]) {
            if !listed.iter().all(|id| is_replacement_card(ctx.db, id)) {
                return None;
            }
            let next = ctx.rec.moves.get(ctx.index + 1)?;
            let table = normalize(&next.state, ctx.rec.version);
            let saver = table["effect"]["card"].as_i64()?;
            let (_, _, card) = find_card(&table, saver, &FIELD)?;
            if card["id"] != clicked {
                return None;
            }
            let prompt = MatchCtx {
                index: ctx.index + 1,
                recorded_table: &table,
                site: Site::RecordedOnly,
                ..*ctx
            };
            return self.skip_recorded(&prompt).map(|(id, span)| (id, span + 1));
        }
        let id = self.excuse(ctx)?;
        if id == "D021" {
            return Some((id, ctx.rec.moves.len() - ctx.index));
        }
        let saver = ctx.recorded_table["effect"]["card"].as_i64()?;
        Some((id, prompt_span(ctx, saver)))
    }

    /// The entry that skips the recorded pick, and how many recorded decisions it covers.
    pub fn skip_pick(&self, ctx: &MatchCtx) -> Option<(&'static str, usize)> {
        self.excuse(ctx).map(|id| (id, if id == "D007" { 2 } else { 1 }))
    }
}

/// The card id of the waiting effect a recorded order question starts, and the ids of all it lists.
/// The sim asks the player who isn't taking the turn to click even their only waiting effect
/// (`CreateActionChoices` 32507).
pub fn order_click(m: &crate::load::RecordedMove) -> Option<(&str, Vec<&str>)> {
    let choices = m.state["action_choices"].as_array()?;
    let handle = |a: &Value| a["card"].as_i64().filter(|&h| kind_of(a) == "click" && h >= i64::from(ORDER_BASE));
    if !m.state["effect"].is_null() || m.actions.is_empty() || !m.actions.iter().all(|a| handle(a).is_some()) {
        return None;
    }
    let k = handle(&m.actions[m.chosen])? - i64::from(ORDER_BASE);
    let id = choices.get(usize::try_from(k).ok()?)?["id"].as_str()?;
    Some((id, choices.iter().filter_map(|c| c["id"].as_str()).collect()))
}

/// The run of one player's replacement prompts and order clicks just before the prompt at
/// `ctx.index`: whether one of them was used (its last pick wasn't Cancel), and the recorded
/// decision before the run, which the removing effect asked.
struct Run<'a> {
    used: bool,
    before: Option<&'a crate::load::RecordedMove>,
}

fn replacement_run<'a>(ctx: &'a MatchCtx, saver: i64, seat: usize) -> Run<'a> {
    let moves = &ctx.rec.moves;
    let mut used = false;
    let mut j = ctx.index;
    while let Some(i) = j.checked_sub(1) {
        let m = &moves[i];
        if order_click(m).is_some() {
            j = i;
            continue;
        }
        let t = &m.state;
        let other = t["effect"]["card"].as_i64().filter(|&u| u != saver);
        let is_replacement = other.and_then(|u| find_card(t, u, &FIELD)).is_some_and(|(s, _, c)| {
            s == seat && c["id"].as_str().is_some_and(|id| is_replacement_card(ctx.db, id))
        });
        if !is_replacement {
            return Run { used, before: Some(m) };
        }
        used |= chosen_of(m).is_some_and(|a| !is_button(a, "Cancel"));
        j = (0..i).rev().find(|&k| moves[k].state["effect"]["card"].as_i64() != other).map_or(0, |k| k + 1);
    }
    Run { used, before: None }
}

/// What an excuse leaves for the replay to do afterwards.
pub fn needs_recorded_order(id: &str) -> bool {
    id == "D003"
}

fn headings(md: &str) -> BTreeSet<String> {
    md.lines()
        .filter_map(|l| l.strip_prefix("## D"))
        .filter_map(|rest| {
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            (!digits.is_empty()).then(|| format!("D{digits}"))
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Reading a recorded table.

fn actor_of(table: &Value) -> usize {
    table["actor"].as_u64().unwrap_or(0) as usize
}

fn phase_of(table: &Value) -> &str {
    table["phase"].as_str().unwrap_or_default()
}

fn kind_of(action: &Value) -> &str {
    action["kind"].as_str().unwrap_or_default()
}

fn is_button(action: &Value, name: &str) -> bool {
    kind_of(action) == "button" && action["button"] == name
}

fn list<'a>(table: &'a Value, seat: usize, zone: &str) -> &'a [Value] {
    table["players"][seat][zone].as_array().map_or(&[], Vec::as_slice)
}

const FIELD: [&str; 3] = ["leader", "characters", "stage"];
const AREAS: [&str; 7] = ["leader", "characters", "stage", "hand", "life", "trash", "deck"];

/// Every card of one area of a seat, the Leader as a list of one.
fn cards<'a>(table: &'a Value, seat: usize, zone: &str) -> Vec<&'a Value> {
    let v = &table["players"][seat][zone];
    match v {
        Value::Array(a) => a.iter().collect(),
        Value::Null => Vec::new(),
        one => vec![one],
    }
}

fn card_uid(c: &Value) -> Option<i64> {
    c["uid"].as_i64()
}

/// The card with this uid anywhere on the table: its seat, area and the card.
fn find_card<'a>(table: &'a Value, uid: i64, areas: &[&'static str]) -> Option<(usize, &'static str, &'a Value)> {
    (0..2).find_map(|seat| {
        areas.iter().find_map(|&zone| {
            cards(table, seat, zone)
                .into_iter()
                .find(|c| card_uid(c) == Some(uid))
                .map(|c| (seat, zone, c))
        })
    })
}

fn text_of<'a>(db: &'a CardDb, id: &str) -> Option<&'a optcg_cards::CardText> {
    db.idx(id).and_then(|i| db.def(i).text.as_ref())
}

fn has_trigger(db: &CardDb, id: &str) -> bool {
    text_of(db, id).is_some_and(|t| !t.trigger.is_empty())
}

fn mv<'a>(ctx: &'a MatchCtx) -> &'a crate::load::RecordedMove {
    &ctx.rec.moves[ctx.index]
}

/// The recorded table `n` decisions on, if the recording has it.
fn later_table(ctx: &MatchCtx, n: usize) -> Option<Value> {
    ctx.rec.moves.get(ctx.index + n).map(|m| normalize(&m.state, ctx.rec.version))
}

/// The sim says the move before `n` changed nothing, or the recording doesn't say.
fn sim_agrees_nothing_changed(ctx: &MatchCtx, n: usize) -> bool {
    ctx.rec.moves.get(ctx.index + n).is_some_and(|m| m.last_noop != Some(false))
}

/// The pick made at this decision satisfies `situation`, and the table `span` decisions later is
/// the table now.
fn pick_changed_nothing(ctx: &MatchCtx, span: usize, situation: fn(&MatchCtx, &Value) -> bool) -> bool {
    let m = mv(ctx);
    let Some(chosen) = m.actions.get(m.chosen) else { return false };
    situation(ctx, chosen)
        && later_table(ctx, span).as_ref() == Some(ctx.recorded_table)
        && sim_agrees_nothing_changed(ctx, span)
}

fn only_finalize_is_listed(ctx: &MatchCtx) -> bool {
    let actions = &mv(ctx).actions;
    !actions.is_empty() && actions.iter().all(|a| is_button(a, "FinalizeTopDeck"))
}

// ---------------------------------------------------------------------------------------------
// D001 Buggy's leader ability offered without 5 DON!!

fn d001(ctx: &MatchCtx) -> bool {
    match &ctx.site {
        Site::RecordedExtra { action } | Site::Forbidden { action } => d001_situation(ctx, action),
        Site::NoEffectPick => pick_changed_nothing(ctx, 1, d001_situation),
        _ => false,
    }
}

fn d001_situation(ctx: &MatchCtx, action: &Value) -> bool {
    let t = ctx.recorded_table;
    if kind_of(action) != "ability" || phase_of(t) != "PlayerTurn_Action" {
        return false;
    }
    let seat = actor_of(t);
    let leader = &t["players"][seat]["leader"];
    leader["id"] == "OP09-042"
        && action["card"].as_i64().is_some_and(|c| card_uid(leader) == Some(c))
        && t["players"][seat]["don_active"].as_u64().is_some_and(|n| n < 5)
}

// ---------------------------------------------------------------------------------------------
// D002 Attack offered with no target it can reach

fn d002(ctx: &MatchCtx) -> bool {
    match &ctx.site {
        Site::RecordedExtra { action } | Site::Forbidden { action } => d002_situation(ctx, action),
        Site::NoEffectPick => pick_changed_nothing(ctx, 1, d002_situation),
        _ => false,
    }
}

/// A Character played this turn with [Rush: Character] only, and none of the opponent's Characters
/// is rested. (The text also bars a Character a rule on the table protects; that is left to fail.)
fn d002_situation(ctx: &MatchCtx, action: &Value) -> bool {
    let t = ctx.recorded_table;
    if kind_of(action) != "attack" || phase_of(t) != "PlayerTurn_Action" {
        return false;
    }
    let me = actor_of(t);
    let Some(uid) = action["card"].as_i64() else { return false };
    let Some(attacker) = list(t, me, "characters").iter().find(|c| card_uid(c) == Some(uid)) else {
        return false;
    };
    let rush_character_only = attacker["id"]
        .as_str()
        .and_then(|id| text_of(ctx.db, id))
        .is_some_and(|text| text.effect.contains("[Rush: Character]") && !text.effect.contains("[Rush]"));
    attacker["sick"] == true
        && attacker["silenced"] == false
        && rush_character_only
        && list(t, 1 - me, "characters").iter().all(|c| c["rested"] == false)
}

// ---------------------------------------------------------------------------------------------
// D003 Ordering looked-at cards put back on the deck

const D003_CARDS: [&str; 3] = ["OP09-056", "OP09-057", "OP17-050"];
/// Of those, the cards that may put them back on top as well as at the bottom.
const D003_TOP_TOO: [&str; 1] = ["OP17-050"];

fn d003(ctx: &MatchCtx) -> bool {
    match &ctx.site {
        Site::OrderingPicksDropped => {
            ctx.engine_effect.is_some_and(|e| D003_CARDS.contains(&e.card_id.as_str()))
                && only_finalize_is_listed(ctx)
        }
        Site::Table => d003_table(ctx),
        _ => false,
    }
}

/// The recorded deck differs from the engine's only in the order of the cards the step just placed
/// at the bottom (or, for Streusen, on top), and every other field is the same.
fn d003_table(ctx: &MatchCtx) -> bool {
    let Some(ordering) = ctx.ordering else { return false };
    if !D003_CARDS.contains(&ordering.source_id.as_str()) {
        return false;
    }
    let (rt, et) = (ctx.recorded_table, ctx.engine_table);
    let mut adjusted = et.clone();
    let mut changed = false;
    for seat in Seat::BOTH {
        let s = seat.index();
        let placed: BTreeSet<i64> = ordering
            .placed
            .iter()
            .filter(|(_, owner)| *owner == seat)
            .map(|(u, _)| i64::from(*u))
            .collect();
        let (rec_deck, eng_deck) = (list(rt, s, "deck"), list(et, s, "deck"));
        if rec_deck == eng_deck {
            continue;
        }
        let (k, n) = (placed.len(), eng_deck.len());
        if k == 0 || rec_deck.len() != n || k > n {
            return false;
        }
        let uids = |d: &[Value]| -> BTreeSet<i64> { d.iter().filter_map(card_uid).collect() };
        // The deck is listed bottom first, so the block placed at the bottom comes first.
        let at_bottom = uids(&eng_deck[..k]) == placed;
        let on_top = D003_TOP_TOO.contains(&ordering.source_id.as_str()) && uids(&eng_deck[n - k..]) == placed;
        let same_block = if at_bottom {
            uids(&rec_deck[..k]) == placed && rec_deck[k..] == eng_deck[k..]
        } else if on_top {
            uids(&rec_deck[n - k..]) == placed && rec_deck[..n - k] == eng_deck[..n - k]
        } else {
            false
        };
        if !same_block {
            return false;
        }
        adjusted["players"][s]["deck"] = rt["players"][s]["deck"].clone();
        changed = true;
    }
    changed && adjusted == *rt
}

// ---------------------------------------------------------------------------------------------
// D004 Life cards placed right after each player's own mulligan

fn d004(ctx: &MatchCtx) -> bool {
    if !matches!(ctx.site, Site::Table) {
        return false;
    }
    let (rt, et) = (ctx.recorded_table, ctx.engine_table);
    let first = ctx.rec.first.index();
    if phase_of(rt) != "Start_WaitOnMulliganChoice" || actor_of(rt) == first || actor_of(et) != actor_of(rt) {
        return false;
    }
    let life = list(rt, first, "life");
    let (rec_deck, eng_deck) = (list(rt, first, "deck"), list(et, first, "deck"));
    let placed = life.len();
    if placed == 0
        || !list(et, first, "life").is_empty()
        || !list(rt, 1 - first, "life").is_empty()
        || eng_deck.len() != rec_deck.len() + placed
    {
        return false;
    }
    // The first card placed lies at the bottom of Life, and came off the top of the deck: the deck
    // the engine lists bottom first ends with the Life cards in the reverse of the recorded order.
    let top_of_deck: Vec<Option<i64>> = eng_deck[rec_deck.len()..].iter().rev().map(card_uid).collect();
    let recorded_life: Vec<Option<i64>> = life.iter().map(card_uid).collect();
    if top_of_deck != recorded_life || eng_deck[..rec_deck.len()] != *rec_deck {
        return false;
    }
    let mut adjusted = et.clone();
    adjusted["players"][first]["life"] = rt["players"][first]["life"].clone();
    adjusted["players"][first]["deck"] = rt["players"][first]["deck"].clone();
    adjusted == *rt
}

// ---------------------------------------------------------------------------------------------
// D006 Both decks empty at the same time

fn d006(ctx: &MatchCtx) -> bool {
    let Site::Outcome { recorded_winner } = &ctx.site else { return false };
    *recorded_winner == Some(Seat::P1)
        && ctx.outcome
            == Some(Outcome {
                winner: None,
                reason: EndReason::DeckOut,
            })
        && Seat::BOTH.iter().all(|s| list(ctx.engine_table, s.index(), "deck").is_empty())
}

// ---------------------------------------------------------------------------------------------
// D007 Cancel offered while choosing an attack target

fn d007(ctx: &MatchCtx) -> bool {
    match &ctx.site {
        Site::RecordedExtra { action } | Site::Forbidden { action } => d007_situation(ctx, action),
        Site::NoEffectPick => d007_attack_then_cancel(ctx),
        _ => false,
    }
}

fn d007_situation(ctx: &MatchCtx, action: &Value) -> bool {
    is_button(action, "Cancel") && phase_of(ctx.recorded_table) == "Attack_SelectingTarget"
}

/// The attack pick, then Cancel at the target, then the table as it was before the attack.
fn d007_attack_then_cancel(ctx: &MatchCtx) -> bool {
    let m = mv(ctx);
    let Some(chosen) = m.actions.get(m.chosen) else { return false };
    let Some(selecting) = ctx.rec.moves.get(ctx.index + 1) else { return false };
    let cancelled = selecting.actions.get(selecting.chosen).is_some_and(|a| is_button(a, "Cancel"));
    kind_of(chosen) == "attack"
        && phase_of(ctx.recorded_table) == "PlayerTurn_Action"
        && phase_of(&selecting.state) == "Attack_SelectingTarget"
        && cancelled
        && later_table(ctx, 2).as_ref() == Some(ctx.recorded_table)
        && sim_agrees_nothing_changed(ctx, 2)
}

// ---------------------------------------------------------------------------------------------
// D008 The hit Life card is already in hand during the [Trigger] question

fn d008(ctx: &MatchCtx) -> bool {
    if !matches!(ctx.site, Site::Table) {
        return false;
    }
    let (rt, et) = (ctx.recorded_table, ctx.engine_table);
    if phase_of(rt) != "Life_ActivateTrigger" || !rt["effect"].is_null() {
        return false;
    }
    let seat = actor_of(rt);
    let (Some(in_hand), Some(on_life)) =
        (list(rt, seat, "hand").last(), list(et, seat, "life").last())
    else {
        return false;
    };
    if card_uid(in_hand) != card_uid(on_life) || in_hand["id"] != on_life["id"] {
        return false;
    }
    if !in_hand["id"].as_str().is_some_and(|id| has_trigger(ctx.db, id)) {
        return false;
    }
    let mut adjusted = et.clone();
    if let Some(life) = adjusted["players"][seat]["life"].as_array_mut() {
        life.pop();
    }
    if let Some(hand) = adjusted["players"][seat]["hand"].as_array_mut() {
        hand.push(in_hand.clone());
    }
    adjusted == *rt
}

// ---------------------------------------------------------------------------------------------
// D010 Where a [Trigger] card is while its effect runs

fn d010(ctx: &MatchCtx) -> bool {
    if !matches!(ctx.site, Site::Table) {
        return false;
    }
    let (rt, et) = (ctx.recorded_table, ctx.engine_table);
    if phase_of(rt) != "Life_ActivateTrigger" {
        return false;
    }
    // The [Trigger]'s own effect asking, or a question inside it: an effect that interrupts it,
    // such as a replacement, or the order of such effects.
    let own = ctx
        .engine_effect
        .filter(|e| rt["effect"]["card"].as_i64() == Some(i64::from(e.card)) && has_trigger(ctx.db, &e.card_id));
    let Some(trigger) = ctx.resolving_trigger.or(own) else { return false };
    if !has_trigger(ctx.db, &trigger.card_id) {
        return false;
    }
    let owner = if trigger.card > 0 { 0 } else { 1 };
    let Some(in_trash) = list(rt, owner, "trash").last() else { return false };
    if card_uid(in_trash) != Some(i64::from(trigger.card)) || in_trash["id"] != trigger.card_id.as_str() {
        return false;
    }
    let mut adjusted = et.clone();
    if let Some(trash) = adjusted["players"][owner]["trash"].as_array_mut() {
        trash.push(in_trash.clone());
    }
    adjusted == *rt
}

// ---------------------------------------------------------------------------------------------
// D011 The order question lists effects that can't go first

fn d011(ctx: &MatchCtx) -> bool {
    let Site::RecordedExtra { action } = &ctx.site else { return false };
    if kind_of(action) != "click" {
        return false;
    }
    let Some(handle) = action["card"].as_i64().filter(|&h| h >= i64::from(ORDER_BASE)) else {
        return false;
    };
    let waiting = ctx.recorded_table["action_choices"].as_array().map_or(0, Vec::len) as i64;
    let engine_asks_order = !ctx.engine_options.is_empty()
        && ctx.engine_options.iter().all(|o| matches!(o, Action::Pick(u) if *u >= ORDER_BASE));
    handle - i64::from(ORDER_BASE) < waiting
        && ctx.engine_table["action_choices"] == ctx.recorded_table["action_choices"]
        && engine_asks_order
        && !ctx.engine_options.iter().any(|o| matches!(o, Action::Pick(u) if i64::from(*u) == handle))
}

// ---------------------------------------------------------------------------------------------
// D012 A [When Attacking] effect after its attacker has left the field

fn d012(ctx: &MatchCtx) -> bool {
    if !matches!(ctx.site, Site::WholeDecision) {
        return false;
    }
    let t = ctx.recorded_table;
    let Some(uid) = t["effect"]["card"].as_i64() else { return false };
    if find_card(t, uid, &FIELD).is_some() {
        return false;
    }
    let Some((_, _, card)) = find_card(t, uid, &AREAS) else { return false };
    card["id"]
        .as_str()
        .and_then(|id| ctx.db.idx(id))
        .is_some_and(|i| ctx.db.def(i).actions.iter().any(|a| a.proc.on_attack))
}

// ---------------------------------------------------------------------------------------------
// D013 Who orders the Characters Gravity Blade puts on the deck bottom

const FINALIZE: Action = Action::Button {
    kind: optcg_core::ButtonKind::FinalizeTopDeck,
    choice: -1,
};

/// The owner's ordering question for OP06-058's Characters. Only an ordering question offers
/// Finalize, and it offers nothing else but the cards to place next.
fn d013(ctx: &MatchCtx) -> bool {
    matches!(ctx.site, Site::EngineOnlyDecision)
        && ctx.engine_effect.is_some_and(|e| e.card_id == "OP06-058")
        && ctx.engine_options.contains(&FINALIZE)
        && ctx.engine_options.iter().all(|o| *o == FINALIZE || matches!(o, Action::Pick(_)))
}

/// D013's answer: the order the next recorded table shows. Each card placed goes below the ones
/// placed before it, so the card highest in the recorded deck goes first; with one card left, or
/// none of them in the recorded deck, Finalize.
pub fn d013_answer(options: &[Action], recorded: &Value) -> Action {
    let picks: Vec<Uid> = options.iter().filter_map(|o| if let Action::Pick(u) = o { Some(*u) } else { None }).collect();
    if picks.len() < 2 {
        return FINALIZE;
    }
    let height = |uid: Uid| {
        (0..2).find_map(|s| list(recorded, s, "deck").iter().position(|c| card_uid(c) == Some(i64::from(uid))))
    };
    let heights: Option<Vec<usize>> = picks.iter().map(|&u| height(u)).collect();
    match heights {
        Some(h) => {
            let top = (0..picks.len()).max_by_key(|&k| h[k]).expect("two picks");
            Action::Pick(picks[top])
        }
        None => FINALIZE,
    }
}

// ---------------------------------------------------------------------------------------------
// D015 The sick mark on cards that have left the field

const OFF_FIELD: [&str; 5] = ["stage", "hand", "life", "trash", "deck"];

fn d015(ctx: &MatchCtx) -> bool {
    matches!(ctx.site, Site::LeftOut(LeftOut::OffFieldSick))
        && with_recorded_off_field_sick(ctx.recorded_table, ctx.engine_table) != *ctx.engine_table
}

/// `engine` with the recorded sick mark copied onto each card outside the Leader and Character
/// areas that sits at the same place in both tables, so that the mark isn't compared there. The
/// cards an effect is looking at (`shown`) are in the deck, so the same goes for them.
pub fn with_recorded_off_field_sick(recorded: &Value, engine: &Value) -> Value {
    let mut out = engine.clone();
    for seat in 0..2 {
        for zone in OFF_FIELD {
            let rec = cards(recorded, seat, zone);
            let eng = &mut out["players"][seat][zone];
            let slots: Vec<&mut Value> = match eng {
                Value::Array(a) => a.iter_mut().collect(),
                Value::Null => Vec::new(),
                one => vec![one],
            };
            for (r, e) in rec.into_iter().zip(slots) {
                copy_sick(r, e);
            }
        }
    }
    let on_field = |uid: Option<i64>| uid.is_some_and(|u| find_card(engine, u, &["leader", "characters"]).is_some());
    if let (Some(rec), Some(eng)) = (recorded["shown"].as_array(), out["shown"].as_array_mut()) {
        for (r, e) in rec.iter().zip(eng.iter_mut()) {
            if !on_field(card_uid(e)) {
                copy_sick(r, e);
            }
        }
    }
    out
}

/// `recorded`'s sick mark onto `engine`, if both are the same card.
fn copy_sick(recorded: &Value, engine: &mut Value) {
    if card_uid(recorded).is_some()
        && card_uid(recorded) == card_uid(engine)
        && recorded["sick"].is_boolean()
        && engine["sick"].is_boolean()
    {
        engine["sick"] = recorded["sick"].clone();
    }
}

// ---------------------------------------------------------------------------------------------
// D019 A battle's power boosts end before the [Trigger] question

/// At a [Trigger] decision, every card the engine has boosted for the battle shows the recorded
/// power without its boost.
fn d019(ctx: &MatchCtx) -> bool {
    if !matches!(ctx.site, Site::LeftOut(LeftOut::BattleBoosts))
        || phase_of(ctx.recorded_table) != "Life_ActivateTrigger"
        || ctx.battle_boosts.is_empty()
    {
        return false;
    }
    ctx.battle_boosts.iter().all(|&(uid, boost)| {
        let power = |t: &Value| find_card(t, i64::from(uid), &FIELD).and_then(|(_, _, c)| c["power"].as_i64());
        matches!((power(ctx.recorded_table), power(ctx.engine_table)), (Some(r), Some(e)) if r == e - i64::from(boost))
    })
}

/// `engine` with each boosted card on the field at its power without the boost.
pub fn without_battle_boosts(engine: &Value, boosts: &[(Uid, i32)]) -> Value {
    let mut out = engine.clone();
    for &(uid, boost) in boosts {
        for seat in 0..2 {
            for zone in FIELD {
                let slots: Vec<&mut Value> = match &mut out["players"][seat][zone] {
                    Value::Array(a) => a.iter_mut().collect(),
                    Value::Null => Vec::new(),
                    one => vec![one],
                };
                for c in slots {
                    if card_uid(c) == Some(i64::from(uid))
                        && let Some(p) = c["power"].as_i64()
                    {
                        c["power"] = (p - i64::from(boost)).into();
                    }
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------
// D016 A replacement offered that can't be carried out, D018 a second replacement for a removal
// that is already saved, and D020 that second replacement carried out

/// How many recorded decisions from this one run the effect of `saver`.
fn prompt_span(ctx: &MatchCtx, saver: i64) -> usize {
    ctx.rec.moves[ctx.index..]
        .iter()
        .take_while(|m| m.state["effect"]["card"].as_i64() == Some(saver))
        .count()
}

fn chosen_of(m: &crate::load::RecordedMove) -> Option<&Value> {
    m.actions.get(m.chosen)
}

fn is_replacement_card(db: &CardDb, id: &str) -> bool {
    db.idx(id).is_some_and(|i| db.def(i).actions.iter().any(|a| a.proc.is_replacement()))
}

/// How many Characters on `seat`'s field, waiting in the sim's save queue (which the bridge lists
/// in the prompt's targets), the replacement `saver` covers: the card itself, or any of its
/// owner's Characters of its categories (sim `AllyMatchesPreConditions` 17890).
fn covered_waiting(ctx: &MatchCtx, saver: i64, seat: usize) -> usize {
    let t = ctx.recorded_table;
    let Some(def) = find_card(t, saver, &FIELD).and_then(|(_, _, c)| c["id"].as_str()).and_then(|id| ctx.db.idx(id))
    else {
        return 0;
    };
    let covers = |uid: i64, card: &Value| {
        let categories = card["id"].as_str().and_then(|id| ctx.db.idx(id)).map(|i| &ctx.db.def(i).categories);
        ctx.db.def(def).actions.iter().map(|a| &a.proc).filter(|p| p.is_replacement()).any(|p| {
            let own = p.pre_trash || p.pre_bounce || p.pre_deck_bottom;
            let ally = p.pre_ally_trash || p.pre_ally_bounce || p.pre_ally_deck_bottom;
            let category =
                p.pre_ally_category.is_empty() || categories.is_some_and(|cs| p.pre_ally_category.iter().any(|c| cs.contains(c)));
            own && uid == saver || ally && category
        })
    };
    t["effect"]["targets"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_i64)
        .filter(|&uid| {
            list(t, seat, "characters").iter().find(|c| card_uid(c) == Some(uid)).is_some_and(|c| covers(uid, c))
        })
        .count()
}

/// The recorded prompt is a replacement on its owner's field that the engine isn't running: its
/// card, the owner's seat, and the decisions it lasts.
fn recorded_replacement<'a>(ctx: &'a MatchCtx) -> Option<(i64, usize, &'a Value, usize)> {
    if !matches!(ctx.site, Site::RecordedOnly) {
        return None;
    }
    let t = ctx.recorded_table;
    let saver = t["effect"]["card"].as_i64()?;
    let (seat, _, card) = find_card(t, saver, &FIELD)?;
    let id = card["id"].as_str()?;
    let engine_runs_it = ctx.engine_effect.is_some_and(|e| i64::from(e.card) == saver);
    (is_replacement_card(ctx.db, id) && actor_of(t) == seat && !engine_runs_it)
        .then(|| (saver, seat, card, prompt_span(ctx, saver)))
}

/// Kyo's prompt at a removal by the opponent's effect, its owner holding fewer than 2 cards, ended
/// by Cancel.
fn d016(ctx: &MatchCtx) -> bool {
    let Some((saver, seat, card, span)) = recorded_replacement(ctx) else { return false };
    let Some(before) = replacement_run(ctx, saver, seat).before.map(|m| &m.state) else { return false };
    let remover = before["effect"]["card"].as_i64().and_then(|u| find_card(before, u, &AREAS)).map(|(s, _, _)| s);
    let Some(last) = ctx.index.checked_add(span).and_then(|end| end.checked_sub(1)).filter(|_| span > 0) else {
        return false;
    };
    let ended_by_cancel = chosen_of(&ctx.rec.moves[last]).is_some_and(|a| is_button(a, "Cancel"));
    card["id"] == "OP17-045"
        && covered_waiting(ctx, saver, seat) > 0
        && list(ctx.recorded_table, seat, "hand").len() < 2
        && remover == Some(1 - seat)
        && ended_by_cancel
}

/// A second replacement the recording declines with Cancel: nothing happened.
fn d018(ctx: &MatchCtx) -> bool {
    second_replacement(ctx) && ends_with_cancel(ctx)
}

/// The same prompt answered with cards: the sim carried the second replacement out. It is for the
/// removal already replaced only while nothing it covers still waits.
fn d020(ctx: &MatchCtx) -> bool {
    let same_removal = recorded_replacement(ctx).is_some_and(|(saver, seat, _, _)| covered_waiting(ctx, saver, seat) == 0);
    second_replacement(ctx) && same_removal && !ends_with_cancel(ctx)
}

/// The last recorded decision of the prompt at `ctx.index` was answered with Cancel.
fn ends_with_cancel(ctx: &MatchCtx) -> bool {
    let Some(saver) = ctx.recorded_table["effect"]["card"].as_i64() else { return false };
    let span = prompt_span(ctx, saver);
    span > 0 && chosen_of(&ctx.rec.moves[ctx.index + span - 1]).is_some_and(|a| is_button(a, "Cancel"))
}

/// A replacement prompt after another replacement of the same player ran, in the run of that
/// player's replacement prompts just before it.
fn second_replacement(ctx: &MatchCtx) -> bool {
    recorded_replacement(ctx).is_some_and(|(saver, seat, _, _)| replacement_run(ctx, saver, seat).used)
}

// ---------------------------------------------------------------------------------------------
// D021 A decision recorded after a deck has run out

/// The recording's last decision, where the loser's deck is already empty and the engine's game
/// has ended by deck out with the recording's winner.
fn d021(ctx: &MatchCtx) -> bool {
    let Some(Outcome { winner: Some(winner), reason: EndReason::DeckOut }) = ctx.outcome else { return false };
    matches!(ctx.site, Site::RecordedOnly)
        && ctx.rec.winner == Some(winner)
        && ctx.index + 1 == ctx.rec.moves.len()
        && list(ctx.recorded_table, winner.other().index(), "deck").is_empty()
}

// ---------------------------------------------------------------------------------------------
// D022 The battle ended while a replacement for a [Trigger]'s removal still waits

/// Both sides ask the same replacement, which a [Trigger]'s effect is waiting on. The recording has
/// the battle over: the main phase, no attack, the [Trigger] card in the trash and no power for
/// the battle. Everything else is the engine's.
fn d022(ctx: &MatchCtx) -> bool {
    if !matches!(ctx.site, Site::Table) {
        return false;
    }
    let (rt, et) = (ctx.recorded_table, ctx.engine_table);
    let Some(trigger) = ctx.resolving_trigger else { return false };
    let battle_over = phase_of(rt) == "PlayerTurn_Action" && rt["attacker"].is_null() && rt["defender"].is_null();
    if !battle_over || phase_of(et) != "Life_ActivateTrigger" {
        return false;
    }
    let Some(saver) = rt["effect"]["card"].as_i64().filter(|&u| et["effect"]["card"].as_i64() == Some(u)) else {
        return false;
    };
    let replacement = find_card(rt, saver, &FIELD)
        .is_some_and(|(_, _, c)| c["id"].as_str().is_some_and(|id| is_replacement_card(ctx.db, id)));
    let owner = if trigger.card > 0 { 0 } else { 1 };
    let Some(in_trash) = list(rt, owner, "trash").last().filter(|c| card_uid(c) == Some(i64::from(trigger.card)))
    else {
        return false;
    };
    if !replacement {
        return false;
    }
    let mut adjusted = without_battle_boosts(et, ctx.battle_boosts);
    adjusted["phase"] = rt["phase"].clone();
    adjusted["attacker"] = Value::Null;
    adjusted["defender"] = Value::Null;
    if let Some(trash) = adjusted["players"][owner]["trash"].as_array_mut() {
        trash.push(in_trash.clone());
    }
    adjusted == *rt
}
