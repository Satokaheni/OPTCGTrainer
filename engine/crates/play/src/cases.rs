//! A flagged moment kept as a test. A case is a playtest, a move in it, and what that move's
//! decision must offer, whoever decides. `check_case` replays the moves before it through
//! `Session`, the one place that replays and logs moves, and reads the game's own labels, so the
//! bot's labels never reach the session's public calls.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use optcg_cards::CardDb;
use optcg_core::Game;
use serde::{Deserialize, Serialize};

use crate::playtest::Playtest;
use crate::session::Session;

/// One thing a case demands of the decision at its move. Labels match exactly.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Expect {
    Offered(String),
    NotOffered(String),
    /// Plays the first option with this label, and wants `log_has` inside one line of that move's
    /// log: the choice line ("You: ..." or "Bot: ...") or a line of what happened.
    AfterChoosing {
        label: String,
        log_has: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaytestCase {
    /// What looked wrong, in Zach's words.
    pub about: String,
    pub playtest: Playtest,
    /// The number of moves made before the moment, as in a flag's `decision`.
    pub at: usize,
    pub expect: Vec<Expect>,
}

fn past_the_end(at: usize, moves: usize) -> String {
    format!("move {at} is past the end of the playtest, which has {moves} moves")
}

/// The session after the first `at` moves of the playtest, whoever made them. A file cut short
/// loses what came after: its result, later flags and its log, which the replay writes again.
/// A file taken whole keeps them, so its log is the file's own.
fn session_at(db: Arc<CardDb>, playtest: &Playtest, at: usize) -> Result<Session, String> {
    let moves = playtest.saved.choices.len();
    if at > moves {
        return Err(past_the_end(at, moves));
    }
    let mut cut = playtest.clone();
    if at < moves {
        cut.saved.choices.truncate(at);
        cut.flags.retain(|flag| flag.decision <= at);
        cut.log.clear();
        cut.opens.clear();
        cut.result = None;
    }
    Session::resume(db, cut).map_err(|e| e.to_string())
}

/// The game after the first `at` moves, and every log line up to there. Bot lines are in it:
/// this is for reading a file, never for the screen.
#[doc(hidden)]
pub struct Moment {
    pub game: Game,
    pub log: Vec<String>,
}

/// For the `optcg` command-line tool only. The app never calls it.
#[doc(hidden)]
pub fn moment_at(db: Arc<CardDb>, playtest: &Playtest, at: usize) -> Result<Moment, String> {
    let session = session_at(db, playtest, at)?;
    Ok(Moment {
        game: session.game_ref().full_copy(),
        log: session.log().iter().map(|l| l.text.clone()).collect(),
    })
}

/// Replays `playtest` to move `at`, then checks each expectation against that decision's labels,
/// whoever decides. The first failure comes back as the error.
pub fn check_case(db: Arc<CardDb>, case: &PlaytestCase) -> Result<(), String> {
    let at = case.at;
    let replay_error = |e: String| format!("the case no longer replays to move {at}: {e}");
    let session = session_at(Arc::clone(&db), &case.playtest, at).map_err(replay_error)?;
    let labels = session.game_ref().decision().labels.clone();
    for expect in &case.expect {
        match expect {
            Expect::Offered(label) if !labels.contains(label) => {
                return Err(format!(
                    "expected {label:?} to be offered at move {at}, but the options are {}",
                    quoted(&labels)
                ));
            }
            Expect::NotOffered(label) if labels.contains(label) => {
                return Err(format!(
                    "expected {label:?} not to be offered at move {at}, but the options are {}",
                    quoted(&labels)
                ));
            }
            Expect::AfterChoosing { label, log_has } => {
                let Some(index) = labels.iter().position(|l| l == label) else {
                    return Err(format!(
                        "can't choose {label:?} at move {at}, because the options are {}",
                        quoted(&labels)
                    ));
                };
                let lines = session_at(Arc::clone(&db), &case.playtest, at)
                    .map_err(replay_error)?
                    .play_for_case(index)
                    .map_err(|e| format!("choosing {label:?} at move {at}: {e}"))?;
                if !lines.iter().any(|line| line.contains(log_has.as_str())) {
                    return Err(format!(
                        "after choosing {label:?} at move {at}, no log line has {log_has:?}; the lines are {}",
                        quoted(&lines)
                    ));
                }
            }
            Expect::Offered(_) | Expect::NotOffered(_) => {}
        }
    }
    Ok(())
}

fn quoted(items: &[String]) -> String {
    if items.is_empty() {
        return "(none)".to_owned();
    }
    items
        .iter()
        .map(|s| format!("{s:?}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Every `*.json` file in `dir`, by name, each read as a case. Other files and folders are
/// skipped. A folder or an entry that can't be read comes back as a failed entry, never as
/// nothing.
pub fn load_cases(dir: &Path) -> Vec<(PathBuf, Result<PlaytestCase, String>)> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) => {
            let message = format!("can't read the folder {}: {e}", dir.display());
            return vec![(dir.to_path_buf(), Err(message))];
        }
    };
    let mut cases = Vec::new();
    let mut paths = Vec::new();
    for entry in entries {
        let path = match entry {
            Ok(entry) => entry.path(),
            Err(e) => {
                let message = format!("can't read an entry of {}: {e}", dir.display());
                cases.push((dir.to_path_buf(), Err(message)));
                continue;
            }
        };
        if !path.extension().is_some_and(|e| e == "json") {
            continue;
        }
        match std::fs::metadata(&path) {
            Ok(meta) if meta.is_file() => paths.push(path),
            Ok(_) => {}
            Err(e) => {
                let message = format!("can't read {}: {e}", path.display());
                cases.push((path, Err(message)));
            }
        }
    }
    paths.sort();
    cases.extend(paths.into_iter().map(|path| {
        let case = std::fs::read_to_string(&path)
            .map_err(|e| format!("{}: {e}", path.display()))
            .and_then(|text| {
                serde_json::from_str(&text)
                    .map_err(|e| format!("{} isn't a case: {e}", path.display()))
            });
        (path, case)
    }));
    cases.sort_by(|a, b| a.0.cmp(&b.0));
    cases
}
