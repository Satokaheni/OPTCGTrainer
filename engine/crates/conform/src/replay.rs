//! Plays one recorded game through the engine, decision by decision, and holds the engine to the
//! recording: the options it offers, the table it reaches, and the cards it has revealed. A
//! difference is excused only by an entry of `known_differences.json` whose matcher accepts it.
//! Anything else stops that game and becomes its first mismatch.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::panic::{self, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::{Arc, Once};

use optcg_cards::repo_path;
use optcg_cards::{CardDb, Unsupported, check_deck, load_deck};
use optcg_core::effects::ORDER_BASE;
use optcg_core::import::card_db;
use optcg_core::{Action, ButtonKind, Event, Game, Seat, Uid, ZoneKind};
use optcg_simfmt::{
    LogMemory, RecordVersion, SeatRules, TranslateError, export_state, from_sim_action,
    import_start, import_table, log_lines_tracked, normalize, resync_after_redraw,
    resync_deck_order, to_sim_action,
};
use serde::Serialize;
use serde_json::{Value, json};

use crate::differences::{
    Differences, EngineEffect, LeftOut, MatchCtx, Ordering, Site, d013_answer,
};
use crate::gaps;
use crate::load::RecordedGame;
use crate::reveals::RevealTracker;

const FINALIZE: Action = Action::Button {
    kind: ButtonKind::FinalizeTopDeck,
    choice: -1,
};
/// Moves made to fill one gap, at most. A gap is a few DON!! attaches.
const MAX_GAP_MOVES: usize = 40;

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
}

impl GameReport {
    pub fn new(source: &str, game: i64, total_decisions: u32) -> GameReport {
        GameReport {
            source: source.to_owned(),
            game,
            total_decisions,
            decisions: 0,
            matched: 0,
            excused: BTreeMap::new(),
            not_compared: 0,
            filled: Filled::default(),
            left_rules: None,
            failure: None,
            unsupported: BTreeMap::new(),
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
    IN_REPLAY.with(|c| c.set(true));
    let result = panic::catch_unwind(AssertUnwindSafe(|| {
        play(&db, game, diffs, opts, &mut report)
    }));
    IN_REPLAY.with(|c| c.set(false));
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

fn play(
    db: &Arc<CardDb>,
    rec: &RecordedGame,
    diffs: &Differences,
    opts: &ReplayOptions,
    report: &mut GameReport,
) {
    if let Some(failure) = check_decks(db, rec, opts, report) {
        report.failure = Some(failure);
        return;
    }
    let first = &rec.moves[0];
    let start = if first.state["phase"] == "Start_WaitOnMulliganChoice" {
        import_start(db.clone(), &first.state, rec.first, opts.seed)
    } else {
        import_table(db.clone(), &first.state, rec.first, opts.seed)
    };
    let mut g = match start {
        Ok(g) => g,
        Err(e) => {
            report.failure = Some(mismatch(
                rec,
                0,
                MismatchKind::Table,
                "table: the first table can't be imported",
                e.to_string(),
                Value::Null,
                Value::Null,
            ));
            return;
        }
    };
    // The sim keeps a put-back open with one card left and asks for Finalize.
    g.set_wait_for_finalize(true);
    let flagged = rec.moves.iter().any(|m| m.forced || m.last_noop.is_some());
    let memory = LogMemory::new(&g);
    let mut r = Replayer {
        db,
        rec,
        diffs,
        opts,
        g,
        rules: [Seat::P0, Seat::P1].map(|s| {
            let mut rules = SeatRules::new(rec.human_seat != Some(s));
            rules.put_back_picks &= lists_put_back_picks(rec, s);
            rules
        }),
        flagged,
        seq: 0,
        memory,
        rec_tracker: RevealTracker::default(),
        eng_tracker: RevealTracker::default(),
        eng_lines: Vec::new(),
        ordering: None,
        tables: None,
        report,
    };
    r.run();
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

fn mismatch(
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

fn check_decks(
    db: &CardDb,
    rec: &RecordedGame,
    opts: &ReplayOptions,
    report: &mut GameReport,
) -> Option<Mismatch> {
    let mut problems = Vec::new();
    for name in &rec.decks {
        let path = opts.decks_dir.join(format!("{name}.txt"));
        match load_deck(&path, db) {
            Err(e) => problems.push(format!("deck {name} can't be checked: {e}")),
            Ok(deck) => {
                if let Err(Unsupported { cards }) = check_deck(&deck, db) {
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

/// What a decision's comparison looked at, kept for the entries asked about the pick.
#[derive(Clone)]
struct Tables {
    rec: Value,
    eng: Value,
    options: Vec<Action>,
    effect: Option<EngineEffect>,
    trigger: Option<EngineEffect>,
    boosts: Vec<(Uid, i32)>,
}

enum Verdict {
    /// Everything matched, apart from what these entries excused.
    Ok {
        excused: Vec<&'static str>,
    },
    /// An entry says the game left the rules here.
    Stop(&'static str),
    Fail(Box<Mismatch>),
}

struct Replayer<'a> {
    db: &'a Arc<CardDb>,
    rec: &'a RecordedGame,
    diffs: &'a Differences,
    opts: &'a ReplayOptions,
    g: Game,
    rules: [SeatRules; 2],
    /// The recording was made with the bridge sending its one-option decisions.
    flagged: bool,
    seq: u32,
    memory: LogMemory,
    rec_tracker: RevealTracker,
    eng_tracker: RevealTracker,
    /// The engine's lines since the last recorded decision.
    eng_lines: Vec<String>,
    ordering: Option<Ordering>,
    tables: Option<Tables>,
    report: &'a mut GameReport,
}

impl Replayer<'_> {
    fn run(&mut self) {
        let n = self.rec.moves.len();
        let mut i = 0;
        while i < n {
            self.report.decisions = i as u32 + 1;
            #[cfg(feature = "testing")]
            if self.opts.panic_at_decision == Some(i as u32) {
                panic!("injected panic at decision {i}");
            }
            if let Some((id, span)) = self.recorded_only(i) {
                *self.report.excused.entry(id.to_owned()).or_default() += 1;
                if self.diffs.stops_game(id) {
                    self.report.left_rules = Some((i as u32, id.to_owned()));
                    return;
                }
                for m in &self.rec.moves[i..i + span] {
                    self.rec_tracker.feed(&m.log);
                }
                i += span;
                continue;
            }
            self.rec_tracker.feed(&self.rec.moves[i].log);
            match self.align(i) {
                Verdict::Fail(mm) => {
                    self.report.failure = Some(*mm);
                    return;
                }
                Verdict::Stop(id) => {
                    self.report.left_rules = Some((i as u32, id.to_owned()));
                    *self.report.excused.entry(id.to_owned()).or_default() += 1;
                    return;
                }
                Verdict::Ok { excused } => {
                    for id in excused {
                        *self.report.excused.entry(id.to_owned()).or_default() += 1;
                        if crate::differences::needs_recorded_order(id)
                            && let Err(mm) = self.adopt_recorded_order(i)
                        {
                            self.report.failure = Some(*mm);
                            return;
                        }
                    }
                    self.report.matched += 1;
                }
            }
            self.ordering = None;
            if let Some(mm) = self.reveals_mismatch(i) {
                self.report.failure = Some(mm);
                return;
            }
            self.eng_lines.clear();
            match self.pick(i) {
                Ok(consumed) => i += consumed,
                Err(mm) => {
                    self.report.failure = Some(*mm);
                    return;
                }
            }
        }
        self.finish();
    }

    // -----------------------------------------------------------------------------------------
    // Comparing

    fn align(&mut self, i: usize) -> Verdict {
        let Verdict::Fail(first) = self.compare(i) else {
            return self.compare(i);
        };
        let mut applied = 0;
        let mut last = None;
        let verdict = self.fill_gap(i, &mut applied, &mut last);
        if let Some(v) = verdict {
            return v;
        }
        let mut mm = last.unwrap_or(first);
        if applied > 0 {
            mm.detail = format!("after filling {applied} missed moves: {}", mm.detail);
        } else {
            mm.detail = format!(
                "{} (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to {} moves finds no run that reaches the recorded table)",
                mm.detail, self.opts.search_depth
            );
        }
        self.as_gap_if_elsewhere(i, &mut mm);
        Verdict::Fail(mm)
    }

    /// The engine asks someone else, or something else, than the recording.
    fn as_gap_if_elsewhere(&self, i: usize, mm: &mut Mismatch) {
        let m = &self.rec.moves[i];
        let d = self.g.decision();
        let there = (d.actor, self.g.phase().sim_name());
        let want = (m.actor, m.state["phase"].as_str().unwrap_or_default());
        if there.0 != want.0 || there.1 != want.1 {
            mm.what = MismatchKind::Gap;
            mm.cause = format!(
                "gap: the engine is at {} but the recording is at {}",
                there.1, want.1
            );
            mm.expected = json!({"actor": want.0.index(), "phase": want.1});
            mm.got = json!({"actor": there.0.index(), "phase": there.1});
        }
    }

    fn engine_effect(&self) -> Option<EngineEffect> {
        self.g.effect().map(|e| self.named(e.card))
    }

    fn resolving_trigger(&self) -> Option<EngineEffect> {
        self.g.resolving_trigger().map(|card| self.named(card))
    }

    fn named(&self, card: Uid) -> EngineEffect {
        EngineEffect {
            card,
            card_id: card_db(&self.g).def(self.g.card(card).card).id.clone(),
        }
    }

    fn ctx<'b>(&'b self, i: usize, t: &'b Tables, site: Site<'b>) -> MatchCtx<'b> {
        MatchCtx {
            db: self.db,
            rec: self.rec,
            index: i,
            recorded_table: &t.rec,
            engine_table: &t.eng,
            engine_options: &t.options,
            engine_effect: t.effect.as_ref(),
            resolving_trigger: t.trigger.as_ref(),
            outcome: self.g.outcome(),
            ordering: self.ordering.as_ref(),
            battle_boosts: &t.boosts,
            site,
        }
    }

    fn ask(&self, i: usize, t: &Tables, site: Site) -> Option<&'static str> {
        self.diffs.excuse(&self.ctx(i, t, site))
    }

    /// The engine's cards with power until the end of the battle.
    fn battle_boosts(&self) -> Vec<(Uid, i32)> {
        let mut out = Vec::new();
        for seat in Seat::BOTH {
            for zone in [ZoneKind::Leader, ZoneKind::Characters] {
                for &(uid, _) in &self.g.zone(seat, zone) {
                    let boost = self.g.card(uid).power_this_battle;
                    if boost != 0 {
                        out.push((uid, boost));
                    }
                }
            }
        }
        out
    }

    fn compare(&mut self, i: usize) -> Verdict {
        let m = &self.rec.moves[i];
        let version = self.rec.version;
        let mut recorded: Vec<(&Value, Action)> = Vec::new();
        for v in &m.actions {
            match from_sim_action(&self.g, v) {
                Ok(a) => recorded.push((v, a)),
                Err(e) => return Verdict::Fail(Box::new(self.translate_failure(i, v, &e))),
            }
        }
        let d = self.g.decision();
        let unfiltered = d.options.clone();
        let filtered = self.rules[d.actor.index()].filter(&self.g, &unfiltered);
        let tables = Tables {
            rec: normalize(&m.state, version),
            eng: engine_table(&self.g, &m.state, version),
            options: unfiltered.clone(),
            effect: self.engine_effect(),
            trigger: self.resolving_trigger(),
            boosts: self.battle_boosts(),
        };

        let verdict = self.compare_with(i, &tables, &recorded, &filtered, &unfiltered);
        self.tables = Some(tables);
        if let Verdict::Fail(_) = verdict {
            let t = self.tables.as_ref().expect("just set");
            if let Some(id) = self.ask(i, t, Site::WholeDecision)
                && self.diffs.stops_game(id)
            {
                return Verdict::Stop(id);
            }
        }
        verdict
    }

    fn compare_with(
        &self,
        i: usize,
        t: &Tables,
        recorded: &[(&Value, Action)],
        filtered: &[Action],
        unfiltered: &[Action],
    ) -> Verdict {
        let m = &self.rec.moves[i];
        let phase = m.state["phase"].as_str().unwrap_or_default().to_owned();
        let engine_json: Vec<Value> = filtered.iter().map(|a| to_sim_action(&self.g, a)).collect();
        let mut excused: Vec<&'static str> = Vec::new();
        let options_failure = |cause: String, detail: String| {
            Verdict::Fail(Box::new(mismatch(
                self.rec,
                i,
                MismatchKind::Options,
                &cause,
                detail,
                json!(m.actions),
                json!(engine_json),
            )))
        };

        let mut rec_left: Vec<String> = m.actions.iter().map(canon).collect();
        let mut eng_only: Vec<(&Action, &Value)> = Vec::new();
        for (a, v) in filtered.iter().zip(&engine_json) {
            match rec_left.iter().position(|r| *r == canon(v)) {
                Some(p) => {
                    rec_left.swap_remove(p);
                }
                None => eng_only.push((a, v)),
            }
        }
        for key in rec_left {
            let (v, _) = recorded
                .iter()
                .find(|(v, _)| canon(v) == key)
                .expect("a recorded option");
            match self.ask(i, t, Site::RecordedExtra { action: v }) {
                Some(id) => excused.push(id),
                None => {
                    return options_failure(
                        format!(
                            "options: only the recording has {} [{phase}]",
                            describe_action(v, &t.rec)
                        ),
                        format!(
                            "the recording offers {} and the engine doesn't",
                            describe_action(v, &t.rec)
                        ),
                    );
                }
            }
        }
        if let Some((_, v)) = eng_only.first() {
            return options_failure(
                format!(
                    "options: only the engine has {} [{phase}]",
                    describe_action(v, &t.eng)
                ),
                format!(
                    "the engine offers {} and the recording doesn't",
                    describe_action(v, &t.eng)
                ),
            );
        }
        for v in &engine_json {
            if let Some(id) = self.ask(i, t, Site::Forbidden { action: v }) {
                return options_failure(
                    format!("options: the engine offers a move {id} forbids [{phase}]"),
                    format!(
                        "the engine offers {}, which {id} says it must not",
                        describe_action(v, &t.rec)
                    ),
                );
            }
        }
        let dropped_picks = unfiltered
            .iter()
            .any(|a| matches!(a, Action::Pick(_)) && !filtered.contains(a));
        if dropped_picks {
            match self.ask(i, t, Site::OrderingPicksDropped) {
                Some(id) => excused.push(id),
                None => {
                    return options_failure(
                        format!("options: picks hidden outside a deck-bottom prompt [{phase}]"),
                        "the seat rules hid picks where no entry says the bridge lists only Finalize".to_owned(),
                    );
                }
            }
        }

        let mut adjusted: Option<Tables> = None;
        for what in LeftOut::ALL {
            let now = adjusted.as_ref().unwrap_or(t);
            let ctx = self.ctx(i, now, Site::LeftOut(what));
            if let Some(id) = self.diffs.excuse(&ctx) {
                excused.push(id);
                let eng = what.adjust(&ctx);
                adjusted = Some(Tables { eng, ..now.clone() });
            }
        }
        let t = adjusted.as_ref().unwrap_or(t);
        if t.eng != t.rec {
            match self.ask(i, t, Site::Table) {
                Some(id) => excused.push(id),
                None => {
                    let diff = first_difference(&t.rec, &t.eng).expect("the tables differ");
                    return Verdict::Fail(Box::new(mismatch(
                        self.rec,
                        i,
                        MismatchKind::Table,
                        &format!("table: {} [{phase}]", diff.cause),
                        format!("{} differs", diff.path),
                        diff.expected,
                        diff.got,
                    )));
                }
            }
        }
        excused.dedup();
        Verdict::Ok { excused }
    }

    fn translate_failure(&self, i: usize, v: &Value, e: &TranslateError) -> Mismatch {
        let cause = match e {
            TranslateError::UnknownButton(b) => format!("translate: the engine has no button {b}"),
            other => format!("translate: {other}"),
        };
        mismatch(
            self.rec,
            i,
            MismatchKind::Translate,
            &cause,
            e.to_string(),
            v.clone(),
            Value::Null,
        )
    }

    fn reveals_mismatch(&self, i: usize) -> Option<Mismatch> {
        for seat in 0..2 {
            let (want, got) = (
                self.rec_tracker.known_in_hand(seat),
                self.eng_tracker.known_in_hand(seat),
            );
            if want != got {
                return Some(mismatch(
                    self.rec,
                    i,
                    MismatchKind::Reveals,
                    &format!("reveals: the cards known in seat {seat}'s hand differ"),
                    format!("the cards of seat {seat}'s hand the other seat has seen differ"),
                    json!(want),
                    json!(got),
                ));
            }
        }
        None
    }

    // -----------------------------------------------------------------------------------------
    // Filling what the recording lacks

    /// Makes the moves the recording lacks until the engine is at decision `i`: those the log names,
    /// then a lone answer the bridge gives itself, then a search. `Some` once it is there.
    fn fill_gap(
        &mut self,
        i: usize,
        applied: &mut usize,
        last: &mut Option<Box<Mismatch>>,
    ) -> Option<Verdict> {
        let mut queue: VecDeque<Action> =
            gaps::from_log(&self.g, &self.rec.moves[i].log, &self.eng_lines).into();
        let mut searched = false;
        for _ in 0..MAX_GAP_MOVES {
            match self.compare(i) {
                Verdict::Fail(mm) => *last = Some(mm),
                done => return Some(done),
            }
            let legal = self.g.decision().options.clone();
            if let Some(id) = self.engine_only(i) {
                let answer = d013_answer(
                    &legal,
                    &normalize(&self.rec.moves[i].state, self.rec.version),
                );
                if self.apply(&answer).is_err() {
                    break;
                }
                *self.report.excused.entry(id.to_owned()).or_default() += 1;
                continue;
            }
            if let Some(a) = queue.front().copied()
                && legal.contains(&a)
            {
                queue.pop_front();
                if self.apply(&a).is_err() {
                    break;
                }
                self.report.filled.log += 1;
                *applied += 1;
                continue;
            }
            if let Some(a) = self.auto_move() {
                if self.apply(&a).is_err() {
                    break;
                }
                self.report.filled.auto += 1;
                *applied += 1;
                continue;
            }
            if !searched {
                searched = true;
                let target = &self.rec.moves[i].state;
                if let Some(path) = gaps::search(
                    &self.g,
                    target,
                    self.rec.version,
                    self.opts.search_depth,
                    self.opts.search_nodes,
                    self.diffs.entry("D015").is_some(),
                ) {
                    for a in path {
                        if self.apply(&a).is_err() {
                            return None;
                        }
                        self.report.filled.search += 1;
                        self.report.not_compared += 1;
                        *applied += 1;
                    }
                    continue;
                }
            }
            break;
        }
        None
    }

    /// An entry that says recorded decision `i` is a question the engine never asks, and how many
    /// recorded decisions it lasts.
    fn recorded_only(&self, i: usize) -> Option<(&'static str, usize)> {
        let state = &self.rec.moves[i].state;
        if state["effect"].is_null()
            && crate::differences::order_click(&self.rec.moves[i]).is_none()
            && self.g.outcome().is_none()
        {
            return None;
        }
        let t = Tables {
            rec: normalize(state, self.rec.version),
            eng: engine_table(&self.g, state, self.rec.version),
            options: self.g.decision().options.clone(),
            effect: self.engine_effect(),
            trigger: self.resolving_trigger(),
            boosts: Vec::new(),
        };
        self.diffs
            .skip_recorded(&self.ctx(i, &t, Site::RecordedOnly))
    }

    /// An entry that says the engine's current question is one the recordings never contain.
    fn engine_only(&self, i: usize) -> Option<&'static str> {
        let t = Tables {
            rec: Value::Null,
            eng: Value::Null,
            options: self.g.decision().options.clone(),
            effect: self.engine_effect(),
            trigger: self.resolving_trigger(),
            boosts: Vec::new(),
        };
        self.ask(i, &t, Site::EngineOnlyDecision)
    }

    /// The move the bridge makes without asking: a lone "no block", and, in a recording made before
    /// the bridge sent its one-option decisions, an AI seat's only option.
    fn auto_move(&self) -> Option<Action> {
        let d = self.g.decision();
        let seat = d.actor.index();
        let options = self.rules[seat].filter(&self.g, &d.options);
        let a = self.rules[seat].auto(&options)?;
        let lone_no_block = matches!(
            a,
            Action::Button {
                kind: ButtonKind::NoBlocker,
                ..
            }
        );
        (lone_no_block || !self.flagged).then_some(a)
    }

    /// Applies a move on the engine's side and keeps what follows from it: the lines, the seat
    /// rules, the ordering step.
    fn apply(&mut self, a: &Action) -> Result<Vec<Event>, optcg_core::Illegal> {
        let actor = self.g.decision().actor;
        // The cards the effect is looking at when it puts the rest in order are the ones placed.
        let looking: Vec<Uid> = self.g.shown().to_vec();
        let source = (*a == FINALIZE)
            .then(|| self.engine_effect().map(|e| e.card_id))
            .flatten();
        let events = self.g.apply(a)?;
        let lines = log_lines_tracked(&self.g, &events, &mut self.seq, &mut self.memory);
        self.eng_tracker.feed(&lines);
        self.eng_lines.extend(lines);
        self.rules[actor.index()].observe(a, false);
        // Kept through the moves that fill the gap to the next recorded decision, which reads it.
        // A seat whose picks the recording lists plays them, so its order has to match: no excuse.
        if let Some(source_id) = source.filter(|_| !self.rules[actor.index()].put_back_picks) {
            self.ordering = Some(Ordering {
                source_id,
                placed: looking
                    .iter()
                    .map(|&uid| (uid, self.g.card(uid).owner))
                    .filter(|&(uid, owner)| {
                        self.g
                            .zone(owner, ZoneKind::Deck)
                            .iter()
                            .any(|&(u, _)| u == uid)
                    })
                    .collect(),
            });
        }
        Ok(events)
    }

    /// D003: the recorded table has the cards just placed at the bottom of a deck in another order.
    /// The engine takes the order from it, which `resync_deck_order` only does for those cards.
    fn adopt_recorded_order(&mut self, i: usize) -> Result<(), Box<Mismatch>> {
        let Some(ordering) = self.ordering.take() else {
            return Ok(());
        };
        for seat in Seat::BOTH {
            let placed: Vec<Uid> = ordering
                .placed
                .iter()
                .filter(|(_, o)| *o == seat)
                .map(|(u, _)| *u)
                .collect();
            if placed.is_empty() {
                continue;
            }
            if let Err(e) = resync_deck_order(&mut self.g, &self.rec.moves[i].state, seat, &placed)
            {
                return Err(Box::new(mismatch(
                    self.rec,
                    i,
                    MismatchKind::Table,
                    "table: the recorded deck order can't be adopted",
                    e.to_string(),
                    Value::Null,
                    Value::Null,
                )));
            }
        }
        Ok(())
    }

    // -----------------------------------------------------------------------------------------
    // The pick

    /// Plays the recorded pick, or skips it where an entry says it did nothing. Returns how many
    /// recorded decisions that covers.
    fn pick(&mut self, i: usize) -> Result<usize, Box<Mismatch>> {
        let rec = self.rec;
        let m = &rec.moves[i];
        let chosen = &m.actions[m.chosen];
        let rec_table = self
            .tables
            .as_ref()
            .expect("the decision was compared")
            .rec
            .clone();
        let skip = {
            let tables = self.tables.as_ref().expect("the decision was compared");
            let ctx = MatchCtx {
                db: self.db,
                rec: self.rec,
                index: i,
                recorded_table: &rec_table,
                engine_table: &tables.eng,
                engine_options: &tables.options,
                engine_effect: tables.effect.as_ref(),
                resolving_trigger: tables.trigger.as_ref(),
                outcome: None,
                ordering: self.ordering.as_ref(),
                battle_boosts: &tables.boosts,
                site: Site::NoEffectPick,
            };
            self.diffs.skip_pick(&ctx)
        };
        if let Some((id, span)) = skip {
            *self.report.excused.entry(id.to_owned()).or_default() += 1;
            for later in &rec.moves[i + 1..(i + span).min(rec.moves.len())] {
                self.rec_tracker.feed(&later.log);
            }
            return Ok(span);
        }
        let action = from_sim_action(&self.g, chosen)
            .map_err(|e| Box::new(self.translate_failure(i, chosen, &e)))?;
        let events = self.apply(&action).map_err(|e| {
            Box::new(mismatch(
                self.rec,
                i,
                MismatchKind::Options,
                &format!(
                    "options: the engine refuses the recorded pick of {}",
                    describe_action(chosen, &rec_table)
                ),
                format!(
                    "the engine refuses {}: {e}",
                    describe_action(chosen, &rec_table)
                ),
                chosen.clone(),
                Value::Null,
            ))
        })?;
        if let Some(Event::Mulligan { seat, .. }) = events
            .iter()
            .find(|e| matches!(e, Event::Mulligan { redrew: true, .. }))
            && let Some(next) = rec.moves.get(i + 1)
        {
            resync_after_redraw(&mut self.g, &next.state, *seat, &events).map_err(|e| {
                Box::new(mismatch(
                    self.rec,
                    i + 1,
                    MismatchKind::Table,
                    "table: the redrawn hand can't be matched to the recording",
                    e.to_string(),
                    Value::Null,
                    Value::Null,
                ))
            })?;
        }
        Ok(1)
    }

    // -----------------------------------------------------------------------------------------
    // The end

    fn finish(&mut self) {
        let Some(winner) = self.rec.winner else {
            return;
        };
        let last = self.rec.moves.len() - 1;
        if self.rec.reason == "concede" {
            self.g.concede(winner.other());
        } else {
            for _ in 0..64 {
                if self.g.outcome().is_some() {
                    break;
                }
                let Some(a) = self.auto_move() else { break };
                if self.apply(&a).is_err() {
                    break;
                }
            }
        }
        let fail = |what: String, got: Value| {
            Box::new(mismatch(
                self.rec,
                last,
                MismatchKind::Outcome,
                "outcome: the game doesn't end as the recording does",
                what,
                json!({"winner": winner.index(), "reason": self.rec.reason}),
                got,
            ))
        };
        match self.g.outcome() {
            None => {
                self.report.failure = Some(*fail(
                    format!(
                        "the recording ends with seat {} winning ({}), and the engine's game is at {}",
                        winner.index(),
                        self.rec.reason,
                        self.g.phase().sim_name()
                    ),
                    json!({"phase": self.g.phase().sim_name()}),
                ));
            }
            Some(o) if o.winner == Some(winner) => {}
            Some(o) => {
                let tables = Tables {
                    rec: normalize(&self.rec.moves[last].state, self.rec.version),
                    eng: engine_table(&self.g, &self.rec.moves[last].state, self.rec.version),
                    options: Vec::new(),
                    effect: None,
                    trigger: None,
                    boosts: Vec::new(),
                };
                match self.ask(
                    last,
                    &tables,
                    Site::Outcome {
                        recorded_winner: Some(winner),
                    },
                ) {
                    Some(id) => *self.report.excused.entry(id.to_owned()).or_default() += 1,
                    None => {
                        self.report.failure = Some(*fail(
                            format!(
                                "the engine's game ends with winner {:?} by {:?}",
                                o.winner, o.reason
                            ),
                            json!({"winner": o.winner.map(Seat::index), "reason": format!("{:?}", o.reason)}),
                        ));
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Reading values

/// A value as one canonical string, whatever order its keys were written in.
fn canon(v: &Value) -> String {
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
