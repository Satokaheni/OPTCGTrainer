//! Recorded sim games: Zach's saved games (`runs/*/human_games/*.json`) and the recorder's
//! gzipped output (`engine/recordings/*.json.gz`).

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use flate2::read::GzDecoder;
use optcg_core::Seat;
use optcg_simfmt::{RecordVersion, record_version};
use serde_json::{Value, json};

#[derive(Clone, Debug)]
pub struct RecordedMove {
    pub by: String,
    pub step: u32,
    pub actor: Seat,
    pub state: Value,
    pub log: Vec<String>,
    pub actions: Vec<Value>,
    pub chosen: usize,
    /// Only the recorder writes it: the bridge had one option and sent it anyway.
    pub forced: bool,
    /// Only the recorder writes it: the sim says the previous move's pick changed nothing.
    pub last_noop: Option<bool>,
}

impl RecordedMove {
    /// The shape the recorder writes a decision in.
    pub fn to_value(&self) -> Value {
        let mut v = json!({
            "by": self.by, "step": self.step, "actor": self.actor.index(), "state": self.state,
            "log": self.log, "actions": self.actions, "chosen": self.chosen, "forced": self.forced,
        });
        if let Some(n) = self.last_noop {
            v["last_noop"] = json!(n);
        }
        v
    }
}

#[derive(Clone, Debug)]
pub struct RecordedGame {
    pub source: String,
    pub game: i64,
    pub first: Seat,
    pub decks: [String; 2],
    /// The decks as `NxCARDID` lines, when the file carries them: the recorder writes them for
    /// playlist games, whose decks have no file in `decks/`.
    pub deck_texts: Option<[String; 2]>,
    /// The card set the game was recorded on, when the file says.
    pub set: Option<String>,
    /// The recorder's label for the sim it played on, such as `sim-1.45b-recorder`. Older files
    /// carry no set, and this is where their sim version is.
    pub label: Option<String>,
    pub human_seat: Option<Seat>,
    pub winner: Option<Seat>,
    pub reason: String,
    pub version: RecordVersion,
    pub moves: Vec<RecordedMove>,
}

impl RecordedGame {
    /// A recording of the moves given, with no result, for tests and partial recordings.
    pub fn new(source: &str, first: Seat, decks: [&str; 2], moves: Vec<RecordedMove>) -> RecordedGame {
        RecordedGame {
            source: source.to_owned(),
            game: 0,
            first,
            decks: decks.map(str::to_owned),
            deck_texts: None,
            set: None,
            label: None,
            human_seat: None,
            winner: None,
            reason: String::new(),
            version: record_version(moves.iter().map(|m| &m.state)),
            moves,
        }
    }

    /// The file shape `parse_game` reads.
    pub fn to_value(&self) -> Value {
        let moves: Vec<Value> = self.moves.iter().map(RecordedMove::to_value).collect();
        let mut v = json!({
            "game": self.game,
            "human_seat": self.human_seat.map(Seat::index),
            "first": self.first.index(),
            "decks": {"0": self.decks[0], "1": self.decks[1]},
            "winner": self.winner.map(Seat::index),
            "reason": self.reason,
            "moves": moves,
        });
        if let Some([a, b]) = &self.deck_texts {
            v["deck_texts"] = json!({"0": a, "1": b});
        }
        if let Some(set) = &self.set {
            v["set"] = json!(set);
        }
        if let Some(label) = &self.label {
            v["source"] = json!(label);
        }
        v
    }

    /// The sim this game was recorded on.
    pub fn recorded(&self) -> Recorded {
        Recorded { set: self.set.clone(), sim: self.label.as_deref().and_then(sim_version_in) }
    }
}

/// The sim a game was recorded on: the card set its file names, or, for an older file, the version
/// in the recorder's label.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Recorded {
    pub set: Option<String>,
    pub sim: Option<String>,
}

impl Recorded {
    /// A game that names the card set `set`.
    pub fn on_set(set: &str) -> Recorded {
        Recorded { set: Some(set.to_owned()), sim: None }
    }

    /// Whether a game recorded so counts for the tested list of `set`: it names that set, or, with
    /// no set named, its sim is the version the set came from. A game that says neither counts for
    /// no list, and neither does one whose set and sim disagree.
    pub fn counts_for(&self, set: &str) -> bool {
        if self.disagrees() {
            return false;
        }
        match (&self.set, &self.sim) {
            (Some(own), _) => own == set,
            (None, Some(sim)) => sim == sim_version_of(set),
            (None, None) => false,
        }
    }

    /// Whether the game names a set and a label for different sim versions, so that nothing says
    /// which card data it was played on.
    pub fn disagrees(&self) -> bool {
        matches!((&self.set, &self.sim), (Some(set), Some(sim)) if sim != sim_version_of(set))
    }

    /// How the sim is named in a message.
    pub fn describe(&self) -> String {
        match (&self.set, &self.sim) {
            (Some(set), Some(sim)) if self.disagrees() => {
                format!("the set {set} and the label of the sim {sim}, which disagree")
            }
            (Some(set), _) => format!("the set {set}"),
            (None, Some(sim)) => format!("the sim {sim}"),
            (None, None) => "no sim version".to_owned(),
        }
    }
}

/// The sim version a card set came from: `1.46a` for `1.46a.2`.
pub fn sim_version_of(set: &str) -> &str {
    set.match_indices('.').nth(1).map_or(set, |(i, _)| &set[..i])
}

/// The version in a recorder's label: `1.45b` in `sim-1.45b-recorder-own-copy`. A version is
/// digits, a dot, digits and at most one lowercase letter.
fn sim_version_in(label: &str) -> Option<String> {
    let version = label.strip_prefix("sim-")?.split('-').next()?;
    let (major, minor) = version.split_once('.')?;
    let minor_digits = minor.strip_suffix(|c: char| c.is_ascii_lowercase()).unwrap_or(minor);
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    (digits(major) && digits(minor_digits)).then(|| version.to_owned())
}

pub struct Loaded {
    /// Distinct games, ordered by game id then source.
    pub games: Vec<RecordedGame>,
    /// Files that couldn't be read or parsed, which the report counts as failures.
    pub unreadable: Vec<(PathBuf, String)>,
}

/// Reads every `.json` and `.json.gz` file given. Games with the same content are one game, whichever
/// file, compression or spacing they came in.
pub fn load_games(paths: &[PathBuf]) -> Loaded {
    let mut games: Vec<RecordedGame> = Vec::new();
    let mut unreadable = Vec::new();
    let mut seen = Vec::new();
    for path in paths {
        let bytes = match read_bytes(path) {
            Ok(b) => b,
            Err(e) => {
                unreadable.push((path.clone(), e));
                continue;
            }
        };
        let hash = content_hash(&bytes);
        if seen.contains(&hash) {
            continue;
        }
        match parse_game(&path.display().to_string(), &bytes) {
            Ok(game) => {
                seen.push(hash);
                games.push(game);
            }
            Err(e) => unreadable.push((path.clone(), e)),
        }
    }
    games.sort_by(|a, b| (a.game, &a.source).cmp(&(b.game, &b.source)));
    Loaded { games, unreadable }
}

/// What a first look at one recording tells, kept in place of the parsed game.
#[derive(Clone, Debug)]
pub struct Stamp {
    pub path: PathBuf,
    pub game: i64,
    pub source: String,
    /// The card set the game says it was recorded on.
    pub set: Option<String>,
}

/// Reads each file once to know its game and its card set, and lets the parsed game go at once: a run can
/// then check the card sets and the `--tested-out` name before the first game, and read the recordings a
/// part at a time. Like [`load_games`], a file whose content lies twice counts once (the first), and the
/// files that can't be read are named apart. The stamps are ordered by game id, then source.
pub fn stamp_games(paths: &[PathBuf]) -> (Vec<Stamp>, Vec<(PathBuf, String)>) {
    let (mut stamps, mut unreadable, mut seen) = (Vec::new(), Vec::new(), Vec::new());
    for path in paths {
        let bytes = match read_bytes(path) {
            Ok(b) => b,
            Err(e) => {
                unreadable.push((path.clone(), e));
                continue;
            }
        };
        let hash = content_hash(&bytes);
        if seen.contains(&hash) {
            continue;
        }
        match parse_game(&path.display().to_string(), &bytes) {
            Ok(game) => {
                seen.push(hash);
                stamps.push(Stamp { path: path.clone(), game: game.game, source: game.source, set: game.set });
            }
            Err(e) => unreadable.push((path.clone(), e)),
        }
    }
    stamps.sort_by(|a, b| (a.game, &a.source).cmp(&(b.game, &b.source)));
    (stamps, unreadable)
}

fn read_bytes(path: &Path) -> Result<Vec<u8>, String> {
    let raw = fs::read(path).map_err(|e| e.to_string())?;
    if path.extension().is_some_and(|x| x == "gz") {
        let mut out = Vec::new();
        GzDecoder::new(raw.as_slice())
            .read_to_end(&mut out)
            .map_err(|e| format!("not a gzip file: {e}"))?;
        Ok(out)
    } else {
        Ok(raw)
    }
}

/// A hash of what the file says, not of how it is spaced: the same game written with other
/// whitespace or key order is one game (a JSON object's keys are kept sorted). A file that isn't JSON hashes its bytes, and fails to
/// parse anyway.
fn content_hash(bytes: &[u8]) -> u64 {
    match serde_json::from_slice::<Value>(bytes) {
        Ok(v) => fnv1a(&serde_json::to_vec(&v).expect("a JSON value writes")),
        Err(_) => fnv1a(bytes),
    }
}

fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

fn seat_of(v: &Value, what: &str) -> Result<Seat, String> {
    match v.as_u64() {
        Some(0) => Ok(Seat::P0),
        Some(1) => Ok(Seat::P1),
        _ => Err(format!("{what} is not 0 or 1")),
    }
}

fn opt_seat(v: &Value, what: &str) -> Result<Option<Seat>, String> {
    if v.is_null() { Ok(None) } else { seat_of(v, what).map(Some) }
}

pub fn parse_game(source: &str, bytes: &[u8]) -> Result<RecordedGame, String> {
    let v: Value = serde_json::from_slice(bytes).map_err(|e| format!("not JSON: {e}"))?;
    let deck = |k: &str| {
        v["decks"][k]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| format!("no deck for seat {k}"))
    };
    let raw_moves = v["moves"].as_array().ok_or("no moves")?;
    let mut moves = Vec::with_capacity(raw_moves.len());
    for (i, m) in raw_moves.iter().enumerate() {
        let at = |what: &str| format!("move {i}: {what}");
        let actions = m["actions"].as_array().ok_or_else(|| at("no actions"))?.clone();
        let chosen = m["chosen"].as_u64().ok_or_else(|| at("no chosen"))? as usize;
        if chosen >= actions.len() {
            return Err(at("chosen is not one of the actions"));
        }
        moves.push(RecordedMove {
            by: m["by"].as_str().unwrap_or_default().to_owned(),
            step: m["step"].as_u64().ok_or_else(|| at("no step"))? as u32,
            actor: seat_of(&m["actor"], "actor").map_err(|e| at(&e))?,
            state: m["state"].clone(),
            log: m["log"]
                .as_array()
                .map(|l| l.iter().filter_map(|s| s.as_str().map(str::to_owned)).collect())
                .unwrap_or_default(),
            actions,
            chosen,
            forced: m["forced"].as_bool().unwrap_or(false),
            last_noop: m["last_noop"].as_bool(),
        });
    }
    if moves.is_empty() {
        return Err("no moves".to_owned());
    }
    let deck_texts = match &v["deck_texts"] {
        Value::Null => None,
        texts => {
            let text = |k: &str| {
                texts[k]
                    .as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| format!("no deck text for seat {k}"))
            };
            Some([text("0")?, text("1")?])
        }
    };
    let set = match &v["set"] {
        Value::Null => None,
        Value::String(name) => Some(name.clone()),
        _ => return Err("set is not a name".to_owned()),
    };
    Ok(RecordedGame {
        source: source.to_owned(),
        game: v["game"].as_i64().ok_or("no game id")?,
        first: seat_of(&v["first"], "first")?,
        decks: [deck("0")?, deck("1")?],
        deck_texts,
        set,
        label: v["source"].as_str().map(str::to_owned),
        human_seat: opt_seat(&v["human_seat"], "human_seat")?,
        winner: opt_seat(&v["winner"], "winner")?,
        reason: v["reason"].as_str().unwrap_or_default().to_owned(),
        version: record_version(moves.iter().map(|m| &m.state)),
        moves,
    })
}
