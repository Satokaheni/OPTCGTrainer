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

#[derive(Clone, Debug)]
pub struct RecordedGame {
    pub source: String,
    pub game: i64,
    pub first: Seat,
    pub decks: [String; 2],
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
            human_seat: None,
            winner: None,
            reason: String::new(),
            version: record_version(moves.iter().map(|m| &m.state)),
            moves,
        }
    }

    /// The file shape `parse_game` reads.
    pub fn to_value(&self) -> Value {
        let moves: Vec<Value> = self
            .moves
            .iter()
            .map(|m| {
                let mut v = json!({
                    "by": m.by, "step": m.step, "actor": m.actor.index(), "state": m.state,
                    "log": m.log, "actions": m.actions, "chosen": m.chosen, "forced": m.forced,
                });
                if let Some(n) = m.last_noop {
                    v["last_noop"] = json!(n);
                }
                v
            })
            .collect();
        json!({
            "game": self.game,
            "human_seat": self.human_seat.map(Seat::index),
            "first": self.first.index(),
            "decks": {"0": self.decks[0], "1": self.decks[1]},
            "winner": self.winner.map(Seat::index),
            "reason": self.reason,
            "moves": moves,
        })
    }
}

pub struct Loaded {
    /// Distinct games, ordered by game id then source.
    pub games: Vec<RecordedGame>,
    /// Files that couldn't be read or parsed, which the report counts as failures.
    pub unreadable: Vec<(PathBuf, String)>,
}

/// Reads every `.json` and `.json.gz` file given. Games with the same content are one game, whichever
/// file or compression they came in.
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
        let hash = fnv1a(&bytes);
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
    Ok(RecordedGame {
        source: source.to_owned(),
        game: v["game"].as_i64().ok_or("no game id")?,
        first: seat_of(&v["first"], "first")?,
        decks: [deck("0")?, deck("1")?],
        human_seat: opt_seat(&v["human_seat"], "human_seat")?,
        winner: opt_seat(&v["winner"], "winner")?,
        reason: v["reason"].as_str().unwrap_or_default().to_owned(),
        version: record_version(moves.iter().map(|m| &m.state)),
        moves,
    })
}
