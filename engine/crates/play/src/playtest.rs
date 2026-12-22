//! The playtest file: a whole test game (its seed and every choice) plus Zach's flags and the
//! log. It holds hidden cards, because the seed does: it is Zach's test file and never training
//! data.

use std::fmt;
use std::path::{Path, PathBuf};

use optcg_core::Seat;
use optcg_core::save::SavedGame;
use serde::{Deserialize, Serialize};

pub const FORMAT: u32 = 1;

/// A point Zach marked as odd: the number of moves made so far, the turn, and their note.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flag {
    pub decision: usize,
    pub turn: u32,
    pub note: String,
}

/// The marks of a file as far as they are marks: a list of places. Anything else (null, a word, a
/// list with something else in it) is no marks, and the file is read by the words of its lines.
fn marks<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Vec<usize>, D::Error> {
    let value = serde_json::Value::deserialize(from)?;
    Ok(value
        .as_array()
        .and_then(|list| list.iter().map(|v| v.as_u64().and_then(|n| usize::try_from(n).ok())).collect())
        .unwrap_or_default())
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Playtest {
    pub format: u32,
    pub saved: SavedGame,
    #[serde(with = "seat_as_number")]
    pub me: Seat,
    /// `[mine, the bot's]`.
    pub deck_names: [String; 2],
    pub started_unix: u64,
    pub flags: Vec<Flag>,
    pub log: Vec<String>,
    /// The places in `log` of the lines that open a move, which a replay finds the moves by. A
    /// file written before this has none, and its moves are found by the words of their lines.
    #[serde(default, skip_serializing_if = "Vec::is_empty", deserialize_with = "marks")]
    pub opens: Vec<usize>,
    /// The result line once the game is over, else `None`.
    pub result: Option<String>,
    /// Set on a game that began as a copy of an older file's game at some move.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copied_from: Option<CopiedFrom>,
}

impl Playtest {
    /// Whether the file's marks fit its moves: one for each, in order, on lines of the log that
    /// aren't a flag's. A file whose marks don't fit is read as one without.
    pub fn marks_fit(&self) -> bool {
        self.opens.len() == self.saved.choices.len()
            && self.opens.windows(2).all(|w| w[0] < w[1])
            && self.opens.iter().all(|&i| self.log.get(i).is_some_and(|l| !l.starts_with("Flag ")))
    }
}

/// Where a copy came from: the old file's name, the move it was cut at, and whether the copy was
/// made to keep a flag's moment (`true`) or to play on from (`false`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CopiedFrom {
    pub file: String,
    pub at: usize,
    pub flag: bool,
}

#[derive(Debug)]
pub enum PlaytestError {
    Io(std::io::Error),
    Json(serde_json::Error),
}

impl fmt::Display for PlaytestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlaytestError::Io(e) => write!(f, "can't read the playtest file: {e}"),
            PlaytestError::Json(e) => write!(f, "the playtest file isn't one we can read: {e}"),
        }
    }
}

impl std::error::Error for PlaytestError {}

impl Playtest {
    pub fn load(path: &Path) -> Result<Playtest, PlaytestError> {
        let text = std::fs::read_to_string(path).map_err(PlaytestError::Io)?;
        #[derive(Deserialize)]
        struct Header {
            format: u32,
        }
        let Header { format } = serde_json::from_str(&text).map_err(PlaytestError::Json)?;
        if format != FORMAT {
            return Err(PlaytestError::Json(serde::de::Error::custom(format!(
                "this file is playtest format {format}, and this build reads format {FORMAT}"
            ))));
        }
        serde_json::from_str(&text).map_err(PlaytestError::Json)
    }

    /// `"{started_unix}-{mine}-vs-{bots}.json"`.
    pub fn file_name(&self) -> String {
        format!(
            "{}-{}-vs-{}.json",
            self.started_unix, self.deck_names[0], self.deck_names[1]
        )
    }
}

/// The newest file in `dir` (by when its game started) whose game isn't over. Files that don't
/// load are skipped, and so are flag copies: they keep a moment, not a game to continue.
pub fn latest_unfinished(dir: &Path) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .filter_map(|path| Some((Playtest::load(&path).ok()?, path)))
        .filter(|(playtest, _)| {
            playtest.result.is_none() && !playtest.copied_from.as_ref().is_some_and(|c| c.flag)
        })
        .max_by(|(a, pa), (b, pb)| (a.started_unix, pa).cmp(&(b.started_unix, pb)))
        .map(|(_, path)| path)
}

mod seat_as_number {
    use optcg_core::Seat;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(seat: &Seat, s: S) -> Result<S::Ok, S::Error> {
        (seat.index() as u8).serialize(s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Seat, D::Error> {
        match u8::deserialize(d)? {
            0 => Ok(Seat::P0),
            1 => Ok(Seat::P1),
            n => Err(serde::de::Error::custom(format!(
                "seat must be 0 or 1, not {n}"
            ))),
        }
    }
}
