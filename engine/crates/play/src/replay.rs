//! A saved game opened to be watched: any position of it, read-only. Opening deals the file's
//! game with today's engine and card data, whatever versions the file carries, then plays its
//! choices as far as they still play as saved. The game ends up with moves a replay reaches
//! (`fits`) and moves it doesn't, because a rule changed since.

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use optcg_cards::{CardDb, CardIdx, DeckError, Unsupported};
use optcg_core::save::{ReplayError, SavedGame};

use crate::log::{LogKind, LogLine};
use crate::playtest::{CopiedFrom, Playtest, PlaytestError};
use crate::rewordings::reworded;
use crate::session::Session;

/// Why a file can't be dealt at all.
#[derive(Debug)]
pub enum ReplayOpenError {
    Deck { seat: usize, error: DeckError },
    Unsupported(Unsupported),
}

impl fmt::Display for ReplayOpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReplayOpenError::Deck { seat, error } => write!(f, "the deck of seat {seat}: {error}"),
            ReplayOpenError::Unsupported(refused) => {
                write!(f, "the decks have cards the engine can't play:\n{refused}")
            }
        }
    }
}

impl std::error::Error for ReplayOpenError {}

pub struct Replay {
    db: Arc<CardDb>,
    playtest: Playtest,
    /// The deal, with today's engine and card versions and no choices.
    dealt: SavedGame,
    fits: usize,
    /// Where each move's saved log lines end: `ends[k]` lines belong to the deal and the first
    /// `k` moves, the flags saved at move `k` among them. The last also holds what the file
    /// logged after its last move, such as a concession.
    ends: Vec<usize>,
    /// Where the lines of the last move end, before anything the file logged after it (a
    /// concession). Only meaningful when `fits == moves`.
    last_end: usize,
}

impl Replay {
    pub fn open(db: Arc<CardDb>, mut playtest: Playtest) -> Result<Replay, ReplayOpenError> {
        if !playtest.marks_fit() {
            playtest.opens.clear();
        }
        let names = Printed::of(&db);
        let saved = &playtest.saved;
        let dealt = SavedGame::new(&db, saved.decks.clone(), saved.first, saved.seed);
        let mut session = Session::dealt(
            Arc::clone(&db),
            playtest.format,
            dealt.clone(),
            playtest.me,
            playtest.deck_names.clone(),
            playtest.started_unix,
        )
        .map_err(|error| match error {
            ReplayError::Deck { seat, error } => ReplayOpenError::Deck { seat, error },
            ReplayError::Unsupported(refused) => ReplayOpenError::Unsupported(refused),
            other => unreachable!("a deal with no choices fails only on its decks: {other}"),
        })?;

        let saved_log = &playtest.log;
        let moves = saved.choices.len();
        let mut at = skip_flags(saved_log, 0);
        let mut ends = vec![at];
        let mut seen = 0;
        let mut stopped = None;
        let mut marks_agree = true;
        // A file without marks is an old one: its log told a card shown from a hand by another rule.
        let old = playtest.opens.is_empty();
        let played = session.play_choices(&saved.choices, |session, step| {
            // Where the file says this move's lines begin, and where the lines are.
            marks_agree &= playtest.opens.is_empty() || playtest.opens.get(step) == Some(&at);
            let lines = session.log();
            let shown = lines[seen..].first().filter(|_| old).and_then(|choice| card_shown_by(&choice.text));
            let shown = shown.as_deref();
            let same = lines[seen..].iter().all(|line| {
                if at_reveal_of(saved_log, at, shown) && !is_reveal_of(&line.text, shown) {
                    at = skip_flags(saved_log, at + 1);
                }
                let ok = saved_log.get(at).is_some_and(|text| {
                    names.same(text, &line.text, line.kind) || names.old_answer(text, line) || old && only_a_name_apart(text, &line.text)
                });
                if !ok && is_reveal_of(&line.text, shown) {
                    return true;
                }
                // A game saved before the engine said an Event does nothing has no such line: it is the only new one.
                if !ok && says_nothing_happens(&line.text) {
                    return true;
                }
                at = skip_flags(saved_log, at + 1);
                ok
            });
            if at_reveal_of(saved_log, at, shown) {
                at = skip_flags(saved_log, at + 1);
            }
            seen = lines.len();
            // When another move follows, what is saved next must begin that move: a line saved
            // after this move's own that the engine no longer writes is this move's change, not
            // the next move's.
            let same = same
                && (step + 1 == moves
                    || opens_a_move(&playtest, at));
            if same {
                ends.push(at);
            } else {
                stopped = Some(step);
            }
            same
        });
        // Marks that don't say where the moves begin are no marks: the file is read by its words.
        if !marks_agree {
            let mut unmarked = playtest;
            unmarked.opens.clear();
            return Replay::open(db, unmarked);
        }
        let mut fits = match (played, stopped) {
            (Err((step, _)), _) | (Ok(()), Some(step)) => step,
            (Ok(()), None) => moves,
        };
        if fits == moves && moves > 0 && !ends_as_saved(&mut session, &playtest, at, &names) {
            fits = moves - 1;
        }
        let last_end = at;
        ends.truncate(fits + 1);
        if fits == moves {
            ends[fits] = saved_log.len();
        }
        Ok(Replay {
            db,
            playtest,
            dealt,
            fits,
            ends,
            last_end,
        })
    }

    pub fn playtest(&self) -> &Playtest {
        &self.playtest
    }

    /// The file's moves.
    pub fn moves(&self) -> usize {
        self.playtest.saved.choices.len()
    }

    /// The moves that replay as saved, `0..=moves()`.
    pub fn fits(&self) -> usize {
        self.fits
    }

    /// The file as a new game that begins at move `k`: the choices through `k`, the flags saved
    /// by then, the log through `k` (a concession's lines left out), today's versions, and no
    /// result. Panics when `k` is past `fits()`.
    pub fn cut(&self, k: usize, started_unix: u64, flag: bool) -> Playtest {
        assert!(
            k <= self.fits,
            "move {k} is past the {} moves this replay reaches",
            self.fits
        );
        let mut cut = self.playtest.clone();
        cut.saved.choices.truncate(k);
        cut.saved.engine_version = self.dealt.engine_version.clone();
        cut.saved.cards_version = self.dealt.cards_version.clone();
        if k == self.moves() {
            // Past the last move's lines come the concession's, which the cut leaves out, and
            // any flag saved after it, which it keeps.
            let after = cut.log.split_off(self.last_end);
            cut.log
                .extend(after.into_iter().filter(|text| text.starts_with("Flag ")));
        } else {
            cut.log.truncate(self.ends[k]);
        }
        let kept = cut.log.len();
        cut.opens.retain(|&i| i < kept);
        cut.flags.retain(|f| f.decision <= k);
        cut.result = None;
        cut.started_unix = started_unix;
        cut.copied_from = Some(CopiedFrom {
            file: self.playtest.file_name(),
            at: k,
            flag,
        });
        cut
    }

    /// Whether a game can go on from move `k`: not when the engine says it is over there. A
    /// conceded end counts as live.
    pub fn can_play_from(&self, k: usize) -> bool {
        assert!(
            k <= self.fits,
            "move {k} is past the {} moves this replay reaches",
            self.fits
        );
        let mut saved = self.dealt.clone();
        saved.choices = self.playtest.saved.choices[..k].to_vec();
        let game = saved
            .replay(Arc::clone(&self.db))
            .unwrap_or_else(|e| panic!("the first {k} moves played when the replay opened: {e}"));
        game.outcome().is_none()
    }

    pub fn older_rules(&self) -> Option<String> {
        (self.fits < self.moves()).then(|| {
            format!(
                "From move {} this game was played under older rules.",
                self.fits + 1
            )
        })
    }

    /// The game after `k` moves, read-only. Its log is the file's lines through move `k`, the
    /// flags saved at move `k` included. Panics when `k` is past `fits()`.
    pub fn at(&self, k: usize) -> Session {
        assert!(
            k <= self.fits,
            "move {k} is past the {} moves this replay reaches",
            self.fits
        );
        let playtest = &self.playtest;
        let mut session = Session::dealt(
            Arc::clone(&self.db),
            playtest.format,
            self.dealt.clone(),
            playtest.me,
            playtest.deck_names.clone(),
            playtest.started_unix,
        )
        .expect("the deal opened");
        session
            .play_choices(&playtest.saved.choices[..k], |_, _| true)
            .unwrap_or_else(|(step, _)| panic!("move {} played when the replay opened", step + 1));
        let whole = k == self.moves();
        let flags = playtest
            .flags
            .iter()
            .filter(|flag| flag.decision <= k)
            .cloned()
            .collect();
        session.settle(
            whole && playtest.result.is_some(),
            &playtest.log[..self.ends[k]],
            flags,
        );
        session.make_read_only();
        session
    }
}

/// Whether the saved lines from `from` on, after the last move, are what the game writes now:
/// the lines of a concession when the file has a result, else none. Flag lines are skipped. A
/// game that ends on the board has its result in its last move's lines and nothing after.
fn ends_as_saved(session: &mut Session, playtest: &Playtest, from: usize, names: &Printed) -> bool {
    let before = session.log().len();
    if playtest.result.is_some() {
        session.concede();
    }
    let written = &session.log()[before..];
    let left: Vec<&str> = playtest.log[from.min(playtest.log.len())..]
        .iter()
        .map(String::as_str)
        .filter(|text| !text.starts_with("Flag "))
        .collect();
    written.len() == left.len()
        && written
            .iter()
            .zip(left)
            .all(|(line, saved)| names.same(saved, &line.text, line.kind))
}

/// The line the engine writes when an Event is paid and trashed and its effect does nothing: its price can't be
/// paid or its condition isn't met (CR 8-5-2). Older saved files lack it.
fn says_nothing_happens(text: &str) -> bool {
    text.ends_with(", so nothing happens.")
}

/// The index of the first line from `from` on that isn't a flag line: flags are written by the
/// board at the move they are saved at, and a replay doesn't make them.
fn skip_flags(saved_log: &[String], from: usize) -> usize {
    let mut at = from;
    while saved_log.get(at).is_some_and(|text| text.starts_with("Flag ")) {
        at += 1;
    }
    at
}

/// Whether the saved line at `at` opens a move. A file with marks says so itself, which a line
/// of the words of a price's result written for no choice (a DON!! an effect returns) can't
/// fake; a file without (every game saved before the marks) is read by the words of its lines.
fn opens_a_move(playtest: &Playtest, at: usize) -> bool {
    if playtest.opens.is_empty() {
        playtest.log.get(at).is_some_and(|text| starts_a_move(text))
    } else {
        playtest.opens.binary_search(&at).is_ok()
    }
}

/// Whether a saved line is the first line of a move, as `apply_move` writes it: "You: {label}"
/// (with " (only choice)" or not), "Bot: {label}", or what a choice of mine the board plays at
/// once says.
fn starts_a_move(text: &str) -> bool {
    text.starts_with("You: ")
        || text.starts_with("Bot: ")
        || text == "You have no Blocker that can block."
        || text.ends_with("to your DON!! deck.") && text.starts_with("You returned 1 ")
        || text.ends_with("to their DON!! deck.") && text.starts_with("Your opponent returned 1 ")
        || text.ends_with("effect: no card can be chosen.")
        || text.ends_with("effect wasn't used again: it would change nothing.")
        || text.ends_with("effect goes first: the order doesn't matter, none would be used again.")
}

/// The card a choice shows from a hand: "You: Play Nami (cost 1)", "Bot: Use Guard Point's
/// [Counter]". Until 2026-12-20 the log told "revealed Nami" there only when the other seat hadn't
/// known the card, which gave a second copy away; now what is told doesn't depend on that. So an
/// old file may lack this one line, or have one more, in a game that is the same.
fn card_shown_by(choice: &str) -> Option<String> {
    let label = choice.strip_prefix("You: ").or_else(|| choice.strip_prefix("Bot: "))?;
    if let Some(card) = label.strip_prefix("Play ") {
        return Some(card.rsplit_once(" (cost ").map_or(card, |(name, _)| name).to_owned());
    }
    // "Use X's [Counter]", "Use X's effect"
    let (card, _) = label.strip_prefix("Use ")?.rsplit_once("'s ")?;
    Some(card.to_owned())
}

/// Whether two lines tell the same and one names a card the other keeps hidden: "Your opponent put
/// Gecko Moria at the bottom of their deck." and "... put a card at the bottom ...". What a line
/// names depends on what I know of the bot's cards, and that rule was mended on 2026-12-20.
fn only_a_name_apart(a: &str, b: &str) -> bool {
    let names = |hidden: &str, named: &str| {
        if let Some(after) = hidden.strip_prefix("A card's effect ") {
            return named.strip_suffix(after).is_some_and(|start| start.ends_with("'s effect "));
        }
        hidden.split_once(" a card").is_some_and(|(before, after)| {
            named
                .strip_prefix(before)
                .and_then(|rest| rest.strip_suffix(after))
                .is_some_and(|name| name.len() > 1 && name.starts_with(' '))
        })
    };
    names(a, b) || names(b, a)
}

/// Whether the line tells that `card` was shown.
fn is_reveal_of(line: &str, card: Option<&str>) -> bool {
    card.is_some_and(|card| {
        line.strip_prefix("You revealed ")
            .or_else(|| line.strip_prefix("Your opponent revealed "))
            .and_then(|rest| rest.strip_suffix('.'))
            == Some(card)
    })
}

/// Whether the saved line at `at` is one.
fn at_reveal_of(saved_log: &[String], at: usize, card: Option<&str>) -> bool {
    saved_log.get(at).is_some_and(|line| is_reveal_of(line, card))
}

/// Card names as the sim's data spells them and as they are in print. A game saved before the engine read
/// the printed names has the sim's spellings in its lines ("Mr. 1 (Daz Bonez)"), and today's lines have the
/// printed ones ("Mr.1(Daz.Bonez)"): a line is read by its printed names on both sides, so that the file's
/// words are still the words the game writes. A name is taken whole and alone, longest first, so that "Kid"
/// in "Kid & Killer" stays.
struct Printed {
    by_first: HashMap<char, Vec<(String, String)>>,
}

impl Printed {
    fn of(db: &CardDb) -> Printed {
        let mut to: BTreeMap<String, Option<String>> = BTreeMap::new();
        for i in (0..db.len()).filter_map(|i| u16::try_from(i).ok()) {
            let d = db.def(CardIdx(i));
            to.entry(d.name.clone()).or_insert_with(|| Some(d.name.clone()));
            match to.get(&d.data_name) {
                None => {
                    to.insert(d.data_name.clone(), Some(d.name.clone()));
                }
                Some(Some(p)) if *p != d.name && d.data_name != d.name => {
                    to.insert(d.data_name.clone(), None);
                }
                _ => {}
            }
        }
        let mut by_first: HashMap<char, Vec<(String, String)>> = HashMap::new();
        for (from, name) in to {
            if let (Some(c), Some(name)) = (from.chars().next(), name) {
                by_first.entry(c).or_default().push((from, name));
            }
        }
        for list in by_first.values_mut() {
            list.sort_by_key(|(from, _)| Reverse(from.len()));
        }
        Printed { by_first }
    }

    /// `line` with each name in it put under its printed form.
    fn apply(&self, line: &str) -> String {
        let mut out = String::with_capacity(line.len());
        let mut i = 0;
        while i < line.len() {
            let rest = &line[i..];
            let c = rest.chars().next().expect("a char");
            let before = line[..i].chars().next_back();
            let found = self.by_first.get(&c).filter(|_| !before.is_some_and(char::is_alphanumeric)).and_then(|list| {
                list.iter().find(|(from, _)| rest.starts_with(from.as_str()) && !rest[from.len()..].chars().next().is_some_and(char::is_alphanumeric))
            });
            match found {
                Some((from, name)) => {
                    out.push_str(name);
                    i += from.len();
                }
                None => {
                    out.push(c);
                    i += c.len_utf8();
                }
            }
        }
        out
    }

    fn same(&self, saved: &str, replayed: &str, kind: LogKind) -> bool {
        same_line(saved, replayed, kind) || same_line(&self.apply(saved), &self.apply(replayed), kind)
    }

    /// [`old_trigger_answer`], with the names of both sides also put under their printed forms.
    fn old_answer(&self, saved: &str, line: &LogLine) -> bool {
        let Some(hidden) = line.hidden.as_deref() else { return false };
        old_trigger_answer(saved, &line.text, hidden) || old_trigger_answer(&self.apply(saved), &line.text, &self.apply(hidden))
    }
}

/// A game saved on update 10 named the bot's [Trigger] card in its answer where Zach didn't know it (review C1 of wave
/// 8a); today's line names no card. Exactly those two old lines, each against its own line of today, and only when the
/// card it names is the one the bot really kept or used (`hidden`): a rewording rule can't drop a named card
/// (`rewordings`), and nothing else may.
fn old_trigger_answer(saved: &str, replayed: &str, hidden: &str) -> bool {
    let names = |before: &str, after: &str| saved.strip_prefix(before).and_then(|rest| rest.strip_suffix(after)) == Some(hidden);
    replayed == "Bot: Add the card to its hand" && names("Bot: Add ", " to its hand")
        || replayed == "Bot: Activate the card's [Trigger]" && names("Bot: Activate the [Trigger] of ", "")
}

/// Whether the saved line is the one the replay made: the same words, a line of mine with the
/// " (only choice)" note the replay can't know, or words that were changed on purpose since
/// (`rewordings`, ruling R70).
fn same_line(saved: &str, replayed: &str, kind: LogKind) -> bool {
    if saved == replayed {
        return true;
    }
    if kind == LogKind::BotChoice {
        // Before the bot's choices were worded from Zach's side they said "your" for its own.
        return reworded(saved, replayed)
            || saved
                .strip_prefix("Bot: ")
                .is_some_and(|old| replayed == format!("Bot: {}", crate::step::bot_side(old)));
    }
    if kind != LogKind::MyChoice {
        return reworded(saved, replayed);
    }
    let plain = saved.strip_suffix(" (only choice)").unwrap_or(saved);
    plain == replayed || reworded(plain, replayed)
}

/// What the start screen's Past games list shows of one file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameSummary {
    pub started_unix: u64,
    pub deck_names: [String; 2],
    pub result: Option<String>,
    pub moves: usize,
    pub flags: usize,
    pub copied_from: Option<CopiedFrom>,
    /// The moves a replay reaches, or why the game won't deal.
    pub fits: Result<usize, String>,
}

/// One file of Past games: its path and name, and what was read from it or why it can't be.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PastGame {
    pub path: PathBuf,
    pub file: String,
    pub read: Result<GameSummary, String>,
}

pub fn past_game(path: &Path, db: &Arc<CardDb>) -> PastGame {
    let file = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let read = Playtest::load(path)
        .map(|playtest| {
            let summary = |fits| GameSummary {
                started_unix: playtest.started_unix,
                deck_names: playtest.deck_names.clone(),
                result: playtest.result.clone(),
                moves: playtest.saved.choices.len(),
                flags: playtest.flags.len(),
                copied_from: playtest.copied_from.clone(),
                fits,
            };
            match Replay::open(Arc::clone(db), playtest.clone()) {
                Ok(replay) => summary(Ok(replay.fits())),
                Err(error) => summary(Err(error.to_string())),
            }
        })
        .map_err(|error| match error {
            // The file system's or the JSON reader's own words, which the list puts after "can't
            // be read:", so the sentence `PlaytestError` adds isn't said twice.
            PlaytestError::Io(e) => e.to_string(),
            PlaytestError::Json(e) => e.to_string(),
        });
    PastGame {
        path: path.to_path_buf(),
        file,
        read,
    }
}

/// The `*.json` files directly in `dir`, newest game first, then by file name. Files that don't
/// load come last.
pub fn past_games(dir: &Path, db: &Arc<CardDb>) -> Vec<PastGame> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut games: Vec<PastGame> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && path.extension().is_some_and(|e| e == "json"))
        .map(|path| past_game(&path, db))
        .collect();
    newest_first(&mut games);
    games
}

/// Puts games newest first, then by file name. Files that don't load come last.
pub fn newest_first(games: &mut [PastGame]) {
    games.sort_by(|a, b| {
        let started = |g: &PastGame| g.read.as_ref().map_or(0, |s| s.started_unix);
        (Reverse(started(a)), &a.file).cmp(&(Reverse(started(b)), &b.file))
    });
}
