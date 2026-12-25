//! Which cards have earned a place on a set's tested list: used often enough in recorded sim games
//! that replay with no unexplained difference.
//!
//! A card is used in a game when it was played, activated, countered with, or one of its effects
//! started. An ability counts in a game when a step after its price acted: the engine says which
//! steps acted (they changed the table, or looked at a card), so an ability that starts and finds
//! nothing to act on never counts, and neither does one that was only paid for. A replacement
//! counts when it replaced a move. A passive counts when it was in force at a compared decision. A game counts only when its whole replay has no unexplained
//! difference, and only for the card set it was recorded on, so a card never earns a place from a
//! game the engine got wrong or from another sim.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use optcg_cards::{CardDb, CardDef, tested_ids, v3};
use optcg_core::effects::order::{REPLACED, can_act, effect_is_timing, step_can_act, step_seats};
use optcg_core::{ActedStep, Action, Event, Game, Seat, Uid, ZoneKind};
use serde_json::Value;

use crate::load::RecordedGame;
use crate::replay::GameReport;

/// Clean games a card must be used in.
pub const GAMES_PER_CARD: u32 = 10;
/// Clean games each of a card's abilities must count in.
pub const GAMES_PER_ABILITY: u32 = 3;
/// Clean games each step that has an effect must have acted in.
pub const GAMES_PER_STEP: u32 = 1;

/// How often a card was used. Each count is of clean games, once per game.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Uses {
    pub games: u32,
    /// The games each ability counted in, by the ability's index in the card's actions.
    pub abilities: BTreeMap<u8, u32>,
    /// The games each step acted in, by the ability's index and the step's.
    pub steps: BTreeMap<(u8, u8), u32>,
}

/// What a card did in one game.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CardUse {
    /// The abilities that counted: a step after the price acted, a replaced move, or a passive in force.
    pub abilities: BTreeSet<u8>,
    /// The steps that acted, as the ability's index and the step's.
    pub steps: BTreeSet<(u8, u8)>,
}

/// What each card was used for in one game, by card id. A card used with no ability counting, such
/// as one played for its body, has an empty entry.
pub type GameUses = BTreeMap<String, CardUse>;

/// Adds what `from` holds to `into`.
pub fn merge(into: &mut GameUses, from: GameUses) {
    for (id, used) in from {
        let entry = into.entry(id).or_default();
        entry.abilities.extend(used.abilities);
        entry.steps.extend(used.steps);
    }
}

/// The uses of every clean game recorded on `set`, counted by card. A game with a difference
/// nothing explains counts for no card, and neither does one recorded on another set or sim. A
/// game an entry says left the rules counts as far as it was compared.
pub fn tally(reports: &[GameReport], set: &str) -> BTreeMap<String, Uses> {
    let mut out: BTreeMap<String, Uses> = BTreeMap::new();
    for report in reports.iter().filter(|r| r.failure.is_none() && r.recorded.counts_for(set)) {
        for (id, used) in &report.uses {
            let uses = out.entry(id.clone()).or_default();
            uses.games += 1;
            for &ability in &used.abilities {
                *uses.abilities.entry(ability).or_default() += 1;
            }
            for &step in &used.steps {
                *uses.steps.entry(step).or_default() += 1;
            }
        }
    }
    out
}

/// Whether an ability with these steps counts, given the steps that acted. Its price is the leading
/// steps of [`price_of`]. It counts when a step after the price acted, and an ability that is all
/// price counts when its last step that can act did. A replacement counts when it replaced a move:
/// whoever looks at the price and then says no has used nothing.
pub fn counts(action: &v3::Action, acted: impl Fn(usize) -> bool) -> bool {
    if action.proc.is_replacement() {
        return acted(usize::from(REPLACED));
    }
    let (price, steps) = (price_of(action), action.steps.len());
    if price == steps {
        (0..steps).rev().find(|&i| step_can_act(action, i)).is_some_and(acted)
    } else {
        (price..steps).any(acted)
    }
}

/// How many leading steps are the price: the steps marked required, the ones that can't act (an
/// Event trashes itself first, and its data doesn't mark that), a look into the trash for the cards
/// the next, required step takes, and a step that gives up a card of one's own with more after it.
fn price_of(action: &v3::Action) -> usize {
    let required = |i: usize| action.steps.get(i).is_some_and(|s| s.details.required);
    let only_looks = |i: usize| {
        let mut rest = action.steps[i].effect.clone();
        std::mem::take(&mut rest.start_top_deck_from_trash) && !can_act(&rest)
    };
    (0..action.steps.len())
        .take_while(|&i| {
            let more = i + 1 < action.steps.len();
            required(i)
                || !step_can_act(action, i)
                || only_looks(i) && required(i + 1)
                || more && gives_up_own(&action.steps[i])
        })
        .count()
}

/// Whether a step does nothing but give up cards of one's own from the field or the hand, as "you
/// may return this Character to your hand: ..." does. Taking a card from the trash gives up nothing.
fn gives_up_own(step: &v3::Step) -> bool {
    let own = |t: &v3::Target| (t.auto_self || t.friendly_only) && !t.trash_card && !t.top_deck_card;
    let mut rest = step.effect.clone();
    let gives = [
        std::mem::take(&mut rest.send_to_hand),
        std::mem::take(&mut rest.send_to_deck_bottom),
        std::mem::take(&mut rest.send_to_deck_top),
        std::mem::take(&mut rest.trash_card),
        std::mem::take(&mut rest.ko_card),
    ];
    gives.contains(&true) && !step.targets.is_empty() && step.targets.iter().all(own) && !can_act(&rest)
}

/// The steps of an ability that must be seen acting: the ones with a setting that can act. A
/// passive's other steps are never read, since the sim reads a passive's settings from its first
/// step only. An ability whose effect is its timing, a replacement that does nothing else, must be
/// seen replacing a move, which its last step records. A step that no button or path reaches
/// (OP17-101 Caribou's bottom take, which its choice never jumps to) can never be seen acting, so
/// it is not asked for ([`step_seats`] follows the jumps).
fn steps_of(action: &v3::Action) -> Vec<usize> {
    if effect_is_timing(action) {
        return vec![action.steps.len() - 1];
    }
    let last = if action.proc.passive { 1 } else { action.steps.len() };
    let reached = step_seats(action);
    (0..last.min(action.steps.len())).filter(|&i| step_can_act(action, i) && reached[i] != [false, false]).collect()
}

/// The steps a card must see act, as the ability's index and the step's.
pub fn steps_to_see(def: &CardDef) -> Vec<(u8, u8)> {
    let mut out = Vec::new();
    for (a, action) in def.actions.iter().enumerate() {
        for s in steps_of(action) {
            if let (Ok(a), Ok(s)) = (u8::try_from(a), u8::try_from(s)) {
                out.push((a, s));
            }
        }
    }
    out
}

/// What the card still needs to earn its place, or `None` when it has. A card with no effect data
/// has no rule of its own to test, so it needs nothing. An ability with no effect and no timing
/// asks for nothing either.
pub fn short_of(def: &CardDef, uses: &Uses) -> Option<String> {
    if def.actions.is_empty() {
        return None;
    }
    let mut short = Vec::new();
    if !def.unsupported.is_empty() {
        let pieces: Vec<&str> = def.unsupported.iter().map(String::as_str).collect();
        short.push(format!("the engine lacks {}", pieces.join(", ")));
    }
    if uses.games < GAMES_PER_CARD {
        short.push(format!("used in {} of {GAMES_PER_CARD} games", uses.games));
    }
    for (index, action) in def.actions.iter().enumerate() {
        let to_see = steps_of(action);
        let Ok(ability) = u8::try_from(index) else { continue };
        if to_see.is_empty() {
            continue;
        }
        let games = uses.abilities.get(&ability).copied().unwrap_or(0);
        if games < GAMES_PER_ABILITY {
            short.push(format!("ability {ability} used in {games} of {GAMES_PER_ABILITY} games"));
        }
        for step in to_see {
            let games = u8::try_from(step).ok().and_then(|s| uses.steps.get(&(ability, s))).copied().unwrap_or(0);
            if games < GAMES_PER_STEP {
                let what =
                    if effect_is_timing(action) { "it replaces a move".to_owned() } else { what_it_does(&action.steps[step].effect) };
                short.push(format!("ability {ability} step {step} never acted ({what})"));
            }
        }
    }
    (!short.is_empty()).then(|| short.join("; "))
}

/// The settings of an effect that are not at their default, in words: `draw cards 1`, `ko card`.
fn what_it_does(effect: &v3::Effect) -> String {
    let base = fields_of(&format!("{:?}", v3::Effect::default()));
    let words: Vec<String> = fields_of(&format!("{effect:?}"))
        .into_iter()
        .filter(|f| !base.contains(f))
        .map(|f| {
            let (name, value) = f.split_once(": ").unwrap_or((&f, ""));
            let name = name.replace('_', " ");
            if value == "true" { name } else { format!("{name} {value}") }
        })
        .collect();
    if words.is_empty() { "no setting".to_owned() } else { words.join(", ") }
}

/// The `name: value` pairs of a struct's debug text, split where a comma isn't inside brackets or a
/// string.
fn fields_of(debug: &str) -> Vec<String> {
    let body = debug.split_once(" { ").and_then(|(_, rest)| rest.strip_suffix(" }")).unwrap_or("");
    let (mut out, mut depth, mut quoted, mut escaped, mut start) = (Vec::new(), 0, false, false, 0);
    for (i, c) in body.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            '(' | '[' | '{' if !quoted => depth += 1,
            ')' | ']' | '}' if !quoted => depth -= 1,
            ',' if !quoted && depth == 0 => {
                out.push(body[start..i].trim().to_owned());
                start = i + 1;
            }
            _ => {}
        }
    }
    if start < body.len() {
        out.push(body[start..].trim().to_owned());
    }
    out
}

/// The cards with effect data that have earned a place, by id.
pub fn earned(db: &CardDb, tally: &BTreeMap<String, Uses>) -> Vec<String> {
    tally
        .iter()
        .filter(|(id, uses)| {
            db.idx(id).is_some_and(|idx| !db.def(idx).actions.is_empty() && short_of(db.def(idx), uses).is_none())
        })
        .map(|(id, _)| id.clone())
        .collect()
}

/// The cards no tested list may take yet, each with the reason: `engine/cards/held-back.txt`.
pub fn held_by_name() -> BTreeMap<&'static str, &'static str> {
    include_str!("../../../cards/held-back.txt")
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| l.split_once(' ').unwrap_or((l, "")))
        .collect()
}

/// Adds `ids` to the tested list at `path`, keeping every line it has, and writes nothing when
/// there is nothing to add. A card [`held_by_name`] is left out. Returns the ids that were new.
pub fn grow_list(path: &Path, ids: &[String]) -> Result<Vec<String>, String> {
    let before = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let listed: BTreeSet<&str> = tested_ids(&before).into_iter().collect();
    let held = held_by_name();
    let mut seen = BTreeSet::new();
    let new: Vec<String> = ids
        .iter()
        .filter(|id| !listed.contains(id.as_str()) && !held.contains_key(id.as_str()) && seen.insert(id.as_str()))
        .cloned()
        .collect();
    if new.is_empty() {
        return Ok(new);
    }
    let mut text = before.clone();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    for id in &new {
        text.push_str(id);
        text.push('\n');
    }
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(new)
}

/// A line for each card on the tested list that was in a game that failed: the list must not
/// grow from such a game, and its card may be what broke.
pub fn listed_in_failures(db: &CardDb, listed: &BTreeSet<String>, reports: &[GameReport]) -> Vec<String> {
    let mut lines = Vec::new();
    for report in reports.iter().filter(|r| r.failure.is_some()) {
        for id in &report.deck_cards {
            let on_list = listed.contains(id) || db.idx(id).is_some_and(|idx| db.def(idx).tested);
            if on_list {
                lines.push(format!("{id} is on the tested list and was in a game that failed: game {} ({})", report.game, report.source));
            }
        }
    }
    lines
}

/// The cards a game that failed holds back, each with the first such game: they are not added to
/// the list in the run that shows the failure, since one of them may be what broke. They are the
/// cards the engine used, the cards the recording shows used up to the failed decision, and the
/// cards the failure's own text names.
pub fn used_in_failures(reports: &[GameReport]) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for report in reports.iter().filter(|r| r.failure.is_some()) {
        let named: BTreeSet<String> = report
            .failure
            .iter()
            .flat_map(|f| ids_named(&f.cause).into_iter().chain(ids_named(&f.detail)))
            .collect();
        for id in report.uses.keys().chain(&report.blamed).chain(&named) {
            out.entry(id.clone()).or_insert_with(|| format!("game {} ({})", report.game, report.source));
        }
    }
    out
}

/// The card ids in a text: letters, an optional set number, a dash and three digits, as `OP17-118`.
pub fn ids_named(text: &str) -> BTreeSet<String> {
    let is_id = |t: &str| {
        let Some((set, number)) = t.split_once('-') else { return false };
        let letters = set.chars().take_while(char::is_ascii_uppercase).count();
        let digits = &set[letters..];
        (1..=4).contains(&letters)
            && digits.len() <= 2
            && digits.bytes().all(|b| b.is_ascii_digit())
            && number.len() == 3
            && number.bytes().all(|b| b.is_ascii_digit())
    };
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).filter(|t| is_id(t)).map(str::to_owned).collect()
}

/// The cards the recording shows used in its decisions 0 to `upto`, the failed one included: a card
/// played or activated, a card countered with, and the card whose effect was resolving. The
/// recording is the sim's, so this holds even where the engine never offered the move.
pub fn recorded_uses(rec: &RecordedGame, upto: usize) -> BTreeSet<String> {
    const ZONES: [&str; 7] = ["leader", "characters", "stage", "hand", "trash", "life", "deck"];
    let id_in = |table: &Value, uid: i64| -> Option<String> {
        table["players"].as_array()?.iter().find_map(|player| {
            ZONES.iter().find_map(|zone| {
                let found = |c: &&Value| c["uid"].as_i64() == Some(uid);
                match &player[*zone] {
                    Value::Array(cards) => cards.iter().find(found),
                    one @ Value::Object(_) => Some(one).filter(found),
                    _ => None,
                }
                .and_then(|c| c["id"].as_str().map(str::to_owned))
            })
        })
    };
    let mut out = BTreeSet::new();
    for m in rec.moves.iter().take(upto.saturating_add(1)) {
        let table = &m.state;
        if let Some(pick) = m.actions.get(m.chosen) {
            let counter = table["phase"].as_str().is_some_and(|p| p.contains("WaitOnCounters"));
            let used = matches!(pick["kind"].as_str(), Some("deploy" | "ability")) || counter && pick["kind"] == "click";
            if let (true, Some(uid)) = (used, pick["card"].as_i64()) {
                out.extend(id_in(table, uid));
            }
        }
        if let Some(uid) = table["effect"]["card"].as_i64() {
            out.extend(id_in(table, uid));
        }
    }
    out
}

fn id_of(g: &Game, uid: Uid) -> String {
    g.db().def(g.card(uid).card).id.clone()
}

/// What `action` and the `events` it caused use, and which steps of effects acted. Call it with
/// the game as it is after the move, and only for a move the replay really played.
pub fn note_move(g: &mut Game, action: &Action, events: &[Event], uses: &mut GameUses) {
    if let Action::Activate { card, .. } = action {
        uses.entry(id_of(g, *card)).or_default();
    }
    for event in events {
        match event {
            Event::Played { uid, .. } | Event::Countered { uid, .. } | Event::EffectStarted { uid, .. } => {
                uses.entry(id_of(g, *uid)).or_default();
            }
            _ => {}
        }
    }
    let acted = g.take_acted();
    note_acted(g, &acted, uses);
}

fn note_acted(g: &Game, acted: &[ActedStep], uses: &mut GameUses) {
    for &ActedStep { card, action, step } in acted {
        let def = g.db().def(card);
        let used = uses.entry(def.id.clone()).or_default();
        used.steps.insert((action, step));
        if let Some(act) = def.actions.get(usize::from(action))
            && counts(act, |s| used.steps.contains(&(action, s as u8)))
        {
            used.abilities.insert(action);
        }
    }
}

/// The passives in force now. A card on the field has its field passives in force, and a card in
/// a hand has the passives that change its cost or Counter there. The step a passive reads, its
/// first, acts while the passive is in force.
pub fn note_passives(g: &Game, uses: &mut GameUses) {
    for seat in Seat::BOTH {
        for zone in [ZoneKind::Leader, ZoneKind::Characters, ZoneKind::Stage, ZoneKind::Hand] {
            let in_hand = zone == ZoneKind::Hand;
            for (uid, _) in g.zone(seat, zone) {
                for (action, effect) in g.passives(uid) {
                    // A passive [Banish] is used by a hit that it banished and a passive [Double
                    // Attack] by its second damage (the engine notes both there), and a field buff
                    // by a card it buffs: in force with nothing to act on is not a use.
                    // A passive [Unblockable] by the Block Step it kept a Blocker out of (the engine notes it there).
                    if effect.banish || effect.double_attack || effect.unblockable || effect.field_power_buff != 0 && !g.field_buff_applies(uid, action) {
                        continue;
                    }
                    let hand_only = effect.hand_cost_change != 0 || effect.hand_counter_change != 0;
                    if hand_only == in_hand {
                        let used = uses.entry(id_of(g, uid)).or_default();
                        used.abilities.insert(action);
                        used.steps.insert((action, 0));
                    }
                }
            }
        }
    }
}
