mod bench;
mod bots;
mod coverage;
mod bundles;
mod pieces;
mod playlist;
mod playtest;
mod replay;
mod sets;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use clap::{Parser, Subcommand};
use optcg_cards::{CardDb, CardSets};

#[derive(Parser)]
#[command(name = "optcg", about = "Command-line tool for the Rust rules engine")]
struct Cli {
    /// The folder that holds `data/`, `decks/` and `engine/`. Defaults to the one this was built in.
    #[arg(long, global = true)]
    root: Option<PathBuf>,
    /// The card set to read, such as `1.45b`. Defaults to the current set: the newest one that has
    /// a tested list. `replay` and `playtest --file` default to the set the saved game was played
    /// with. `optcg sets` lists the sets.
    #[arg(long, global = true, value_name = "NAME")]
    set: Option<String>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Play random-bot games and report games/s. Exits 1 if any game hangs or panics.
    Bots(bots::Args),
    /// Measure steps/s, full_copy/s and seat_copy/s on mid-game positions and write a report.
    Bench(bench::Args),
    /// Say which cards of a deck the engine can play, and what the others lack.
    Coverage(coverage::Args),
    /// Replay a saved game and print its outcome.
    Replay(replay::Args),
    /// Show a flagged moment of a test-board game, or check the saved cases.
    Playtest(playtest::Args),
    /// List the card sets, file a dump from the sim as a new set, or compare two sets.
    Sets(sets::Args),
    /// Rank the effect pieces the engine lacks: the pieces of cards in `decks/mine/` first, then
    /// the pieces that free the most cards.
    Pieces(pieces::Args),
    /// Write pairs of decks for the recorder, so the sim plays the cards a set still has to test.
    Playlist(playlist::Args),
}

/// Exit 1: the run completed and found a bug. Exit 2: the run couldn't happen.
pub const EXIT_BUG: u8 = 1;
pub const EXIT_REFUSED: u8 = 2;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let root = cli.root.unwrap_or_else(|| {
        let built_in = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        built_in.canonicalize().unwrap_or(built_in)
    });
    let set = cli.set.as_deref();
    let result = match cli.command {
        Command::Bots(args) => bots::run(&root, set, args),
        Command::Bench(args) => bench::run(&root, set, args),
        Command::Coverage(args) => coverage::run(&root, set, args),
        Command::Replay(args) => replay::run(&root, set, args),
        Command::Playtest(args) => playtest::run(&root, set, args),
        Command::Sets(args) => sets::run(&root, args),
        Command::Pieces(args) => pieces::run(&root, set, args),
        Command::Playlist(args) => playlist::run(&root, set, args),
    };
    match result {
        Ok(code) => code,
        Err(message) => {
            eprintln!("optcg: {message}");
            ExitCode::from(EXIT_REFUSED)
        }
    }
}

/// The card set `set` names, or the current one.
pub fn load_db(root: &Path, set: Option<&str>) -> Result<Arc<CardDb>, String> {
    let sets = CardSets::find(root);
    match set {
        Some(name) => sets.named(name),
        None => sets.current(),
    }
    .map_err(|e| e.to_string())
}

/// The card set `set` names, or else the one a saved game with `cards_version` was played with.
pub fn load_db_for_saved(root: &Path, set: Option<&str>, cards_version: &str) -> Result<Arc<CardDb>, String> {
    let sets = CardSets::find(root);
    match set {
        Some(name) => sets.named(name),
        None => sets.for_saved(cards_version),
    }
    .map_err(|e| e.to_string())
}
