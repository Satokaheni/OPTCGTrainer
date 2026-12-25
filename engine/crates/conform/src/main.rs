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
    /// The card set to replay on, such as `1.45b`. Defaults to the current set: the newest one
    /// that has a tested list (`optcg sets` lists them).
    #[arg(long, value_name = "NAME", conflicts_with = "data_dir")]
    set: Option<String>,
    /// A folder with the old pair of files cards_dump.jsonl and card_text.jsonl, read instead of a set.
    #[arg(long)]
    data_dir: Option<PathBuf>,
    /// The folder that holds `data/`, `decks/` and `engine/`. Defaults to the one this was built in.
    #[arg(long)]
    root: Option<PathBuf>,
    /// The folder with the deck lists.
    #[arg(long)]
    decks_dir: Option<PathBuf>,
    /// Add the cards that earned a place to this tested list, which must be named for the set
    /// replayed (`engine/cards/tested-<set>.txt`), keeping every line it has, and write
    /// `<out>.tested.md` with who is still short and which step never acted. A card earns a place
    /// after 10 clean games, 3 for each ability, and each step that has an effect acting in 1.
    /// Only games recorded on that set count: the set the file names, or for an older file the
    /// sim in its label. A card used in a game that failed is not added in this run. The list never
    /// loses a card: a listed card in a failing game is printed, and the run exits 1.
    #[arg(long, value_name = "FILE")]
    tested_out: Option<PathBuf>,
    /// The recordings the sim's own changes made unreplayable, which are skipped and counted.
    /// Defaults to `engine/docs/retired_recordings.json`.
    #[arg(long, value_name = "FILE")]
    retired: Option<PathBuf>,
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
    config.set = a.set;
    config.data_dir = a.data_dir;
    if let Some(root) = a.root {
        config = config.with_root(root);
    }
    if let Some(d) = a.decks_dir {
        config.decks_dir = d;
    }
    config.tested_out = a.tested_out;
    if let Some(retired) = a.retired {
        config.retired = retired;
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
