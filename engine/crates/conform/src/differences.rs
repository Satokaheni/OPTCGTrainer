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
use optcg_core::events::Event;
use optcg_core::{Action, EndReason, Outcome, Seat, Uid, ZoneKind};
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
    /// The ability and step it is at, and the cards picked so far (`Game::effect`).
    pub action: u8,
    pub step: u8,
    pub targets: Vec<Uid>,
}

/// The step that just put cards at the bottom of a deck, which D003 reads the order of.
#[derive(Clone, Debug)]
pub struct Ordering {
    /// The id of the card whose effect placed them.
    pub source_id: String,
    pub placed: Vec<(Uid, Seat)>,
}

/// A [Trigger] card the sim puts in the trash at its effect's first step and the engine only when
/// the effect ends (D010), and the cards the effect trashed meanwhile: the sim has the card just
/// before them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TriggerTrash {
    pub card: Uid,
    /// The cards that went to a trash while its effect ran, in order.
    pub with: Vec<Uid>,
    /// The engine has trashed the card.
    pub done: bool,
    /// The card has left the trash since: D010 says nothing of it from then on.
    pub left: bool,
}

/// D010's record of the [Trigger] cards used: `used` is the card whose effect the move that gave
/// `events` started. Every card that goes to a trash until it is trashed itself came after it in
/// the sim.
pub fn note_trigger_trash(list: &mut Vec<TriggerTrash>, used: Option<Uid>, events: &[Event]) {
    if let Some(card) = used {
        list.push(TriggerTrash { card, with: Vec::new(), done: false, left: false });
    }
    if let Some(open) = list.iter_mut().rev().find(|t| !t.done) {
        for e in events {
            match e {
                // The card plays itself, or goes to the hand or the deck: in the sim it was in the
                // trash for that moment, and it has left. The engine never trashes it, so the
                // entry would stay open.
                Event::Played { uid, .. } | Event::Moved { uid, to: ZoneKind::Hand | ZoneKind::Deck, .. }
                    if *uid == open.card =>
                {
                    open.done = true;
                    open.left = true;
                    break;
                }
                Event::Moved { uid, to: ZoneKind::Trash, .. } => {
                    if *uid == open.card {
                        open.done = true;
                        break;
                    }
                    open.with.push(*uid);
                }
                _ => {}
            }
        }
    }
    for t in list.iter_mut().filter(|t| t.done && !t.left) {
        t.left = events
            .iter()
            .any(|e| matches!(e, Event::Moved { uid, from: ZoneKind::Trash, .. } if *uid == t.card));
    }
}

/// What a matcher is asked about.
pub enum Site<'a> {
    /// The recording lists `action` and the engine doesn't offer it.
    RecordedExtra { action: &'a Value },
    /// The engine offers `action` (in the recording's form) and the recording doesn't list it.
    EngineExtra { action: &'a Value },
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
    /// D024: the face-up mark of the trash cards past the tenth of a choice list.
    TrashOverflow,
    /// D010: where the sim has a used [Trigger] card in the trash, among the cards its effect trashed.
    TriggerTrashOrder,
    /// D083: the Characters the resolving effect K.O.'d at its own steps, which the sim keeps on the field with their
    /// DON!! until the effect ends.
    KodOnField,
}

impl LeftOut {
    pub const ALL: [LeftOut; 5] =
        [LeftOut::KodOnField, LeftOut::OffFieldSick, LeftOut::BattleBoosts, LeftOut::TrashOverflow, LeftOut::TriggerTrashOrder];

    /// The engine's table without it, as the recording has it.
    pub fn adjust(self, ctx: &MatchCtx) -> Value {
        match self {
            LeftOut::OffFieldSick => with_recorded_off_field_sick(ctx.recorded_table, ctx.engine_table),
            LeftOut::BattleBoosts => without_battle_boosts(ctx.engine_table, ctx.battle_boosts),
            LeftOut::TrashOverflow => with_overflow_face_down(ctx.recorded_table, ctx.engine_table),
            LeftOut::TriggerTrashOrder => with_trigger_cards_placed(ctx.engine_table, ctx.trigger_trash),
            LeftOut::KodOnField => with_kod_on_field(ctx),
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
    /// Every [Trigger] card the engine has used since the follow began, oldest first.
    pub trigger_trash: &'a [TriggerTrash],
    /// The same game played on the sim's own cards (`CardDb::as_the_sim`), from before the last
    /// pick with that pick, gives this recorded decision (D069). False unless asked at a
    /// `WholeDecision` of a game with such a card.
    pub sim_line: bool,
    /// The ability the effect resolving in that same game on the sim's cards belongs to, where it ran one: the recording
    /// doesn't number it (`opened_by_a_card_that_follows_its_words`).
    pub sim_action: Option<u8>,
    /// D053: the same game with the sim's reading of "if you have a [name]", played from before the last
    /// pick, gives the recorded decision. Asked only after the gap search has failed.
    pub names_line: bool,
    /// The engine's game, for what only it knows: the marks it holds on its cards (D044). `None` in a unit test that has none.
    pub game: Option<&'a optcg_core::Game>,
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
    ("D024", d024),
    ("D025", d025),
    ("D026", d026),
    ("D027", d027),
    ("D028", d028),
    ("D029", d029),
    ("D032", d032),
    ("D033", d033),
    ("D034", d034),
    ("D035", d035),
    ("D037", d037),
    ("D038", d038),
    ("D039", d039),
    ("D040", d040),
    ("D041", d041),
    ("D042", d042),
    ("D043", d043),
    ("D044", d044),
    ("D045", d045),
    ("D046", d046),
    ("D047", d047),
    ("D048", d048),
    ("D049", d049),
    ("D050", d050),
    ("D051", d051),
    ("D052", d052),
    ("D070", d070),
    ("D071", d071),
    ("D060", d060),
    ("D061", d061),
    ("D062", d062),
    ("D063", d063),
    ("D064", d064),
    ("D065", d065),
    ("D066", d066),
    ("D067", d067),
    ("D072", d072),
    // Before D068: a K.O.'d card the sim still lists would otherwise be D068's through its look at the same game on the
    // sim's cards, whose own compare D083 excuses.
    ("D083", d083),
    ("D084", d084),
    ("D068", crate::by_text::d068),
    ("D069", crate::by_text::d069),
    ("D086", crate::by_text::d086),
    ("D087", d087),
    ("D088", d088),
    ("D089", d089),
    ("D092", d092),
    ("D093", d093),
    ("D075", d075),
    ("D076", d076),
    ("D077", d077),
    ("D078", d078),
    ("D079", d079),
    ("D080", d080),
    ("D081", d081),
    ("D073", crate::by_text::d073),
    ("D074", crate::by_text::d074),
    ("D053", crate::by_text::d053),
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

#[derive(Clone)]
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

    /// An entry that ends the replay of a game where it applies: `left_rules`, D012 and D010 (at the
    /// [Trigger] effect that counts its own card in the trash), whose text says the replay stops there.
    pub fn stops_game(&self, id: &str) -> bool {
        id == "D012" || id == "D010" || id == "D053" || id == "D074" || self.entry(id).is_some_and(|e| e.kind == "left_rules")
    }

    /// The entry that skips recorded decisions the engine never reaches, and how many. An order
    /// question listing only replacements goes with the prompt its pick starts, if that prompt is
    /// skipped.
    pub fn skip_recorded(&self, ctx: &MatchCtx) -> Option<(&'static str, usize)> {
        if let D081Run::End(end) = d081_run(ctx) {
            return Some(("D081", end - ctx.index));
        }
        if d039(ctx) {
            return Some(("D039", 1));
        }
        if d041(ctx) {
            return Some(("D041", 1));
        }
        if d071(ctx) {
            return Some(("D071", 1));
        }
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
        if id == "D032" || id == "D035" || id == "D079" || id == "D080" {
            return Some((id, 1));
        }
        let saver = ctx.recorded_table["effect"]["card"].as_i64()?;
        Some((id, prompt_span(ctx, saver)))
    }

    /// How many decisions the recording must hold before `skip_recorded`'s answer for
    /// `ctx.index` can't change, unless the game has ended. `None`: it skips nothing there,
    /// whatever comes. It reads the decision after an order click, a prompt to the first decision
    /// of another effect card, and (D021) whether the decision is the game's last.
    pub fn skip_recorded_needs(&self, ctx: &MatchCtx) -> Option<usize> {
        if d041(ctx) || d071(ctx) || matches!(ctx.site, Site::RecordedOnly) && d025_unpaid_event(ctx) {
            return Some(ctx.index + 1);
        }
        if d044_prompt_asked(ctx) {
            return Some(ctx.index + 2);
        }
        if let Some(uid) = d049_asked(ctx) {
            return Some(ctx.index + prompt_span(ctx, uid) + 1);
        }
        if let Some(span) = crate::by_text::d086_asked(ctx) {
            return Some(ctx.index + span + 1);
        }
        match d081_run(ctx) {
            D081Run::End(end) => return Some(end + 1),
            D081Run::Open => return Some(ctx.rec.moves.len() + 1),
            D081Run::No => {}
        }
        if dead_button(ctx.rec, ctx.index)
            || attackers_counter_window(ctx.rec, ctx.index)
            || block_window_leftover(ctx.rec, ctx.index)
            || counter_step_after_a_declined_prompt(ctx.rec, ctx.index)
        {
            return Some(ctx.index + 2);
        }
        let m = mv(ctx);
        let order = order_question(m);
        let only_replacements = order && listed_ids(m).iter().all(|id| is_replacement_card(ctx.db, id));
        if !only_replacements && replacement_prompt(ctx).is_none() && ctx.outcome.is_none() {
            return None;
        }
        let prompt = ctx.index + usize::from(order);
        let last_known = if ctx.outcome.is_some() { prompt + 2 } else { 0 };
        let moves = &ctx.rec.moves;
        let prompt_known = match moves.get(prompt).map(|p| p.state["effect"]["card"].as_i64()) {
            None | Some(None) => prompt + 1,
            Some(Some(saver)) => moves[prompt..]
                .iter()
                .position(|m| m.state["effect"]["card"].as_i64() != Some(saver))
                .map_or(moves.len() + 1, |k| prompt + k + 1),
        };
        Some(last_known.max(prompt_known))
    }

    /// The entry that skips the recorded pick, and how many recorded decisions it covers.
    pub fn skip_pick(&self, ctx: &MatchCtx) -> Option<(&'static str, usize)> {
        self.excuse(ctx).map(|id| (id, if id == "D007" || id == "D025" { 2 } else { 1 }))
    }

    /// Whether `skip_pick` could still skip this pick once the decision after next comes: D007's
    /// attack, whose target the next decision asks.
    pub fn skip_pick_may_wait(&self, ctx: &MatchCtx) -> bool {
        ctx.rec.moves.len() < ctx.index + 3 && d007_attack_asking_target(ctx)
    }

    /// Whether the pick must wait for the decision after next: D025's opening, which the engine
    /// refuses and so can't play and take back as D007's attack is. Skipped only if the table after
    /// its Cancel is the table before it.
    pub fn skip_pick_waits(&self, ctx: &MatchCtx) -> bool {
        ctx.rec.moves.len() < ctx.index + 3 && d025_opening_cancelled(ctx)
    }
}

/// The card id of the waiting effect a recorded order question starts, and the ids of all it lists.
/// The sim asks the player who isn't taking the turn to click even their only waiting effect
/// (`CreateActionChoices` 32507).
pub fn order_click(m: &crate::load::RecordedMove) -> Option<(&str, Vec<&str>)> {
    let choices = m.state["action_choices"].as_array()?;
    if !order_question(m) {
        return None;
    }
    let k = order_handle(&m.actions[m.chosen])? - i64::from(ORDER_BASE);
    let id = choices.get(usize::try_from(k).ok()?)?["id"].as_str()?;
    Some((id, listed_ids(m)))
}

/// A recorded order question, whichever effect its pick starts: no effect is asking, and every
/// action clicks a waiting effect.
pub fn order_question(m: &crate::load::RecordedMove) -> bool {
    m.state["effect"].is_null() && !m.actions.is_empty() && m.actions.iter().all(|a| order_handle(a).is_some())
}

fn order_handle(a: &Value) -> Option<i64> {
    a["card"].as_i64().filter(|&h| kind_of(a) == "click" && h >= i64::from(ORDER_BASE))
}

/// The ids of the waiting effects a recorded decision lists.
fn listed_ids(m: &crate::load::RecordedMove) -> Vec<&str> {
    m.state["action_choices"].as_array().into_iter().flatten().filter_map(|c| c["id"].as_str()).collect()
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

pub(crate) fn actor_of(table: &Value) -> usize {
    table["actor"].as_u64().unwrap_or(0) as usize
}

fn phase_of(table: &Value) -> &str {
    table["phase"].as_str().unwrap_or_default()
}

pub(crate) fn kind_of(action: &Value) -> &str {
    action["kind"].as_str().unwrap_or_default()
}

/// The engine's table as the replay compares it: with each thing an entry leaves out of the
/// comparison taken as the recording has it.
fn engine_as_compared(ctx: &MatchCtx) -> Value {
    let mut table = ctx.engine_table.clone();
    for what in LeftOut::ALL {
        let now = MatchCtx { engine_table: &table, site: Site::LeftOut(what), ..*ctx };
        if MATCHERS.iter().any(|(_, m)| m(&now)) {
            table = what.adjust(&now);
        }
    }
    table
}

/// Whether the two tables show the same players and the same turn. What else differs is the effect
/// or the battle an entry is about.
fn same_players(ctx: &MatchCtx) -> bool {
    let engine = engine_as_compared(ctx);
    ["players", "turn", "turn_player"].iter().all(|k| ctx.recorded_table[*k] == engine[*k])
}

pub(crate) fn is_button(action: &Value, name: &str) -> bool {
    kind_of(action) == "button" && action["button"] == name
}

fn list<'a>(table: &'a Value, seat: usize, zone: &str) -> &'a [Value] {
    table["players"][seat][zone].as_array().map_or(&[], Vec::as_slice)
}

pub(crate) const FIELD: [&str; 3] = ["leader", "characters", "stage"];
pub(crate) const AREAS: [&str; 7] = ["leader", "characters", "stage", "hand", "life", "trash", "deck"];

/// Every card of one area of a seat, the Leader as a list of one.
pub(crate) fn cards<'a>(table: &'a Value, seat: usize, zone: &str) -> Vec<&'a Value> {
    let v = &table["players"][seat][zone];
    match v {
        Value::Array(a) => a.iter().collect(),
        Value::Null => Vec::new(),
        one => vec![one],
    }
}

pub(crate) fn card_uid(c: &Value) -> Option<i64> {
    c["uid"].as_i64()
}

/// The card with this uid anywhere on the table: its seat, area and the card.
pub(crate) fn find_card<'a>(table: &'a Value, uid: i64, areas: &[&'static str]) -> Option<(usize, &'static str, &'a Value)> {
    (0..2).find_map(|seat| {
        areas.iter().find_map(|&zone| {
            cards(table, seat, zone)
                .into_iter()
                .find(|c| card_uid(c) == Some(uid))
                .map(|c| (seat, zone, c))
        })
    })
}

/// What the card's effect data says: a set has no card text, so nothing here may read it.
pub(crate) fn actions_of<'a>(db: &'a CardDb, id: &str) -> &'a [optcg_cards::v3::Action] {
    db.idx(id).map_or(&[], |i| &db.def(i).actions)
}

/// A question of the [Trigger] phase: `Life_ActivateTrigger`, or `Life_DoubleTriggering` for the first
/// damage of a [Double Attack].
fn in_trigger_phase(table: &Value) -> bool {
    matches!(phase_of(table), "Life_ActivateTrigger" | "Life_DoubleTriggering")
}

fn has_trigger(db: &CardDb, id: &str) -> bool {
    actions_of(db, id).iter().any(|a| a.proc.trigger)
}

/// A passive action gives [Rush: Character]. A card with the full [Rush] has a setting the engine
/// doesn't run, so a replay never reaches one.
fn has_rush_character(db: &CardDb, id: &str) -> bool {
    actions_of(db, id)
        .iter()
        .any(|a| a.proc.passive && a.steps.first().is_some_and(|s| s.effect.rush_characters))
}

fn mv<'a>(ctx: &'a MatchCtx) -> &'a crate::load::RecordedMove {
    &ctx.rec.moves[ctx.index]
}

/// The recorded table `n` decisions on, if the recording has it.
pub(crate) fn later_table(ctx: &MatchCtx, n: usize) -> Option<Value> {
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
    let rush_character_only = attacker["id"].as_str().is_some_and(|id| has_rush_character(ctx.db, id));
    // "Can also attack active Characters" lets it reach one (sim `CardCanAttackActive` 10352): with a card of
    // its owner's in play or in the trash that gives it, the missing attack is the engine's fault, not D002.
    !marks_attackers(ctx, me)
        && attacker["sick"] == true
        && attacker["silenced"] == false
        && rush_character_only
        && list(t, 1 - me, "characters").iter().all(|c| c["rested"] == false)
}

/// An effect of `seat`'s own card that gives "can also attack active Characters" ran earlier in this turn, up to the
/// decision now: the attacker may have been marked (a Character's [On Play] or [When Attacking], an Event's
/// [Main]). A marker that only lies in a trash or a hand marks nothing.
fn marks_attackers(ctx: &MatchCtx, seat: usize) -> bool {
    let turn = &ctx.recorded_table["turn"];
    ctx.rec.moves[..=ctx.index].iter().rev().take_while(|m| m.state["turn"] == *turn).any(|m| {
        let Some(uid) = m.state["effect"]["card"].as_i64() else { return false };
        find_card(&m.state, uid, &AREAS).is_some_and(|(owner, _, c)| {
            owner == seat
                && c["id"].as_str().is_some_and(|id| {
                    actions_of(ctx.db, id).iter().flat_map(|a| &a.steps).any(|s| s.effect.gain_can_attack_active)
                })
        })
    })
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
    // The Leader and Characters whose passive counts Life show what the 5 placed Life give.
    with_life_gifts(ctx, &mut adjusted, first, 0, placed) && adjusted == *rt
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
    let Some(selecting) = ctx.rec.moves.get(ctx.index + 1) else { return false };
    let cancelled = selecting.actions.get(selecting.chosen).is_some_and(|a| is_button(a, "Cancel"));
    d007_attack_asking_target(ctx)
        && cancelled
        && later_table(ctx, 2).as_ref() == Some(ctx.recorded_table)
        && sim_agrees_nothing_changed(ctx, 2)
}

/// The attack pick at the main phase, and the next decision asks its target.
fn d007_attack_asking_target(ctx: &MatchCtx) -> bool {
    let m = mv(ctx);
    let Some(chosen) = m.actions.get(m.chosen) else { return false };
    let Some(selecting) = ctx.rec.moves.get(ctx.index + 1) else { return false };
    kind_of(chosen) == "attack"
        && phase_of(ctx.recorded_table) == "PlayerTurn_Action"
        && phase_of(&selecting.state) == "Attack_SelectingTarget"
}

// ---------------------------------------------------------------------------------------------
// D008 The hit Life card is already in hand during the [Trigger] question

fn d008(ctx: &MatchCtx) -> bool {
    if !matches!(ctx.site, Site::Table) {
        return false;
    }
    let (rt, et) = (ctx.recorded_table, ctx.engine_table);
    if !in_trigger_phase(rt) || !rt["effect"].is_null() {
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
    // A passive that counts Life sees one card fewer in the sim, and one that counts the hand one card more.
    let engine_life = list(et, seat, "life").len();
    let engine_hand = list(et, seat, "hand").len();
    with_hand_passives(ctx, &mut adjusted, seat, engine_hand);
    with_life_gifts(ctx, &mut adjusted, seat, engine_life, engine_life - 1) && adjusted == *rt
}

/// A passive "if you have N or less cards in your hand" of `seat`'s field that gives power to `seat`'s Characters
/// (`FieldPowerBuff`) is on at the engine's `hand` cards and off at the sim's one more (rec11 run 3 game 240 at 198:
/// EB01-024 Hamlet's +1000 for {SMILE} Characters, 4 cards in the engine's hand and 5 in the sim's). Each Character
/// loses only the buffs whose target covers it (its type and color, read from the card's data; a passive whose target
/// asks anything else is left out), and only where the recorded power is the engine's less exactly that.
fn with_hand_passives(ctx: &MatchCtx, adjusted: &mut Value, seat: usize, hand: usize) {
    let leader = adjusted["players"][seat]["leader"]["id"].as_str().unwrap_or_default().to_owned();
    let buffs: Vec<(optcg_cards::v3::Target, i64)> = FIELD
        .iter()
        .flat_map(|&zone| cards(adjusted, seat, zone))
        .filter_map(|c| Some((c["id"].as_str()?.to_owned(), c["silenced"] == true)))
        .flat_map(|(id, negated)| {
            actions_of(ctx.db, &id)
                .iter()
                .filter(|a| a.proc.passive && usize::from(a.proc.hand_x_or_less) == hand && passive_in_force(ctx.db, a, negated, &leader))
                .flat_map(|a| &a.steps)
                .filter(|s| s.effect.field_power_buff > 0)
                .filter_map(|s| Some((s.targets.first()?.clone(), i64::from(s.effect.field_power_buff))))
                .collect::<Vec<_>>()
        })
        .collect();
    // What a target may ask that this reads: its own seat's Characters on the field, a type, a color.
    let readable = |t: &optcg_cards::v3::Target| {
        let mut plain = t.clone();
        plain.deployed_character = false;
        plain.friendly_only = false;
        plain.only_categories.clear();
        plain.only_colors.clear();
        plain == optcg_cards::v3::Target::default()
    };
    let covers = |t: &optcg_cards::v3::Target, id: &str| {
        let Some(def) = ctx.db.idx(id).map(|i| ctx.db.def(i)) else { return false };
        (t.only_categories.is_empty() || t.only_categories.iter().any(|c| def.categories.contains(c)))
            && (t.only_colors.is_empty() || t.only_colors.iter().any(|&c| def.colors.iter().any(|d| *d as u8 == c)))
    };
    if buffs.is_empty() || !buffs.iter().all(|(t, _)| readable(t)) {
        return;
    }
    let Some(slots) = adjusted["players"][seat]["characters"].as_array_mut() else { return };
    for c in slots {
        let (Some(uid), Some(power), Some(id)) = (card_uid(c), c["power"].as_i64(), c["id"].as_str().map(str::to_owned)) else { continue };
        let off: i64 = buffs.iter().filter(|(t, _)| covers(t, &id)).map(|(_, n)| n).sum();
        let recorded = find_card(ctx.recorded_table, uid, &FIELD).and_then(|(_, _, r)| r["power"].as_i64());
        if off != 0 && recorded == Some(power - off) {
            c["power"] = (power - off).into();
        }
    }
}

// ---------------------------------------------------------------------------------------------
// D010 Where a [Trigger] card is while its effect runs

fn d010(ctx: &MatchCtx) -> bool {
    match ctx.site {
        Site::LeftOut(LeftOut::TriggerTrashOrder) => d010_after_the_effect(ctx),
        Site::Table => d010_during_the_effect(ctx),
        Site::RecordedExtra { action } => d010_pick_of_the_trigger_card(ctx, action),
        Site::WholeDecision => d010_trash_count(ctx),
        _ => false,
    }
}

/// A [Trigger] effect that needs N cards in the trash (OP15-097: 10 or more) counts the card
/// itself in the sim, which has it in the trash already. In the engine the card is in no area, so
/// with N - 1 other cards the effect does nothing and ends, while the recording goes on with it.
/// Only that: the recorded trash with the card has N or more and without it fewer, and the effect
/// is the card's [Trigger], at a step that asks for the count, and the players are the same in both
/// tables, the engine having trashed the card as its effect ended. The replay stops there.
fn d010_trash_count(ctx: &MatchCtx) -> bool {
    let rt = ctx.recorded_table;
    if ctx.engine_effect.is_some() || !in_trigger_phase(rt) || !same_players(ctx) {
        return false;
    }
    let (Some(uid), Some(step)) = (rt["effect"]["card"].as_i64(), rt["effect"]["step"].as_u64()) else { return false };
    let trash = list(rt, usize::from(uid < 0), "trash");
    let Some(id) = trash.iter().find(|c| card_uid(c) == Some(uid)).and_then(|c| c["id"].as_str()) else { return false };
    let need = actions_of(ctx.db, id)
        .iter()
        .find(|a| a.proc.trigger)
        .and_then(|a| a.steps.get(step as usize))
        .map_or(0, |s| usize::from(s.details.trash_x_or_more));
    need > 0 && trash.len() >= need && trash.len() - 1 < need
}

/// While a [Trigger] effect chooses cards from the trash, the sim lists the card being used
/// among them (it is already in the trash there), and the engine, which holds it in no area, does
/// not. Only that pick, only for the card whose effect resolves, and only while the recorded
/// trash has it and the list of cards to choose from holds it.
fn d010_pick_of_the_trigger_card(ctx: &MatchCtx, action: &Value) -> bool {
    if kind_of(action) != "click" || !in_trigger_phase(ctx.recorded_table) {
        return false;
    }
    let Some(trigger) = resolving_trigger(ctx) else { return false };
    let uid = i64::from(trigger.card);
    action["card"].as_i64() == Some(uid)
        && list(ctx.recorded_table, seat_of_uid(trigger.card), "trash")
            .iter()
            .any(|c| card_uid(c) == Some(uid) && c["id"] == trigger.card_id.as_str())
        && ctx.recorded_table["shown"].as_array().is_some_and(|shown| shown.iter().any(|c| card_uid(c) == Some(uid)))
}

/// After the effect: the engine trashed the card last, the sim before the cards the effect trashed
/// that are still there, and every later card goes after both. The engine's table is taken with
/// the card there; whatever else differs is for the table check, which this can't excuse.
fn d010_after_the_effect(ctx: &MatchCtx) -> bool {
    with_trigger_cards_placed(ctx.engine_table, ctx.trigger_trash) != *ctx.engine_table
}

/// `engine` with each used [Trigger] card, trashed last by the engine, just before the first of
/// the cards its effect trashed that are still in the trash, in the trash and in a list of trash
/// cards to choose from.
pub fn with_trigger_cards_placed(engine: &Value, used: &[TriggerTrash]) -> Value {
    let mut out = engine.clone();
    for t in used.iter().filter(|t| t.done && !t.left && !t.with.is_empty()) {
        let Some(trash) = out["players"][seat_of_uid(t.card)]["trash"].as_array_mut() else { continue };
        let Some(at) = trash.iter().position(|c| card_uid(c) == Some(i64::from(t.card))) else { continue };
        let card = trash.remove(at);
        let to = place_trigger_at(trash, &t.with, at);
        trash.insert(to, card);
        // A list of cards to choose from the trash is in the trash's order.
        if let Some(shown) = out["shown"].as_array_mut()
            && let Some(at) = shown.iter().position(|c| card_uid(c) == Some(i64::from(t.card)))
        {
            let card = shown.remove(at);
            let to = place_trigger_at(shown, &t.with, at);
            shown.insert(to, card);
        }
    }
    out
}

/// While the effect runs.
fn d010_during_the_effect(ctx: &MatchCtx) -> bool {
    // A [Trigger] used from the hand after effect damage runs outside the [Trigger] phase (`TriggerEffect` with
    // `bOutOfOrder`; fix round 3, which retired D090): only while that card's effect runs in the engine, as the engine
    // reads it before it trashes the card, or the recorded effect is the card's (review of fix round 3, I1).
    let from_the_hand = resolving_trigger(ctx).is_some_and(|t| {
        ctx.game.is_some_and(|g| {
            g.hand_trigger_runs(t.card)
                || g.used_from_the_hand(t.card) && ctx.recorded_table["effect"]["card"].as_i64() == Some(i64::from(t.card))
        })
    });
    (in_trigger_phase(ctx.recorded_table) || from_the_hand) && trigger_card_in_the_trash(ctx)
}

/// The engine's table with the [Trigger] card it is using, in no area, put in the trash where the recording has it,
/// equals the recorded table.
fn trigger_card_in_the_trash(ctx: &MatchCtx) -> bool {
    let (rt, et) = (ctx.recorded_table, ctx.engine_table);
    let mut adjusted = et.clone();
    let mut changed = false;
    if let Some(trigger) = resolving_trigger(ctx) {
        // The card is in no area for the engine and last in the trash, or before the cards its
        // effect trashed since, for the sim; with it the trash count is one more.
        let owner = seat_of_uid(trigger.card);
        let uid = i64::from(trigger.card);
        let Some(card) = list(rt, owner, "trash").iter().find(|c| card_uid(c) == Some(uid) && c["id"] == trigger.card_id.as_str())
        else {
            return false;
        };
        let with = ctx.trigger_trash.iter().find(|t| t.card == trigger.card && !t.done).map_or(&[][..], |t| &t.with);
        let before = list(et, owner, "trash").len();
        let Some(trash) = adjusted["players"][owner]["trash"].as_array_mut() else { return false };
        place_trigger(trash, card.clone(), with);
        // A step that chooses from the trash lists the card there too, where the recording has it.
        if let Some(at) = rt["shown"].as_array().into_iter().flatten().position(|c| card_uid(c) == Some(uid))
            && let Some(shown) = adjusted["shown"].as_array_mut()
        {
            shown.insert(at.min(shown.len()), card.clone());
        }
        add_trash_power(ctx, &mut adjusted, owner, before);
        add_trash_threshold(ctx, &mut adjusted, owner, before);
        changed = true;
    }
    changed && adjusted == *rt
}

fn seat_of_uid(uid: Uid) -> usize {
    usize::from(uid < 0)
}

/// The [Trigger] card the engine is using whose effect is asking now, or an effect that interrupts
/// it, such as a replacement, or the order between such effects.
fn resolving_trigger<'a>(ctx: &'a MatchCtx) -> Option<&'a EngineEffect> {
    let own = ctx
        .engine_effect
        .filter(|e| ctx.recorded_table["effect"]["card"].as_i64() == Some(i64::from(e.card)) && has_trigger(ctx.db, &e.card_id));
    ctx.resolving_trigger.or(own).filter(|t| has_trigger(ctx.db, &t.card_id))
}

/// `card` in `trash` where the sim has it: just before the first card of `with` that is there,
/// else last.
fn place_trigger(trash: &mut Vec<Value>, card: Value, with: &[Uid]) {
    let at = place_trigger_at(trash, with, trash.len());
    trash.insert(at, card);
}

/// The place in `trash` before the first card of `with` among its first `end` cards, else `end`.
fn place_trigger_at(trash: &[Value], with: &[Uid], end: usize) -> usize {
    trash[..end]
        .iter()
        .position(|c| with.iter().any(|&u| card_uid(c) == Some(i64::from(u))))
        .unwrap_or(end)
}

/// Whether a passive of a Character is in force, as far as the table shows: the Character isn't
/// negated (a `temp` effect is kept) and its owner's Leader has the type or name it asks for.
pub(crate) fn passive_in_force(db: &CardDb, action: &optcg_cards::v3::Action, negated: bool, leader_id: &str) -> bool {
    let p = &action.proc;
    let leader = db.idx(leader_id).map(|i| db.def(i));
    !(negated && !action.temp)
        && (p.leader_category_required.is_empty()
            || leader.is_some_and(|d| p.leader_category_required.iter().any(|c| d.categories.contains(c))))
        && (p.leader_name_required.is_empty()
            || leader.is_some_and(|d| {
                p.leader_name_required.iter().any(|n| d.name == *n || d.extra_names.contains(n))
            }))
}

/// A card in the trash adds to the power of the owner's cards that count it (+1000 for every
/// `passive_1k_per_x_trash` cards in the trash): where the recorded power is the engine's plus
/// exactly that, it is that.
fn add_trash_power(ctx: &MatchCtx, adjusted: &mut Value, owner: usize, before: usize) {
    let leader = adjusted["players"][owner]["leader"]["id"].as_str().unwrap_or_default().to_owned();
    for zone in ["leader", "characters"] {
        let slots: Vec<&mut Value> = match &mut adjusted["players"][owner][zone] {
            Value::Array(a) => a.iter_mut().collect(),
            Value::Null => Vec::new(),
            one => vec![one],
        };
        for c in slots {
            let (Some(id), Some(uid), Some(power)) = (c["id"].as_str(), card_uid(c), c["power"].as_i64()) else { continue };
            let negated = c["silenced"] == true;
            let gain: i64 = actions_of(ctx.db, id)
                .iter()
                .filter(|a| passive_in_force(ctx.db, a, negated, &leader))
                .flat_map(|a| &a.steps)
                .map(|s| i64::from(s.effect.passive_1k_per_x_trash))
                .filter(|&per| per > 0)
                .map(|per| 1000 * ((before as i64 + 1) / per - before as i64 / per))
                .sum();
            let recorded = find_card(ctx.recorded_table, uid, &FIELD).and_then(|(_, _, r)| r["power"].as_i64());
            if gain != 0 && recorded == Some(power + gain) {
                c["power"] = (power + gain).into();
            }
        }
    }
}

/// A passive of the owner's field that waits only for N cards in the trash, which the sim reaches
/// one card early while a [Trigger] effect runs (it has the used card in the trash): the engine's
/// `before` cards are N - 1 and the sim's N. What the tables show of it is the card's own power and
/// the cost of the Characters the passive's target matches (OP14-086: +1000 power, +2 cost for
/// "Baroque Works" Characters). Rush, [Blocker] and what can't be removed show in the options, not
/// here. A table is changed only where the recording says exactly that much more, so any other
/// difference is left for the table check.
fn add_trash_threshold(ctx: &MatchCtx, adjusted: &mut Value, owner: usize, before: usize) {
    let turns_on = |a: &optcg_cards::v3::Action| {
        let p = &a.proc;
        p.passive
            && usize::from(p.trash_x_or_more) == before + 1
            && !(p.your_turn || p.opponent_turn || p.active || p.rested)
            && p.don_x == 0
            && p.hand_x_or_less == 0
            && p.leader_category_required.is_empty()
            && p.leader_name_required.is_empty()
    };
    let leader = adjusted["players"][owner]["leader"]["id"].as_str().unwrap_or_default().to_owned();
    let sources: Vec<(String, bool)> = FIELD
        .iter()
        .flat_map(|&zone| cards(adjusted, owner, zone))
        .filter_map(|c| Some((c["id"].as_str()?.to_owned(), c["silenced"] == true)))
        .collect();
    for zone in ["leader", "characters"] {
        let Some(slots): Option<Vec<&mut Value>> = (match &mut adjusted["players"][owner][zone] {
            Value::Array(a) => Some(a.iter_mut().collect()),
            Value::Null => None,
            one => Some(vec![one]),
        }) else {
            continue;
        };
        for c in slots {
            let (Some(id), Some(uid)) = (c["id"].as_str().map(str::to_owned), card_uid(c)) else { continue };
            let (Some(power), Some(cost)) = (c["power"].as_i64(), c["cost"].as_i64()) else { continue };
            let negated = c["silenced"] == true;
            let on_character = zone == "characters";
            let target_def = ctx.db.idx(&id).map(|i| ctx.db.def(i));
            let power_gain: i64 = actions_of(ctx.db, &id)
                .iter()
                .filter(|a| turns_on(a) && passive_in_force(ctx.db, a, negated, &leader))
                .filter_map(|a| a.steps.first())
                .map(|s| i64::from(s.effect.passive_power_change))
                .sum();
            let cost_gain: i64 = if on_character {
                sources
                    .iter()
                    .filter_map(|(source, negated)| {
                        actions_of(ctx.db, source)
                            .iter()
                            .filter(|a| turns_on(a) && passive_in_force(ctx.db, a, *negated, &leader))
                            .filter_map(|a| a.steps.first())
                            .find(|s| s.effect.ally_field_cost_change != 0 && target_def.is_some_and(|d| matches_cost_target(d, s)))
                            .map(|s| i64::from(s.effect.ally_field_cost_change))
                    })
                    .sum()
            } else {
                0
            };
            let recorded = find_card(ctx.recorded_table, uid, &FIELD);
            let (rp, rc) = (
                recorded.as_ref().and_then(|(_, _, r)| r["power"].as_i64()),
                recorded.as_ref().and_then(|(_, _, r)| r["cost"].as_i64()),
            );
            // The passive turns on whole: a card with only one of its gains in the recording is a
            // difference of another kind.
            let whole = (power_gain == 0 || rp == Some(power + power_gain)) && (cost_gain == 0 || rc == Some(cost + cost_gain));
            if whole {
                c["power"] = (power + power_gain).into();
                c["cost"] = (cost + cost_gain).into();
            }
        }
    }
}

/// Whether the first target of a passive's step accepts the Character `def`: the kinds it names (a
/// Character), its categories and its colours. A target with a condition this doesn't read is not
/// matched, so a card the target may refuse is never excused.
fn matches_cost_target(def: &optcg_cards::CardDef, step: &optcg_cards::v3::Step) -> bool {
    let Some(t) = step.targets.first() else { return true };
    let plain = t.cost_or_less == 0
        && t.cost_or_more == 0
        && !t.cost_zero
        && t.original_cost_or_less == 0
        && t.power_x_or_less == 0
        && t.power_x_or_more == 0
        && t.original_power_x_or_less == 0
        && t.only_names.is_empty()
        && t.not_names.is_empty()
        && t.name_overrides.is_empty()
        && !t.active_only
        && !t.rested_only
        && !t.not_self
        && !t.has_trigger;
    plain
        && t.deployed_character
        && (t.only_categories.is_empty() || t.only_categories.iter().any(|c| def.categories.contains(c)))
        && (t.only_colors.is_empty() || def.colors.iter().any(|&col| t.only_colors.contains(&(col as u8))))
        && (t.only_types.is_empty() || t.only_types.contains(&1))
}

// ---------------------------------------------------------------------------------------------
// D042 The redirect that can be declined after it was paid for
// D043 A counter given before a redirect stays with the card it was given to
// D044 A card that can't be rested pays an ability that rests it for nothing
// D046 A hit with [Banish] queues no "when you deal damage" effect
// D049 A Life card turned face up as a price is not turned again when none is face down on top

/// The recording lists `SelectFriendlyTargets` at the redirect's choice with nothing chosen
/// (EB01-038, OP14-060, OP16-080: `BecomeDefenderCharacter`, `NoCancel`, not `Required`, no `FullTargetsRequired`),
/// and the engine, at the same card and step, lists only the cards to pick. The engine must not list
/// it where a card can be picked. A recorded press of it stops the replay (follow.rs): the sim's
/// attack stays as it was, which the engine's choice has no way to reach. Read from the card's data
/// and the table's effect.
fn d042(ctx: &MatchCtx) -> bool {
    match &ctx.site {
        Site::RecordedExtra { action } => {
            let (rec, eng) = (&ctx.recorded_table["effect"], &ctx.engine_table["effect"]);
            rec["card"] == eng["card"] && rec["step"] == eng["step"] && d042_step(ctx, ctx.recorded_table, action)
        }
        Site::Forbidden { action } => {
            ctx.engine_options.iter().any(|o| matches!(o, Action::Pick(_))) && d042_step(ctx, ctx.engine_table, action)
        }
        _ => false,
    }
}

/// `action` is the Select button and `table`'s effect is at a redirect step the player may leave.
fn d042_step(ctx: &MatchCtx, table: &Value, action: &Value) -> bool {
    let (Some(uid), Some(step)) = (table["effect"]["card"].as_i64(), table["effect"]["step"].as_u64()) else {
        return false;
    };
    is_button(action, "SelectFriendlyTargets")
        && find_card(table, uid, &AREAS).and_then(|(_, _, c)| c["id"].as_str()).is_some_and(|id| {
            actions_of(ctx.db, id).iter().any(|a| {
                a.steps.get(step as usize).is_some_and(|s| {
                    s.effect.become_defender_character
                        && s.details.no_cancel
                        && !s.details.required
                        && !s.details.full_targets_required.contains(&0)
                })
            })
        })
}

/// No recording has EB01-038 used after a counter, so nothing is excused yet.
fn d043(_: &MatchCtx) -> bool {
    false
}

/// The sim lists the [Activate: Main] of a card that rests itself in a later step while the card can't be rested
/// (OP05-082 Shirahoshi after OP16-032 Boa Hancock's [On Play], run 4 game 136 at 274). The engine holds the mark on
/// that copy, and it knows when the mark ends.
fn d044(ctx: &MatchCtx) -> bool {
    match &ctx.site {
        Site::RecordedExtra { action } | Site::Forbidden { action } => d044_situation(ctx, action),
        Site::RecordedOnly => d044_prompt(ctx),
        _ => false,
    }
}

/// The "use this?" question of an [On Your Opponent's Attack] whose next step rests its own card (OP05-099 Amazon: "You may
/// rest this Character:"), asked in the Block Step while the card can't be rested (run 2 game 164 at 100 and 104, after
/// OP18-068 Senor Pink's [On Play]). `CanUseV3Action` reads only the first step, so the sim asks; the next step is
/// `Required` and can't be used (`CanUseV3ActionStep` 3779), so the effect ends and the press changes nothing: the table
/// after it is the table now. The engine holds the mark on that copy (by uid) and never queues the ability (D044). Only that
/// prompt, of an active Character of the player asked, with Cancel and "use" as its only buttons, the decision after it
/// having the same players, and a recorded line that says "can't be rested" for the card's id this turn or the turn before.
fn d044_prompt(ctx: &MatchCtx) -> bool {
    // The decision after the press is not the same effect's (a later step is a decision the skip would pass unchecked).
    let same_effect = ctx.rec.moves.get(ctx.index + 1).is_some_and(|m| m.state["effect"]["card"] == ctx.recorded_table["effect"]["card"]);
    d044_prompt_asked(ctx) && !same_effect && later_table(ctx, 1).is_some_and(|next| next["players"] == ctx.recorded_table["players"])
}

/// What `d044_prompt` reads before the decision after the question: the replay waits for that decision where this holds.
fn d044_prompt_asked(ctx: &MatchCtx) -> bool {
    let t = ctx.recorded_table;
    if !matches!(ctx.site, Site::RecordedOnly) || ctx.engine_effect.is_some() {
        return false;
    }
    let (Some(uid), Some(0)) = (t["effect"]["card"].as_i64(), t["effect"]["step"].as_u64()) else { return false };
    if t["effect"]["targets"].as_array().is_none_or(|x| !x.is_empty()) || phase_of(t) != "Attack_WaitOnBlocker" {
        return false;
    }
    let Some((seat, "characters", card)) = find_card(t, uid, &["characters"]) else { return false };
    let options = &mv(ctx).actions;
    let only_asking = options.len() == 2 && options.iter().all(|a| is_button(a, "Cancel") || is_button(a, "UseV3OnPlay"));
    let Some(id) = card["id"].as_str() else { return false };
    let rests_itself = actions_of(ctx.db, id).iter().any(|a| {
        a.proc.on_opponent_attack
            && a.steps.first().is_some_and(|s| s.details.confirm_action)
            && a.steps.iter().skip(1).any(|s| s.effect.rest_self && s.details.required)
    });
    let marked = ctx.game.zip(Uid::try_from(uid).ok()).is_some_and(|(g, u)| g.cant_rest(u));
    let turn = t["turn"].as_i64().unwrap_or(0);
    let link = format!("link=\"{id}\"");
    let said = ctx.rec.moves[..=ctx.index].iter().any(|m| {
        m.state["turn"].as_i64().is_some_and(|n| n >= turn - 1) && m.log.iter().any(|l| l.contains("can't be rested") && l.contains(&link))
    });
    only_asking && actor_of(t) == seat && card["rested"] == false && rests_itself && marked && said
}

fn d044_situation(ctx: &MatchCtx, action: &Value) -> bool {
    let t = ctx.recorded_table;
    if kind_of(action) != "ability" || phase_of(t) != "PlayerTurn_Action" || !t["effect"].is_null() {
        return false;
    }
    let (Some(uid), Some(choice)) = (action["card"].as_i64(), action["choice"].as_u64()) else { return false };
    let seat = actor_of(t);
    let Some(card) = ["characters", "stage"].iter().flat_map(|z| cards(t, seat, z)).find(|c| card_uid(c) == Some(uid)) else {
        return false;
    };
    let Some(id) = card["id"].as_str() else { return false };
    let rests_itself = actions_of(ctx.db, id)
        .get(choice as usize)
        .is_some_and(|a| a.proc.activate_main && a.steps.iter().skip(1).any(|s| s.effect.rest_self && s.details.required));
    // The mark is the engine's own, on that copy (by uid), for as long as the engine holds it: what the sim lacks is the
    // check, not the mark (`CanActivateAction` looks only at a first step that rests the card).
    let marked = ctx.game.zip(Uid::try_from(uid).ok()).is_some_and(|(g, u)| g.cant_rest(u));
    // And the recording says so for that card's id, this turn or the one before (the mark lasts to the end of its owner's
    // next turn): the engine's mark alone would excuse a hidden ability for a wrong copy or a mark held too long.
    let turn = t["turn"].as_i64().unwrap_or(0);
    let link = format!("link=\"{id}\"");
    let said = ctx.rec.moves[..=ctx.index].iter().any(|m| {
        m.state["turn"].as_i64().is_some_and(|n| n >= turn - 1) && m.log.iter().any(|l| l.contains("can't be rested") && l.contains(&link))
    });
    card["rested"] == false && rests_itself && marked && said
}

/// Nothing is built for D046 and no card that reads it can be played, so nothing is excused.
fn d046(_: &MatchCtx) -> bool {
    false
}

/// How many Life cards of `seat` lie face down from the top (the recorded list is bottom first, the top card is the last).
fn top_facedown(table: &Value, seat: usize) -> usize {
    list(table, seat, "life").iter().rev().take_while(|c| c["face_up"] != true).count()
}

/// D049: the "use this?" question of an ability whose first step turns Life cards from the top face up (OP10-099 Kid's
/// [End of Your Turn], run 1 game 150 at decisions 28 and 166), asked after a flip of another ability turned the top card up.
/// `FacedownLife` is read when the ability is queued (`CanUseV3Action` 2944), so the sim still asks, and goes on if the
/// player uses it: `FlipLifeUp_Internal` turns the top cards up whether or not they are (12559), and the target step that
/// follows may be left with nothing chosen. The engine reads the price again when the effect starts (`flip_price_short`)
/// and never asks. Skipped: the effect's decisions in the recording, from its prompt (step 0 of a card of the player asked,
/// with Cancel and "use" as its only buttons, no card picked yet), when the Life of that player had fewer face-down cards on
/// top than the flip needs now and enough at a decision of the same turn before, and the player's cards and DON!! counts in
/// the table after the effect are those of the table now: the sim's run changed nothing.
fn d049(ctx: &MatchCtx) -> bool {
    let Some(uid) = d049_asked(ctx) else { return false };
    let seat = find_card(ctx.recorded_table, uid, &FIELD).map_or(0, |(seat, _, _)| seat);
    let span = prompt_span(ctx, uid);
    // Every decision of the effect after its prompt chose nothing (a Select or Cancel button, the step's targets empty): a
    // real pick at the later step (a target that gains [Blocker], say) changes what the table after it doesn't show.
    let nothing_picked = ctx.rec.moves[ctx.index + 1..ctx.index + span].iter().all(|m| {
        m.state["effect"]["targets"].as_array().is_some_and(Vec::is_empty)
            && chosen_of(m).is_some_and(|a| is_button(a, "Cancel") || a["button"].as_str().is_some_and(|b| b.starts_with("Select")))
    });
    nothing_picked
        && later_table(ctx, span)
            .is_some_and(|after| {
                let other = 1 - seat;
                same_cards_of(ctx.recorded_table, &after, seat) && same_other_seat(ctx.recorded_table, &after, other)
            })
}

/// Whether `seat`'s own turn in `table` is past its Refresh Phase (Untap and DON!! phase done: the phase is not Start,
/// StartWait or Untap) and past its draw (not DrawCard either). A table of the other seat's turn has neither.
fn turn_passed(table: &Value, seat: usize) -> (bool, bool) {
    if table["turn_player"].as_u64() != Some(seat as u64) {
        return (false, false);
    }
    let phase = table["phase"].as_str();
    let refreshed = !matches!(phase, Some("PlayerTurn_Start" | "PlayerTurn_StartWait" | "PlayerTurn_Untap"));
    (refreshed, refreshed && phase != Some("PlayerTurn_DrawCard"))
}

/// Whether the other seat is the same in the two tables, except for what its own turn changes between them: its Refresh
/// (Untap) and DON!! phase change the rested marks and the DON!! counts, its draw the hand and deck. Each is compared unless
/// that step lies between (the table after is the seat's own turn past it: the span at 28 is past both, the span at 166 is
/// before both). Leader, Characters, Stage, Life and trash are compared always.
fn same_other_seat(a: &Value, b: &Value, seat: usize) -> bool {
    let (refreshed, drawn) = turn_passed(b, seat);
    let marks = |z: &str, t: &Value| cards(t, seat, z).into_iter().map(|c| (c["uid"].as_i64(), c["rested"].clone())).collect::<Vec<_>>();
    let places = |z: &str, t: &Value| {
        cards(t, seat, z).into_iter().map(|c| (c["uid"].as_i64(), c["id"].clone(), c["face_up"].clone(), c["rested"].clone())).collect::<Vec<_>>()
    };
    same_board_of(a, b, seat)
        && (refreshed
            || (["leader", "characters", "stage", "life", "trash"].iter().all(|z| marks(z, a) == marks(z, b))
                && ["don_active", "don_rested", "don_deck"].iter().all(|k| a["players"][seat][k] == b["players"][seat][k])))
        && (drawn || ["hand", "deck"].iter().all(|z| places(z, a) == places(z, b)))
}

/// Whether `seat` has the same cards in the same places, turned the same way, and the same DON!! counts in both tables: not
/// the power, cost, DON!! given or sick marks, which the turn passing (the next table is the next turn's) changes.
fn same_cards_of(a: &Value, b: &Value, seat: usize) -> bool {
    let key = |c: &Value| (c["uid"].as_i64(), c["id"].clone(), c["face_up"].clone(), c["rested"].clone());
    ["leader", "characters", "stage", "hand", "life", "trash", "deck"]
        .iter()
        .all(|z| cards(a, seat, z).into_iter().map(key).collect::<Vec<_>>() == cards(b, seat, z).into_iter().map(key).collect::<Vec<_>>())
        && ["don_active", "don_rested", "don_deck"].iter().all(|k| a["players"][seat][k] == b["players"][seat][k])
}

/// Whether the other seat has the same Leader, Characters, Stage, Life and trash in both tables, face up or down as they
/// were. What its Refresh and draw change is `same_other_seat`'s.
fn same_board_of(a: &Value, b: &Value, seat: usize) -> bool {
    let key = |c: &Value| (c["uid"].as_i64(), c["id"].clone(), c["face_up"].clone());
    ["leader", "characters", "stage", "life", "trash"]
        .iter()
        .all(|z| cards(a, seat, z).into_iter().map(key).collect::<Vec<_>>() == cards(b, seat, z).into_iter().map(key).collect::<Vec<_>>())
}

/// What `d049` reads before the decisions after the effect: the uid of the card whose question this is.
fn d049_asked(ctx: &MatchCtx) -> Option<i64> {
    let t = ctx.recorded_table;
    if !matches!(ctx.site, Site::RecordedOnly) || ctx.engine_effect.is_some() {
        return None;
    }
    let (Some(uid), Some(0)) = (t["effect"]["card"].as_i64(), t["effect"]["step"].as_u64()) else { return None };
    if t["effect"]["targets"].as_array().is_none_or(|x| !x.is_empty()) {
        return None;
    }
    let (seat, _, card) = find_card(t, uid, &FIELD)?;
    let options = &mv(ctx).actions;
    let only_asking = options.len() == 2 && options.iter().all(|a| is_button(a, "Cancel") || is_button(a, "UseV3OnPlay"));
    let needs: Vec<usize> = actions_of(ctx.db, card["id"].as_str()?)
        .iter()
        .filter(|a| a.steps.first().is_some_and(|s| s.details.confirm_action && s.effect.flip_top_life_up > 0))
        .map(|a| usize::from(a.steps[0].effect.flip_top_life_up))
        .collect();
    let turn = t["turn"].as_i64();
    let had_enough = |need: usize| {
        ctx.rec.moves[..ctx.index]
            .iter()
            .rev()
            .take(8)
            .map(|m| normalize(&m.state, ctx.rec.version))
            .any(|before| before["turn"].as_i64() == turn && top_facedown(&before, seat) >= need)
    };
    (only_asking && actor_of(t) == seat && !needs.is_empty() && needs.iter().all(|&need| top_facedown(t, seat) < need && had_enough(need)))
        .then_some(uid)
}

/// D060 to D063 are applied inside an old-format span, by `old_format`, which counts each use. No
/// recording has an old card yet, so nothing else is excused: a difference that these entries
/// don't cover stays a failure.
fn d060(_: &MatchCtx) -> bool {
    false
}

fn d061(_: &MatchCtx) -> bool {
    false
}

/// An old Event or ability the engine lists and the sim doesn't, for one of the reasons the sim's offer
/// check gives. (1) 27743: its price rests N Characters and the player has fewer than N untapped ones.
/// The engine pays the Event first and offers it, as D025 says of the newer prices it can't count; the
/// sim doesn't list it. (2) 27663: it K.O.s a Character of cost N or less (`KOCostOrLess`), which the
/// sim can't choose nobody for (`ActionCanChooseNoTarget`), and the opponent has no Character of cost N
/// or less (rested or not, as `CharacterCostXOrLessExists` reads it). The engine offers it, as "up to
/// 1" may take nobody and its price, trashing itself, can be paid (CR 8-3-1-3 isn't met). The hand
/// count of 27640 and the targets of 27655 are written from the first table that shows them.
fn d062(ctx: &MatchCtx) -> bool {
    let Site::EngineExtra { action } = ctx.site else { return false };
    if kind_of(action) != "ability" {
        return false;
    }
    let (Some(uid), Some(choice)) = (action["card"].as_i64(), action["choice"].as_u64()) else { return false };
    let rt = ctx.recorded_table;
    let Some((seat, _, card)) = find_card(rt, uid, &["hand", "characters", "stage", "leader"]) else { return false };
    let Some(def) = card["id"].as_str().and_then(|id| ctx.db.idx(id)).map(|i| ctx.db.def(i)) else { return false };
    let Some(act) = def.legacy.then(|| def.actions.get(choice as usize)).flatten() else { return false };
    let price = act.steps.iter().find(|s| s.details.required && s.effect.rest && s.targets.first().is_some_and(|t| t.friendly_only && t.deployed_character));
    if let Some(n) = price.and_then(|s| s.targets.first()).map(|t| usize::from(t.target_count)) {
        let untapped = rt["players"][seat]["characters"].as_array().map_or(0, |c| c.iter().filter(|c| c["rested"] == false).count());
        return untapped < n;
    }
    let ko = act.steps.iter().find(|s| s.effect.ko_card && s.targets.first().is_some_and(|t| t.enemy_only && t.deployed_character && t.cost_or_less > 0));
    if let Some(n) = ko.and_then(|s| s.targets.first()).map(|t| i64::from(t.cost_or_less)) {
        let foes = rt["players"][1 - seat]["characters"].as_array().cloned().unwrap_or_default();
        return foes.iter().all(|c| c["cost"].as_i64().is_none_or(|cost| cost > n));
    }
    false
}

fn d063(_: &MatchCtx) -> bool {
    false
}

/// An old effect given up after a pick (D065) is a span that `old_format` stops by itself.
fn d065(_: &MatchCtx) -> bool {
    false
}

/// D066 and D067 are applied inside an old-format span, by `old_format` and the follow.
fn d066(_: &MatchCtx) -> bool {
    false
}

/// D067 where no recorded decision shows the old effect: the sim ran it at once (a [Trigger] answered "yes", rec11 run 5
/// game 97 at 64; a [When Attacking] with no DON!! left in the DON!! deck, run 2 game 3 at 107), so the engine's own
/// "add up to 1 DON!!" question of an old-format card is one the recording never has. It is answered "yes"
/// ([`d067_answer`]), and the next recorded table must agree.
fn d067(ctx: &MatchCtx) -> bool {
    let (Site::EngineOnlyDecision, Some(e)) = (&ctx.site, ctx.engine_effect) else { return false };
    let Some(def) = ctx.db.idx(&e.card_id).map(|i| ctx.db.def(i)) else { return false };
    let step = def.actions.get(usize::from(e.action)).and_then(|a| a.steps.get(usize::from(e.step)));
    def.legacy
        && step.is_some_and(|s| {
            let texts: Vec<&str> = s.effect.choices.iter().map(|c| c.button_text.as_str()).collect();
            matches!(texts.as_slice(), ["Choice.0ActiveDon", "Choice.1ActiveDon"] | ["Choice.0RestedDon", "Choice.1RestedDon"])
        })
}

/// D067's answer: the old sim adds the DON!! at once, so "1".
pub fn d067_answer(options: &[Action]) -> Option<Action> {
    options.iter().copied().find(|a| matches!(a, Action::Button { kind: optcg_core::ButtonKind::V3Choice, choice: 1 }))
}

/// D072 stops the game inside an old-format span, in the follow (`left_rules`).
fn d072(_: &MatchCtx) -> bool {
    false
}

/// None of the first old cards has a negatable passive (D064); the matcher is written with the first.
fn d064(_: &MatchCtx) -> bool {
    false
}

/// D050: Carrot's [Activate: Main] with no {Minks} Character (the sim offers it, and it does nothing).
fn d050(ctx: &MatchCtx) -> bool {
    match &ctx.site {
        Site::RecordedExtra { action } | Site::Forbidden { action } => d050_situation(ctx, action),
        Site::NoEffectPick => d050_press(ctx),
        _ => false,
    }
}

/// The press of her ability changed no table: the next decision is the same table with the same options
/// and no new line. The sim's `last_noop` isn't asked, as it is for D001: of the 510 recorded presses that
/// changed no table, every one has `last_noop` false, so the sim's own signature moves though nothing
/// shown does.
fn d050_press(ctx: &MatchCtx) -> bool {
    let m = mv(ctx);
    let (Some(chosen), Some(next)) = (m.actions.get(m.chosen), ctx.rec.moves.get(ctx.index + 1)) else { return false };
    d050_situation(ctx, chosen)
        && later_table(ctx, 1).as_ref() == Some(ctx.recorded_table)
        && next.actions == m.actions
        && next.log.is_empty()
}

fn d050_situation(ctx: &MatchCtx, action: &Value) -> bool {
    let t = ctx.recorded_table;
    if kind_of(action) != "ability" || phase_of(t) != "PlayerTurn_Action" {
        return false;
    }
    let seat = actor_of(t);
    let leader = &t["players"][seat]["leader"];
    let minks = |c: &&Value| {
        c["id"].as_str().and_then(|id| ctx.db.idx(id)).is_some_and(|i| ctx.db.def(i).categories.contains(&17))
    };
    leader["id"] == "OP08-021"
        && action["card"].as_i64().is_some_and(|c| card_uid(leader) == Some(c))
        && !cards(t, seat, "characters").iter().any(minks)
}

/// D070: an Event of the hand whose [Main] rests the DON!! of its cost in its first step, with a cost of
/// less in the data (EB04-060: cost 0 and `DonTap` 2). The sim lists it with fewer active DON!! than that.
fn d070(ctx: &MatchCtx) -> bool {
    match &ctx.site {
        Site::RecordedExtra { action } | Site::Forbidden { action } => d070_situation(ctx, action),
        _ => false,
    }
}

fn d070_situation(ctx: &MatchCtx, action: &Value) -> bool {
    let t = ctx.recorded_table;
    if kind_of(action) != "ability" || phase_of(t) != "PlayerTurn_Action" || !t["effect"].is_null() {
        return false;
    }
    let seat = actor_of(t);
    let Some(card) = action["card"].as_i64().and_then(|uid| list(t, seat, "hand").iter().find(|c| card_uid(c) == Some(uid))) else {
        return false;
    };
    let Some(def) = card["id"].as_str().and_then(|id| ctx.db.idx(id)).map(|i| ctx.db.def(i)) else { return false };
    let price = actions_of(ctx.db, &def.id)
        .iter()
        .find(|a| a.proc.activate_main)
        .and_then(|a| a.steps.first())
        .filter(|s| s.effect.trash_self && !s.details.required)
        .map_or(0, |s| s.effect.don_tap);
    def.kind == optcg_cards::CardKind::Event
        && i16::from(price) > i16::from(def.cost)
        && t["players"][seat]["don_active"].as_u64().is_some_and(|n| n < u64::from(price))
}

/// D071: the recording asks "use this?" for an [On Play], [On K.O.] or [When Attacking] whose next step
/// returns DON!! (a required "DON!! -N" with full targets) and the owner has fewer than N on the field, or
/// asks more cards in the owner's hand than it holds (OP09-072 Franky: "DON!! -2, trash 1 card from your hand"),
/// for the abilities of the kind the phase asks (main phase: [On Play] and [On K.O.]; a battle: [When Attacking]).
/// The engine queues no such effect (D025). Only that question: the owner's own prompt of step 0, which
/// offers Cancel and the "use" button and nothing else, of a card of the owner's field.
fn d071(ctx: &MatchCtx) -> bool {
    let t = ctx.recorded_table;
    if !matches!(ctx.site, Site::RecordedOnly) {
        return false;
    }
    let (Some(uid), Some(0)) = (t["effect"]["card"].as_i64(), t["effect"]["step"].as_u64()) else { return false };
    if ctx.engine_effect.is_some_and(|e| i64::from(e.card) == uid) {
        return false;
    }
    if t["effect"]["targets"].as_array().is_none_or(|x| !x.is_empty()) {
        return false;
    }
    // A Character K.O.'d in battle asks its [On K.O.] from the trash (rec11 run 4 game 59 at 106: OP10-062).
    let Some((seat, zone, card)) = find_card(t, uid, &["leader", "characters", "stage", "trash"]) else { return false };
    let in_trash = zone == "trash";
    let options = &mv(ctx).actions;
    let only_asking = options.len() == 2 && options.iter().all(|a| is_button(a, "Cancel") || is_button(a, "UseV3OnPlay"));
    let on_field = cards(t, seat, "characters")
        .into_iter()
        .chain(cards(t, seat, "leader"))
        .map(|c| c["don"].as_u64().unwrap_or(0))
        .sum::<u64>()
        + t["players"][seat]["don_active"].as_u64().unwrap_or(0)
        + t["players"][seat]["don_rested"].as_u64().unwrap_or(0);
    only_asking
        && actor_of(t) == seat
        && card["id"].as_str().is_some_and(|id| {
            // The table doesn't name the ability: the phase says which kind of effect asks (the main
            // phase an [On Play] or [On K.O.], a battle a [When Attacking]), and every ability of that
            // kind that opens with "use this?" must have the shape and not be payable.
            let main = phase_of(t) == "PlayerTurn_Action";
            // A Character an effect just played asks its [On Play] in a battle too: the [On K.O.] of another
            // Character put it there (run 3 game 94 at 189, Katakuri deploying OP09-076 Zoro). The table's sick mark
            // doesn't say who played it; the log line of the effect's own deploy does ("SOURCE: Deploy CARD").
            let link = format!("link=\"{id}\"");
            // The link that counts is the one after "Deploy", not the source's before it: the deploying card or an older
            // copy of the deployed id is not what was just played. The sick mark is the second condition.
            let just_played = card["sick"] == true
                && find_card(t, uid, &["characters"]).is_some()
                && mv(ctx).log.iter().any(|l| l.split_once(": Deploy ").is_some_and(|(_, after)| after.contains(&link)));
            let asked = |a: &&optcg_cards::v3::Action| {
                let p = &a.proc;
                (if in_trash { main && p.on_ko } else if main { p.on_play || p.on_ko } else { p.on_attack || just_played && p.on_play })
                    && a.steps.first().is_some_and(|s| s.details.confirm_action)
            };
            // The step after the question can't run (`CanUseV3ActionStep` 3739): its "DON!! -N" is more than the
            // field holds, or its details ask more cards in the owner's hand than it has (3823).
            let hand = list(t, seat, "hand").len();
            let unpayable = |a: &optcg_cards::v3::Action| {
                a.steps.get(1).is_some_and(|price| {
                    price.details.required
                        && !price.details.full_targets_required.is_empty()
                        && (price.effect.don_minus > 0 && on_field < u64::from(price.effect.don_minus)
                            || price.details.hand_x_or_more > 0 && hand < usize::from(price.details.hand_x_or_more))
                })
            };
            let kind: Vec<_> = actions_of(ctx.db, id).iter().filter(asked).collect();
            !kind.is_empty() && kind.iter().all(|a| unpayable(a))
        })
}

// ---------------------------------------------------------------------------------------------
// D092 and D093 A Leader's effect for a K.O. of its owner's Character, which the sim misses or holds back

/// The engine's resolving effect is a Leader's effect for a K.O. of one of its owner's Characters (EB05-010, OP18-041:
/// `YourCharacterMatchingTargetKOd`) at its first steps, and the recording has no effect of that Leader.
fn engine_runs_a_ko_watcher(ctx: &MatchCtx) -> Option<usize> {
    let e = ctx.engine_effect?;
    let watcher = actions_of(ctx.db, &e.card_id).get(usize::from(e.action)).is_some_and(|a| a.proc.your_character_matching_target_k_od);
    let (seat, zone, _) = find_card(ctx.engine_table, i64::from(e.card), &["leader"])?;
    (watcher && zone == "leader" && ctx.recorded_table["effect"]["card"].as_i64() != Some(i64::from(e.card))).then_some(seat)
}

/// D092: rec11 run 3 game 75 at 178. A Character whose own "would be removed" replacement its owner declines is K.O.'d in
/// the sim's Cancel (25321-25333), which takes it off the field before it asks the Leaders (`QueueUpCharacterKOdEffects`);
/// the watcher's "Character" filter (`TempCheckCardIsViableTargetV3`) no longer finds it there, so OP18-041's effect for
/// that K.O. never starts. By the card's words the Character was K.O.'d, so the effect starts. The engine reads
/// the filter on the field on every path (ruling 11's note). Here the engine runs the watcher and the recording doesn't,
/// within three decisions of a Cancel at the replacement of a card now in the watcher's owner's trash. The game stops.
fn d092(ctx: &MatchCtx) -> bool {
    if !matches!(ctx.site, Site::WholeDecision) {
        return false;
    }
    let Some(seat) = engine_runs_a_ko_watcher(ctx) else { return false };
    (1..=3).filter_map(|k| ctx.index.checked_sub(k)).filter_map(|i| ctx.rec.moves.get(i)).any(|m| {
        let t = &m.state;
        let card = t["effect"]["card"].as_i64();
        chosen_of(m).is_some_and(|a| is_button(a, "Cancel"))
            && card.is_some_and(|u| {
                is_replacement_card(ctx.db, find_card(t, u, &AREAS).and_then(|(_, _, c)| c["id"].as_str()).unwrap_or_default())
                    && list(ctx.recorded_table, seat, "trash").iter().any(|c| card_uid(c) == Some(u))
            })
    })
}

/// D093: rec11 run 3 game 28 at 152. In the Counter Step a [Counter] Event of the attacked player K.O.s a Character of the
/// turn player's. The sim holds every effect that K.O. queued, the K.O.'d card's own [On K.O.] and both players' Leader
/// effects, until `ResolveAttack` (`ResolvePendingKOs` 14815 queues them; `ResolveAction` then calls
/// `NoBlocker(bQueueAdditionalActions: false)` 30340 in `Attack_WaitOnCounters`, which asks no `CheckPendingActions`):
/// EB05-010's effect is asked at 153, in the main phase. CR 8-6-3 resolves it once the Event is done, in the Counter Step,
/// as the engine does. The matcher stays as narrow as the games show: the engine resolves the turn player's Leader
/// K.O.-watcher effect in the Counter Step, the recording is in the same Counter Step with no effect, a [Counter] Event
/// was used in that Counter Step, a Character of the watcher's owner that was on the field at its start and that the
/// watcher's own filter covers lies in the trash now, and a [Once Per Turn] watcher wasn't asked earlier in the turn. The
/// game stops.
fn d093(ctx: &MatchCtx) -> bool {
    if !matches!(ctx.site, Site::WholeDecision) {
        return false;
    }
    let (rt, et) = (ctx.recorded_table, ctx.engine_table);
    let Some(seat) = engine_runs_a_ko_watcher(ctx) else { return false };
    if !(rt["turn_player"].as_u64() == Some(seat as u64)
        && phase_of(et) == "Attack_WaitOnCounters"
        && phase_of(rt) == "Attack_WaitOnCounters"
        && rt["effect"].is_null())
    {
        return false;
    }
    // This Counter Step: the decisions before this one, back to its start, all in it with the same attacker.
    let attacker = &rt["attacker"];
    let in_it = |i: usize| {
        let t = &ctx.rec.moves[i].state;
        phase_of(t) == "Attack_WaitOnCounters" && t["attacker"] == *attacker
    };
    let Some(start) = (0..ctx.index).rev().take_while(|&i| in_it(i)).last() else { return false };
    let step = &ctx.rec.moves[start..ctx.index];
    let countered = step.iter().any(|m| {
        let t = &m.state;
        t["effect"]["card"]
            .as_i64()
            .and_then(|u| find_card(t, u, &AREAS))
            .and_then(|(_, _, c)| c["id"].as_str())
            .is_some_and(|id| actions_of(ctx.db, id).iter().any(|a| a.proc.counter))
    });
    // The K.O.'d Character is one the watcher's own filter covers (review of fix round 2, N5).
    let Some(e) = ctx.engine_effect else { return false };
    let Some(watcher) = actions_of(ctx.db, &e.card_id).get(usize::from(e.action)) else { return false };
    let Some(filter) = watcher.steps.first().and_then(|s| s.targets.first()) else { return false };
    let trash = list(rt, seat, "trash");
    let kod = list(&ctx.rec.moves[start].state, seat, "characters").iter().any(|c| {
        card_uid(c).is_some_and(|u| trash.iter().any(|t| card_uid(t) == Some(u)))
            && c["id"].as_str().is_some_and(|id| watcher_covers(ctx.db, filter, id))
    });
    // A [Once Per Turn] watcher wasn't used before in this turn: no decision of the same turn asked it.
    let used_this_turn = watcher.proc.once_per_turn
        && ctx.rec.moves[..ctx.index].iter().any(|m| {
            let t = &m.state;
            t["turn"] == rt["turn"] && t["turn_player"] == rt["turn_player"] && t["effect"]["card"].as_i64() == Some(i64::from(e.card))
        });
    countered && kod && !used_this_turn
}

/// Whether a K.O.-watcher Leader's filter covers the Character `id`, read from the card's data: its types, attributes,
/// base power and printed [Blocker]. A filter that asks anything else covers nothing here.
fn watcher_covers(db: &CardDb, filter: &optcg_cards::v3::Target, id: &str) -> bool {
    let mut rest = filter.clone();
    rest.deployed_character = false;
    rest.friendly_only = false;
    rest.only_categories.clear();
    rest.only_strike_types.clear();
    rest.original_power_x_or_more = 0;
    rest.not_blocker = false;
    let Some(def) = db.idx(id).map(|i| db.def(i)) else { return false };
    let blocker = def.actions.iter().any(|a| a.proc.passive && a.steps.first().is_some_and(|s| s.effect.blocker));
    rest == optcg_cards::v3::Target::default()
        && (filter.only_categories.is_empty() || filter.only_categories.iter().any(|c| def.categories.contains(c)))
        && (filter.only_strike_types.is_empty() || filter.only_strike_types.iter().any(|a| def.attributes.contains(a)))
        && def.power >= filter.original_power_x_or_more
        && !(filter.not_blocker && blocker)
}

/// No recording has a Slam Gibson against a replacement that is declined, so nothing is excused yet (D051).
fn d051(_: &MatchCtx) -> bool {
    false
}

/// No recording has a saved Character beside one that waits for the other player's K.O., so nothing is
/// excused yet (D052).
fn d052(_: &MatchCtx) -> bool {
    false
}

// ---------------------------------------------------------------------------------------------
// D078 A second DON!! given to the same card can't be chosen in "return 1 or more DON!!"

/// The engine lists a click on a DON!! card that is given to a card, while the recording lists none: the
/// effect running is a step "return 1 or more DON!! cards" (`OptionalReturnDon`), and the sim has already put
/// that DON!! card down as chosen, though another one of the same host was the one it returned
/// (`AttemptAddTargetV3` 17397-17399 stores `NextViableAttachedDonTarget`, not the click). The recorded effect's
/// targets name the DON!! card, and the table still shows it given to its host.
fn d078(ctx: &MatchCtx) -> bool {
    let Site::EngineExtra { action } = ctx.site else { return false };
    // The raw table: `normalize` takes the DON!! cards out of the table and out of the effect's targets.
    let (t, Some(uid)) = (&mv(ctx).state, action["card"].as_i64()) else { return false };
    if kind_of(action) != "click" {
        return false;
    }
    let still_given = t["don_cards"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|seat| seat.as_array().into_iter().flatten())
        .any(|d| d["uid"].as_i64() == Some(uid) && !d["on"].is_null());
    let named_as_chosen = t["effect"]["targets"].as_array().is_some_and(|x| x.iter().any(|v| v.as_i64() == Some(uid)));
    let (Some(card), Some(step)) = (t["effect"]["card"].as_i64(), t["effect"]["step"].as_u64()) else { return false };
    let returns_any = find_card(t, card, &AREAS).and_then(|(_, _, c)| c["id"].as_str()).is_some_and(|id| {
        actions_of(ctx.db, id).iter().any(|a| a.steps.get(step as usize).is_some_and(|s| s.effect.optional_return_don))
    });
    still_given && named_as_chosen && returns_any
}

// ---------------------------------------------------------------------------------------------
// D079 The sim goes on to the Counter Step after the replacement of the attacked card was declined

/// The recording is in the Counter Step of a battle whose attacked card (or attacker) is no longer on the field,
/// the player presses ResolveAttack, and the decision before it was the declined (Cancel) prompt of a replacement.
/// `bEndedCombat` is set only for a card that no replacement waited for (`DoV3KOCard` 2284-2290), so a K.O. whose
/// replacement was declined leaves the battle standing (`ResolveAction` 14891-14960 goes on to the Counter Step); the engine has ended it (CR 7-1-1-4)
/// and is at the main phase. The press ends the sim's battle; the next decision's table must be the engine's.
fn d079(ctx: &MatchCtx) -> bool {
    if !matches!(ctx.site, Site::RecordedOnly) || !counter_step_after_a_declined_prompt(ctx.rec, ctx.index) {
        return false;
    }
    let before = &ctx.rec.moves[ctx.index - 1].state;
    before["effect"]["card"]
        .as_i64()
        .and_then(|u| find_card(before, u, &AREAS))
        .and_then(|(_, _, c)| c["id"].as_str())
        .is_some_and(|id| is_replacement_card(ctx.db, id))
        && ctx.engine_table["attacker"].is_null()
        && engine_between_end_and_main(ctx)
}

/// Whether recorded decision `i` presses ResolveAttack in a Counter Step with no effect running and the attacker
/// or the attacked card off the field, right after an effect's prompt that was declined with Cancel. D079 reads it,
/// and the replay waits for the decision after it.
pub fn counter_step_after_a_declined_prompt(rec: &RecordedGame, i: usize) -> bool {
    let (Some(m), Some(before)) = (rec.moves.get(i), i.checked_sub(1).and_then(|p| rec.moves.get(p))) else {
        return false;
    };
    let t = &m.state;
    let gone = |key: &str| t[key].as_i64().is_some_and(|uid| find_card(t, uid, &FIELD).is_none());
    t["phase"] == "Attack_WaitOnCounters"
        && t["effect"].is_null()
        && chosen_of(m).is_some_and(|a| is_button(a, "ResolveAttack"))
        && (gone("attacker") || gone("defender"))
        && !before.state["effect"].is_null()
        && chosen_of(before).is_some_and(|a| is_button(a, "Cancel"))
}

// ---------------------------------------------------------------------------------------------
// D080 The Block Step's window shown to the attacker for one frame, with no effect left to start

/// The recording is in `Attack_BeforeBlocker` with no effect and one button the decision before offered (the attacker's
/// window, as D048 reads it), the press changed nothing, and the decision after is the Counter Step of the same attack,
/// where the engine is or one lone "no block" from it. The sim set the state to `Attack_BeforeBlocker` because an effect was waiting
/// (`ResolveAction` 14927) and dropped it before it started (`ClearInvalidPending` 33271): the frame stays.
fn d080(ctx: &MatchCtx) -> bool {
    if !matches!(ctx.site, Site::RecordedOnly) || ctx.engine_effect.is_some() || !block_window_leftover(ctx.rec, ctx.index) {
        return false;
    }
    let (t, e) = (ctx.recorded_table, ctx.engine_table);
    let Some(next) = ctx.rec.moves.get(ctx.index + 1) else { return false };
    next.last_noop == Some(true)
        && next.state["phase"] == "Attack_WaitOnCounters"
        && matches!(phase_of(e), "Attack_WaitOnBlocker" | "Attack_WaitOnCounters")
        && e["attacker"] == t["attacker"]
        && e["defender"] == t["defender"]
        && next.state["attacker"] == t["attacker"]
        && next.state["defender"] == t["defender"]
}

// ---------------------------------------------------------------------------------------------
// D081 The sim asks a run of clicks for an effect's K.O.s when it asks a replacement that can't be paid

/// How far the run of recorded decisions at `ctx.index` that D081 skips goes.
pub enum D081Run {
    /// Not D081's.
    No,
    /// Every decision up to the end of the recording fits, and the decision that closes the run isn't there yet.
    Open,
    /// The decision after the run, which is compared as any other.
    End(usize),
}

/// The Characters the engine's running effect K.O.'d at the step before this one, by uid: its targets that lie in the
/// engine's trash, and where the matcher has the engine's game, that the game says this effect K.O.'d.
fn d081_taken(ctx: &MatchCtx, e: &EngineEffect) -> Vec<i64> {
    let ko_before = e.step > 0
        && actions_of(ctx.db, &e.card_id).get(usize::from(e.action)).is_some_and(|a| a.steps.get(usize::from(e.step) - 1).is_some_and(|s| s.effect.ko_card));
    if !ko_before {
        return Vec::new();
    }
    let kod = ctx.game.map(|g| match g.effect_kos() {
        Some(k) if k.card == e.card && k.action == e.action => k.cards.into_iter().map(|(u, _)| u).collect(),
        _ => Vec::new(),
    });
    e.targets
        .iter()
        .filter(|u| kod.as_ref().is_none_or(|k| k.contains(u)))
        .map(|&u| i64::from(u))
        .filter(|&u| find_card(ctx.engine_table, u, &["trash"]).is_some())
        .collect()
}

/// The effect's K.O. targets take a replacement of their owner's that the owner can't pay. The engine queues none
/// (CR 8-1-3-4-5; OP16-018, OP17-045: it plays as if there were none) and K.O.s them when the step is done. The sim
/// queues it anyway (D016), its effect steps aside (`V3ActionSwitchedToReplacementEffect` 17038), and it asks clicks for
/// the waiting effects of the Characters (`CreateActionChoices` 33808-33960), the replacement's prompt with only
/// Cancel, and clicks again (OP08-119 Kaido and Linlin's "K.O. all other Characters" beside OP18-054 Mr. 8's trash of a
/// card with an empty hand, run 3 game 126 at 194 to 199). At the Cancel it carries the K.O.s out (`ResolveAction`
/// 14891: `ResolvePendingKOs`), before the effect's next steps, as the engine has. The run is order clicks and
/// Cancelled prompts of replacements the owner can't pay, with no effect started, until the recording shows the
/// engine's own effect at its own step, and at least one listed effect is a copy of a Character the engine K.O.'d at
/// that step. A listed id with a copy left on the engine's field is not it. The recorded table there must show every
/// Character the engine K.O.'d at that step in a trash; that decision is then compared as any other.
pub fn d081_run(ctx: &MatchCtx) -> D081Run {
    let (Site::RecordedOnly, Some(e)) = (&ctx.site, ctx.engine_effect) else { return D081Run::No };
    if !order_question(mv(ctx)) {
        return D081Run::No;
    }
    let et = ctx.engine_table;
    let taken = d081_taken(ctx, e);
    // Nothing taken is no run: without this the loop below would report Open and the live look-ahead would wait on.
    if taken.is_empty() {
        return D081Run::No;
    }
    let taken_ids: Vec<&str> = taken.iter().filter_map(|&u| find_card(et, u, &["trash"]).and_then(|(_, _, c)| c["id"].as_str())).collect();
    let copy_left = |id: &str| (0..2).any(|s| cards(et, s, "characters").iter().any(|c| c["id"] == id));
    let (mut stale_listed, mut cancelled) = (false, false);
    for k in ctx.index..ctx.rec.moves.len() {
        let m = &ctx.rec.moves[k];
        if order_question(m) {
            for id in listed_ids(m) {
                if taken_ids.contains(&id) && !copy_left(id) && !is_replacement_card(ctx.db, id) {
                    stale_listed = true;
                } else if id != e.card_id && !is_replacement_card(ctx.db, id) {
                    return D081Run::No;
                }
            }
            continue;
        }
        let t = normalize(&m.state, ctx.rec.version);
        let prompt = t["effect"]["card"].as_i64().and_then(|u| find_card(&t, u, &AREAS)).filter(|(_, _, c)| {
            c["id"].as_str().is_some_and(|id| is_replacement_card(ctx.db, id) && id != e.card_id)
        });
        let unpaid = prompt.is_some_and(|(seat, _, c)| {
            c["id"].as_str().is_some_and(|id| {
                d039_cannot_pay(ctx.db, id, &t, seat)
                    || ally_hand_price(ctx.db, id) && list(&t, seat, "hand").len() < replacement_cost(ctx.db, id)
            })
        });
        if unpaid && chosen_of(m).is_some_and(|a| is_button(a, "Cancel")) {
            cancelled = true;
            continue;
        }
        let same = t["effect"]["card"].as_i64() == Some(i64::from(e.card)) && t["effect"]["step"].as_u64() == Some(u64::from(e.step));
        let all_kod = taken.iter().all(|&u| find_card(&t, u, &["trash"]).is_some());
        return if stale_listed && cancelled && same && all_kod { D081Run::End(k) } else { D081Run::No };
    }
    D081Run::Open
}

fn d081(ctx: &MatchCtx) -> bool {
    matches!(d081_run(ctx), D081Run::End(..))
}

// ---------------------------------------------------------------------------------------------
// D083 The sim keeps an effect's K.O.'d Characters on the field until the effect ends

/// The Characters the engine's resolving effect K.O.'d at its own K.O. steps (`Game::effect_kos`) that lie in the
/// engine's trash and that the recorded table, asking the same effect, still shows on their owner's field: by uid, with
/// their seat and the DON!! that went back from each. Empty unless every such card has its DON!! in the recording.
pub fn d083_held(ctx: &MatchCtx) -> Vec<(i64, usize, u64)> {
    let (Some(g), Some(e)) = (ctx.game, ctx.engine_effect) else { return Vec::new() };
    let Some(kod) = g.effect_kos().filter(|k| k.card == e.card && k.action == e.action) else {
        return Vec::new();
    };
    if ctx.recorded_table["effect"]["card"].as_i64() != Some(i64::from(kod.card)) {
        return Vec::new();
    }
    let mut held = Vec::new();
    for (uid, don) in kod.cards {
        let u = i64::from(uid);
        let Some((seat, _, _)) = find_card(ctx.engine_table, u, &["trash"]) else { continue };
        let Some((rs, _, c)) = find_card(ctx.recorded_table, u, &["characters"]) else { continue };
        if rs != seat || c["don"].as_u64() != Some(u64::from(don)) {
            return Vec::new();
        }
        held.push((u, seat, u64::from(don)));
    }
    held
}

/// The engine's table with the cards of [`d083_held`] out of its trash and on the field where the recording has them,
/// their DON!! given to them again: the engine returned it to the cost area rested.
fn with_kod_on_field(ctx: &MatchCtx) -> Value {
    let held = d083_held(ctx);
    let mut out = ctx.engine_table.clone();
    for seat in 0..2 {
        let mine: Vec<&(i64, usize, u64)> = held.iter().filter(|h| h.1 == seat).collect();
        if mine.is_empty() {
            continue;
        }
        let is_held = |c: &Value| card_uid(c).is_some_and(|u| mine.iter().any(|h| h.0 == u));
        let player = &mut out["players"][seat];
        if let Some(trash) = player["trash"].as_array_mut() {
            trash.retain(|c| !is_held(c));
        }
        let mut engine_chars = player["characters"].as_array().cloned().unwrap_or_default().into_iter();
        let mut chars = Vec::new();
        for rc in cards(ctx.recorded_table, seat, "characters") {
            if is_held(rc) {
                chars.push(rc.clone());
            } else if let Some(c) = engine_chars.next() {
                chars.push(c);
            }
        }
        chars.extend(engine_chars);
        player["characters"] = Value::Array(chars);
        let back: u64 = mine.iter().map(|h| h.2).sum();
        if let Some(rested) = player["don_rested"].as_u64() {
            player["don_rested"] = Value::from(rested.saturating_sub(back));
        }
    }
    out
}

/// The recorded `don_cards` with the DON!! the recording gives to the cards of [`d083_held`] back in the cost area,
/// rested, as the engine has them. `None` when D083 holds no card here, or the recording gives one of them another
/// number of DON!!.
pub fn d083_don_cards(ctx: &MatchCtx, don_cards: &Value) -> Option<Value> {
    let held = d083_held(ctx);
    if held.is_empty() {
        return None;
    }
    let mut out = don_cards.clone();
    for seat in 0..2 {
        let list = out.get_mut(seat)?.as_array_mut()?;
        for &(uid, s, don) in &held {
            let on: Vec<&mut Value> = list.iter_mut().filter(|d| s == seat && d["on"].as_i64() == Some(uid)).collect();
            if s == seat && on.len() as u64 != don {
                return None;
            }
            for d in on {
                d["on"] = Value::Null;
                d["rested"] = Value::Bool(true);
            }
        }
    }
    Some(out)
}

/// The sim holds an effect's K.O.s in its `lgo_KOQueue` until the effect ends (`ResolvePendingKOs` 14815, from
/// `ResolveAction` 14891), so at the effect's later decisions the K.O.'d Characters are still on its field with their
/// DON!!, and its later steps may list them. The engine puts them in the trash when their step is done (CR 10-2-1-2,
/// 2-8-3). Excused: those cards on the recorded field ([`LeftOut::KodOnField`]), and a recorded option that picks one of
/// them, unless it is the recorded move.
fn d083(ctx: &MatchCtx) -> bool {
    match &ctx.site {
        Site::LeftOut(LeftOut::KodOnField) => !d083_held(ctx).is_empty(),
        Site::RecordedExtra { action } => {
            let picked = action["card"].as_i64().filter(|_| kind_of(action) == "click");
            picked.is_some_and(|u| d083_held(ctx).iter().any(|h| h.0 == u)) && chosen_of(mv(ctx)) != Some(*action)
        }
        _ => false,
    }
}

// ---------------------------------------------------------------------------------------------
// D084 The sim lets a later step of an effect pick a Character the same effect already K.O.'d

/// Whether, earlier in the effect the recorded table shows, a decision at an earlier step that K.O.s (read from the
/// card's data: `KOCard` or `KOIfCostXOrLess`) recorded a click on `uid`: the recording's own K.O. step took that card.
fn picked_at_an_earlier_ko_step(ctx: &MatchCtx, uid: i64) -> bool {
    let (Some(card), Some(step), Some(e)) =
        (ctx.recorded_table["effect"]["card"].as_i64(), ctx.recorded_table["effect"]["step"].as_u64(), ctx.engine_effect)
    else {
        return false;
    };
    let steps = &actions_of(ctx.db, &e.card_id).get(usize::from(e.action)).map(|a| a.steps.as_slice()).unwrap_or_default();
    let kos = |s: u64| {
        steps.get(s as usize).is_some_and(|st| st.effect.ko_card || st.effect.ko_if_cost_x_or_less > 0)
    };
    ctx.rec.moves[..ctx.index].iter().rev().take_while(|m| m.state["effect"]["card"].as_i64() == Some(card)).any(|m| {
        m.state["effect"]["step"].as_u64().is_some_and(|s| s < step && kos(s))
            && chosen_of(m).is_some_and(|a| kind_of(a) == "click" && a["card"].as_i64() == Some(uid))
    })
}

/// The recorded move itself picks a Character the engine's resolving effect K.O.'d at its own step (one D083 holds),
/// and the recording's earlier K.O. step of that same effect picked that same card, so the sim K.O.'d it too. In the sim
/// the card is still on the field and the later step lists it (EB05-049 Special Hollow gives it +4000, old game 3386 at
/// 77, run 6 game 72 at 66); by the rules it is in the trash and can't be chosen. The game stops there as left the
/// rules. The site is "the recording lists a pick the engine doesn't offer" (the engine refuses it); D083 claims every
/// listing that is not the recorded move, so the recorded-move check is this entry's own.
fn d084(ctx: &MatchCtx) -> bool {
    let Site::RecordedExtra { action } = &ctx.site else { return false };
    let Some(u) = action["card"].as_i64().filter(|_| kind_of(action) == "click") else { return false };
    chosen_of(mv(ctx)) == Some(*action) && d083_held(ctx).iter().any(|h| h.0 == u) && picked_at_an_earlier_ko_step(ctx, u)
}

// ---------------------------------------------------------------------------------------------
// D087 to D089 A "would take damage" replacement (EB05-052 Gloriosa). No recording holds one yet: each matcher is
// written from the sim's code (reports/wave8a-check.md 1.6, 1.7).

fn is_damage_replacement(db: &CardDb, id: &str) -> bool {
    actions_of(db, id).iter().any(|a| a.proc.pre_take_damage)
}

/// The decision before this one pressed `button` at the first step of a "would take damage" replacement: the table of
/// that decision, and the seat of the replacement's owner.
fn damage_replacement_before<'a>(ctx: &'a MatchCtx, button: &str) -> Option<(&'a Value, usize)> {
    let prev = ctx.rec.moves.get(ctx.index.checked_sub(1)?)?;
    let before = &prev.state;
    if !chosen_of(prev).is_some_and(|a| is_button(a, button)) || before["effect"]["step"].as_u64() != Some(0) {
        return None;
    }
    let (seat, _, card) = find_card(before, before["effect"]["card"].as_i64()?, &FIELD)?;
    card["id"].as_str().is_some_and(|id| is_damage_replacement(ctx.db, id)).then_some((before, seat))
}

/// Whether the damage the replacement at decision `index - 1` was asked about is an attack's: the nearest decision
/// before it that pressed `ResolveAttack` or resolved an effect of a card that deals damage is the former. Neither found
/// counts as an attack's, which no entry excuses.
fn an_attacks_damage(ctx: &MatchCtx) -> bool {
    for i in (ctx.index.saturating_sub(6)..ctx.index.saturating_sub(1)).rev() {
        let m = &ctx.rec.moves[i];
        if chosen_of(m).is_some_and(|a| is_button(a, "ResolveAttack")) {
            return true;
        }
        let dealer = m.state["effect"]["card"].as_i64().and_then(|u| find_card(&m.state, u, &AREAS));
        if dealer.is_some_and(|(_, _, c)| {
            c["id"].as_str().is_some_and(|id| actions_of(ctx.db, id).iter().any(|a| a.steps.iter().any(|s| s.effect.deal_damage)))
        }) {
            return false;
        }
    }
    true
}

/// D087: the decision before refused (Cancel) a "would take damage" replacement against an effect's damage (in
/// `Attack_WaitOnCounters` too, unless the damage is the attack's: [`an_attacks_damage`]); here the sim's Life of the
/// replacement's owner is what it was, and the engine dealt the damage: one Life card fewer, or the game won by the other
/// player. `Cancel` in the action states (25610, 25668-25711) ends the action and nothing deals the damage again;
/// CR 8-1-3-4-1 says the damage happens. The game stops there.
fn d087(ctx: &MatchCtx) -> bool {
    if !matches!(ctx.site, Site::WholeDecision) {
        return false;
    }
    let Some((before, seat)) = damage_replacement_before(ctx, "Cancel") else { return false };
    if phase_of(before) == "Attack_WaitOnCounters" && an_attacks_damage(ctx) {
        return false;
    }
    let life = |t: &Value| list(t, seat, "life").len();
    let dealt = match ctx.outcome {
        Some(o) => life(before) == 0 && o.winner.map(Seat::index) == Some(1 - seat),
        None => life(ctx.engine_table) + 1 == life(before),
    };
    life(ctx.recorded_table) == life(before) && dealt
}

/// D088: the recording asks the first step of a "would take damage" replacement the engine isn't asking, and one of the
/// four decisions before used another such replacement of the same player. The sim keeps the second one waiting after the
/// first replaced the damage (`ClearInvalidV3` 34546 has no clause for it; in a battle it is asked after `ResolveNoAttack`),
/// and using it trashes its card for nothing; CR 8-1-3-4-3: once replaced, nothing is left to replace, and the engine
/// drops it. Only the same damage: no other card's effect started between the use and this question, and the engine's
/// Life of that player is the recorded one (both replaced it). The game stops there.
fn d088(ctx: &MatchCtx) -> bool {
    if !matches!(ctx.site, Site::WholeDecision) {
        return false;
    }
    let rt = ctx.recorded_table;
    let Some(uid) = rt["effect"]["card"].as_i64().filter(|_| rt["effect"]["step"].as_u64() == Some(0)) else { return false };
    let Some((seat, _, card)) = find_card(rt, uid, &FIELD) else { return false };
    if !card["id"].as_str().is_some_and(|id| is_damage_replacement(ctx.db, id)) || ctx.engine_effect.is_some_and(|e| i64::from(e.card) == uid) {
        return false;
    }
    let used = (1..=4).filter_map(|k| ctx.index.checked_sub(k)).find_map(|i| {
        let m = ctx.rec.moves.get(i)?;
        let t = &m.state;
        let first = t["effect"]["card"].as_i64().filter(|&u| u != uid)?;
        let (s, _, c) = find_card(t, first, &FIELD)?;
        (chosen_of(m).is_some_and(|a| is_button(a, "UseV3OnPlay"))
            && t["effect"]["step"].as_u64() == Some(0)
            && s == seat
            && c["id"].as_str().is_some_and(|id| is_damage_replacement(ctx.db, id)))
        .then_some((i, first))
    });
    let Some((at, first)) = used else { return false };
    let only_these = ctx.rec.moves[at + 1..ctx.index]
        .iter()
        .all(|m| m.state["effect"]["card"].as_i64().is_none_or(|u| u == uid || u == first));
    let life = |t: &Value| list(t, seat, "life").len();
    only_these && life(ctx.engine_table) == life(rt)
}

/// D089: the decision before used a "would take damage" replacement against an effect's damage while an attack is on
/// (in the Block Step, or in the Counter Step unless the damage is the attack's: [`an_attacks_damage`]), and the sim's
/// attack is over here while the engine's goes on. `EndCombat` ends whatever attack is on in `Attack_BeforeBlocker`,
/// `Attack_WaitOnBlocker` and `Attack_WaitOnCounters` (`ResolveActionAndEndCombat` 14597,
/// `ResolveNoAttackFromAttackerSide`); the card's words end nothing. The game stops there.
fn d089(ctx: &MatchCtx) -> bool {
    if !matches!(ctx.site, Site::WholeDecision) {
        return false;
    }
    let Some((before, _)) = damage_replacement_before(ctx, "UseV3OnPlay") else { return false };
    let counter_step = phase_of(before) == "Attack_WaitOnCounters" && !an_attacks_damage(ctx);
    (counter_step || matches!(phase_of(before), "Attack_WaitOnBlocker" | "Attack_BeforeBlocker"))
        && !before["attacker"].is_null()
        && ctx.recorded_table["attacker"].is_null()
        && !ctx.engine_table["attacker"].is_null()
}

// ---------------------------------------------------------------------------------------------
// D090 is retired (fix round 3): since Zach's ruling of 2026-12-26 the engine asks the [Trigger] of effect damage as the
// sim does, after the dealing effect, of the card in the hand; the used card's place while its [Trigger] runs is D010's.

// ---------------------------------------------------------------------------------------------
// D075 [DON!! xN] is read again after the "DON!! -N" step returned the DON!! it needed

/// The sim goes on to the step after a "DON!! -N" step of an ability that says [DON!! xN], though the
/// DON!! given to its own card no longer number N in the recorded table: the official answer on OP10-069
/// Fighting Fish says there is no K.O. then. The recorded effect is the card's own, at a step after the
/// "DON!! -N" step, and the engine is not at it: the game stops there, as the sim's goes on in a way the
/// rules don't allow.
fn d075(ctx: &MatchCtx) -> bool {
    if !matches!(ctx.site, Site::WholeDecision) {
        return false;
    }
    let t = ctx.recorded_table;
    let (Some(uid), Some(step)) = (t["effect"]["card"].as_i64(), t["effect"]["step"].as_u64()) else { return false };
    if ctx.engine_effect.is_some_and(|e| i64::from(e.card) == uid) {
        return false;
    }
    let Some((_, _, card)) = find_card(t, uid, &FIELD) else { return false };
    let given = card["don"].as_u64().unwrap_or(0);
    card["id"].as_str().is_some_and(|id| {
        actions_of(ctx.db, id).iter().any(|a| {
            a.proc.don_x > 0
                && given < u64::from(a.proc.don_x)
                && a.steps.iter().take(step as usize).any(|s| s.effect.don_minus > 0)
        })
    })
}

// ---------------------------------------------------------------------------------------------
// D077 A passive [Unblockable] is read at the Block Step, the sim reads it at the declaration -----------------

/// At the Block Step one side lists no Blocker and the other lists exactly the defender's ready Blockers, and the attacker
/// has a passive [Unblockable] with a condition that can change between the declaration, where the sim read it once,
/// and the Block Step, where the engine reads it (power, DON!!). An [Unblockable] with no condition (Hancock, Morley,
/// Yamato, Onigumo) can't differ, so a difference with one is the engine's fault and stays one. The engine's own list
/// must agree with its live reading: it lists all the ready Blockers or none.
fn d077(ctx: &MatchCtx) -> bool {
    let action = match &ctx.site {
        Site::EngineExtra { action } | Site::RecordedExtra { action } => *action,
        _ => return false,
    };
    let t = ctx.recorded_table;
    if kind_of(action) != "click" || !t["phase"].as_str().is_some_and(|p| p.contains("Blocker")) {
        return false;
    }
    let Some(attacker) = t["attacker"].as_i64().or_else(|| ctx.engine_table["attacker"].as_i64()) else { return false };
    let Some((_, _, card)) = [t, ctx.engine_table].into_iter().find_map(|table| find_card(table, attacker, &FIELD)) else { return false };
    // The passive's own condition, read from the recorded table at the Block Step as the engine reads it live: the
    // attacker's power against its threshold, its given DON!! against `DonX`. The engine listing every ready Blocker
    // contradicts a reading that is on; the engine listing none contradicts one that is off.
    let (mut changes, mut on) = (false, false);
    if let Some(id) = card["id"].as_str() {
        for a in actions_of(ctx.db, id).iter().filter(|a| a.proc.passive && a.steps.first().is_some_and(|s| s.effect.unblockable)) {
            let power_ok = a.proc.power_x_or_more == 0 || card["power"].as_i64().is_some_and(|n| n >= i64::from(a.proc.power_x_or_more));
            let don_ok = a.proc.don_x == 0 || card["don"].as_i64().is_some_and(|n| n >= i64::from(a.proc.don_x));
            changes |= a.proc.power_x_or_more > 0 || a.proc.don_x > 0;
            on |= power_ok && don_ok;
        }
    }
    if !changes {
        return false;
    }
    // The ready Blockers by the recorded table: the defender's active Characters with a [Blocker] passive in force.
    let Some((seat, _, _)) = find_card(t, attacker, &FIELD) else { return false };
    let ready: std::collections::BTreeSet<i64> = cards(t, 1 - seat, "characters")
        .into_iter()
        .filter(|c| c["rested"] != true && crate::by_text::has_blocker_passive_in_force(ctx, c, 1 - seat))
        .filter_map(card_uid)
        .collect();
    let recorded: std::collections::BTreeSet<i64> = ctx.rec.moves[ctx.index]
        .actions
        .iter()
        .filter(|a| kind_of(a) == "click")
        .filter_map(|a| a["card"].as_i64())
        .collect();
    let engine: std::collections::BTreeSet<i64> = ctx.engine_options.iter().filter_map(|a| if let optcg_core::Action::Pick(u) = a { Some(i64::from(*u)) } else { None }).collect();
    (recorded.is_empty() && engine == ready && !ready.is_empty() && !on) || (engine.is_empty() && recorded == ready && !ready.is_empty() && on)
}

// D076 An Event whose condition the Leader fails: the sim doesn't pay it, the engine does

/// The Leader of the recorded table lacks the type an Event's [Main] asks for. Two shapes of the data. (1) The first
/// step, which pays the Event (OP10-039): the sim lists the Event and, when it is used, skips that step, so the
/// Event stays in the hand with its DON!! active. The pick before this decision used such an Event, and the
/// recorded table still holds it in the hand: the engine paid and trashed it (OP01-089's answer), so the game
/// stops as "left the rules". (2) The [Main]'s own condition (OP08-053): the sim doesn't list the Event, and the
/// engine does; the listing is excused, and a recorded game never presses it.
fn d076(ctx: &MatchCtx) -> bool {
    match &ctx.site {
        Site::WholeDecision => d076_pressed(ctx),
        Site::EngineExtra { action } => d076_listed(ctx, action),
        _ => false,
    }
}

fn d076_pressed(ctx: &MatchCtx) -> bool {
    if ctx.index == 0 {
        return false;
    }
    let prev = &ctx.rec.moves[ctx.index - 1];
    let Some(chosen) = prev.actions.get(prev.chosen).filter(|a| kind_of(a) == "ability") else { return false };
    let (Some(uid), Some(choice)) = (chosen["card"].as_i64(), chosen["choice"].as_u64()) else { return false };
    let before = normalize(&prev.state, ctx.rec.version);
    let Some((seat, _, card)) = find_card(&before, uid, &["hand"]) else { return false };
    let Some(def) = card["id"].as_str().and_then(|id| ctx.db.idx(id)).map(|i| ctx.db.def(i)) else { return false };
    let Some(first) = def.actions.get(choice as usize).filter(|a| !a.proc.trigger).and_then(|a| a.steps.first()) else { return false };
    def.kind == optcg_cards::CardKind::Event
        && first.effect.trash_self
        && !first.details.leader_category_required.is_empty()
        && !leader_has_category(ctx, &before, seat, &first.details.leader_category_required)
        && find_card(ctx.recorded_table, uid, &["hand"]).is_some()
}

fn d076_listed(ctx: &MatchCtx, action: &Value) -> bool {
    let (Some(uid), Some(choice)) = (action["card"].as_i64(), action["choice"].as_u64()) else { return false };
    if kind_of(action) != "ability" {
        return false;
    }
    let t = ctx.recorded_table;
    let Some((seat, _, card)) = find_card(t, uid, &["hand"]) else { return false };
    let Some(def) = card["id"].as_str().and_then(|id| ctx.db.idx(id)).map(|i| ctx.db.def(i)) else { return false };
    let Some(act) = def.actions.get(choice as usize).filter(|a| !a.proc.trigger) else { return false };
    // The sim refuses the Event for the Leader's type only when its cost is covered: without the DON!! the
    // engine's listing is its own slip, not this entry's.
    let need = u64::from(def.cost.max(0) as u8).max(act.steps.first().map_or(0, |s| u64::from(s.effect.don_tap)));
    def.kind == optcg_cards::CardKind::Event
        && !act.proc.leader_category_required.is_empty()
        && !leader_has_category(ctx, t, seat, &act.proc.leader_category_required)
        && t["players"][seat]["don_active"].as_u64().unwrap_or(0) >= need
}

// ---------------------------------------------------------------------------------------------
// D045 A cost gift until the end of the opponent's next turn is dropped at its owner's end of turn

/// The sim zeroes `iCostChangeToOppEnd` of a Character at its owner's end of turn when a cost change
/// "during this turn" is on it too (OP16-087 Shinobu's +20 on a [Kouzuki Momonosuke]); the engine
/// keeps the gift. In the other player's turn the Momonosuke's engine cost is then higher than the
/// recorded one, by what the gifts were. Only that: in the owner's turn before, the owner's own
/// OP16-087 took effect and the owner's own cards that give a cost until the opponent's turn end took
/// effect (their amounts are what the sim lost), the turn and its player are the same in both tables,
/// the Character is a Kouzuki Momonosuke of the player whose turn it isn't, its engine cost is higher
/// by some of those amounts added up and no other number, and with that cost taken as recorded the
/// tables are equal. An engine that keeps Shinobu's 20 too long is 20 more, which no gift makes.
fn d045(ctx: &MatchCtx) -> bool {
    if !matches!(ctx.site, Site::Table) {
        return false;
    }
    let (rt, et) = (ctx.recorded_table, ctx.engine_table);
    let Some(turn_player) = rt["turn_player"].as_u64().map(|s| s as usize).filter(|&s| s < 2) else { return false };
    let Some(turn) = rt["turn"].as_i64() else { return false };
    if rt["turn"] != et["turn"] || rt["turn_player"] != et["turn_player"] || et == rt {
        return false;
    }
    let owner = 1 - turn_player;
    let (mut shinobu, mut gifts): (Vec<i64>, Vec<(i64, i64)>) = (Vec::new(), Vec::new());
    let mut declined: Vec<i64> = Vec::new();
    for m in ctx.rec.moves.iter().take(ctx.index + 1) {
        let st = &m.state;
        if st["turn"].as_i64() != Some(turn - 1) {
            continue;
        }
        let Some(uid) = st["effect"]["card"].as_i64().filter(|&u| usize::from(u < 0) == owner) else { continue };
        // A question answered with Cancel gave nothing: the +20 or the gift never came.
        if m.actions.get(m.chosen).is_some_and(|a| is_button(a, "Cancel")) {
            declined.push(uid);
        }
        let Some(id) = find_card(st, uid, &AREAS).and_then(|(_, _, c)| c["id"].as_str().map(str::to_owned)) else { continue };
        if id == "OP16-087" {
            shinobu.push(uid);
        }
        let given = actions_of(ctx.db, &id)
            .iter()
            .flat_map(|a| &a.steps)
            .map(|s| i64::from(s.effect.change_cost_to_opp_end))
            .find(|&n| n != 0);
        if let Some(n) = given.filter(|_| !gifts.iter().any(|g| g.0 == uid)) {
            gifts.push((uid, n));
        }
    }
    shinobu.retain(|u| !declined.contains(u));
    gifts.retain(|g| !declined.contains(&g.0));
    if shinobu.is_empty() || gifts.is_empty() {
        return false;
    }
    let sums: Vec<i64> = (1..1u32 << gifts.len())
        .map(|mask| gifts.iter().enumerate().filter(|(i, _)| mask >> i & 1 == 1).map(|(_, g)| g.1).sum())
        .collect();
    let mut adjusted = et.clone();
    let mut changed = false;
    if let Some(chars) = adjusted["players"][owner]["characters"].as_array_mut() {
        for c in chars {
            let (Some(id), Some(uid), Some(cost)) = (c["id"].as_str().map(str::to_owned), card_uid(c), c["cost"].as_i64()) else {
                continue;
            };
            let named = ctx.db.idx(&id).is_some_and(|i| ctx.db.def(i).name == "Kouzuki Momonosuke");
            let recorded = find_card(rt, uid, &FIELD).and_then(|(_, _, r)| r["cost"].as_i64());
            if named && let Some(r) = recorded.filter(|r| sums.contains(&(cost - r))) {
                c["cost"] = r.into();
                changed = true;
            }
        }
    }
    changed && adjusted == *rt
}

// ---------------------------------------------------------------------------------------------
// D011 The order question lists effects that can't go first

fn d011(ctx: &MatchCtx) -> bool {
    match &ctx.site {
        Site::RecordedExtra { action } => d011_situation(ctx, action),
        Site::NoEffectPick => d011_press_ignored(ctx),
        _ => false,
    }
}

/// The recording lists a click on a waiting effect that the engine's order question doesn't.
fn d011_situation(ctx: &MatchCtx, action: &Value) -> bool {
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

/// The pick here presses such a click, and the sim ignores the press ("wrong stack order", 22314):
/// the next decision says it changed nothing and its table is this one.
fn d011_press_ignored(ctx: &MatchCtx) -> bool {
    let m = mv(ctx);
    m.actions.get(m.chosen).is_some_and(|chosen| d011_situation(ctx, chosen))
        && ctx.rec.moves.get(ctx.index + 1).is_some_and(|n| n.last_noop == Some(true))
        && later_table(ctx, 1) == Some(normalize(&m.state, ctx.rec.version))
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
    let Some((seat, area, card)) = find_card(t, uid, &AREAS) else { return false };
    let left_for_both = ctx.engine_effect.is_none()
        && ctx.engine_table["effect"].is_null()
        && find_card(ctx.engine_table, uid, &AREAS).is_some_and(|(s, a, _)| (s, a) == (seat, area));
    left_for_both
        && same_players(ctx)
        && card["id"]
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
/// areas that is in the same area in both tables, so that the mark isn't compared there. Where in
/// the area it lies doesn't matter: the place is compared by itself (D010 may move a used
/// [Trigger] card in front of it). The cards an effect is looking at (`shown`) are in the deck, so
/// the same goes for them.
pub fn with_recorded_off_field_sick(recorded: &Value, engine: &Value) -> Value {
    let mut out = engine.clone();
    for seat in 0..2 {
        for zone in OFF_FIELD {
            let rec = cards(recorded, seat, zone);
            let of = |e: &Value| card_uid(e).and_then(|uid| rec.iter().copied().find(|r| card_uid(r) == Some(uid)));
            let eng = &mut out["players"][seat][zone];
            let slots: Vec<&mut Value> = match eng {
                Value::Array(a) => a.iter_mut().collect(),
                Value::Null => Vec::new(),
                one => vec![one],
            };
            for e in slots {
                if let Some(r) = of(e) {
                    copy_sick(r, e);
                }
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
        || !in_trigger_phase(ctx.recorded_table)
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
pub(crate) fn prompt_span(ctx: &MatchCtx, saver: i64) -> usize {
    ctx.rec.moves[ctx.index..]
        .iter()
        .take_while(|m| m.state["effect"]["card"].as_i64() == Some(saver))
        .count()
}

pub(crate) fn chosen_of(m: &crate::load::RecordedMove) -> Option<&Value> {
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
    let (saver, seat, card) = replacement_prompt(ctx)?;
    Some((saver, seat, card, prompt_span(ctx, saver)))
}

/// The card `saver`, off the field now, when it was on the field at the decision before and a replacement of another card
/// ran there with the pick of this very card (OP15-052 sends one of the owner's Characters to the deck bottom): that
/// replacement took it away. A card that was K.O.'d before its own prompt is not this.
fn left_after_it_was_queued<'a>(ctx: &'a MatchCtx, saver: i64) -> Option<(usize, &'static str, &'a Value)> {
    let before = ctx.index.checked_sub(1).and_then(|p| ctx.rec.moves.get(p))?;
    let other = before.state["effect"]["card"].as_i64().filter(|&u| u != saver)?;
    let ran = find_card(&before.state, other, &FIELD)
        .and_then(|(_, _, c)| c["id"].as_str())
        .is_some_and(|id| is_replacement_card(ctx.db, id))
        && chosen_of(before).is_some_and(|a| kind_of(a) == "click" && a["card"].as_i64() == Some(saver));
    (ran && find_card(&before.state, saver, &FIELD).is_some()).then_some(())?;
    find_card(ctx.recorded_table, saver, &AREAS)
}

/// `recorded_replacement` without the decisions it lasts, which the decisions after it say.
fn replacement_prompt<'a>(ctx: &'a MatchCtx) -> Option<(i64, usize, &'a Value)> {
    let t = ctx.recorded_table;
    let saver = t["effect"]["card"].as_i64()?;
    // The replacement's card may have left the field since the sim queued it: the first replacement of the same
    // removal sent it to the deck bottom (OP15-052 Leo, run 5 game 23 at decision 52), and the sim still asks it.
    let (seat, _, card) = find_card(t, saver, &FIELD).or_else(|| left_after_it_was_queued(ctx, saver))?;
    let id = card["id"].as_str()?;
    let engine_runs_it = ctx.engine_effect.is_some_and(|e| i64::from(e.card) == saver);
    (is_replacement_card(ctx.db, id) && actor_of(t) == seat && !engine_runs_it).then_some((saver, seat, card))
}

/// The cards that ask for cards from the hand "instead", and how many.
/// Kyo, whose replacement covers an ally: the sim's save queue lists the waiting Character in the prompt's
/// targets. (Crocodile & Mihawk has an own replacement too, which `own_hand_price` lets through for his own removal;
/// he stays here for an ally's.)
const D016_CARDS: [&str; 2] = ["OP17-045", "ST25-003"];

/// A card whose own replacement ("this Character would be ... instead") has a price of cards from the
/// hand: Vista, Borsalino, Little Oars Jr. and the rest. The sim's save queue holds nothing for an own
/// replacement (it goes through `QueueUpV3ActionPreRemoval`), so the prompt lists no waiting Character.
fn own_hand_price(db: &CardDb, id: &str) -> bool {
    actions_of(db, id).iter().any(|a| {
        let p = &a.proc;
        let own = p.pre_trash
            || p.pre_bounce
            || p.pre_deck_bottom
            || p.pre_send_to_top_life
            || p.pre_send_to_bottom_life
            || p.pre_ko_effect_only
            || p.pre_ko;
        own && a.steps.first().and_then(|s| s.targets.first()).is_some_and(|t| t.hand_card && t.friendly_only)
    })
}

/// A card whose replacement for its owner's Characters ("If your Character ... would be removed ... instead") has a price of
/// cards from the hand, found by its data as the own ones are (OP15-090 Perona: "trash 1 card from your hand instead").
fn ally_hand_price(db: &CardDb, id: &str) -> bool {
    actions_of(db, id).iter().any(|a| {
        let p = &a.proc;
        let ally = p.pre_ally_trash
            || p.pre_ally_bounce
            || p.pre_ally_deck_bottom
            || p.pre_ally_send_to_top_life
            || p.pre_ally_send_to_bottom_life
            || p.pre_ally_ko_effect_only;
        ally && a.steps.first().and_then(|s| s.targets.first()).is_some_and(|t| t.hand_card && t.friendly_only)
    })
}

/// How many hand cards the first step of the card's replacement asks for.
fn replacement_cost(db: &CardDb, id: &str) -> usize {
    actions_of(db, id)
        .iter()
        .find(|a| a.proc.is_replacement())
        .and_then(|a| a.steps.first())
        .and_then(|s| s.targets.first())
        .map_or(0, |t| usize::from(t.target_count))
}

/// Kyo's or Crocodile & Mihawk's prompt at a removal by the opponent's effect, its owner holding
/// fewer cards than it asks for, ended by Cancel.
fn d016(ctx: &MatchCtx) -> bool {
    let Some((saver, seat, card, span)) = recorded_replacement(ctx) else { return false };
    let Some(before) = replacement_run(ctx, saver, seat).before.map(|m| &m.state) else { return false };
    // The seat of the effect that removes the card; in a battle (no effect before the prompt) the turn
    // player's, who attacks.
    let remover = before["effect"]["card"]
        .as_i64()
        .and_then(|u| find_card(before, u, &AREAS))
        .map(|(s, _, _)| s)
        .or_else(|| before["effect"].is_null().then(|| before["turn_player"].as_u64().map(|s| s as usize)).flatten());
    let Some(last) = ctx.index.checked_add(span).and_then(|end| end.checked_sub(1)).filter(|_| span > 0) else {
        return false;
    };
    let ended_by_cancel = chosen_of(&ctx.rec.moves[last]).is_some_and(|a| is_button(a, "Cancel"));
    let own = card["id"].as_str().is_some_and(|id| own_hand_price(ctx.db, id));
    let hand_short = card["id"].as_str().is_some_and(|id| {
        (D016_CARDS.contains(&id) || own || ally_hand_price(ctx.db, id)) && list(ctx.recorded_table, seat, "hand").len() < replacement_cost(ctx.db, id)
    }) && (own || covered_waiting(ctx, saver, seat) > 0);
    let nothing_to_rest = card["id"].as_str().is_some_and(|id| no_card_to_rest(ctx, seat, id));
    let fewer_to_rest = card["id"].as_str().is_some_and(|id| fewer_to_rest_than_asked(ctx.db, id, ctx.recorded_table, seat));
    (hand_short || nothing_to_rest || fewer_to_rest) && remover == Some(1 - seat) && ended_by_cancel
}

/// The card's own replacement rests one of its owner's Leader or Stage cards by name ("rest 1 of your
/// [Fish-Man Island] or your [Shirahoshi] Leader instead", OP11-110 Fukaboshi), and the recorded table has
/// no active card of the owner's Leader or Stage area with one of those names.
fn no_card_to_rest(ctx: &MatchCtx, seat: usize, id: &str) -> bool {
    let Some(first) = actions_of(ctx.db, id).iter().find(|a| a.proc.pre_ko).and_then(|a| a.steps.first()) else {
        return false;
    };
    let Some(target) = first.targets.first().filter(|t| {
        first.effect.rest && t.friendly_only && t.active_only && t.leader && t.stage_card && !t.only_names.is_empty()
    }) else {
        return false;
    };
    let t = ctx.recorded_table;
    let named = |c: &&Value| {
        c["rested"] != true
            && c["id"].as_str().and_then(|id| ctx.db.idx(id)).is_some_and(|i| target.only_names.contains(&ctx.db.def(i).name))
    };
    let mut areas = [&t["players"][seat]["leader"]].into_iter().chain(list(t, seat, "stage").iter());
    !areas.any(|c| named(&c))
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
// D026 The battle goes on after an attacker trashed itself for its own [When Attacking] effect

/// The recording is in a battle whose attacker lies in its owner's trash, trashed by the card's own
/// [When Attacking] effect, and the engine has ended the battle. The attacker is OP13-053, whose
/// step trashes a Character of its owner's, and it lies in its owner's trash in the engine's table
/// too, which is the same as the recorded one but for the battle. The replay stops there.
fn d026(ctx: &MatchCtx) -> bool {
    let (t, e) = (ctx.recorded_table, ctx.engine_table);
    if !matches!(ctx.site, Site::WholeDecision) || !e["attacker"].is_null() || !same_players(ctx) {
        return false;
    }
    let Some(uid) = t["attacker"].as_i64() else { return false };
    if find_card(t, uid, &FIELD).is_some() {
        return false;
    }
    let (Some((seat, _, card)), Some((engine_seat, _, _))) = (find_card(t, uid, &["trash"]), find_card(e, uid, &["trash"])) else {
        return false;
    };
    seat == engine_seat
        && card["id"].as_str().is_some_and(|id| {
            D026_CARDS.contains(&id)
                && actions_of(ctx.db, id).iter().any(|a| {
                    a.proc.on_attack
                        && a.steps.iter().any(|s| {
                            s.effect.trash_card && s.targets.iter().any(|t| t.friendly_only && t.deployed_character)
                        })
                })
        })
}

const D026_CARDS: [&str; 1] = ["OP13-053"];

// ---------------------------------------------------------------------------------------------
// D027 A step that must be done in full, with fewer cards than it asks for

/// The most cards slot 0 of step `step` of the card asks for, when the step is no price (CR 1-3-2
/// lets the engine do it with the cards there are): the data marks it required, with no Cancel, and
/// the action asked no "use this?" before it.
fn short_step_count(db: &CardDb, id: &str, step: usize) -> Option<usize> {
    actions_of(db, id)
        .iter()
        .filter(|a| a.steps[..step.min(a.steps.len())].iter().all(|s| !s.details.confirm_action))
        .filter_map(|a| a.steps.get(step))
        .filter(|s| s.details.required && s.details.no_cancel)
        .filter_map(|s| s.targets.first())
        .filter(|t| !t.auto_self && !t.auto_all_matching_targets && !t.auto_copy_previous_targets)
        .map(|t| usize::from(t.target_count))
        .filter(|&n| n >= 2)
        .max()
}

/// `table` without the cards `uids` in any area of any player.
fn without_cards(table: &Value, uids: &[i64]) -> Value {
    let mut out = table.clone();
    if let Some(players) = out["players"].as_array_mut() {
        for player in players {
            for zone in AREAS {
                if let Some(cards) = player[zone].as_array_mut() {
                    cards.retain(|c| !card_uid(c).is_some_and(|u| uids.contains(&u)));
                }
            }
        }
    }
    out
}

/// The move before pressed the button that ends the choice of a step that must be done in full
/// (OP12-046 Zephyr and OP11-083 Caribou, "Trash 2 cards from your hand") with fewer cards chosen
/// than it asks for, and the cards chosen are in the recorded hand, which the sim's step left alone,
/// and in the engine's trash or deck, where the engine put them. Everything else in the two tables
/// is the same. The replay stops there.
fn d027(ctx: &MatchCtx) -> bool {
    if !matches!(ctx.site, Site::WholeDecision) || ctx.index == 0 {
        return false;
    }
    let before = &ctx.rec.moves[ctx.index - 1];
    if chosen_of(before).is_none_or(|a| kind_of(a) != "button") {
        return false;
    }
    let before_table = normalize(&before.state, ctx.rec.version);
    let (Some(uid), Some(step)) = (before_table["effect"]["card"].as_i64(), before_table["effect"]["step"].as_u64()) else {
        return false;
    };
    let Some((seat, _, card)) = find_card(&before_table, uid, &AREAS) else { return false };
    let Some(asked) = card["id"].as_str().and_then(|id| short_step_count(ctx.db, id, step as usize)) else {
        return false;
    };
    let actor = actor_of(&before_table);
    let engine_hand: Vec<i64> = list(ctx.engine_table, actor, "hand").iter().filter_map(card_uid).collect();
    let left_in_hand: Vec<i64> = list(ctx.recorded_table, actor, "hand")
        .iter()
        .filter_map(card_uid)
        .filter(|u| !engine_hand.contains(u))
        .collect();
    let chosen: Vec<i64> = before_table["effect"]["targets"].as_array().map_or_else(Vec::new, |t| t.iter().filter_map(Value::as_i64).collect());
    seat == actor
        && !left_in_hand.is_empty()
        && left_in_hand.len() < asked
        && left_in_hand.iter().all(|u| chosen.contains(u) && find_card(ctx.engine_table, *u, &["trash", "deck"]).is_some())
        && without_cards(ctx.recorded_table, &left_in_hand) == without_cards(&engine_as_compared(ctx), &left_in_hand)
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
    if !battle_over || !in_trigger_phase(et) {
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

// ---------------------------------------------------------------------------------------------
// D024 The trash cards past the tenth of a choice list are face down

/// How many cards of a choice list the sim's trash view shows face up (`iTopDeckMax`).
const TRASH_VIEW_PAGE: usize = 10;

/// The cards of the recorded choice list past its first ten, which must all be trash cards.
fn overflow_uids(recorded: &Value) -> Vec<i64> {
    let shown = recorded["shown"].as_array().map_or(&[][..], Vec::as_slice);
    shown.iter().skip(TRASH_VIEW_PAGE).filter_map(card_uid).collect()
}

/// `engine` with the trash cards past the tenth of the recorded choice list face down, in the
/// trash and in the list itself.
pub fn with_overflow_face_down(recorded: &Value, engine: &Value) -> Value {
    let mut out = engine.clone();
    let overflow = overflow_uids(recorded);
    for seat in 0..2 {
        if let Some(trash) = out["players"][seat]["trash"].as_array_mut() {
            for c in trash.iter_mut().filter(|c| card_uid(c).is_some_and(|u| overflow.contains(&u))) {
                c["face_up"] = false.into();
            }
        }
    }
    if let Some(shown) = out["shown"].as_array_mut() {
        for c in shown.iter_mut().filter(|c| card_uid(c).is_some_and(|u| overflow.contains(&u))) {
            c["face_up"] = false.into();
        }
    }
    out
}

/// A choice list of more than 10 trash cards, with every card past the tenth face down in the
/// recorded trash and in the list.
fn d024(ctx: &MatchCtx) -> bool {
    if !matches!(ctx.site, Site::LeftOut(LeftOut::TrashOverflow)) {
        return false;
    }
    let overflow = overflow_uids(ctx.recorded_table);
    !overflow.is_empty()
        && overflow.iter().all(|&u| {
            find_card(ctx.recorded_table, u, &["trash"]).is_some_and(|(_, _, c)| c["face_up"] == false)
        })
        && ctx.recorded_table["shown"].as_array().is_some_and(|shown| {
            shown.iter().skip(TRASH_VIEW_PAGE).all(|c| c["face_up"] == false)
        })
}

// ---------------------------------------------------------------------------------------------
// D025 A price that can't be paid in full: cards from the top of the deck, DON!! to return

/// The recording lists a Main effect, or a [Counter] Event of the hand, whose price trashes more
/// cards from the deck or the hand than its owner holds, or returns more DON!! than the owner's field has, in
/// the recorded table and in the engine's alike; the engine doesn't. A pick of it that the sim
/// opens and the player cancels, with nothing changed, is skipped with the Cancel. Questions the
/// sim asks for an [On Play] or [When Attacking] price it can't pay are not excused, and a pick
/// that pays it ends the replay as "left the rules" (the follow stops it).
fn d025(ctx: &MatchCtx) -> bool {
    match &ctx.site {
        Site::RecordedExtra { action } | Site::Forbidden { action } => d025_situation(ctx, action),
        Site::NoEffectPick => d025_opened_and_cancelled(ctx),
        Site::RecordedOnly => d025_unpaid_event(ctx),
        _ => false,
    }
}

/// An Event whose price can't be paid is used for nothing (CR 8-5-2): the engine pays its cost, trashes it
/// and ends it, where the sim opens the effect at the price and asks (Cancel, and the "use" button where the
/// price is a "use this?"). The question is the owner's own, about an Event of the hand, with nothing chosen
/// yet, and its price can't be paid in the recorded table, which is counted here from the card's data (DON!!
/// to return, cards from the top of the deck, cards from the hand). The question and its answer are skipped.
/// A player who pays part of it leaves the table different from the engine's, which the replay then fails on.
fn d025_unpaid_event(ctx: &MatchCtx) -> bool {
    let t = ctx.recorded_table;
    let (Some(uid), Some(step)) = (t["effect"]["card"].as_i64(), t["effect"]["step"].as_u64()) else { return false };
    if ctx.engine_effect.is_some_and(|e| i64::from(e.card) == uid) || t["effect"]["targets"].as_array().is_none_or(|x| !x.is_empty()) {
        return false;
    }
    let options = &mv(ctx).actions;
    let asking = !options.is_empty()
        && options.len() <= 2
        && options.iter().any(|a| is_button(a, "Cancel"))
        && options.iter().all(|a| is_button(a, "Cancel") || is_button(a, "UseV3OnPlay"));
    let Some((seat, _, card)) = find_card(t, uid, &AREAS) else { return false };
    let Some(def) = card["id"].as_str().and_then(|id| ctx.db.idx(id)).map(|i| ctx.db.def(i)) else { return false };
    if !asking || def.kind != optcg_cards::CardKind::Event || actor_of(t) != seat {
        return false;
    }
    // The recorded effect is in the ability the phase says: a [Main] in the Main Phase (the one the pick before it
    // opened, if that pick is the card's own press), a [Counter] in the Counter Step. Any other phase, a [Trigger]
    // question among them, is another ability, whose price this entry doesn't read.
    let main = phase_of(t) == "PlayerTurn_Action";
    if !main && phase_of(t) != "Attack_WaitOnCounters" {
        return false;
    }
    let pressed = ctx.index.checked_sub(1).and_then(|i| ctx.rec.moves.get(i)).and_then(|m| m.actions.get(m.chosen));
    let own = pressed.filter(|a| kind_of(a) == "ability" && a["card"].as_i64() == Some(uid)).and_then(|a| a["choice"].as_u64());
    let (deck, hand) = (list(t, seat, "deck").len(), list(t, seat, "hand").len());
    let don = |key: &str| t["players"][seat][key].as_u64().unwrap_or(0) as usize;
    let given: usize = cards(t, seat, "leader").into_iter().chain(cards(t, seat, "characters")).map(|c| c["don"].as_u64().unwrap_or(0) as usize).sum();
    let (active, rested) = (don("don_active"), don("don_rested"));
    let step = step as usize;
    def.actions
        .iter()
        .enumerate()
        .filter(|(n, a)| if main { a.proc.activate_main && own.is_none_or(|k| k == *n as u64) } else { a.proc.counter && !a.proc.trigger })
        .map(|(_, a)| a)
        .any(|a| {
        (step..(step + 2).min(a.steps.len())).any(|i| {
            let s = &a.steps[i];
            let pool = s.targets.first().map_or(0, |t| match (t.don_area_card, t.active_only, t.rested_only) {
                (false, ..) => 0,
                (_, true, _) => active,
                (_, _, true) => rested,
                _ => active + rested,
            }) + s.targets.first().filter(|t| t.attached_don && !t.rested_only).map_or(0, |_| given);
            data_mill_price(a, i) > deck || data_hand_price(a, i) > hand || s.effect.don_minus > 0 && usize::from(s.effect.don_minus) > pool
        })
    })
}

/// The pick here is one `d025_situation` names, and the next decision asks only for Cancel and
/// takes it.
fn d025_opening_cancelled(ctx: &MatchCtx) -> bool {
    let cancelled = ctx.rec.moves.get(ctx.index + 1).is_some_and(|next| {
        next.state["effect"].is_object()
            && next.actions.len() == 1
            && is_button(&next.actions[0], "Cancel")
            && next.chosen == 0
    });
    let chosen = mv(ctx).actions.get(mv(ctx).chosen);
    cancelled && chosen.is_some_and(|c| d025_situation(ctx, c))
}

/// An opening that is cancelled and leaves the table as it was is skipped with its Cancel. An effect
/// whose first step spent the card (EB05-040, OP09-079 trash themselves first) leaves a different
/// table, and the sim's game has gone on with part of the price paid: that is "left the rules".
/// Not `last_noop`: closing the opened effect is a change to the sim's own signature, though the
/// table is what it was. The table is what a replay compares, taken as the recording has it (the
/// compared table may have had an entry's left-out marks put back).
fn d025_opened_and_cancelled(ctx: &MatchCtx) -> bool {
    d025_opening_cancelled(ctx) && later_table(ctx, 2) == Some(normalize(&mv(ctx).state, ctx.rec.version))
}

/// The cards from the top of the deck that step `i` of the ability trashes as a price, counted from
/// the number in the card's data and read here, not by the engine's own rule: the step asks "use
/// this?", follows a step that only asks, or is the jump of a choice, and it doesn't end its
/// branch (EB06-024's "you trash 3 cards").
fn data_mill_price(a: &optcg_cards::v3::Action, i: usize) -> usize {
    let step = &a.steps[i];
    let asked = step.details.confirm_action
        || i > 0 && a.steps[i - 1].details.confirm_action && a.steps[i - 1].effect == optcg_cards::v3::Effect::default();
    let chosen = a.steps[..i].iter().any(|s| s.effect.choices.iter().any(|c| usize::from(c.jump_to_step) == i));
    if (asked || chosen) && !step.details.end_after_step { usize::from(step.effect.mill_deck) } else { 0 }
}

/// The cards from the hand that step `i` trashes as the second part of a "DON!! -N" price: the
/// step right after a "DON!! -N" step trashes cards of the owner's hand, as many as its target
/// says. Read here from the data, not by the engine's own rule.
fn data_hand_price(a: &optcg_cards::v3::Action, i: usize) -> usize {
    let after_don = i > 0 && a.steps[i - 1].effect.don_minus > 0;
    let step = &a.steps[i];
    match step.targets.first() {
        Some(t) if after_don && step.effect.trash_card && t.hand_card && t.friendly_only => usize::from(t.target_count.max(1)),
        _ => 0,
    }
}

/// The recorded decision's `action` uses a card whose price `table` can't pay. Counted by this
/// entry alone, from the numbers in the card's data and the table's cards, DON!! and deck, so that
/// a wrong rule of the engine can't hide behind it.
fn d025_short_in(ctx: &MatchCtx, table: &Value, action: &Value) -> bool {
    let counter = kind_of(action) == "click"
        && phase_of(ctx.recorded_table) == "Attack_WaitOnCounters"
        && ctx.recorded_table["effect"].is_null()
        && ctx.engine_table["effect"].is_null();
    let listed = matches!(kind_of(action), "ability" | "deploy") && phase_of(ctx.recorded_table) == "PlayerTurn_Action";
    if !counter && !listed {
        return false;
    }
    let Some((seat, area, card)) = action["card"].as_i64().and_then(|uid| find_card(table, uid, &AREAS)) else {
        return false;
    };
    let Some(def) = card["id"].as_str().and_then(|id| ctx.db.idx(id)).map(|i| ctx.db.def(i)) else {
        return false;
    };
    // An Event may be used when its price can't be paid, or its condition isn't met, and nothing happens
    // (CR 8-5-2): no Event is a case of a price. Playing a Character or a Stage from the hand has no price
    // of an ability either.
    if def.kind == optcg_cards::CardKind::Event || counter && area != "hand" || kind_of(action) == "deploy" {
        return false;
    }
    let deck = list(table, seat, "deck").len();
    let hand = list(table, seat, "hand").len() - usize::from(area == "hand");
    let don = |key: &str| table["players"][seat][key].as_u64().unwrap_or(0) as usize;
    let given: usize = cards(table, seat, "leader")
        .into_iter()
        .chain(cards(table, seat, "characters"))
        .map(|c| c["don"].as_u64().unwrap_or(0) as usize)
        .sum();
    let (active, rested) = (don("don_active"), don("don_rested"));
    let rested_on_field = matches!(area, "leader" | "characters" | "stage") && card["rested"] == true;
    def.actions
        .iter()
        .filter(|a| if counter { a.proc.counter } else { a.proc.activate_main })
        .any(|a| {
            (0..a.steps.len()).any(|i| {
                let step = &a.steps[i];
                let pool = step.targets.first().map_or(0, |t| match (t.don_area_card, t.active_only, t.rested_only) {
                    (false, ..) => 0,
                    (_, true, _) => active,
                    (_, _, true) => rested,
                    _ => active + rested,
                }) + step.targets.first().filter(|t| t.attached_don && !t.rested_only).map_or(0, |_| given);
                data_mill_price(a, i) > deck
                    || i == 0 && data_trash_short(ctx, a, table, seat)
                    || data_hand_price(a, i) > hand
                    || step.effect.don_minus > 0 && usize::from(step.effect.don_minus) > pool
                    // "rest this card" as the price, with no [Active] needed by the data: a card
                    // that is rested can't pay it (OP07-058 Isle of Women).
                    || step.effect.rest_self && !a.proc.active && rested_on_field
            })
        })
}

/// A look into the trash that is the price (the second widening of 2026-12-20): an [Activate: Main]
/// whose first step looks into the trash and whose next step that is required, with full targets and
/// a way out, sends cards of it to the bottom of the deck. It takes as many as `TopDeckCountOrMore` or
/// its first target's count, and `seat`'s trash in `table` holds fewer cards of the kind the look names
/// (its categories and colours; a look that names anything else is not counted, so nothing is excused
/// that this can't read). Read here from the data and the table, not by the engine's rule.
fn data_trash_short(ctx: &MatchCtx, a: &optcg_cards::v3::Action, table: &Value, seat: usize) -> bool {
    if !a.proc.activate_main || !a.steps.first().is_some_and(|s| s.effect.start_top_deck_from_trash) {
        return false;
    }
    let Some(price) = a.steps.iter().skip(1).find(|s| {
        s.details.required && !s.details.no_cancel && !s.details.full_targets_required.is_empty() && s.effect.send_to_deck_bottom
    }) else {
        return false;
    };
    let need = price.targets.first().map_or(0, |t| usize::from(t.target_count)).max(usize::from(price.details.top_deck_count_or_more));
    let look = a.steps[0].targets.first();
    if let Some(t) = look {
        let plain = t.cost_or_less == 0
            && t.cost_or_more == 0
            && t.original_cost_or_less == 0
            && t.power_x_or_less == 0
            && t.power_x_or_more == 0
            && t.only_names.is_empty()
            && t.not_names.is_empty()
            && t.name_overrides.is_empty()
            && t.only_types.is_empty()
            && !t.has_trigger
            && !t.not_self;
        if !plain {
            return false;
        }
    }
    let held = list(table, seat, "trash")
        .iter()
        .filter(|c| {
            let Some(def) = c["id"].as_str().and_then(|id| ctx.db.idx(id)).map(|i| ctx.db.def(i)) else { return false };
            look.is_none_or(|t| {
                (t.only_categories.is_empty() || t.only_categories.iter().any(|k| def.categories.contains(k)))
                    && (t.only_colors.is_empty() || def.colors.iter().any(|&col| t.only_colors.contains(&(col as u8))))
            })
        })
        .count();
    held < need
}

/// The Leader of `seat` in `table` has one of the categories (types) of the list.
fn leader_has_category(ctx: &MatchCtx, table: &Value, seat: usize, categories: &[u16]) -> bool {
    cards(table, seat, "leader")
        .first()
        .and_then(|l| l["id"].as_str())
        .and_then(|id| ctx.db.idx(id))
        .is_some_and(|i| categories.iter().any(|c| ctx.db.def(i).categories.contains(c)))
}

/// Short in the recorded table and in the engine's: the engine counts what the recording counts, so
/// that its refusal is the entry's and not a difference of the tables.
fn d025_situation(ctx: &MatchCtx, action: &Value) -> bool {
    d025_short_in(ctx, ctx.recorded_table, action) && d025_short_in(ctx, ctx.engine_table, action)
}

// ---------------------------------------------------------------------------------------------
// D028 A price in DON!! is paid in full: the sim's Select button after the first DON!!

/// The recording lists the button the sim shows once nothing is left to pick for a "DON!! -N" price
/// (`SelectAttachedDon`) while the engine's price asks for the rest
/// of its DON!!. The same entry stops a replay that presses it. It reads the sim's own conditions
/// (`PopulateV3Choice` 33142 to 33163): a price with full targets shows the button only when it has
/// no way out (a DON!! was returned, or the step says `NoCancel`) and none of the DON!! it scans is
/// left, and a price that is only required shows it whenever targets remain.
fn d028(ctx: &MatchCtx) -> bool {
    let Site::RecordedExtra { action } = &ctx.site else { return false };
    is_button(action, "SelectAttachedDon")
        && step_with_don_minus(ctx)
        && ctx.engine_table["effect"] == ctx.recorded_table["effect"]
        && d028_button_shows(ctx)
}

/// The sim's conditions for the Select button at the recorded effect's step (see [`d028`]), and
/// that something is still to be returned: with all of the price back the engine is right not to
/// ask for more.
fn d028_button_shows(ctx: &MatchCtx) -> bool {
    let t = ctx.recorded_table;
    let seat = actor_of(t);
    let picked = mv(ctx).state["effect"]["targets"]
        .as_array()
        .map_or(0, |picked| picked.iter().filter(|p| p.as_i64().is_some_and(|n| (10000..=10099).contains(&n.abs()))).count());
    effect_step_matches(ctx, |s| {
        let Some(target) = s.targets.first().filter(|_| s.effect.don_minus > 0) else { return false };
        if picked >= usize::from(s.effect.don_minus) {
            return false;
        }
        if !s.details.full_targets_required.contains(&0) {
            return true;
        }
        let no_way_out = s.details.no_cancel || picked > 0;
        let don = |key: &str| t["players"][seat][key].as_u64().unwrap_or(0);
        let in_cost_area = match (target.don_area_card, target.active_only, target.rested_only) {
            (false, ..) => 0,
            (_, true, _) => don("don_active"),
            (_, _, true) => don("don_rested"),
            _ => don("don_active") + don("don_rested"),
        };
        let on_characters: u64 = if target.attached_don && !target.rested_only {
            cards(t, seat, "characters").iter().map(|c| c["don"].as_u64().unwrap_or(0)).sum()
        } else {
            0
        };
        no_way_out && in_cost_area + on_characters == 0
    })
}

/// The recorded table is in a step of a card that returns DON!! as a price.
fn step_with_don_minus(ctx: &MatchCtx) -> bool {
    effect_step_matches(ctx, |s| s.effect.don_minus > 0)
}

/// The card whose effect the recorded table shows, at the step it shows, has a step `f` accepts
/// in some ability of it (a table doesn't say which ability).
fn effect_step_matches(ctx: &MatchCtx, f: impl Fn(&optcg_cards::v3::Step) -> bool) -> bool {
    let t = ctx.recorded_table;
    let (Some(uid), Some(step)) = (t["effect"]["card"].as_i64(), t["effect"]["step"].as_u64()) else {
        return false;
    };
    find_card(t, uid, &AREAS)
        .and_then(|(_, _, c)| c["id"].as_str())
        .is_some_and(|id| {
            actions_of(ctx.db, id)
                .iter()
                .any(|a| a.steps.get(step as usize).is_some_and(&f))
        })
}

// ---------------------------------------------------------------------------------------------
// D029 Only one's own DON!! can be returned or set active

/// The recording lists a click on a DON!! card of the other player's where the step is a price in
/// DON!! (OP10-062, OP10-071) or sets DON!! active (OP13-037) and its target doesn't say "your own",
/// and that DON!! is one the target's active or rested mark allows. The engine, at the same step,
/// offers only the player's own. The same entry stops a replay that presses one.
fn d029(ctx: &MatchCtx) -> bool {
    let Site::RecordedExtra { action } = &ctx.site else { return false };
    let t = ctx.recorded_table;
    let Some(n) = action["card"].as_i64().filter(|&n| kind_of(action) == "click" && n.abs() >= 10000 && n.abs() <= 10099)
    else {
        return false;
    };
    let other = 1 - actor_of(t);
    let Some(clicked) = mv(ctx).state["don_cards"]
        .get(other)
        .and_then(Value::as_array)
        .and_then(|l| l.iter().find(|d| d["uid"].as_i64() == Some(n)))
    else {
        return false;
    };
    let rested = clicked["rested"].as_bool().unwrap_or(false);
    let given = !clicked["on"].is_null();
    let same_step = ctx.engine_table["effect"]["card"] == t["effect"]["card"] && ctx.engine_table["effect"]["step"] == t["effect"]["step"];
    same_step
        && effect_step_matches(ctx, |s| {
            (s.effect.don_minus > 0 || s.effect.activate)
                && s.targets.first().is_some_and(|t| {
                    t.don_area_card
                        && !t.friendly_only
                        && !(t.active_only && rested)
                        && !(t.rested_only && !rested)
                        // A DON!! given to a card is the target's only where it says so.
                        && (!given || t.attached_don)
                })
        })
}

// ---------------------------------------------------------------------------------------------
// D032 A button of an effect that has ended stays on the sim's screen

/// The phases the recorder wrote a left-over button in, in the 48 games of 2026-12-20: the end of
/// the turn the effect ran in, and the four phases before the next Main Phase, in which the engine
/// never asks anything.
const DEAD_BUTTON_PHASES: [&str; 5] =
    ["EndingTurn", "PlayerTurn_Start", "PlayerTurn_StartWait", "PlayerTurn_Untap", "PlayerTurn_DrawCard"];

/// The buttons of a question an effect asks, which the sim leaves up: a target pick's Select
/// button, a choice's buttons, and the "use this?" question's two. `SelectEnemyCharacters` is the
/// one OP16-073's [End of Your Turn] leaves (game 182 of the 1,200 of 2026-12-20, 201 to 205).
/// `SelectOptionalReturnDon` is the Select button of "return 1 or more DON!!" (OP09-068
/// Tony Tony.Chopper's [End of Your Turn], run 2 game 5 of 2026-12-24, 95 to 98). `SelectTrashTargets` is the one
/// OP06-006 Saga's queued "trash 1 of your {FILM} type Characters at the end of this turn" leaves (rec11 run 1 game 9,
/// 127 to 129; run 5 game 45, 124 to 127).
const DEAD_BUTTONS: [&str; 7] = [
    "SelectFriendlyTargets",
    "SelectEnemyCharacters",
    "V3Choice",
    "Cancel",
    "UseV3OnPlay",
    "SelectOptionalReturnDon",
    "SelectTrashTargets",
];

/// Whether recorded decision `i` is a left-over button: no effect and no waiting effect, in one of
/// the phases above, and every option a button the decision before listed too.
pub fn dead_button(rec: &RecordedGame, i: usize) -> bool {
    let Some(m) = rec.moves.get(i) else { return false };
    let before = i.checked_sub(1).and_then(|p| rec.moves.get(p));
    let named = |a: &Value| DEAD_BUTTONS.iter().any(|b| is_button(a, b));
    !m.actions.is_empty()
        && m.actions.iter().all(|a| named(a) && before.is_some_and(|b| b.actions.iter().any(|x| x["button"] == a["button"])))
        && m.state["effect"].is_null()
        && m.state["action_choices"].as_array().is_none_or(Vec::is_empty)
        && DEAD_BUTTON_PHASES.contains(&m.state["phase"].as_str().unwrap_or_default())
}

/// The recording asks for the left-over button, the sim says pressing it changed nothing (the next
/// decision's `last_noop`), and the engine isn't resolving an effect or in a battle, but between
/// the End Phase of the turn and the Main Phase of the next (`engine_between_end_and_main`). Nothing is decided there, so
/// the decision is skipped. If the press did change something, the table of the next decision
/// that is compared shows it as a difference, as before.
fn d032(ctx: &MatchCtx) -> bool {
    matches!(ctx.site, Site::RecordedOnly)
        && dead_button(ctx.rec, ctx.index)
        && ctx.engine_effect.is_none()
        && engine_between_end_and_main(ctx)
        && ctx.rec.moves.get(ctx.index + 1).is_some_and(|next| next.last_noop == Some(true))
}

// ---------------------------------------------------------------------------------------------
// D033 The battle is over as soon as the effect that took away its attacked card ends

/// Both sides ask the same [On Your Opponent's Attack] question. The engine's attack still stands,
/// with the attacking or the attacked card gone from the field; the recording has the battle over:
/// the main phase, no attacker and no target, and no power for the battle. Everything else is the
/// engine's.
fn d033(ctx: &MatchCtx) -> bool {
    if !matches!(ctx.site, Site::Table) {
        return false;
    }
    let (rt, et) = (ctx.recorded_table, ctx.engine_table);
    let battle_over = phase_of(rt) == "PlayerTurn_Action" && rt["attacker"].is_null() && rt["defender"].is_null();
    let before_counters = matches!(phase_of(et), "Attack_BeforeBlocker" | "Attack_WaitOnBlocker");
    let (Some(attacker), Some(target)) = (et["attacker"].as_i64(), et["defender"].as_i64()) else { return false };
    let card_left = find_card(et, attacker, &FIELD).is_none() || find_card(et, target, &FIELD).is_none();
    let same_effect = rt["effect"]["card"].as_i64().filter(|_| et["effect"]["card"] == rt["effect"]["card"] && et["effect"]["step"] == rt["effect"]["step"]);
    let has = |zone: &'static [&'static str], proc: fn(&optcg_cards::v3::Proc) -> bool| {
        same_effect.is_some_and(|uid| {
            find_card(rt, uid, zone)
                .is_some_and(|(_, _, c)| c["id"].as_str().is_some_and(|id| actions_of(ctx.db, id).iter().any(|a| proc(&a.proc))))
        })
    };
    // Before the Block Step: an [On Your Opponent's Attack] effect, or the [On K.O.] of a card that lies in the trash
    // and that an effect K.O.'d in the Attack Step with the attacked card (OP08-119 Kaido and Linlin's "K.O. all other
    // Characters"). In the Counter Step: the [On K.O.] of the attacker or the attacked card that a Counter Event just
    // K.O.'d, which lies in the trash.
    // Wave 8a: a Leader's effect for a K.O. of its owner's Character (EB05-010, OP18-041), set off by the K.O. of the
    // attacker or the attacked card, before the Block Step or in the Counter Step (rec11 run 4 game 289 at 45: OP07-030
    // Pappag, the attacker, K.O.'d by EB01-037 Mr. 9's [On Your Opponent's Attack]).
    let watcher = (before_counters || phase_of(et) == "Attack_WaitOnCounters") && has(&["leader"], |p| p.your_character_matching_target_k_od);
    // An [On Your Opponent's Attack] card may have trashed itself as its price by then (rec11 run 5 game 159 at 75:
    // OP11-049 Carrot's step after "You may trash this Character").
    let asks = (before_counters && (has(&["leader", "characters", "stage", "trash"], |p| p.on_opponent_attack) || has(&["trash"], |p| p.on_ko)))
        || (phase_of(et) == "Attack_WaitOnCounters"
            && same_effect.is_some_and(|uid| uid == attacker || uid == target)
            && has(&["trash"], |p| p.on_ko))
        || watcher;
    if !(battle_over && card_left && asks) {
        return false;
    }
    let mut adjusted = without_battle_boosts(et, ctx.battle_boosts);
    adjusted["phase"] = rt["phase"].clone();
    adjusted["attacker"] = Value::Null;
    adjusted["defender"] = Value::Null;
    adjusted == *rt
}

/// The engine has gone past the End Phase and is at the next Main Phase, with no battle and no
/// effects to order. The recording in the first phases of the next turn: the engine is in that
/// turn. The recording still at the end of its turn: the engine is in the turn of the other
/// player, in the same round or the next (turn numbers count rounds).
fn engine_between_end_and_main(ctx: &MatchCtx) -> bool {
    let (rt, et) = (&mv(ctx).state, ctx.engine_table);
    let (Some(r), Some(e)) = (rt["turn"].as_i64(), et["turn"].as_i64()) else { return false };
    let same_player = rt["turn_player"] == et["turn_player"];
    let turn_ok = if rt["phase"] == "EndingTurn" { !same_player && (0..=1).contains(&(e - r)) } else { same_player && e == r };
    phase_of(et) == "PlayerTurn_Action"
        && et["attacker"].is_null()
        && et["defender"].is_null()
        && et["action_choices"].as_array().is_none_or(Vec::is_empty)
        && turn_ok
}

// ---------------------------------------------------------------------------------------------
// D034 The attacked card listed as its own Blocker

fn d034(ctx: &MatchCtx) -> bool {
    match &ctx.site {
        Site::RecordedExtra { action } => d034_situation(ctx, action),
        Site::NoEffectPick => {
            let m = mv(ctx);
            m.actions.get(m.chosen).is_some_and(|chosen| d034_situation(ctx, chosen))
                && ctx.rec.moves.get(ctx.index + 1).is_some_and(|n| n.last_noop == Some(true))
                && later_table(ctx, 1) == Some(normalize(&m.state, ctx.rec.version))
        }
        _ => false,
    }
}

/// In the Block Step of both tables, the click is on the attacked Character itself, which is active
/// and has a [Blocker] of its own.
fn d034_situation(ctx: &MatchCtx, action: &Value) -> bool {
    let (rt, et) = (ctx.recorded_table, ctx.engine_table);
    let Some(uid) = action["card"].as_i64().filter(|_| kind_of(action) == "click") else { return false };
    [rt, et].iter().all(|t| {
        phase_of(t) == "Attack_WaitOnBlocker"
            && t["defender"].as_i64() == Some(uid)
            && find_card(t, uid, &["characters"]).is_some_and(|(_, _, c)| {
                c["rested"] == false
                    && c["silenced"] == false
                    && c["id"].as_str().is_some_and(|id| {
                        actions_of(ctx.db, id).iter().any(|a| a.steps.iter().any(|s| s.effect.blocker))
                    })
            })
    })
}

// ---------------------------------------------------------------------------------------------
// D035 The defender's counter window shown to the attacker

/// Whether recorded decision `i` is the Counter Step's window with the attacking player to act. Only
/// the player being attacked has a Counter Step (CR 7-1-3).
pub fn attackers_counter_window(rec: &RecordedGame, i: usize) -> bool {
    rec.moves.get(i).is_some_and(|m| {
        m.state["phase"] == "Attack_WaitOnCounters"
            && m.state["effect"].is_null()
            && m.state["action_choices"].as_array().is_none_or(Vec::is_empty)
            && m.actions.iter().any(|a| is_button(a, "ResolveAttack"))
            && m.state["attacker"].as_i64().is_some_and(|uid| usize::from(uid < 0) == m.actor.index())
    })
}

/// The engine asks the attacking player whether to use a card's effect instead of what the
/// defender's Event would do to a card, and the sim asks the same one decision later.
fn d035(ctx: &MatchCtx) -> bool {
    let (rt, et) = (ctx.recorded_table, ctx.engine_table);
    let asks = |e: &EngineEffect| {
        is_replacement_card(ctx.db, &e.card_id)
            && seat_of_uid(e.card) == mv(ctx).actor.index()
            && ctx.rec.moves.get(ctx.index + 1).is_some_and(|n| n.state["effect"]["card"].as_i64() == Some(i64::from(e.card)))
    };
    matches!(ctx.site, Site::RecordedOnly)
        && attackers_counter_window(ctx.rec, ctx.index)
        && rt["attacker"] == et["attacker"]
        && rt["defender"] == et["defender"]
        && (0..2).all(|s| ["don_active", "don_rested", "don_deck"].iter().all(|k| rt["players"][s][k] == et["players"][s][k]))
        && ctx.engine_effect.is_some_and(asks)
        && !ctx.engine_options.is_empty()
        && ctx.engine_options.iter().all(|o| {
            matches!(o, Action::Button { kind: optcg_core::ButtonKind::Cancel | optcg_core::ButtonKind::UseV3OnPlay, .. })
        })
}

// ---------------------------------------------------------------------------------------------
// D037 A price of "DON!! -N" whose step also asks for N on the field

/// No recording has OP09-072 Franky played with fewer than 4 DON!! on the field (it costs 4, so
/// only another effect plays it so), so nothing is excused yet.
fn d037(_: &MatchCtx) -> bool {
    false
}

// ---------------------------------------------------------------------------------------------
// D038 The way out of the second part of a price of two parts, which the sim's data leaves open

/// The recording lists Cancel at the step that trashes cards from the hand as the second part of a
/// "DON!! -N" price, where the card's data doesn't say `NoCancel` (OP06-062 Judge). The table holds
/// the card and the step, not the ability, so the hand cards listed with it say that it is that step
/// and not another ability's of the same index (Judge's [Activate: Main] has a step 1 too). The engine has
/// no Cancel there: the first part is paid. A recorded pick of Cancel stops the replay, as the
/// sim's game goes on with the DON!! returned and nothing trashed. Read from the card's data and
/// the table's effect, never by the engine's rule.
fn d038(ctx: &MatchCtx) -> bool {
    match &ctx.site {
        Site::RecordedExtra { action } => {
            let (rec, eng) = (&ctx.recorded_table["effect"], &ctx.engine_table["effect"]);
            let lists_hand_card = mv(ctx)
                .actions
                .iter()
                .any(|a| kind_of(a) == "click" && a["card"].as_i64().is_some_and(|u| find_card(ctx.recorded_table, u, &["hand"]).is_some()));
            rec["card"] == eng["card"]
                && rec["step"] == eng["step"]
                && lists_hand_card
                && d038_situation(ctx, ctx.recorded_table, action)
        }
        Site::Forbidden { action } => {
            let lists_hand_card = ctx
                .engine_options
                .iter()
                .any(|o| matches!(o, Action::Pick(u) if find_card(ctx.engine_table, i64::from(*u), &["hand"]).is_some()));
            lists_hand_card && d038_situation(ctx, ctx.engine_table, action)
        }
        _ => false,
    }
}

/// `action` is Cancel and `table`'s effect is at a step of the shape above.
fn d038_situation(ctx: &MatchCtx, table: &Value, action: &Value) -> bool {
    let (Some(uid), Some(step)) = (table["effect"]["card"].as_i64(), table["effect"]["step"].as_u64()) else {
        return false;
    };
    let step = step as usize;
    is_button(action, "Cancel")
        && find_card(table, uid, &AREAS)
            .and_then(|(_, _, c)| c["id"].as_str())
            .is_some_and(|id| {
                actions_of(ctx.db, id)
                    .iter()
                    .any(|a| a.steps.get(step).is_some_and(|s| !s.details.no_cancel) && data_hand_price(a, step) > 0)
            })
}

// ---------------------------------------------------------------------------------------------
// D039 A replacement whose DON!! price can't be paid is listed in the order question

/// Whether the first step of the replacement of `id` can't run for `seat` in table `t`, for a price the
/// table shows in the open: a DON!! to rest or to return, the cards of the trash, a Life card, a Leader
/// or Stage to rest. (A price of hand cards is D016's: it depends on what the hand holds.) The table's last Life card
/// is the top one, as in the sim's own deck (`NumTopFacedownLife` 18324 counts from the end).
fn d039_cannot_pay(db: &CardDb, id: &str, t: &Value, seat: usize) -> bool {
    let Some(step) = actions_of(db, id).iter().find(|a| a.proc.is_replacement()).and_then(|a| a.steps.first()) else {
        return false;
    };
    let player = &t["players"][seat];
    let (active, rested) = (player["don_active"].as_u64().unwrap_or(0), player["don_rested"].as_u64().unwrap_or(0));
    let given: u64 = ["leader", "characters"].iter().flat_map(|z| cards(t, seat, z)).map(|c| c["don"].as_u64().unwrap_or(0)).sum();
    let (d, e) = (&step.details, &step.effect);
    let rest_target = step.targets.first().filter(|x| e.rest && x.friendly_only && x.active_only && !x.only_names.is_empty());
    let top_facedown_cards = cards(t, seat, "life").iter().rev().take_while(|c| c["face_up"] != true).count();
    d.facedown_life > 0 && top_facedown_cards < usize::from(d.facedown_life)
        || fewer_to_rest_than_asked(db, id, t, seat)
        || d.available_don > 0 && e.don_tap > 0 && active < u64::from(d.available_don)
        || e.don_minus > 0 && active + rested + given == 0
        || d.trash_x_or_more > 0 && list(t, seat, "trash").len() < usize::from(d.trash_x_or_more)
        || d.life_x_or_more > 0 && list(t, seat, "life").len() < usize::from(d.life_x_or_more)
        || rest_target.is_some_and(|x| {
            !["leader", "stage"].iter().flat_map(|z| cards(t, seat, z)).any(|c| {
                c["rested"] == false && c["id"].as_str().is_some_and(|id| db.idx(id).is_some_and(|i| x.only_names.contains(&db.def(i).name)))
            })
        })
}

/// The card's replacement rests N of its owner's cards ("rest 2 of your cards instead", OP15-035 Laboon, OP16-033
/// Morley), and the owner's active Leader, Stage and Characters plus the active DON!! number fewer than N.
fn fewer_to_rest_than_asked(db: &CardDb, id: &str, t: &Value, seat: usize) -> bool {
    let Some(step) = actions_of(db, id).iter().find(|a| a.proc.is_replacement()).and_then(|a| a.steps.first()) else {
        return false;
    };
    let Some(x) = step.targets.first().filter(|x| {
        step.effect.rest && x.friendly_only && x.active_only && x.don_area_card && x.only_names.is_empty()
    }) else {
        return false;
    };
    let standing = ["leader", "stage", "characters"].iter().flat_map(|z| cards(t, seat, z)).filter(|c| c["rested"] == false).count() as u64;
    standing + t["players"][seat]["don_active"].as_u64().unwrap_or(0) < u64::from(x.target_count)
}

/// The recording asks the owner which waiting replacement goes first, the first step of every one
/// listed can't run (`d039_cannot_pay`), and the click starts nothing: the next decision's effect is
/// another card's. The engine never lists such a replacement.
fn d039(ctx: &MatchCtx) -> bool {
    if !matches!(ctx.site, Site::RecordedOnly) {
        return false;
    }
    let Some((clicked, listed)) = order_click(mv(ctx)) else { return false };
    let t = ctx.recorded_table;
    let Some(next) = ctx.rec.moves.get(ctx.index + 1) else { return false };
    let next_table = normalize(&next.state, ctx.rec.version);
    let starts_it = next_table["effect"]["card"]
        .as_i64()
        .and_then(|uid| find_card(&next_table, uid, &AREAS))
        .is_some_and(|(_, _, c)| c["id"] == clicked);
    !starts_it
        && listed.iter().all(|id| d039_cannot_pay(ctx.db, id, t, actor_of(t)))
}

// ---------------------------------------------------------------------------------------------
// D040 An [On K.O.] effect that the sim asks only after the battle

/// The engine asks the [On K.O.] effect of a Character that a Counter Event of the other seat has
/// just K.O.'d. The recording is in the Counter Step with no effect and shows the attacking player
/// the window with ResolveAttack (D035's window), and asks that card's effect at the very next
/// decision. The sim has queued the effect and left the window up for one frame before it starts
/// it (`CheckPendingActions` hands the acting turn to the effect's owner first), and the bridge
/// plays in that frame; the replay stops there. Needs: the card on the field at the decision before
/// with a [Counter] Event of the other seat resolving then, and in a trash now.
fn d040(ctx: &MatchCtx) -> bool {
    let (t, e) = (ctx.recorded_table, ctx.engine_table);
    let (Site::WholeDecision, Some(effect)) = (&ctx.site, ctx.engine_effect) else { return false };
    let uid = i64::from(effect.card);
    let counter_event_before = ctx.index.checked_sub(1).and_then(|p| ctx.rec.moves.get(p)).is_some_and(|before| {
        let before = normalize(&before.state, ctx.rec.version);
        find_card(&before, uid, &FIELD).is_some()
            && phase_of(&before) == "Attack_WaitOnCounters"
            && before["effect"]["card"].as_i64().is_some_and(|event| {
                (event < 0) != (uid < 0)
                    && find_card(&before, event, &AREAS)
                        .and_then(|(_, _, c)| c["id"].as_str())
                        .is_some_and(|id| actions_of(ctx.db, id).iter().any(|a| a.proc.counter))
            })
    });
    let asked_next = ctx.rec.moves.get(ctx.index + 1).is_some_and(|m| m.state["effect"]["card"].as_i64() == Some(uid));
    phase_of(t) == "Attack_WaitOnCounters"
        && phase_of(e) == phase_of(t)
        && t["effect"].is_null()
        && attackers_counter_window(ctx.rec, ctx.index)
        && find_card(t, uid, &["trash"]).is_some()
        && counter_event_before
        && asked_next
        && actions_of(ctx.db, &effect.card_id).iter().any(|a| a.proc.on_ko)
}

// ---------------------------------------------------------------------------------------------
// D041 An [On Play] of a price of two parts that the hand can't pay

/// The recording opens an [On Play] or [When Attacking] whose first step is "DON!! -N" and whose next
/// step trashes more cards from the hand than the owner holds, with nothing chosen yet, and the
/// engine runs no effect: it never queues such an effect (D025). The replay stops there, as the sim's
/// game goes on with a price that can't be paid in part or in full. Read from the card's data and
/// the recorded table, never by the engine's rule.
fn d041(ctx: &MatchCtx) -> bool {
    let t = ctx.recorded_table;
    let (Site::RecordedOnly, None) = (&ctx.site, ctx.engine_effect) else { return false };
    let (Some(uid), Some(step)) = (t["effect"]["card"].as_i64(), t["effect"]["step"].as_u64()) else {
        return false;
    };
    let step = step as usize;
    let hand = list(t, actor_of(t), "hand").len();
    t["effect"]["targets"].as_array().is_some_and(Vec::is_empty)
        && find_card(t, uid, &AREAS).and_then(|(_, _, c)| c["id"].as_str()).is_some_and(|id| {
            actions_of(ctx.db, id).iter().any(|a| {
                (a.proc.on_play || a.proc.on_attack)
                    && a.steps.get(step).is_some_and(|s| s.effect.don_minus > 0 && s.details.hand_x_or_more == 0)
                    && data_hand_price(a, step + 1) > hand
            })
        })
}

// ---------------------------------------------------------------------------------------------
// Passives that count Life, for D004 and D008

/// The power and cost, as `(power, cost)`, that the passives of card `id` give while its owner has
/// `life` Life cards. Read from the data: a passive whose only conditions are Life, the owner's
/// turn or not, and DON!! given to the card, and whose steps only change power or cost (or are
/// invisible in a table: [Blocker], [Rush]). `None` for any other condition or effect on a Life
/// passive, which this reading doesn't cover. `LifeXOrMore` (ST10-003, OP13-004) and `LifeXOrLess`
/// (EB04-001, ST09-001, OP12-100 and others) are the conditions of the engine's `Proc` that read
/// Life; `life_condition` has both.
fn life_gift(ctx: &MatchCtx, id: &str, owners_turn: bool, don: u64, negated: bool, life: usize) -> Option<(i64, i64)> {
    let (mut power, mut cost) = (0, 0);
    for a in actions_of(ctx.db, id) {
        let p = &a.proc;
        // The Life count in the condition of an ability that is no passive (a [When Attacking] that asks
        // for 1 or less Life) is read when it starts: no table shows it.
        let Some(holds) = life_condition(p, life).filter(|_| p.passive) else { continue };
        let mut rest = p.clone();
        (rest.passive, rest.life_x_or_more, rest.life_x_or_less, rest.your_turn) = (false, 0, 0, false);
        (rest.opponent_turn, rest.don_x) = (false, 0);
        if rest != optcg_cards::v3::Proc::default() {
            return None;
        }
        let on = holds
            && !(negated && !a.temp)
            && (!p.your_turn || owners_turn)
            && (!p.opponent_turn || !owners_turn)
            && don >= u64::from(p.don_x);
        for step in &a.steps {
            let mut e = step.effect.clone();
            let (dp, dc) = (e.passive_power_change, e.passive_cost_change);
            (e.passive_power_change, e.passive_cost_change, e.blocker, e.rush) = (0, 0, false, false);
            // A card in the hand costs less (EB04-061): a hand shows no field cost, as [Blocker] shows none.
            e.hand_cost_change = 0;
            if e != optcg_cards::v3::Effect::default() {
                return None;
            }
            if on {
                power += i64::from(dp);
                cost += i64::from(dc);
            }
        }
    }
    Some((power, cost))
}

/// `None` when the passive doesn't read Life, else whether its Life condition holds with `life`.
fn life_condition(p: &optcg_cards::v3::Proc, life: usize) -> Option<bool> {
    (p.life_x_or_more > 0 || p.life_x_or_less > 0).then(|| {
        life >= usize::from(p.life_x_or_more) && (p.life_x_or_less == 0 || life <= usize::from(p.life_x_or_less))
    })
}

/// `table` with the power and cost of `seat`'s Leader and Characters as they are with `to` Life
/// cards where `table` has them as they are with `from`, by the passives of `life_gift`. False when
/// one of those cards has a passive on Life that isn't covered. The turn is the recorded table's.
fn with_life_gifts(ctx: &MatchCtx, table: &mut Value, seat: usize, from: usize, to: usize) -> bool {
    let owners_turn = ctx.recorded_table["turn_player"].as_u64() == Some(seat as u64);
    let Some(player) = table["players"][seat].as_object_mut() else { return false };
    let mut cards: Vec<&mut Value> = Vec::new();
    for (key, card) in player.iter_mut() {
        match key.as_str() {
            "leader" => cards.push(card),
            "characters" => cards.extend(card.as_array_mut().into_iter().flatten()),
            _ => {}
        }
    }
    for card in cards {
        let Some(id) = card["id"].as_str().map(str::to_owned) else { continue };
        let don = card["don"].as_u64().unwrap_or(0);
        let negated = card["silenced"] == true;
        let (Some(before), Some(after)) =
            (life_gift(ctx, &id, owners_turn, don, negated, from), life_gift(ctx, &id, owners_turn, don, negated, to))
        else {
            return false;
        };
        for (key, delta) in [("power", after.0 - before.0), ("cost", after.1 - before.1)] {
            if delta != 0 {
                let Some(now) = card[key].as_i64() else { return false };
                card[key] = serde_json::json!(now + delta);
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------------------------
// D047 Select pressed with nothing chosen ends the sim's effect, the engine goes on to the next step

/// The move before pressed a Select button at a required step with no way out that asks for a
/// target (Gum Gum Giant OP09-078's "up to 1 of your Leader or Character cards gains +4000"), later
/// steps of the card only draw cards, the recording has the effect over with nothing drawn, and the
/// engine has drawn those cards from the top of the deck: removing them from both tables, which
/// still have them in the deck and the hand, leaves the tables equal. The replay stops there.
fn d047(ctx: &MatchCtx) -> bool {
    if !matches!(ctx.site, Site::WholeDecision) || ctx.index == 0 || !ctx.recorded_table["effect"].is_null() {
        return false;
    }
    let before = &ctx.rec.moves[ctx.index - 1];
    let pressed_select = chosen_of(before)
        .is_some_and(|a| kind_of(a) == "button" && a["button"].as_str().is_some_and(|b| b.starts_with("Select")));
    if !pressed_select {
        return false;
    }
    let before_table = normalize(&before.state, ctx.rec.version);
    let (Some(uid), Some(step)) = (before_table["effect"]["card"].as_i64(), before_table["effect"]["step"].as_u64()) else {
        return false;
    };
    let step = step as usize;
    let Some(id) = find_card(&before_table, uid, &AREAS).and_then(|(_, _, c)| c["id"].as_str().map(str::to_owned)) else {
        return false;
    };
    let draws = actions_of(ctx.db, &id).iter().find_map(|a| {
        let asks = a.steps.get(step).is_some_and(|s| {
            s.details.required
                && s.details.no_cancel
                && s.details.full_targets_required.is_empty()
                && s.targets.first().is_some_and(|t| {
                    t.target_count >= 1 && !t.auto_self && !t.auto_all_matching_targets && !t.auto_copy_previous_targets
                })
        });
        let later = a.steps.get(step + 1..).filter(|l| !l.is_empty())?;
        let only_draws = later.iter().all(|s| {
            let mut e = s.effect.clone();
            e.draw_cards = 0;
            e == optcg_cards::v3::Effect::default()
        });
        (asks && only_draws).then(|| later.iter().map(|s| usize::from(s.effect.draw_cards)).sum::<usize>())
    });
    let Some(n) = draws.filter(|&n| n > 0) else { return false };
    let actor = actor_of(&before_table);
    let recorded_hand: Vec<i64> = list(ctx.recorded_table, actor, "hand").iter().filter_map(card_uid).collect();
    let drawn: Vec<i64> =
        list(ctx.engine_table, actor, "hand").iter().filter_map(card_uid).filter(|u| !recorded_hand.contains(u)).collect();
    // The deck is listed bottom first: the cards drawn are its last `n`, the first drawn last of all.
    let top: Vec<i64> = list(ctx.recorded_table, actor, "deck").iter().rev().take(n).filter_map(card_uid).collect();
    drawn.len() == n
        && drawn == top
        && without_cards(ctx.recorded_table, &drawn) == without_cards(&engine_as_compared(ctx), &drawn)
}

// ---------------------------------------------------------------------------------------------
// D048 An effect of the attacker's card that the sim starts one frame after the defender's [On Your Opponent's Attack] effect

/// Whether recorded decision `i` is the Block Step's window the sim shows for one frame while an
/// effect of the attacker's waits (`Attack_BeforeBlocker`): no effect, and every option a button the
/// decision before listed too. D048 reads it, and the replay waits for the decision after next.
pub fn block_window_leftover(rec: &RecordedGame, i: usize) -> bool {
    let (Some(m), Some(before)) = (rec.moves.get(i), i.checked_sub(1).and_then(|p| rec.moves.get(p))) else {
        return false;
    };
    m.state["phase"] == "Attack_BeforeBlocker"
        && m.state["effect"].is_null()
        && m.state["action_choices"].as_array().is_none_or(Vec::is_empty)
        && !m.actions.is_empty()
        && m.actions.iter().all(|a| kind_of(a) == "button" && before.actions.iter().any(|x| x["button"] == a["button"]))
}

/// The engine asks an effect of the attacking player's card, in the Block Step (`Attack_WaitOnBlocker`,
/// or `Attack_BeforeBlocker` after a redirect), as soon as
/// an [On Your Opponent's Attack] effect of the other seat has ended; the effect was waiting (a
/// Character of the attacker's K.O.'d by that effect with an [On K.O.], or a DON!!-returned effect
/// that the attacker's own price set off). The recording is in `Attack_BeforeBlocker` with no effect
/// and shows a left-over button that the decision before listed too, and asks that card's effect at
/// the very next decision. The sim hands the effect to its owner one frame later
/// (`CheckPendingActions`, as in D040) while the bridge plays; the replay stops there. Needs the
/// card to be one of the other seat's than the effect that ran at the decision before, and both
/// players' tables to be equal: an engine that carried the defender's effect out wrongly is not this.
fn d048(ctx: &MatchCtx) -> bool {
    let (t, e) = (ctx.recorded_table, ctx.engine_table);
    let (Site::WholeDecision, Some(effect)) = (&ctx.site, ctx.engine_effect) else { return false };
    if ctx.index == 0 {
        return false;
    }
    let uid = i64::from(effect.card);
    let before_table = normalize(&ctx.rec.moves[ctx.index - 1].state, ctx.rec.version);
    let on_opponent_attack_before = find_card(&before_table, uid, &AREAS).is_some()
        && phase_of(&before_table) == "Attack_WaitOnBlocker"
        && before_table["effect"]["card"].as_i64().is_some_and(|ev| {
            (ev < 0) != (uid < 0)
                && find_card(&before_table, ev, &AREAS)
                    .and_then(|(_, _, c)| c["id"].as_str())
                    .is_some_and(|id| actions_of(ctx.db, id).iter().any(|a| a.proc.on_opponent_attack))
        });
    let asked_next = ctx.rec.moves.get(ctx.index + 1).is_some_and(|m| m.state["effect"]["card"].as_i64() == Some(uid));
    phase_of(t) == "Attack_BeforeBlocker"
        && matches!(phase_of(e), "Attack_WaitOnBlocker" | "Attack_BeforeBlocker")
        && t["effect"].is_null()
        && block_window_leftover(ctx.rec, ctx.index)
        && on_opponent_attack_before
        && asked_next
        && t["players"] == e["players"]
}
