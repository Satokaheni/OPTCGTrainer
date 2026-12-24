#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use optcg_cards::CardDb;
use optcg_cards::repo_path;
use optcg_cards::testing::real_db;
use optcg_conform::differences::Differences;
use optcg_conform::load::{RecordedGame, RecordedMove, load_games};
use optcg_core::{Game, Seat};
use optcg_simfmt::{export_state, to_sim_action};
use serde_json::Value;

pub fn db() -> Arc<CardDb> {
    real_db()
}

/// The real `known_differences.json`.
pub fn diffs_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/known_differences.json")
}

pub fn diffs() -> Differences {
    Differences::load(&diffs_path()).expect("the real differences load")
}

/// Every saved game file under `runs/*/human_games/` (36 files, 24 distinct games).
pub fn saved_paths() -> Vec<PathBuf> {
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
    files
}

pub fn saved_games() -> &'static [RecordedGame] {
    static GAMES: OnceLock<Vec<RecordedGame>> = OnceLock::new();
    GAMES.get_or_init(|| {
        let loaded = load_games(&saved_paths());
        assert!(loaded.unreadable.is_empty(), "{:?}", loaded.unreadable);
        loaded.games
    })
}

pub fn saved(id: i64) -> RecordedGame {
    saved_games()
        .iter()
        .find(|g| g.game == id)
        .unwrap_or_else(|| panic!("no saved game {id}"))
        .clone()
}

pub fn temp_dir(name: &str) -> PathBuf {
    static MADE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let count = MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("optcg-conform-{name}-{}-{count}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

/// A recorded decision for `g` as it stands: every option the engine offers, plus `extra` options
/// the recording alone lists, and `chosen` an index into that list.
pub fn move_of(g: &Game, step: u32, extra: &[Value], chosen: usize) -> RecordedMove {
    let mut actions: Vec<Value> = g
        .decision()
        .options
        .iter()
        .map(|a| to_sim_action(g, a))
        .collect();
    actions.extend(extra.iter().cloned());
    RecordedMove {
        by: "synthetic".to_owned(),
        step,
        actor: g.decision().actor,
        state: export_state(g),
        log: Vec::new(),
        actions,
        chosen,
        forced: false,
        last_noop: None,
    }
}

/// A recording that holds only the moves given: it starts wherever its first table is.
pub fn partial_game(first: Seat, moves: Vec<RecordedMove>) -> RecordedGame {
    RecordedGame::new("synthetic", first, ["rocks", "buggy_user"], moves)
}

pub mod old_shape;
