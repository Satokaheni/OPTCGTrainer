//! The replay test run one decision at a time, as a live sim game is followed. Each `sync` brings
//! one decision of the sim's and each `apply` its pick. The follow holds only what it was given, so
//! a judgment that reads a later decision waits for the sync that brings it:
//!
//! - a pick an entry skips because the table after it is the same (D001, D002) is judged at the
//!   next sync, as is what a pick takes from the next table (a redrawn hand);
//! - D007's attack, then Cancel at the target, is judged two syncs on. Meanwhile the attack is
//!   played, so the engine asks the target with the sim, and the state before it is kept to undo
//!   both picks;
//! - a decision only the sim asks (an order click, a replacement prompt, D021's last decision) is
//!   held until the prompt or the game is over. The engine isn't at it meanwhile.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use std::sync::{Arc, OnceLock};

use optcg_cards::{CardDb, check_deck, check_pieces, parse_deck};
use optcg_core::import::card_db;
use optcg_core::{Action, ButtonKind, Event, Game, Seat, Uid, ZoneKind};
use optcg_simfmt::seat_rules::observe_move;
use optcg_simfmt::{
    LogMemory, RecordVersion, SeatRules, TranslateError, canonical_don_clicks,
    don_cards_difference, from_sim_action_with, import_start, import_table, log_lines_tracked,
    normalize, resync_after_redraw, resync_deck_order, to_sim_action_with,
};
use serde_json::{Value, json};

use crate::differences::{
    Differences, EngineEffect, LeftOut, MatchCtx, Ordering, Site, TriggerTrash, d013_answer, d067_answer, note_trigger_trash,
    attackers_counter_window, block_window_leftover, counter_step_after_a_declined_prompt, dead_button,
    needs_recorded_order, order_click, order_question,
};
use crate::gaps;
use crate::load::{RecordedGame, RecordedMove};
use crate::old_format::{self, Span, SpanEngine};
use crate::replay::{
    GameReport, Mismatch, MismatchKind, ReplayOptions, canon, describe_action, engine_table,
    first_difference, mismatch,
};
use crate::reveals::RevealTracker;
use crate::tested::{self, GameUses};

/// The sim's own buttons for a "DON!! -N" price that has nothing left to pick.
fn is_select_don_button(name: &str) -> bool {
    matches!(name, "SelectAttachedDon")
}

const FINALIZE: Action = Action::Button {
    kind: ButtonKind::FinalizeTopDeck,
    choice: -1,
};
/// Moves made to fill one gap, at most. A gap is a few DON!! attaches.
const MAX_GAP_MOVES: usize = 40;

/// What a follow is told before the first decision.
#[derive(Clone, Debug)]
pub struct FollowSetup {
    /// Both decks as `NxCARDID` lines, leader first.
    pub decks: [String; 2],
    pub first: Seat,
    /// The person's seat. Every other seat is one of the bridge's AIs.
    pub human_seat: Option<Seat>,
    /// Whether the bridge lists each seat's put-back order (D003).
    pub put_back_picks: [bool; 2],
    /// The bridge sends an AI seat's one-option decisions too.
    pub flagged: bool,
    pub version: RecordVersion,
    pub seed: u64,
    pub search_depth: usize,
    pub search_nodes: usize,
    /// Follow decks the engine still refuses (development progress reports).
    pub allow_unsupported: bool,
    /// Refuse a card with effect data that isn't on the set's tested list, as a game on the board
    /// does. A replay leaves this off, because a card earns its place by being replayed.
    pub needs_tested_list: bool,
}

impl FollowSetup {
    /// Today's bridge in `play.py` games: it lists an AI seat's put-back picks and not a person's,
    /// and plays an AI seat's one-option decisions without sending them.
    pub fn live(decks: [String; 2], first: Seat, human_seat: Option<Seat>) -> FollowSetup {
        let replay = ReplayOptions::default();
        FollowSetup {
            decks,
            first,
            human_seat,
            put_back_picks: Seat::BOTH.map(|s| human_seat != Some(s)),
            flagged: false,
            version: RecordVersion::V3,
            seed: replay.seed,
            search_depth: replay.search_depth,
            search_nodes: replay.search_nodes,
            allow_unsupported: false,
            needs_tested_list: true,
        }
    }
}

/// What a call found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FollowStatus {
    /// False from an unexcused difference, or from where an entry says the game left the rules,
    /// until a restart.
    pub ok: bool,
    /// The entries that excused something during this call, once per use.
    pub excused: Vec<&'static str>,
    pub difference: Option<String>,
    pub left_rules: Option<&'static str>,
    /// The engine waits at the sim's newest decision: the same actor and phase.
    pub at_decision: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FollowError {
    /// The decks' cards the engine refuses, with the settings it can't run. A deck text that isn't
    /// a deck list is named by its seat (`deck 0`), with why.
    DeckRefused(BTreeMap<String, BTreeSet<String>>),
    /// A table the engine can't be built at, such as one in the middle of an effect.
    TableRefused(String),
    /// A sync or apply after an unexcused difference, before a restart, or after the game's end.
    Broken,
    /// A pick that isn't one of the decision's actions.
    Translate(String),
}

impl fmt::Display for FollowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FollowError::DeckRefused(cards) => {
                let list: Vec<String> = cards
                    .iter()
                    .map(|(card, why)| {
                        let why: Vec<&str> = why.iter().map(String::as_str).collect();
                        format!("{card} ({})", why.join(", "))
                    })
                    .collect();
                write!(f, "the engine refuses the decks: {}", list.join("; "))
            }
            FollowError::TableRefused(why) => write!(f, "the table can't be imported: {why}"),
            FollowError::Broken => write!(
                f,
                "the follow is broken: a difference no entry excuses came first, and only a restart continues it"
            ),
            FollowError::Translate(why) => write!(f, "the pick can't be read: {why}"),
        }
    }
}

impl std::error::Error for FollowError {}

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

/// What `recorded_only` found for a decision.
enum Later {
    /// The engine asks it too: compare it.
    Compare,
    /// Only later decisions can say.
    Wait,
    /// Only the sim asks it: an entry skips it and the decisions it lasts.
    Skip(&'static str, usize),
}

/// Where the replay's loop is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cursor {
    /// The next recorded decision to take up.
    Next(usize),
    /// This decision was compared, and its pick comes next.
    Pick(usize),
}

#[derive(Clone, Debug)]
enum Halt {
    Difference(String),
    LeftRules(&'static str),
}

/// What the follow made of the decisions so far: everything a D007 undo goes back to.
#[derive(Clone)]
struct State {
    g: Game,
    rules: [SeatRules; 2],
    seq: u32,
    memory: LogMemory,
    rec_tracker: RevealTracker,
    eng_tracker: RevealTracker,
    /// The engine's lines since the last recorded decision.
    eng_lines: Vec<String>,
    ordering: Option<Ordering>,
    /// The [Trigger] cards used so far, for D010's trash order.
    trigger_trash: Vec<TriggerTrash>,
    tables: Option<Tables>,
    report: GameReport,
    /// What the moves played since the last compared decision used. It joins the report once the
    /// table after those moves matched, so a use in the game's last move, which no later table
    /// checks, counts for nothing. A failure keeps it: the cards in it are the suspects.
    pending: GameUses,
    cursor: Cursor,
    halt: Option<Halt>,
    /// The decision after an old-format span: its table is compared with D060 and D061 applied.
    after_old: Option<usize>,
    old_used: Vec<&'static str>,
    /// The attacked card and the amount an old [Counter] Event gave it: the sim keeps it in
    /// `counter_amount` until the battle is over (D061).
    old_counter: Option<(Uid, i32)>,
    /// The game as it stood before the pick that started an old span (D066).
    old_pre: Option<OldPre>,
    /// D083: the effect whose K.O.s (`Game::effect_kos`) the trash has already had one chance to take the recording's
    /// order for.
    d083_done: Option<(Uid, u8, Vec<Uid>)>,
}

#[derive(Clone)]
struct OldPre {
    g: Game,
    pending: GameUses,
    /// The move that started the span, when it can be taken back whole: an ability, the [Counter]
    /// Event itself, or the question of a [Trigger].
    start: Option<Action>,
    /// What the follow kept of the engine's log before the move, which goes back with the game.
    eng_tracker: RevealTracker,
    eng_lines: Vec<String>,
    memory: LogMemory,
    seq: u32,
}

impl State {
    /// D083: at the first decision after an effect that K.O.'d at its own steps has ended, the sim has trashed those
    /// Characters only at its end, after what its later steps trashed. Their places take the recording's order once (as
    /// D060 does, `Game::adopt_trash_order`, public zones only), where the other cards of that trash are in the same
    /// order in both; else the table fails. An effect that steps aside for a replacement has not ended.
    fn d083_trash_order(&mut self, rec: &Value) {
        let Some(kod) = self.g.effect_kos() else { return };
        let (card, action) = (kod.card, kod.action);
        let key = (card, action, kod.cards.iter().map(|k| k.0).collect::<Vec<Uid>>());
        let db = card_db(&self.g);
        let resolving = self.g.effect().is_some_and(|e| {
            (e.card, e.action) == (card, action) || db.def(self.g.card(e.card).card).actions[usize::from(e.action)].proc.is_replacement()
        });
        if resolving || self.d083_done.as_ref() == Some(&key) {
            return;
        }
        let want = old_format::recorded_trash(rec);
        for seat in Seat::BOTH {
            let have: Vec<Uid> = self.g.zone(seat, ZoneKind::Trash).iter().map(|x| x.0).collect();
            let rest = |v: &[Uid]| v.iter().copied().filter(|u| !key.2.contains(u)).collect::<Vec<Uid>>();
            if have != want[seat.index()] && rest(&have) == rest(&want[seat.index()]) && self.g.adopt_trash_order(seat, &want[seat.index()]) {
                self.old_used.push("D083");
            }
        }
        self.d083_done = Some(key);
    }

    fn new(mut g: Game, setup: &FollowSetup, report: GameReport, next: usize) -> State {
        // The sim keeps a put-back open with one card left and asks for Finalize.
        g.set_wait_for_finalize(true);
        g.set_track_acts(true);
        let memory = LogMemory::new(&g);
        State {
            g,
            rules: Seat::BOTH.map(|s| {
                let mut rules = SeatRules::new(setup.human_seat != Some(s));
                rules.put_back_picks &= setup.put_back_picks[s.index()];
                rules
            }),
            seq: 0,
            memory,
            rec_tracker: RevealTracker::default(),
            eng_tracker: RevealTracker::default(),
            eng_lines: Vec::new(),
            ordering: None,
            trigger_trash: Vec::new(),
            tables: None,
            report,
            pending: GameUses::new(),
            cursor: Cursor::Next(next),
            halt: None,
            after_old: None,
            old_used: Vec::new(),
            old_counter: None,
            old_pre: None,
            d083_done: None,
        }
    }
}

/// A follow as the engine a span is played into: each move is made as the follow makes its own.
struct Played<'a>(&'a mut Follow);

impl SpanEngine for Played<'_> {
    fn game(&self) -> &Game {
        &self.0.s.g
    }

    fn play(&mut self, a: &Action) -> Result<(), String> {
        self.0.play_move(a).map(|_| ()).map_err(|e| e.to_string())
    }
}

/// Whether a step that is no price already ran when the first question of an old effect came: a [Trigger] that
/// draws before it asks which Character to K.O. (OP03-097) keeps the draw when the player cancels, since the sim
/// ends only the steps that are left (25402). Only a Cancel before anything ran is free (D066).
fn effect_ran_before_the_question(before: &Game, now: &Game, source: Uid) -> bool {
    let size = |g: &Game, seat: Seat, zone: ZoneKind| {
        let cards = g.zone(seat, zone);
        cards.len() - usize::from(cards.iter().any(|(u, _)| *u == source))
    };
    [Seat::P0, Seat::P1]
        .into_iter()
        .any(|s| [ZoneKind::Deck, ZoneKind::Hand, ZoneKind::Life].into_iter().any(|z| size(before, s, z) != size(now, s, z)))
}

/// The pick D007 may still skip, and the state from before it.
struct Undo {
    pick: usize,
    before: Box<State>,
}

/// A sim game followed decision by decision, held to the sim as the replay test holds a recording.
pub struct Follow {
    db: Arc<CardDb>,
    diffs: Arc<Differences>,
    setup: FollowSetup,
    /// The decisions synced so far. The newest one's `chosen` is 0 until its pick comes.
    rec: Arc<RecordedGame>,
    /// The newest decision's pick has come.
    picked: bool,
    /// `finish` was called.
    ended: bool,
    s: State,
    undo: Option<Undo>,
    /// The state from before the last pick, kept in a game that has a card following its words, so
    /// that D069 can play that pick on the sim's own cards (the decision it was made at is the first).
    sim_before: Option<(usize, Box<State>)>,
    /// A deck holds a card that follows its words.
    tracking: bool,
    /// The cards as the sim has them, made once, for the copy that D069 plays.
    sim_db: OnceLock<Arc<CardDb>>,
    /// Whether the same game on the sim's cards gives recorded decision `.0`, once it was asked.
    sim_line_seen: std::sync::Mutex<Option<(usize, bool)>>,
    /// This is the copy on the sim's own cards, which never asks D069.
    twin: bool,
    /// The entries this call counted, for its status.
    excused_now: Vec<&'static str>,
    /// For the test that a panic is caught per game: panic on reaching this decision.
    #[cfg(feature = "testing")]
    pub(crate) panic_at: Option<u32>,
}

impl Follow {
    /// Checks both decks, builds the game at `start` (the first mulligan, or a table with no effect
    /// resolving) and syncs it.
    pub fn start(
        db: Arc<CardDb>,
        diffs: Arc<Differences>,
        setup: FollowSetup,
        start: &Value,
    ) -> Result<Follow, FollowError> {
        let mut follow = Follow::new(db, diffs, setup, start)?;
        follow.sync(start);
        Ok(follow)
    }

    /// `start` without the sync.
    pub(crate) fn new(
        db: Arc<CardDb>,
        diffs: Arc<Differences>,
        setup: FollowSetup,
        start: &Value,
    ) -> Result<Follow, FollowError> {
        let (unsupported, deck_cards) = check_decks(&db, &setup)?;
        let table = &start["state"];
        let imported = if table["phase"] == "Start_WaitOnMulliganChoice" {
            import_start(db.clone(), table, setup.first, setup.seed)
        } else {
            import_table(db.clone(), table, setup.first, setup.seed)
        };
        let g = imported.map_err(|e| FollowError::TableRefused(e.to_string()))?;
        let mut report = GameReport::new("", 0, 0);
        report.unsupported = unsupported;
        report.deck_cards = deck_cards;
        let tracking = report.deck_cards.iter().any(|id| db.idx(id).is_some_and(|c| db.def(c).sim_actions.is_some() || db.def(c).sim_card.is_some()));
        let s = State::new(g, &setup, report, 0);
        let rec = Arc::new(RecordedGame {
            source: String::new(),
            game: 0,
            first: setup.first,
            decks: [String::new(), String::new()],
            deck_texts: None,
            set: None,
            label: None,
            human_seat: setup.human_seat,
            winner: None,
            reason: String::new(),
            version: setup.version,
            moves: Vec::new(),
        });
        Ok(Follow {
            db,
            diffs,
            setup,
            rec,
            picked: false,
            ended: false,
            s,
            undo: None,
            sim_before: None,
            sim_db: OnceLock::new(),
            sim_line_seen: std::sync::Mutex::new(None),
            tracking,
            twin: false,
            excused_now: Vec::new(),
            #[cfg(feature = "testing")]
            panic_at: None,
        })
    }

    /// The game as the engine has it, hidden cards included.
    /// What the moves played since the last compared table used: the cards to suspect when the
    /// follow stops there.
    pub fn pending_uses(&self) -> tested::GameUses {
        self.s.pending.clone()
    }

    pub fn game(&self) -> &Game {
        &self.s.g
    }

    pub fn report(&self) -> &GameReport {
        &self.s.report
    }

    /// What the bridge does for `seat`, as far as the follow has seen.
    pub fn rules(&self, seat: Seat) -> &SeatRules {
        &self.s.rules[seat.index()]
    }

    /// What the engine's own log lines have recorded so far: the memory they keep.
    pub fn log_memory(&self) -> &LogMemory {
        &self.s.memory
    }

    /// The record number the engine's log lines have reached.
    pub fn record_number(&self) -> u32 {
        self.s.seq
    }

    /// For the test that an undo forgets the kept answer: keeps one.
    #[cfg(feature = "testing")]
    pub fn remember_sim_line(&self, decision: usize, answer: bool) {
        *self.sim_line_seen.lock().expect("the cache") = Some((decision, answer));
    }

    #[cfg(feature = "testing")]
    pub fn remembered_sim_line(&self) -> Option<(usize, bool)> {
        *self.sim_line_seen.lock().expect("the cache")
    }

    /// The decisions synced so far.
    #[cfg(feature = "testing")]
    pub fn recorded(&self) -> &RecordedGame {
        &self.rec
    }

    /// The sim's next decision: a decision dict, with the recorder's `by`, `step`, `forced` and
    /// `last_noop` if it has them. Its pick comes with `apply`.
    pub fn sync(&mut self, decision: &Value) -> FollowStatus {
        self.excused_now.clear();
        if self.ended {
            return over();
        }
        let healthy = !self.broken();
        let unpicked = !self.picked && !self.rec.moves.is_empty();
        match read_decision(decision) {
            Ok(m) => Arc::make_mut(&mut self.rec).moves.push(m),
            Err(why) => {
                if healthy {
                    let mm = self.unreadable(self.rec.moves.len(), why);
                    self.break_with(mm);
                }
                return self.status();
            }
        }
        self.picked = false;
        self.s.report.total_decisions = self.rec.moves.len() as u32;
        if healthy && unpicked {
            let mm = self.unreadable(self.rec.moves.len() - 2, "no pick was applied".to_owned());
            self.break_with(mm);
        } else if healthy {
            self.advance();
        }
        self.status()
    }

    /// The pick for the newest decision, as the sim reported it. The next sync judges it.
    pub fn apply(&mut self, action: &Value) -> Result<(), FollowError> {
        if self.ended || self.broken() {
            return Err(FollowError::Broken);
        }
        let at = self.rec.moves.len() - 1;
        let m = &mut Arc::make_mut(&mut self.rec).moves[at];
        let key = canon(action);
        m.chosen = m
            .actions
            .iter()
            .position(|a| canon(a) == key)
            .ok_or_else(|| {
                FollowError::Translate(format!("{action} is not one of decision {at}'s actions"))
            })?;
        self.picked = true;
        Ok(())
    }

    /// Rebuilds the game at `decision`'s table and follows on from there. A refused table changes
    /// nothing.
    pub fn restart(&mut self, decision: &Value) -> Result<(), FollowError> {
        let m = read_decision(decision).map_err(|why| {
            FollowError::TableRefused(format!("the decision can't be read: {why}"))
        })?;
        let g = import_table(self.db.clone(), &m.state, self.setup.first, self.setup.seed)
            .map_err(|e| FollowError::TableRefused(e.to_string()))?;
        Arc::make_mut(&mut self.rec).moves.push(m);
        self.picked = false;
        self.ended = false;
        self.undo = None;
        self.sim_before = None;
        self.excused_now.clear();
        let report = std::mem::replace(&mut self.s.report, GameReport::new("", 0, 0));
        self.s = State::new(g, &self.setup, report, self.rec.moves.len() - 1);
        self.s.report.total_decisions = self.rec.moves.len() as u32;
        self.advance();
        Ok(())
    }

    /// The game's end, as the sim says it ended: what still waited on a later decision is judged
    /// with none to come, and the engine's game has to end the same way.
    pub fn finish(&mut self, winner: Option<Seat>, reason: &str) -> FollowStatus {
        self.excused_now.clear();
        if self.ended {
            return over();
        }
        let healthy = !self.broken();
        self.ended = true;
        if healthy {
            let rec = Arc::make_mut(&mut self.rec);
            rec.winner = winner;
            rec.reason = reason.to_owned();
            if self.picked {
                self.advance();
                if self.s.halt.is_none() {
                    self.end_of_game();
                }
            } else {
                let last = self.rec.moves.len() - 1;
                let mm = self.unreadable(last, "no pick was applied".to_owned());
                self.break_with(mm);
            }
        }
        self.status()
    }

    // -----------------------------------------------------------------------------------------
    // Status

    fn broken(&self) -> bool {
        self.s.halt.is_some() && self.undo.is_none()
    }

    /// The status of the last decision `start`, `sync` or `restart` took.
    pub fn status(&self) -> FollowStatus {
        let broken = self.broken();
        let halt = self.s.halt.as_ref().filter(|_| broken);
        FollowStatus {
            ok: !broken,
            excused: self.excused_now.clone(),
            difference: match halt {
                Some(Halt::Difference(d)) => Some(d.clone()),
                _ => None,
            },
            left_rules: match halt {
                Some(Halt::LeftRules(id)) => Some(*id),
                _ => None,
            },
            at_decision: !broken && self.at_decision(),
        }
    }

    fn at_decision(&self) -> bool {
        let Some(m) = self.rec.moves.last() else {
            return false;
        };
        let g = &self.s.g;
        !self.ended
            && self.s.halt.is_none()
            && self.s.cursor == Cursor::Pick(self.rec.moves.len() - 1)
            && g.outcome().is_none()
            && g.decision().actor == m.actor
            && g.sim_phase_name() == m.state["phase"].as_str().unwrap_or_default()
    }

    fn count(&mut self, id: &'static str) {
        *self.s.report.excused.entry(id.to_owned()).or_default() += 1;
        self.excused_now.push(id);
    }

    fn fail(&mut self, mm: Mismatch) {
        let suspects = std::mem::take(&mut self.s.pending);
        tested::merge(&mut self.s.report.uses, suspects);
        self.s.halt = Some(Halt::Difference(format!(
            "decision {} (step {}): {}. {}",
            mm.decision, mm.step, mm.cause, mm.detail
        )));
        self.s.report.failure = Some(mm);
    }

    /// A failure no D007 undo can take back.
    fn break_with(&mut self, mm: Mismatch) {
        self.undo = None;
        self.fail(mm);
    }

    fn left_rules(&mut self, i: usize, id: &'static str) {
        self.s.report.left_rules = Some((i as u32, id.to_owned()));
        self.s.halt = Some(Halt::LeftRules(id));
    }

    fn unreadable(&self, i: usize, why: String) -> Mismatch {
        mismatch(
            &self.rec,
            i,
            MismatchKind::Load,
            "load: the decision can't be followed",
            why,
            Value::Null,
            Value::Null,
        )
    }

    // -----------------------------------------------------------------------------------------
    // The replay's loop, as far as the synced decisions take it

    fn advance(&mut self) {
        loop {
            let settle = self
                .undo
                .as_ref()
                .is_some_and(|u| self.ended || self.rec.moves.len() > u.pick + 2);
            if settle {
                self.settle_undo();
                continue;
            }
            if self.s.halt.is_some() {
                return;
            }
            let moved = match self.s.cursor {
                Cursor::Next(i) => i < self.rec.moves.len() && self.take_up(i),
                Cursor::Pick(i) => {
                    let ready = self.ended || self.rec.moves.len() > i + 1 && !self.pick_waits(i);
                    if ready {
                        self.pick(i);
                    }
                    ready
                }
            };
            if !moved {
                return;
            }
        }
    }

    /// The top of the loop for decision `i`: skip it if only the sim asks it, or compare it. False
    /// while that waits for later decisions.
    fn take_up(&mut self, i: usize) -> bool {
        self.s.report.decisions = i as u32 + 1;
        #[cfg(feature = "testing")]
        if self.panic_at == Some(i as u32) {
            panic!("injected panic at decision {i}");
        }
        if let Some(done) = self.take_old_span(i) {
            return done;
        }
        match self.recorded_only(i) {
            Later::Wait => return false,
            Later::Skip(id, span) => {
                self.count(id);
                if self.diffs.stops_game(id) {
                    self.left_rules(i, id);
                } else {
                    for m in &self.rec.moves[i..i + span] {
                        self.s.rec_tracker.feed(&m.log);
                    }
                    self.s.cursor = Cursor::Next(i + span);
                }
                return true;
            }
            Later::Compare => {}
        }
        self.s.rec_tracker.feed(&self.rec.moves[i].log);
        match self.align(i) {
            Verdict::Fail(mm) => {
                self.fail(*mm);
                return true;
            }
            Verdict::Stop(id) => {
                self.left_rules(i, id);
                self.count(id);
                return true;
            }
            Verdict::Ok { excused } => {
                if self.s.after_old == Some(i) {
                    self.s.after_old = None;
                }
                let mut used = std::mem::take(&mut self.s.old_used);
                used.sort_unstable();
                used.dedup();
                for id in used {
                    self.count(id);
                }
                for id in excused {
                    self.count(id);
                    if needs_recorded_order(id)
                        && let Err(mm) = self.adopt_recorded_order(i)
                    {
                        self.fail(*mm);
                        return true;
                    }
                }
                self.s.report.matched += 1;
                let confirmed = std::mem::take(&mut self.s.pending);
                tested::merge(&mut self.s.report.uses, confirmed);
                tested::note_passives(&self.s.g, &mut self.s.report.uses);
            }
        }
        self.s.ordering = None;
        if let Some(mm) = self.reveals_mismatch(i) {
            self.fail(mm);
            return true;
        }
        self.s.eng_lines.clear();
        self.s.cursor = Cursor::Pick(i);
        true
    }

    /// The old effect that starts at recorded decision `j`, with its card's id.
    fn old_span_start(&self, j: usize) -> Option<(i64, String)> {
        let moves = &self.rec.moves;
        let (uid, id) = old_format::effect_card(&moves.get(j)?.state)?;
        if !self.db.idx(&id).is_some_and(|c| self.db.def(c).legacy) {
            return None;
        }
        if j > 0 && moves[j - 1].state["effect"]["card"].as_i64() == Some(uid) {
            return None;
        }
        Some((uid, id))
    }

    /// An old-format effect starts at decision `i` ([`old_format`]). Its first table is compared
    /// apart from the price, its clicks are played into the engine as a whole with every offered
    /// set compared, and the decision after the span is compared as any other, with D060 and D061
    /// applied. `None` when `i` doesn't start one, `Some(false)` while the span's end is to come.
    fn take_old_span(&mut self, i: usize) -> Option<bool> {
        let (uid, id) = self.old_span_start(i)?;
        let source = Uid::try_from(uid).ok()?;
        let moves = &self.rec.moves;
        let mut end = i + 1;
        while end < moves.len() && moves[end].state["effect"]["card"].as_i64() == Some(uid) {
            end += 1;
        }
        if end == moves.len() && !self.ended {
            return Some(false);
        }
        let pre = self.s.old_pre.take();
        let version = self.rec.version;
        let rec = normalize(&moves[i].state, version);
        let mut eng = engine_table(&self.s.g, &moves[i].state, version);
        if let Some((defender, amount)) = self.s.old_counter
            && let Some(adjusted) = old_format::with_old_counter(&rec, &eng, defender, amount)
        {
            eng = adjusted;
        }
        // What the entries leave out of every compare (D015's sick mark of cards off the field, D019,
        // D024, D010) is left out here too.
        let mut tables = Tables {
            rec: rec.clone(),
            eng,
            options: self.s.g.decision().options.clone(),
            effect: self.engine_effect(),
            trigger: self.resolving_trigger(),
            boosts: self.battle_boosts(),
        };
        let mut left_out = Vec::new();
        for what in LeftOut::ALL {
            let ctx = self.ctx(i, &tables, Site::LeftOut(what));
            if let Some(id) = self.diffs.excuse(&ctx) {
                left_out.push(id);
                let eng = what.adjust(&ctx);
                tables = Tables { eng, ..tables.clone() };
            }
        }
        let eng = tables.eng;
        if let Some(d) = old_format::before_difference(&rec, &eng, uid) {
            let mm = mismatch(
                &self.rec,
                i,
                MismatchKind::Table,
                &format!("table: before the old effect of {id}: {}", d.cause),
                format!("{} differs", d.path),
                d.expected,
                d.got,
            );
            self.fail(mm);
            return Some(true);
        }
        for id in left_out {
            self.count(id);
        }
        let span = Span { card: uid, start: i, end };
        let qs = old_format::questions(&self.rec.moves, &span, &self.s.g);
        self.s.report.old_spans += 1;
        self.s.report.matched += 1;
        self.s.report.not_compared += (end - i - 1) as u32;
        self.s.report.decisions = end as u32;
        if old_format::cancelled_after_paying(&qs) && self.diffs.stops_game("D065") {
            self.left_rules(i, "D065");
            self.count("D065");
            return Some(true);
        }
        if old_format::cancelled_for_free(&qs)
            && let Some(pre) = pre.filter(|p| p.start.is_some() && !effect_ran_before_the_question(&p.g, &self.s.g, source))
        {
            if let Err(e) = old_format::check_free_cancel(&self.s.g, &qs, source) {
                let mm = mismatch(
                    &self.rec,
                    i,
                    MismatchKind::Options,
                    &format!("options: the cancelled old effect of {id} offered other cards"),
                    format!("{e:?}"),
                    Value::Null,
                    Value::Null,
                );
                self.fail(mm);
                return Some(true);
            }
            for m in &self.rec.moves[i..end] {
                self.s.rec_tracker.feed(&m.log);
            }
            let actor = pre.g.decision().actor;
            let start = pre.start.expect("filtered");
            self.s.g = pre.g;
            self.s.pending = pre.pending;
            self.s.eng_tracker = pre.eng_tracker;
            self.s.eng_lines = pre.eng_lines;
            self.s.memory = pre.memory;
            self.s.seq = pre.seq;
            self.s.ordering = None;
            match start {
                Action::Activate { .. } => {
                    // The bridge doesn't list a cancelled ability again until something else happens.
                    observe_move(&mut self.s.rules, actor, &Action::Button { kind: ButtonKind::Cancel, choice: -1 }, false);
                }
                _ => {
                    // The question of a [Trigger]: back at it, "no", which leaves the card in the hand as the sim does.
                    let no = self.s.g.decision().options.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::NoTrigger, .. }));
                    if let Some(no) = no
                        && let Err(e) = self.play_move(&no)
                    {
                        let mm = mismatch(&self.rec, i, MismatchKind::Options, "options: the engine refuses no [Trigger]", e.to_string(), Value::Null, Value::Null);
                        self.fail(mm);
                        return Some(true);
                    }
                }
            }
            self.count("D066");
            self.s.cursor = Cursor::Next(end);
            return Some(true);
        }
        let attacked = self.s.g.defender().map(|d| (d, self.s.g.card(d).power_this_battle));
        match old_format::run(&mut Played(self), &qs, source) {
            Err(e) => {
                let mm = mismatch(
                    &self.rec,
                    i,
                    MismatchKind::Options,
                    &format!("options: the old effect of {id} can't be followed"),
                    format!("{e:?}"),
                    Value::Null,
                    Value::Null,
                );
                self.fail(mm);
            }
            Ok(run) => {
                for m in &self.rec.moves[i..end] {
                    self.s.rec_tracker.feed(&m.log);
                }
                let presses: u32 = qs.iter().map(|q| q.after_no_effect).sum();
                let price = qs.iter().find_map(|q| q.action).and_then(|a| self.db.def(self.db.idx(&id)?).actions.get(a as usize)).and_then(|a| a.steps.first()).map_or(0, |s| s.effect.don_tap);
                let next = self.rec.moves.get(end).map(|m| &m.state);
                if presses > 0
                    && next.is_some_and(|t| old_format::paid_again(t, &self.s.g, self.rec.moves[i].actor, presses, price))
                    && self.diffs.stops_game("D072")
                {
                    // The sim paid the price again with each press that ended nothing: the tables part there.
                    self.left_rules(i, "D072");
                    self.count("D072");
                    return Some(true);
                }
                if run.order_asked {
                    self.count("D063");
                }
                if run.yes_to_don > 0 {
                    self.count("D067");
                }
                if run.unpayable > 0 {
                    self.count("D062");
                }
                if let Some((card, before)) = attacked {
                    let gave = self.s.g.card(card).power_this_battle - before;
                    if gave != 0 && run.boost_to_attacked {
                        let before = self.s.old_counter.filter(|(c, _)| *c == card).map_or(0, |(_, n)| n);
                        self.s.old_counter = Some((card, before + gave));
                    }
                }
                self.s.ordering = None;
                self.s.after_old = Some(end);
                self.s.cursor = Cursor::Next(end);
            }
        }
        Some(true)
    }

    // -----------------------------------------------------------------------------------------
    // Comparing

    fn align(&mut self, i: usize) -> Verdict {
        let Verdict::Fail(first) = self.compare(i) else {
            return self.compare(i);
        };
        let first_tables = self.s.tables.clone().filter(|t| crate::by_text::reads_a_name(&self.db, &t.rec, false));
        let names_line = first_tables.is_some() && self.names_line_matches(i);
        let mut applied = 0;
        let mut last = None;
        let verdict = self.fill_gap(i, &mut applied, &mut last);
        if let Some(v) = verdict {
            return v;
        }
        if let (true, Some(t)) = (names_line, &first_tables) {
            let ctx = MatchCtx { names_line, ..self.ctx(i, t, Site::WholeDecision) };
            if self.diffs.excuse(&ctx) == Some("D053") && self.diffs.stops_game("D053") {
                return Verdict::Stop("D053");
            }
        }
        let mut mm = last.unwrap_or(first);
        if applied > 0 {
            mm.detail = format!("after filling {applied} missed moves: {}", mm.detail);
        } else {
            mm.detail = format!(
                "{} (nothing bridges the gap: the log names no missed move, no single option can be played, and a search of up to {} moves finds no run that reaches the recorded table)",
                mm.detail, self.setup.search_depth
            );
        }
        self.as_gap_if_elsewhere(i, &mut mm);
        Verdict::Fail(mm)
    }

    /// The engine asks someone else, or something else, than the recording.
    fn as_gap_if_elsewhere(&self, i: usize, mm: &mut Mismatch) {
        let m = &self.rec.moves[i];
        let d = self.s.g.decision();
        let there = (d.actor, self.s.g.sim_phase_name());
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
        self.s.g.effect().map(|e| EngineEffect { action: e.action, step: e.step, targets: e.targets.clone(), ..self.named(e.card) })
    }

    fn resolving_trigger(&self) -> Option<EngineEffect> {
        self.s.g.resolving_trigger().map(|card| self.named(card))
    }

    fn named(&self, card: Uid) -> EngineEffect {
        EngineEffect {
            card,
            card_id: card_db(&self.s.g).def(self.s.g.card(card).card).id.clone(),
            action: 0,
            step: 0,
            targets: Vec::new(),
        }
    }

    fn ctx<'b>(&'b self, i: usize, t: &'b Tables, site: Site<'b>) -> MatchCtx<'b> {
        self.ctx_at(&self.s, i, t, site)
    }

    fn ctx_at<'b>(&'b self, s: &'b State, i: usize, t: &'b Tables, site: Site<'b>) -> MatchCtx<'b> {
        MatchCtx {
            db: &self.db,
            rec: &self.rec,
            index: i,
            recorded_table: &t.rec,
            engine_table: &t.eng,
            engine_options: &t.options,
            engine_effect: t.effect.as_ref(),
            resolving_trigger: t.trigger.as_ref(),
            outcome: s.g.outcome(),
            ordering: s.ordering.as_ref(),
            battle_boosts: &t.boosts,
            trigger_trash: &s.trigger_trash,
            sim_line: false,
            sim_action: None,
            names_line: false,
            game: Some(&s.g),
            site,
        }
    }

    fn ask(&self, i: usize, t: &Tables, site: Site) -> Option<&'static str> {
        // An option listed by one side only may come from a card that follows its words (D068, D074): the
        // same game on the sim's own cards, played from before the last pick, then lists what was recorded.
        // The answer is a property of the decision, so it is asked once: the pick of an option the sim
        // listed is asked again after the game has moved on.
        let sim_line = matches!(site, Site::RecordedExtra { .. } | Site::EngineExtra { .. }) && {
            let mut seen = self.sim_line_seen.lock().expect("the cache");
            match *seen {
                Some((at, answer)) if at == i => answer,
                _ => {
                    let answer = self.sim_line_matches(i);
                    *seen = Some((i, answer));
                    answer
                }
            }
        };
        self.diffs.excuse(&MatchCtx { sim_line, ..self.ctx(i, t, site) })
    }

    /// The engine's cards with power until the end of the battle.
    fn battle_boosts(&self) -> Vec<(Uid, i32)> {
        let g = &self.s.g;
        let mut out = Vec::new();
        for seat in Seat::BOTH {
            for zone in [ZoneKind::Leader, ZoneKind::Characters] {
                for &(uid, _) in &g.zone(seat, zone) {
                    let boost = g.card(uid).power_this_battle;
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
        let don_cards = m.state.get("don_cards");
        let rec_actions = canonical_don_clicks(&m.actions, don_cards);
        for v in &rec_actions {
            match from_sim_action_with(&self.s.g, v, don_cards) {
                Ok(_) => {}
                // The sim's own Select button for a "DON!! -N" price has no name in the engine; an
                // entry (D028) says whether it may be left out, which is asked with the options.
                Err(TranslateError::UnknownButton(b)) if is_select_don_button(&b) => {}
                Err(e) => return Verdict::Fail(Box::new(self.translate_failure(i, v, &e))),
            }
        }
        let rec = normalize(&m.state, version);
        self.s.d083_trash_order(&rec);
        if self.s.after_old == Some(i) {
            let want = old_format::recorded_trash(&rec);
            for seat in Seat::BOTH {
                let have: Vec<Uid> = self.s.g.zone(seat, ZoneKind::Trash).iter().map(|x| x.0).collect();
                if have != want[seat.index()] && self.s.g.adopt_trash_order(seat, &want[seat.index()]) {
                    self.s.old_used.push("D060");
                }
            }
        }
        let d = self.s.g.decision();
        let unfiltered = d.options.clone();
        let filtered = self.s.rules[d.actor.index()].filter(&self.s.g, &unfiltered);
        let mut eng = engine_table(&self.s.g, &m.state, version);
        let boosts = self.battle_boosts();
        if let Some((defender, amount)) = self.s.old_counter {
            if rec["defender"].is_null() {
                self.s.old_counter = None;
            } else if let Some(adjusted) = old_format::with_old_counter(&rec, &eng, defender, amount) {
                eng = adjusted;
                self.s.old_used.push("D061");
            }
        }
        let tables = Tables {
            rec,
            eng,
            options: unfiltered.clone(),
            effect: self.engine_effect(),
            trigger: self.resolving_trigger(),
            boosts,
        };

        let verdict = self.compare_with(i, &tables, &rec_actions, &filtered, &unfiltered);
        self.s.tables = Some(tables);
        if let Verdict::Fail(_) = verdict {
            let line = self.sim_line_effect(i);
            let t = self.s.tables.as_ref().expect("just set");
            let ctx = MatchCtx { sim_line: line.is_some(), sim_action: line.flatten(), ..self.ctx(i, t, Site::WholeDecision) };
            if let Some(id) = self.diffs.excuse(&ctx)
                && self.diffs.stops_game(id)
            {
                return Verdict::Stop(id);
            }
        }
        verdict
    }

    /// Whether the same game on the sim's own cards, played from before the last pick with that
    /// pick, gives recorded decision `i` (D069). It is asked only where the engine's decision
    /// failed, once, and the copy never asks it again.
    fn sim_line_matches(&self, i: usize) -> bool {
        self.sim_line_effect(i).is_some()
    }

    /// As [`Follow::sim_line_matches`], and the ability of the effect the recorded decision belongs to, which the same
    /// game on the sim's cards runs (the recording doesn't number it): `Some(None)` where no effect is resolving.
    fn sim_line_effect(&self, i: usize) -> Option<Option<u8>> {
        if self.tracking { self.twin_matches(i, true, false) } else { None }
    }

    /// Whether the same game with the sim's reading of "if you have a [name]" (D053) gives recorded
    /// decision `i`, from before the last pick with that pick.
    fn names_line_matches(&self, i: usize) -> bool {
        self.twin_matches(i, false, true).is_some()
    }

    fn twin_matches(&self, i: usize, sim_cards: bool, sim_names: bool) -> Option<Option<u8>> {
        let (pick, before) = self.sim_before.as_ref()?;
        if self.twin || pick + 1 != i || self.s.cursor != Cursor::Next(i) {
            return None;
        }
        let sim = if sim_cards { self.sim_db.get_or_init(|| Arc::new(self.db.as_the_sim())).clone() } else { self.db.clone() };
        let mut state = (**before).clone();
        state.g.set_db(sim.clone());
        state.g.set_sim_names(sim_names);
        let mut twin = Follow {
            db: sim,
            diffs: self.diffs.clone(),
            setup: self.setup.clone(),
            rec: Arc::clone(&self.rec),
            picked: true,
            ended: false,
            s: state,
            undo: None,
            sim_before: None,
            sim_db: OnceLock::new(),
            sim_line_seen: std::sync::Mutex::new(None),
            tracking: false,
            twin: true,
            excused_now: Vec::new(),
            #[cfg(feature = "testing")]
            panic_at: None,
        };
        twin.pick(*pick);
        (twin.s.halt.is_none() && twin.s.cursor == Cursor::Next(i) && matches!(twin.compare(i), Verdict::Ok { .. }))
            .then(|| twin.s.g.effect().map(|e| e.action))
    }

    fn compare_with(
        &self,
        i: usize,
        t: &Tables,
        rec_actions: &[Value],
        filtered: &[Action],
        unfiltered: &[Action],
    ) -> Verdict {
        let m = &self.rec.moves[i];
        let phase = m.state["phase"].as_str().unwrap_or_default().to_owned();
        let don_cards = m.state.get("don_cards");
        let engine_json: Vec<Value> = filtered
            .iter()
            .map(|a| to_sim_action_with(&self.s.g, a, don_cards))
            .collect();
        let missing = don_cards.is_none() && self.rec.moves.iter().any(|m| m.state.get("don_cards").is_some());
        let missing_diff =
            missing.then(|| format!("don_cards is missing at decision {i}, and the recording has it at others"));
        let mut excused: Vec<&'static str> = Vec::new();
        // D083: the DON!! the recording still gives to Characters the engine's effect has K.O.'d are back rested.
        let held = don_cards.and_then(|d| crate::differences::d083_don_cards(&self.ctx(i, t, Site::LeftOut(LeftOut::KodOnField)), d));
        let don_cards_now = held.as_ref().or(don_cards);
        if held.is_some() && don_cards.is_some_and(|d| don_cards_difference(&self.s.g, d).is_some()) {
            excused.push("D083");
        }
        if let Some(diff) = missing_diff.or_else(|| don_cards_now.and_then(|d| don_cards_difference(&self.s.g, d))) {
            return Verdict::Fail(Box::new(mismatch(
                &self.rec,
                i,
                MismatchKind::Table,
                "table: don_cards",
                diff,
                m.state["don_cards"].clone(),
                Value::Null,
            )));
        }
        let options_failure = |cause: String, detail: String| {
            Verdict::Fail(Box::new(mismatch(
                &self.rec,
                i,
                MismatchKind::Options,
                &cause,
                detail,
                json!(rec_actions),
                json!(engine_json),
            )))
        };

        let mut rec_left: Vec<String> = rec_actions.iter().map(canon).collect();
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
            let v = rec_actions.iter().find(|v| canon(v) == key).expect("a recorded option");
            match self.ask(i, t, Site::RecordedExtra { action: v }) {
                Some(id) => excused.push(id),
                None => {
                    return options_failure(
                        format!(
                            "options: only the recording has {} [{phase}]",
                            describe_action(v, &t.rec)
                        ),
                        format!(
                            "the recording offers {} and the engine doesn't{}",
                            describe_action(v, &t.rec),
                            from_sim_action_with(&self.s.g, v, don_cards)
                                .ok()
                                .and_then(|a| self.s.g.why_not(&a))
                                .map_or_else(String::new, |w| format!(" (the engine says: {})", w.text))
                        ),
                    );
                }
            }
        }
        for (_, v) in &eng_only {
            match self.ask(i, t, Site::EngineExtra { action: v }) {
                Some(id) => excused.push(id),
                None => {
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
            }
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
                        &self.rec,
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

    /// A recorded pick that the engine can't make, for a rule an entry (D025, D028, D029, D042) says the
    /// sim breaks: the game left the rules there. True when an entry stops the game.
    fn stop_for_don_entry(&mut self, i: usize, chosen: &Value) -> bool {
        let Some(t) = self.s.tables.clone() else { return false };
        match self.ask(i, &t, Site::RecordedExtra { action: chosen }) {
            // D025: the sim opened an effect whose price the engine says can't be paid, and the
            // player paid some of it (a pick that cancels was skipped, with its Cancel).
            Some(id) if self.diffs.stops_game(id) || id == "D025" || id == "D042" || id == "D068" || id == "D070" || id == "D073" => {
                self.left_rules(i, id);
                self.count(id);
                true
            }
            _ => false,
        }
    }

    fn translate_failure(&self, i: usize, v: &Value, e: &TranslateError) -> Mismatch {
        let cause = match e {
            TranslateError::UnknownButton(b) => format!("translate: the engine has no button {b}"),
            other => format!("translate: {other}"),
        };
        mismatch(
            &self.rec,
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
                self.s.rec_tracker.known_in_hand(seat),
                self.s.eng_tracker.known_in_hand(seat),
            );
            if want != got {
                return Some(mismatch(
                    &self.rec,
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

    /// Makes the moves the recording lacks until the engine is at decision `i`: those the log
    /// names, then a lone answer the bridge gives itself, then a search. `Some` once it is there.
    fn fill_gap(
        &mut self,
        i: usize,
        applied: &mut usize,
        last: &mut Option<Box<Mismatch>>,
    ) -> Option<Verdict> {
        let mut queue: VecDeque<Action> =
            gaps::from_log(&self.s.g, &self.rec.moves[i].log, &self.s.eng_lines).into();
        let mut searched = false;
        for _ in 0..MAX_GAP_MOVES {
            match self.compare(i) {
                Verdict::Fail(mm) => *last = Some(mm),
                done => return Some(done),
            }
            let legal = self.s.g.decision().options.clone();
            if let Some(id) = self.engine_only(i) {
                // D013 orders the cards, D067 adds the DON!!; every other entry of the engine's own question answers its
                // only option.
                let d067 = (id == "D067").then(|| d067_answer(&legal)).flatten();
                let answer = if let Some(yes) = d067 {
                    yes
                } else if id == "D013" || legal.len() != 1 {
                    d013_answer(&legal, &normalize(&self.rec.moves[i].state, self.rec.version))
                } else {
                    legal[0]
                };
                if self.play_move(&answer).is_err() {
                    break;
                }
                self.count(id);
                continue;
            }
            if let Some(a) = queue.front().copied()
                && legal.contains(&a)
            {
                queue.pop_front();
                if self.play_move(&a).is_err() {
                    break;
                }
                self.s.report.filled.log += 1;
                *applied += 1;
                continue;
            }
            if let Some(a) = self.auto_move() {
                if self.play_move(&a).is_err() {
                    break;
                }
                self.s.report.filled.auto += 1;
                *applied += 1;
                continue;
            }
            if !searched {
                searched = true;
                let target = &self.rec.moves[i].state;
                if let Some(path) = gaps::search(
                    &self.s.g,
                    target,
                    self.rec.version,
                    self.setup.search_depth,
                    self.setup.search_nodes,
                    self.diffs.entry("D015").is_some(),
                ) {
                    for a in path {
                        if self.play_move(&a).is_err() {
                            return None;
                        }
                        self.s.report.filled.search += 1;
                        self.s.report.not_compared += 1;
                        *applied += 1;
                    }
                    continue;
                }
            }
            break;
        }
        None
    }

    /// Whether recorded decision `i` is a question the engine never asks, which an entry skips with
    /// the decisions it lasts. The entries read the decisions after it, so this can wait for them.
    fn recorded_only(&self, i: usize) -> Later {
        let m = &self.rec.moves[i];
        let state = &m.state;
        let outcome = self.s.g.outcome();
        let dead = dead_button(&self.rec, i)
            || attackers_counter_window(&self.rec, i)
            || block_window_leftover(&self.rec, i)
            || counter_step_after_a_declined_prompt(&self.rec, i);
        if state["effect"].is_null() && !order_question(m) && outcome.is_none() && !dead {
            return Later::Compare;
        }
        let t = Tables {
            rec: normalize(state, self.rec.version),
            eng: engine_table(&self.s.g, state, self.rec.version),
            options: self.s.g.decision().options.clone(),
            effect: self.engine_effect(),
            trigger: self.resolving_trigger(),
            boosts: Vec::new(),
        };
        let ctx = self.ctx(i, &t, Site::RecordedOnly);
        let Some(needs) = self.diffs.skip_recorded_needs(&ctx) else {
            return Later::Compare;
        };
        if !self.ended && self.rec.moves.len() < needs {
            return Later::Wait;
        }
        if state["effect"].is_null() && order_click(m).is_none() && outcome.is_none() && !dead {
            return Later::Compare;
        }
        match self.diffs.skip_recorded(&ctx) {
            Some((id, span)) => Later::Skip(id, span),
            None => Later::Compare,
        }
    }


    /// An entry that says the engine's current question is one the recordings never contain.
    fn engine_only(&self, i: usize) -> Option<&'static str> {
        let t = Tables {
            rec: Value::Null,
            eng: Value::Null,
            options: self.s.g.decision().options.clone(),
            effect: self.engine_effect(),
            trigger: self.resolving_trigger(),
            boosts: Vec::new(),
        };
        self.ask(i, &t, Site::EngineOnlyDecision)
    }

    /// The move the bridge makes without asking: a lone "no block", and, where the bridge doesn't
    /// send its one-option decisions, an AI seat's only option.
    fn auto_move(&self) -> Option<Action> {
        let d = self.s.g.decision();
        let seat = d.actor.index();
        let options = self.s.rules[seat].filter(&self.s.g, &d.options);
        let a = self.s.rules[seat].auto(&options)?;
        let lone_no_block = matches!(
            a,
            Action::Button {
                kind: ButtonKind::NoBlocker,
                ..
            }
        );
        (lone_no_block || !self.setup.flagged).then_some(a)
    }

    /// Applies a move on the engine's side and keeps what follows from it: the lines, the seat
    /// rules, the ordering step.
    fn play_move(&mut self, a: &Action) -> Result<Vec<Event>, optcg_core::Illegal> {
        self.sim_before = None;
        let actor = self.s.g.decision().actor;
        // The cards the effect is looking at when it puts the rest in order are the ones placed.
        let looking: Vec<Uid> = self.s.g.shown().to_vec();
        let source = (*a == FINALIZE)
            .then(|| self.engine_effect().map(|e| e.card_id))
            .flatten();
        // A [Trigger] used after a hit or after effect damage: the sim trashes it at its own first step, TrashSelf (D010).
        let asked = self.s.g.trigger_question().or(self.s.g.trigger_chance());
        let s = &mut self.s;
        let events = s.g.apply(a)?;
        let used = matches!(a, Action::Button { kind: ButtonKind::Trigger | ButtonKind::TriggerOutOfOrder, .. });
        note_trigger_trash(&mut s.trigger_trash, asked.filter(|_| used), &events);
        tested::note_move(&mut s.g, a, &events, &mut s.pending);
        let lines = log_lines_tracked(&s.g, &events, &mut s.seq, &mut s.memory);
        s.eng_tracker.feed(&lines);
        s.eng_lines.extend(lines);
        observe_move(&mut s.rules, actor, a, false);
        // Kept through the moves that fill the gap to the next recorded decision, which reads it.
        // A seat whose picks the recording lists plays them, so its order has to match: no excuse.
        if let Some(source_id) = source.filter(|_| !s.rules[actor.index()].put_back_picks) {
            s.ordering = Some(Ordering {
                source_id,
                placed: looking
                    .iter()
                    .map(|&uid| (uid, s.g.card(uid).owner))
                    .filter(|&(uid, owner)| {
                        s.g.zone(owner, ZoneKind::Deck).iter().any(|&(u, _)| u == uid)
                    })
                    .collect(),
            });
        }
        Ok(events)
    }

    /// D003: the recorded table has the cards just placed at the bottom of a deck in another order.
    /// The engine takes the order from it, which `resync_deck_order` only does for those cards.
    fn adopt_recorded_order(&mut self, i: usize) -> Result<(), Box<Mismatch>> {
        let Some(ordering) = self.s.ordering.take() else {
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
            let table = &self.rec.moves[i].state;
            if let Err(e) = resync_deck_order(&mut self.s.g, table, seat, &placed) {
                return Err(Box::new(mismatch(
                    &self.rec,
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

    /// Whether decision `i`'s pick waits for the decision after next (D025's opening).
    fn pick_waits(&self, i: usize) -> bool {
        let t = self.s.tables.as_ref().expect("the decision was compared");
        let ctx = MatchCtx { outcome: None, ..self.ctx(i, t, Site::NoEffectPick) };
        self.diffs.skip_pick_waits(&ctx)
    }

    /// Plays decision `i`'s pick, or skips it where an entry says it did nothing. A pick D007 may
    /// still skip is played, with the state before it kept.
    fn pick(&mut self, i: usize) {
        let (skip, may_wait) = {
            let t = self.s.tables.as_ref().expect("the decision was compared");
            let ctx = MatchCtx {
                outcome: None,
                ..self.ctx(i, t, Site::NoEffectPick)
            };
            (self.diffs.skip_pick(&ctx), self.diffs.skip_pick_may_wait(&ctx))
        };
        if let Some((id, span)) = skip {
            self.skip_picks(i, id, span);
            return;
        }
        if may_wait && self.undo.is_none() {
            self.undo = Some(Undo {
                pick: i,
                before: Box::new(self.s.clone()),
            });
        }
        let names_may_part = self.s.tables.as_ref().is_some_and(|t| crate::by_text::reads_a_name(&self.db, &t.rec, true));
        let before = (self.tracking || names_may_part).then(|| Box::new(self.s.clone()));
        let m = &self.rec.moves[i];
        let chosen = m.actions[m.chosen].clone();
        let rec_table = self.s.tables.as_ref().expect("the decision was compared").rec.clone();
        let action = match from_sim_action_with(&self.s.g, &chosen, self.rec.moves[i].state.get("don_cards")) {
            Ok(a) => a,
            Err(e) => {
                if let TranslateError::UnknownButton(b) = &e
                    && is_select_don_button(b)
                    && self.stop_for_don_entry(i, &chosen)
                {
                    return;
                }
                let mm = self.translate_failure(i, &chosen, &e);
                self.fail(mm);
                return;
            }
        };
        let starts = self.old_span_start(i + 1);
        let start = match action {
            Action::Activate { .. } => Some(action),
            // the span's own Event, picked at the Counter Step (a card a newer effect plays is no start)
            Action::Pick(u) if self.s.g.decision().phase == optcg_core::Phase::Counter && starts.as_ref().is_some_and(|(uid, _)| *uid == i64::from(u)) => Some(action),
            Action::Button { kind: ButtonKind::Trigger, .. } => Some(action),
            _ => None,
        };
        self.s.old_pre = starts.map(|_| OldPre {
            g: self.s.g.clone(),
            pending: self.s.pending.clone(),
            start,
            eng_tracker: self.s.eng_tracker.clone(),
            eng_lines: self.s.eng_lines.clone(),
            memory: self.s.memory.clone(),
            seq: self.s.seq,
        });
        let events = match self.play_move(&action) {
            Ok(events) => events,
            Err(e) => {
                if self.stop_for_don_entry(i, &chosen) {
                    return;
                }
                let mm = mismatch(
                    &self.rec,
                    i,
                    MismatchKind::Options,
                    &format!(
                        "options: the engine refuses the recorded pick of {}",
                        describe_action(&chosen, &rec_table)
                    ),
                    format!(
                        "the engine refuses {}: {e}",
                        describe_action(&chosen, &rec_table)
                    ),
                    chosen.clone(),
                    Value::Null,
                );
                self.fail(mm);
                return;
            }
        };
        self.sim_before = before.map(|b| (i, b));
        if let Some(Event::Mulligan { seat, .. }) = events
            .iter()
            .find(|e| matches!(e, Event::Mulligan { redrew: true, .. }))
            && let Some(next) = self.rec.moves.get(i + 1)
            && let Err(e) = resync_after_redraw(&mut self.s.g, &next.state, *seat, &events)
        {
            let mm = mismatch(
                &self.rec,
                i + 1,
                MismatchKind::Table,
                "table: the redrawn hand can't be matched to the recording",
                e.to_string(),
                Value::Null,
                Value::Null,
            );
            self.fail(mm);
            return;
        }
        self.s.cursor = Cursor::Next(i + 1);
    }

    /// An entry skipped the pick at `i` and the `span - 1` decisions after it.
    fn skip_picks(&mut self, i: usize, id: &'static str, span: usize) {
        self.count(id);
        let end = (i + span).min(self.rec.moves.len());
        for later in &self.rec.moves[i + 1..end] {
            self.s.rec_tracker.feed(&later.log);
        }
        self.s.cursor = Cursor::Next(i + span);
    }

    /// D007's judgment, two decisions after its attack: undo both picks, or keep the attack.
    fn settle_undo(&mut self) {
        let Some(undo) = self.undo.take() else {
            return;
        };
        let i = undo.pick;
        let skip = {
            let t = undo.before.tables.as_ref().expect("the decision was compared");
            let ctx = MatchCtx {
                outcome: None,
                ..self.ctx_at(&undo.before, i, t, Site::NoEffectPick)
            };
            self.diffs.skip_pick(&ctx)
        };
        if let Some((id, span)) = skip {
            self.s = *undo.before;
            // The game is back before the picks: a decision asked again is another question.
            *self.sim_line_seen.lock().expect("the cache") = None;
            self.s.report.total_decisions = self.rec.moves.len() as u32;
            self.skip_picks(i, id, span);
        }
    }

    // -----------------------------------------------------------------------------------------
    // The end

    fn end_of_game(&mut self) {
        let Some(winner) = self.rec.winner else {
            return;
        };
        let last = self.rec.moves.len() - 1;
        if self.rec.reason == "concede" {
            self.s.g.concede(winner.other());
        } else {
            for _ in 0..64 {
                if self.s.g.outcome().is_some() {
                    break;
                }
                let Some(a) = self.auto_move() else { break };
                if self.play_move(&a).is_err() {
                    break;
                }
            }
        }
        let fail = |what: String, got: Value| {
            mismatch(
                &self.rec,
                last,
                MismatchKind::Outcome,
                "outcome: the game doesn't end as the recording does",
                what,
                json!({"winner": winner.index(), "reason": self.rec.reason}),
                got,
            )
        };
        match self.s.g.outcome() {
            None => {
                let mm = fail(
                    format!(
                        "the recording ends with seat {} winning ({}), and the engine's game is at {}",
                        winner.index(),
                        self.rec.reason,
                        self.s.g.sim_phase_name()
                    ),
                    json!({"phase": self.s.g.sim_phase_name()}),
                );
                self.fail(mm);
            }
            Some(o) if o.winner == Some(winner) => {}
            Some(o) => {
                let tables = Tables {
                    rec: normalize(&self.rec.moves[last].state, self.rec.version),
                    eng: engine_table(&self.s.g, &self.rec.moves[last].state, self.rec.version),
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
                    Some(id) => self.count(id),
                    None => {
                        let mm = fail(
                            format!(
                                "the engine's game ends with winner {:?} by {:?}",
                                o.winner, o.reason
                            ),
                            json!({"winner": o.winner.map(Seat::index), "reason": format!("{:?}", o.reason)}),
                        );
                        self.fail(mm);
                    }
                }
            }
        }
    }
}

/// The status of a call after `finish`.
fn over() -> FollowStatus {
    FollowStatus {
        ok: false,
        excused: Vec::new(),
        difference: Some("the game is over: the follow takes no more decisions".to_owned()),
        left_rules: None,
        at_decision: false,
    }
}

/// Each refused card with the settings it lacks.
type Refused = BTreeMap<String, BTreeSet<String>>;

/// The cards of both decks the engine refuses, with the settings it can't run, and the ids of
/// every card the decks hold. Refused unless `allow_unsupported`, as is a deck text that isn't a
/// deck list.
fn check_decks(
    db: &CardDb,
    setup: &FollowSetup,
) -> Result<(Refused, BTreeSet<String>), FollowError> {
    let mut cards: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut held = BTreeSet::new();
    let mut unreadable = BTreeMap::new();
    for (seat, text) in setup.decks.iter().enumerate() {
        match parse_deck(text, db) {
            Ok(deck) => {
                held.extend(std::iter::once(deck.leader).chain(deck.cards.iter().copied()).map(|i| db.def(i).id.clone()));
                let check = if setup.needs_tested_list { check_deck } else { check_pieces };
                if let Err(refused) = check(&deck, db) {
                    for (card, settings) in refused.cards {
                        cards.entry(card).or_default().extend(settings);
                    }
                }
            }
            Err(e) => {
                unreadable.insert(format!("deck {seat}"), BTreeSet::from([e.to_string()]));
            }
        }
    }
    if setup.allow_unsupported || (cards.is_empty() && unreadable.is_empty()) {
        return Ok((cards, held));
    }
    cards.extend(unreadable);
    Err(FollowError::DeckRefused(cards))
}

/// A decision dict, with the recorder's `by`, `step`, `forced` and `last_noop` if it has them.
fn read_decision(v: &Value) -> Result<RecordedMove, String> {
    let actor = match v["actor"].as_u64() {
        Some(0) => Seat::P0,
        Some(1) => Seat::P1,
        _ => return Err("its actor is not 0 or 1".to_owned()),
    };
    let actions = v["actions"].as_array().ok_or("it has no actions")?.clone();
    if actions.is_empty() {
        return Err("it offers no action".to_owned());
    }
    if !v["state"].is_object() {
        return Err("it has no table".to_owned());
    }
    Ok(RecordedMove {
        by: v["by"].as_str().unwrap_or_default().to_owned(),
        step: v["step"].as_u64().unwrap_or(0) as u32,
        actor,
        state: v["state"].clone(),
        log: v["log"]
            .as_array()
            .map(|l| l.iter().filter_map(|s| s.as_str().map(str::to_owned)).collect())
            .unwrap_or_default(),
        actions,
        chosen: 0,
        forced: v["forced"].as_bool().unwrap_or(false),
        last_noop: v["last_noop"].as_bool(),
    })
}
