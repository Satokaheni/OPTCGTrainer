mod bench;
mod bots;
mod coverage;
mod playtest;
mod replay;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use clap::{Parser, Subcommand};
use optcg_cards::CardDb;

#[derive(Parser)]
#[command(name = "optcg", about = "Command-line tool for the Rust rules engine")]
struct Cli {
    /// The folder that holds `data/`, `decks/` and `engine/`. Defaults to the one this was built in.
    #[arg(long, global = true)]
    root: Option<PathBuf>,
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
    let result = match cli.command {
        Command::Bots(args) => bots::run(&root, args),
        Command::Bench(args) => bench::run(&root, args),
        Command::Coverage(args) => coverage::run(&root, args),
        Command::Replay(args) => replay::run(&root, args),
        Command::Playtest(args) => playtest::run(&root, args),
    };
    match result {
        Ok(code) => code,
        Err(message) => {
            eprintln!("optcg: {message}");
            ExitCode::from(EXIT_REFUSED)
        }
    }
}

pub fn load_db(root: &Path) -> Result<Arc<CardDb>, String> {
    CardDb::load(
        &root.join("data/cards_dump.jsonl"),
        &root.join("data/card_text.jsonl"),
    )
    .map(Arc::new)
    .map_err(|e| e.to_string())
}
