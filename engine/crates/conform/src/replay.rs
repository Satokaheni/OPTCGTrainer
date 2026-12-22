//! Plays one recorded game through the engine, decision by decision, and holds the engine to the
//! recording: the options it offers, the table it reaches, and the cards it has revealed. A
//! difference is excused only by an entry of `known_differences.json` whose matcher accepts it.
//! Anything else stops that game and becomes its first mismatch. The recording is fed to a
//! [`Follow`] one decision at a time, as a live game would come.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::panic::{self, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::{Arc, Once};

use optcg_cards::repo_path;
use optcg_cards::{CardDb, Unsupported, check_pieces, parse_deck};
use optcg_core::effects::ORDER_BASE;
use optcg_core::{Game, Seat};
use optcg_simfmt::{RecordVersion, export_state, normalize};
use serde::Serialize;
use serde_json::{Value, json};

use crate::differences::Differences;
use crate::follow::{Follow, FollowError, FollowSetup};
use crate::load::{Recorded, RecordedGame};
use crate::tested::{self, GameUses};

#[derive(Clone, Debug)]
pub struct ReplayOptions {
    /// Replay games whose decks the engine still refuses (development progress reports).
    pub allow_unsupported: bool,
    pub search_depth: usize,
    pub search_nodes: usize,
    pub seed: u64,
    pub decks_dir: PathBuf,
    /// For the test that a panic is caught per game: panic on reaching this decision.
    #[cfg(feature = "testing")]
    pub panic_at_decision: Option<u32>,
}

impl Default for ReplayOptions {
    fn default() -> ReplayOptions {
        ReplayOptions {
            allow_unsupported: false,
            search_depth: 6,
            search_nodes: 20_000,
            seed: 1,
            decks_dir: repo_path("decks"),
            #[cfg(feature = "testing")]
            panic_at_decision: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum MismatchKind {
    Options,
    Table,
    Reveals,
    /// A recorded action the engine has no name for.
    Translate,
    /// The engine is at another decision than the recording, and nothing bridges them.
    Gap,
    Panic,
    /// The deck holds cards the engine still refuses.
    Unsupported,
    /// The game's result is not the recording's.
    Outcome,
    /// The recording itself couldn't be read.
    Load,
}

#[derive(Clone, Debug, Serialize)]
pub struct Mismatch {
    /// Zero-based index of the recorded decision.
    pub decision: u32,
    pub step: u32,
    pub what: MismatchKind,
    /// A short key that equal causes share, for counting failures by cause.
    pub cause: String,
    pub detail: String,
    /// What the recording has, and what the engine has.
    pub expected: Value,
    pub got: Value,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Filled {
    pub log: u32,
    pub auto: u32,
    pub search: u32,
}

#[derive(Clone, Debug, Serialize)]
pub struct GameReport {
    pub source: String,
    pub game: i64,
    /// Decisions in the recording, and how many the replay reached.
    pub total_decisions: u32,
    pub decisions: u32,
    /// Decisions whose options, table and reveals all matched, excuses included.
    pub matched: u32,
    /// Old-format effects followed as a span ([`crate::old_format`]), so that a run that skipped them
    /// all can't look clean.
    pub old_spans: u32,
    /// How many times each entry excused something.
    pub excused: BTreeMap<String, u32>,
    /// Engine moves found by searching: made, but not compared with anything recorded.
    pub not_compared: u32,
    pub filled: Filled,
    /// The decision where an entry said the game left the rules, and the entry.
    pub left_rules: Option<(u32, String)>,
    pub failure: Option<Mismatch>,
    /// Cards of the decks the engine refuses, with the settings missing.
    pub unsupported: BTreeMap<String, BTreeSet<String>>,
    /// What each card was used for, by what the follow really played and by the passives in force
    /// at its compared decisions. The tested list's tally reads it.
    #[serde(skip)]
    pub uses: GameUses,
    /// The id of every card in the two decks.
    #[serde(skip)]
    pub deck_cards: BTreeSet<String>,
    /// The cards the recording shows used up to the decision that failed, when the game failed: the
    /// tested list holds them back with the cards the engine used.
    #[serde(skip)]
    pub blamed: BTreeSet<String>,
    /// The sim the game was recorded on, which decides whose tested list it can count for.
    #[serde(skip)]
    pub recorded: Recorded,
}

impl GameReport {
    pub fn new(source: &str, game: i64, total_decisions: u32) -> GameReport {
        GameReport {
            source: source.to_owned(),
            game,
            total_decisions,
            decisions: 0,
            matched: 0,
            old_spans: 0,
            excused: BTreeMap::new(),
            not_compared: 0,
            filled: Filled::default(),
            left_rules: None,
            failure: None,
            unsupported: BTreeMap::new(),
            uses: GameUses::new(),
            deck_cards: BTreeSet::new(),
            blamed: BTreeSet::new(),
            recorded: Recorded::default(),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Panics are caught per game, and their text kept instead of printed.

thread_local! {
    static IN_REPLAY: Cell<bool> = const { Cell::new(false) };
    static LAST_PANIC: RefCell<Option<String>> = const { RefCell::new(None) };
}

fn install_hook() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let previous = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            if IN_REPLAY.with(Cell::get) {
                let message = info
                    .payload()
                    .downcast_ref::<&str>()
                    .map(|s| (*s).to_owned())
                    .or_else(|| info.payload().downcast_ref::<String>().cloned())
                    .unwrap_or_else(|| "a panic with no message".to_owned());
                let at = info
                    .location()
                    .map(|l| format!(" at {}:{}", l.file(), l.line()))
                    .unwrap_or_default();
                LAST_PANIC.with(|p| *p.borrow_mut() = Some(format!("{message}{at}")));
            } else {
                previous(info);
            }
        }));
    });
}

/// Replays `game`. Never panics: an engine panic becomes the game's failure.
pub fn replay(
    db: Arc<CardDb>,
    game: &RecordedGame,
    diffs: &Differences,
    opts: &ReplayOptions,
) -> GameReport {
    install_hook();
    let mut report = GameReport::new(&game.source, game.game, game.moves.len() as u32);
    let mut follow = None;
    IN_REPLAY.with(|c| c.set(true));
    let result = panic::catch_unwind(AssertUnwindSafe(|| {
        play(&db, game, diffs, opts, &mut report, &mut follow)
    }));
    IN_REPLAY.with(|c| c.set(false));
    if let Some(f) = follow {
        let suspects = f.pending_uses();
        report = GameReport {
            source: report.source,
            game: report.game,
            total_decisions: report.total_decisions,
            ..f.report().clone()
        };
        if result.is_err() {
            tested::merge(&mut report.uses, suspects);
        }
    }
    if result.is_err() {
        let detail = LAST_PANIC
            .with(|p| p.borrow_mut().take())
            .unwrap_or_default();
        let at = report.decisions.saturating_sub(1);
        report.failure = Some(Mismatch {
            decision: at,
            step: game.moves.get(at as usize).map_or(0, |m| m.step),
            what: MismatchKind::Panic,
            cause: "the engine panicked".to_owned(),
            detail,
            expected: Value::Null,
            got: Value::Null,
        });
    }
    if let Some(failure) = &report.failure {
        report.blamed = tested::recorded_uses(game, failure.decision as usize);
    }
    report.recorded = game.recorded();
    report
}

/// Every game, `threads` at a time, in the order given.
pub fn replay_all(
    db: Arc<CardDb>,
    games: &[RecordedGame],
    diffs: &Differences,
    opts: &ReplayOptions,
    threads: usize,
) -> Vec<GameReport> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let slots: Vec<std::sync::Mutex<Option<GameReport>>> =
        games.iter().map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|scope| {
        for _ in 0..threads.clamp(1, games.len().max(1)) {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    let Some(game) = games.get(i) else { break };
                    let report = replay(db.clone(), game, diffs, opts);
                    *slots[i].lock().expect("a report slot") = Some(report);
                }
            });
        }
    });
    slots
        .into_iter()
        .map(|s| {
            s.into_inner()
                .expect("a report slot")
                .expect("every game was replayed")
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------

/// Feeds the recording to a follow: each decision, then its pick, then the game's end. Stops where
/// the follow breaks.
fn play(
    db: &Arc<CardDb>,
    rec: &RecordedGame,
    diffs: &Differences,
    opts: &ReplayOptions,
    report: &mut GameReport,
    slot: &mut Option<Follow>,
) {
    if let Some(failure) = check_decks(db, rec, opts, report) {
        report.failure = Some(failure);
        return;
    }
    // A deck that can't be read was refused above, unless development runs allow it.
    let deck = |seat: usize| deck_text(rec, seat, opts).unwrap_or_default();
    let setup = FollowSetup {
        decks: [deck(0), deck(1)],
        first: rec.first,
        human_seat: rec.human_seat,
        put_back_picks: Seat::BOTH.map(|s| lists_put_back_picks(rec, s)),
        flagged: rec.moves.iter().any(|m| m.forced || m.last_noop.is_some()),
        version: rec.version,
        seed: opts.seed,
        search_depth: opts.search_depth,
        search_nodes: opts.search_nodes,
        allow_unsupported: opts.allow_unsupported,
        needs_tested_list: false,
    };
    let start = rec.moves[0].to_value();
    let follow = match Follow::new(db.clone(), Arc::new(diffs.clone()), setup, &start) {
        Ok(f) => slot.insert(f),
        Err(e) => {
            let detail = match e {
                FollowError::TableRefused(why) => why,
                other => other.to_string(),
            };
            report.failure = Some(mismatch(
                rec,
                0,
                MismatchKind::Table,
                "table: the first table can't be imported",
                detail,
                Value::Null,
                Value::Null,
            ));
            return;
        }
    };
    #[cfg(feature = "testing")]
    {
        follow.panic_at = opts.panic_at_decision;
    }
    for m in &rec.moves {
        if !follow.sync(&m.to_value()).ok || follow.apply(&m.actions[m.chosen]).is_err() {
            return;
        }
    }
    follow.finish(rec.winner, &rec.reason);
}

/// Whether the recording lists `seat`'s put-back order anywhere: a decision of that seat with the
/// Finalize button and a click. Recordings made before the bridge change (2026-11-14) never do.
pub fn lists_put_back_picks(rec: &RecordedGame, seat: Seat) -> bool {
    rec.moves.iter().any(|m| {
        let has = |f: fn(&Value) -> bool| m.actions.iter().any(f);
        m.actor == seat
            && has(|a| a["button"] == "FinalizeTopDeck")
            && has(|a| a["kind"] == "click")
    })
}

pub(crate) fn mismatch(
    rec: &RecordedGame,
    decision: usize,
    what: MismatchKind,
    cause: &str,
    detail: String,
    expected: Value,
    got: Value,
) -> Mismatch {
    Mismatch {
        decision: decision as u32,
        step: rec.moves.get(decision).map_or(0, |m| m.step),
        what,
        cause: cause.to_owned(),
        detail,
        expected,
        got,
    }
}

/// The deck list a seat plays: the text the recording carries, else `<decks_dir>/<name>.txt`.
fn deck_text(rec: &RecordedGame, seat: usize, opts: &ReplayOptions) -> Result<String, String> {
    if let Some(texts) = &rec.deck_texts {
        return Ok(texts[seat].clone());
    }
    let path = opts.decks_dir.join(format!("{}.txt", rec.decks[seat]));
    fs::read_to_string(&path).map_err(|e| format!("cannot read the deck: {}: {e}", path.display()))
}

/// Where the deck lists a game carries disagree with the cards on its first table, when that table
/// is the game's start, which shows every card of both decks. A game's own deck lists are what the
/// engine plays it with, so lists that are not the table's would make a clean replay prove nothing
/// about the cards that were really played.
fn deck_texts_differ_from_table(db: &CardDb, rec: &RecordedGame) -> Option<String> {
    let texts = rec.deck_texts.as_ref()?;
    let table = &rec.moves.first()?.state;
    if table["phase"] != "Start_WaitOnMulliganChoice" {
        return None;
    }
    for (seat, text) in texts.iter().enumerate() {
        let deck = parse_deck(text, db).ok()?;
        let mut listed: Vec<String> =
            std::iter::once(deck.leader).chain(deck.cards.iter().copied()).map(|i| db.def(i).id.clone()).collect();
        let player = &table["players"][seat];
        let mut seen: Vec<String> = Vec::new();
        for zone in ["leader", "characters", "stage", "hand", "life", "trash", "deck"] {
            match &player[zone] {
                Value::Array(cards) => seen.extend(cards.iter().filter_map(|c| c["id"].as_str().map(str::to_owned))),
                card => seen.extend(card["id"].as_str().map(str::to_owned)),
            }
        }
        listed.sort();
        seen.sort();
        if listed != seen {
            let count = |cards: &[String], id: &str| cards.iter().filter(|c| *c == id).count();
            let ids: BTreeSet<&String> = listed.iter().chain(&seen).collect();
            let off: Vec<String> = ids
                .into_iter()
                .filter(|id| count(&listed, id) != count(&seen, id))
                .map(|id| format!("{id} x{} in the list, x{} on the table", count(&listed, id), count(&seen, id)))
                .collect();
            return Some(format!("seat {seat}: {}", off.join("; ")));
        }
    }
    None
}

/// Refuses a game whose decks hold a card with a setting the engine lacks. A card not yet on the
/// tested list is no reason to refuse: a replay is how it gets there.
fn check_decks(
    db: &CardDb,
    rec: &RecordedGame,
    opts: &ReplayOptions,
    report: &mut GameReport,
) -> Option<Mismatch> {
    if let Some(wrong) = deck_texts_differ_from_table(db, rec) {
        return Some(mismatch(
            rec,
            0,
            MismatchKind::Load,
            "load: the deck lists don't match the cards on the first table",
            wrong,
            Value::Null,
            Value::Null,
        ));
    }
    let mut problems = Vec::new();
    for (seat, name) in rec.decks.iter().enumerate() {
        match deck_text(rec, seat, opts).and_then(|text| parse_deck(&text, db).map_err(|e| e.to_string())) {
            Err(e) => problems.push(format!("deck {name} can't be checked: {e}")),
            Ok(deck) => {
                report
                    .deck_cards
                    .extend(std::iter::once(deck.leader).chain(deck.cards.iter().copied()).map(|i| db.def(i).id.clone()));
                if let Err(Unsupported { cards }) = check_pieces(&deck, db) {
                    for (card, settings) in cards {
                        report.unsupported.entry(card).or_default().extend(settings);
                    }
                }
            }
        }
    }
    if opts.allow_unsupported || (report.unsupported.is_empty() && problems.is_empty()) {
        return None;
    }
    let mut detail = String::new();
    for (card, settings) in &report.unsupported {
        let list: Vec<&str> = settings.iter().map(String::as_str).collect();
        detail.push_str(&format!("{card}: {}\n", list.join(", ")));
    }
    for p in problems {
        detail.push_str(&format!("{p}\n"));
    }
    Some(mismatch(
        rec,
        0,
        MismatchKind::Unsupported,
        "the decks hold cards the engine refuses",
        detail,
        Value::Null,
        json!(report.unsupported),
    ))
}

// ---------------------------------------------------------------------------------------------
// Reading values

/// A value as one canonical string, whatever order its keys were written in.
pub(crate) fn canon(v: &Value) -> String {
    match v {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let parts: Vec<String> = keys
                .into_iter()
                .map(|k| format!("{k:?}:{}", canon(&map[k])))
                .collect();
            format!("{{{}}}", parts.join(","))
        }
        Value::Array(a) => format!("[{}]", a.iter().map(canon).collect::<Vec<_>>().join(",")),
        other => other.to_string(),
    }
}

pub struct Difference {
    /// Where the tables first differ, as `players[1].hand[2].counter`.
    pub path: String,
    /// The path with its numbers taken out and the card named, which equal causes share.
    pub cause: String,
    pub expected: Value,
    pub got: Value,
}

/// The engine's table, as it is compared with `recorded`. `placed` and `to_top` are compared only
/// when the recorded table has them: recordings made before 2026-11-14 never do.
pub(crate) fn engine_table(g: &Game, recorded: &Value, version: RecordVersion) -> Value {
    let mut table = normalize(&export_state(g), version);
    if let Some(keys) = table.as_object_mut() {
        for key in ["placed", "to_top"] {
            if recorded.get(key).is_none() {
                keys.remove(key);
            }
        }
    }
    table
}

/// The first place `want` and `got` differ. Values shown are the card or list that holds it.
pub fn first_difference(want: &Value, got: &Value) -> Option<Difference> {
    fn walk(
        path: &mut Vec<String>,
        want: &Value,
        got: &Value,
    ) -> Option<(Vec<String>, Value, Value)> {
        match (want, got) {
            (Value::Object(a), Value::Object(b)) => {
                let mut keys: Vec<&String> = a.keys().chain(b.keys()).collect();
                keys.sort();
                keys.dedup();
                for k in keys {
                    path.push(k.clone());
                    let d = match (a.get(k), b.get(k)) {
                        (Some(x), Some(y)) => walk(path, x, y),
                        (x, y) => Some((
                            path.clone(),
                            x.cloned().unwrap_or(Value::Null),
                            y.cloned().unwrap_or(Value::Null),
                        )),
                    };
                    path.pop();
                    if d.is_some() {
                        return d;
                    }
                }
                None
            }
            (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
                for (i, (x, y)) in a.iter().zip(b).enumerate() {
                    path.push(format!("[{i}]"));
                    let d = walk(path, x, y);
                    path.pop();
                    if d.is_some() {
                        return d;
                    }
                }
                None
            }
            _ if want == got => None,
            _ => Some((path.clone(), want.clone(), got.clone())),
        }
    }
    let (segments, w, g) = walk(&mut Vec::new(), want, got)?;
    let path = segments.iter().fold(String::new(), |mut acc, s| {
        if !s.starts_with('[') && !acc.is_empty() {
            acc.push('.');
        }
        acc.push_str(s);
        acc
    });
    // The card (an object with a uid) that holds the difference, if there is one.
    let mut holder = want;
    let mut card_end = None;
    for (n, seg) in segments.iter().enumerate() {
        holder = match seg
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .and_then(|s| s.parse::<usize>().ok())
        {
            Some(i) => &holder[i],
            None => &holder[seg.as_str()],
        };
        if holder.get("uid").is_some() {
            card_end = Some((n, holder.clone()));
            break;
        }
    }
    let plain: String = {
        let mut out = String::new();
        let mut depth = 0;
        for c in path.chars() {
            match c {
                '[' => depth += 1,
                ']' => depth -= 1,
                _ if depth == 0 => out.push(c),
                _ => {}
            }
        }
        out
    };
    let (expected, got_shown, cause) = match card_end {
        Some((n, card)) => {
            let mut other = got;
            for seg in &segments[..=n] {
                other = match seg
                    .strip_prefix('[')
                    .and_then(|s| s.strip_suffix(']'))
                    .and_then(|s| s.parse::<usize>().ok())
                {
                    Some(i) => &other[i],
                    None => &other[seg.as_str()],
                };
            }
            let id = card["id"].as_str().unwrap_or("?");
            (card.clone(), other.clone(), format!("{plain} ({id})"))
        }
        None => (w, g, plain),
    };
    Some(Difference {
        path,
        cause,
        expected,
        got: got_shown,
    })
}

/// A recorded action in words, naming its card by the table it was recorded at.
pub fn describe_action(v: &Value, table: &Value) -> String {
    let name = |uid: &Value| -> String {
        let Some(u) = uid.as_i64() else {
            return "?".to_owned();
        };
        if u >= i64::from(ORDER_BASE) {
            let i = (u - i64::from(ORDER_BASE)) as usize;
            let id = table["action_choices"][i]["id"].as_str().unwrap_or("?");
            return format!("the waiting effect of {id}");
        }
        for p in 0..2 {
            for zone in [
                "leader",
                "characters",
                "stage",
                "hand",
                "trash",
                "life",
                "deck",
            ] {
                let list: Vec<&Value> = match &table["players"][p][zone] {
                    Value::Array(a) => a.iter().collect(),
                    Value::Null => Vec::new(),
                    one => vec![one],
                };
                if let Some(c) = list.into_iter().find(|c| c["uid"].as_i64() == Some(u)) {
                    return format!("{} ({zone})", c["id"].as_str().unwrap_or("?"));
                }
            }
        }
        format!("card {u}")
    };
    match v["kind"].as_str().unwrap_or("?") {
        "deploy" => format!("deploy {}", name(&v["card"])),
        "attack" => format!("attack with {}", name(&v["card"])),
        "attach" => format!("give DON!! to {}", name(&v["target"])),
        "ability" => format!("use the ability of {}", name(&v["card"])),
        "end_turn" => "end the turn".to_owned(),
        "click" => format!("pick {}", name(&v["card"])),
        "button" => format!("the {} button", v["button"].as_str().unwrap_or("?")),
        other => other.to_owned(),
    }
}
