use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use optcg_conform::run::{Config, run};

/// Replays recorded sim games through the Rust engine and reports every difference no entry of
/// known_differences.json explains. Exits 1 if there is one.
#[derive(Parser)]
struct Args {
    /// Game files or patterns (quote them): saved games and recordings, `.json` or `.json.gz`.
    #[arg(long, num_args = 1.., required = true)]
    games: Vec<String>,
    #[arg(long, default_value = "docs/known_differences.json")]
    diffs: PathBuf,
    /// Where to write the report, without an extension: `<out>.md` and `<out>.json`.
    #[arg(long)]
    out: String,
    /// Replay games whose decks the engine still refuses (progress reports while cards are added).
    #[arg(long)]
    allow_unsupported: bool,
    #[arg(long, default_value_t = 0)]
    threads: usize,
    #[arg(long, default_value_t = 6)]
    search_depth: usize,
    #[arg(long, default_value_t = 20_000)]
    search_nodes: usize,
    /// The folder with cards_dump.jsonl and card_text.jsonl.
    #[arg(long)]
    data_dir: Option<PathBuf>,
    /// The folder with the deck lists.
    #[arg(long)]
    decks_dir: Option<PathBuf>,
}

fn main() -> ExitCode {
    let a = Args::parse();
    let mut config = Config {
        games: a.games,
        diffs: a.diffs,
        out: a.out,
        allow_unsupported: a.allow_unsupported,
        threads: a.threads,
        search_depth: a.search_depth,
        search_nodes: a.search_nodes,
        ..Config::default()
    };
    if let Some(d) = a.data_dir {
        config.data_dir = d;
    }
    if let Some(d) = a.decks_dir {
        config.decks_dir = d;
    }
    match run(&config) {
        Ok(0) => ExitCode::SUCCESS,
        Ok(_) => ExitCode::from(1),
        Err(e) => {
            eprintln!("optcg-conform: {e}");
            ExitCode::from(2)
        }
    }
}
