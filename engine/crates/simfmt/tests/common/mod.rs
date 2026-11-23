#![allow(dead_code)]

use std::collections::HashSet;
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, OnceLock};

use optcg_cards::CardDb;
use optcg_cards::repo_path;
use optcg_cards::testing::real_db;
use optcg_core::{Game, Seat};
use optcg_simfmt::{RecordVersion, import_start, record_version};
use serde_json::Value;

#[derive(Clone)]
pub struct Saved {
    pub id: i64,
    pub first: Seat,
    pub version: RecordVersion,
    pub moves: Vec<Value>,
}

impl Saved {
    pub fn state(&self, i: usize) -> &Value {
        &self.moves[i]["state"]
    }

    /// The game as the recording's first table has it, ready for the first mulligan.
    pub fn start(&self) -> Game {
        import_start(db(), self.state(0), self.first, 1).expect("the first table imports")
    }
}

pub fn db() -> Arc<CardDb> {
    real_db()
}

pub fn seat(i: u64) -> Seat {
    if i == 0 { Seat::P0 } else { Seat::P1 }
}

/// Zach's saved games: `runs/*/human_games/*.json`, each distinct game once. Some runs hold copies
/// of the same games.
pub fn saved_games() -> &'static [Saved] {
    static GAMES: OnceLock<Vec<Saved>> = OnceLock::new();
    GAMES.get_or_init(|| {
        let mut files = Vec::new();
        for run in fs::read_dir(repo_path("runs")).expect("runs/ exists") {
            let dir = run.expect("run entry").path().join("human_games");
            if let Ok(entries) = fs::read_dir(dir) {
                files.extend(
                    entries
                        .map(|e| e.expect("game entry").path())
                        .filter(|p| p.extension().is_some_and(|x| x == "json")),
                );
            }
        }
        files.sort();
        let mut seen = HashSet::new();
        let mut games = Vec::new();
        for path in files {
            let bytes = fs::read(&path).expect("game file reads");
            let mut h = DefaultHasher::new();
            bytes.hash(&mut h);
            if !seen.insert(h.finish()) {
                continue;
            }
            let v: Value = serde_json::from_slice(&bytes).expect("game file is JSON");
            let moves = v["moves"].as_array().expect("moves").clone();
            games.push(Saved {
                id: v["game"].as_i64().expect("game id"),
                first: seat(v["first"].as_u64().expect("first")),
                version: record_version(moves.iter().map(|m| &m["state"])),
                moves,
            });
        }
        games.sort_by_key(|g| g.id);
        assert_eq!(games.len(), 24, "36 files hold 24 distinct games");
        games
    })
}

/// The first place two values differ, as a path and both sides.
pub fn first_diff(a: &Value, b: &Value) -> Option<String> {
    fn walk(path: &mut String, a: &Value, b: &Value) -> Option<String> {
        match (a, b) {
            (Value::Object(x), Value::Object(y)) => {
                for k in x.keys().chain(y.keys()) {
                    let len = path.len();
                    path.push('.');
                    path.push_str(k);
                    let d = match (x.get(k), y.get(k)) {
                        (Some(p), Some(q)) => walk(path, p, q),
                        (p, q) => Some(format!("{path}: {p:?} vs {q:?}")),
                    };
                    path.truncate(len);
                    if d.is_some() {
                        return d;
                    }
                }
                None
            }
            (Value::Array(x), Value::Array(y)) if x.len() == y.len() => {
                for (i, (p, q)) in x.iter().zip(y).enumerate() {
                    let len = path.len();
                    path.push_str(&format!("[{i}]"));
                    let d = walk(path, p, q);
                    path.truncate(len);
                    if d.is_some() {
                        return d;
                    }
                }
                None
            }
            _ if a == b => None,
            _ => Some(format!("{path}: {a} vs {b}")),
        }
    }
    walk(&mut String::new(), a, b)
}

/// The real `RevealTracker` of `python/optcg_ai/reveals.py` fed the batches one after another:
/// after each batch, the cards each seat is known to hold in hand.
pub fn python_known_in_hand(
    batches: &[Vec<String>],
) -> Vec<[std::collections::BTreeMap<String, i64>; 2]> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let script = "import sys, json\n\
        from optcg_ai.reveals import RevealTracker\n\
        t = RevealTracker()\n\
        out = []\n\
        for batch in json.load(sys.stdin):\n\
        \x20   t.feed(batch)\n\
        \x20   out.append([dict(t.known_in_hand(0)), dict(t.known_in_hand(1))])\n\
        print(json.dumps(out))\n";
    let mut child = Command::new("uv")
        .args(["run", "--no-sync", "python", "-c", script])
        .current_dir(repo_path("python"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("`uv` runs the project's python");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(
            serde_json::to_string(batches)
                .expect("batches are JSON")
                .as_bytes(),
        )
        .expect("python reads its input");
    let out = child.wait_with_output().expect("python finishes");
    assert!(
        out.status.success(),
        "reveals.py failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).expect("python prints the known cards")
}
