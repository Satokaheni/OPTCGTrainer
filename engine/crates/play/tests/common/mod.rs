//! Shared setup for the screen tests: the real card data and the two E1 decks.

#![allow(dead_code)]

use std::sync::Arc;

use optcg_cards::testing::real_db;
use optcg_cards::{CardDb, Deck, load_deck, repo_path};
use optcg_core::{Game, Seat};

pub fn db() -> Arc<CardDb> {
    real_db()
}

pub fn decks(db: &CardDb) -> [Deck; 2] {
    let load = |f: &str| load_deck(&repo_path(f), db).expect("deck loads");
    [load("decks/rocks.txt"), load("decks/buggy_user.txt")]
}

/// A fresh `rocks` vs `buggy_user` game: `first` mulligans first.
pub fn fresh_game(first: Seat, seed: u64) -> Game {
    let db = db();
    let decks = decks(&db);
    Game::new(db, decks, first, seed).expect("Rocks and Buggy pass check_deck")
}

// Playtest sessions

use std::path::PathBuf;

use optcg_core::rng::Rng;
use optcg_play::decks::DeckFile;
use optcg_play::session::{First, GameSetup, Session, Waiting};

pub const STARTED: u64 = 1_700_000_000;

pub fn deck_file(name: &str) -> DeckFile {
    let text = std::fs::read_to_string(repo_path(&format!("decks/{name}.txt"))).expect("deck file");
    DeckFile {
        name: name.to_owned(),
        text,
    }
}

pub fn setup(me: Seat, first: First, seed: u64) -> GameSetup {
    GameSetup {
        mine: deck_file("rocks"),
        bots: deck_file("buggy_user"),
        me,
        first,
        seed,
    }
}

pub fn start(me: Seat, first: First, seed: u64) -> Session {
    Session::start(db(), &setup(me, first, seed), STARTED).expect("Rocks and Buggy start")
}

/// A fresh folder in the system's temp folder. The caller removes it at the end.
pub fn temp_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock is after 1970")
        .as_nanos();
    // The clock steps in microseconds: a count of the process makes each folder its own.
    static MADE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let count = MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("optcg-play-{tag}-{}-{nanos}-{count}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp folder");
    dir
}

/// One move by whoever decides, my moves picked from `rng`. False once the game is over.
pub fn step(s: &mut Session, rng: &mut Rng) -> bool {
    match s.waiting() {
        Waiting::Over(_) => false,
        Waiting::Bot => {
            assert!(s.bot_move(), "the bot decides, so it moves");
            true
        }
        Waiting::Me => {
            let pick = rng.below(u32::try_from(s.options().len()).expect("few options")) as usize;
            s.choose(s.serial(), pick).expect("an offered option plays");
            true
        }
    }
}

/// `step`, except a lone option of mine is taken with `choose_only`.
pub fn step_only(s: &mut Session, rng: &mut Rng) -> bool {
    if s.waiting() == Waiting::Me && s.only_choice() {
        assert!(s.choose_only());
        return true;
    }
    step(s, rng)
}

pub fn play_to_end(s: &mut Session, rng: &mut Rng, cap: u64) {
    while step(s, rng) {
        assert!(s.serial() <= cap, "the game should end within {cap} moves");
    }
}
