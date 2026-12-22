use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Args as ClapArgs;
use optcg_core::Seat;
use optcg_core::save::SavedGame;

#[derive(ClapArgs)]
pub struct Args {
    /// A saved game written by `bots --save-dir`.
    #[arg(long)]
    file: PathBuf,
}

pub fn run(root: &Path, set: Option<&str>, args: Args) -> Result<ExitCode, String> {
    let text =
        fs::read_to_string(&args.file).map_err(|e| format!("{}: {e}", args.file.display()))?;
    let saved: SavedGame = serde_json::from_str(&text)
        .map_err(|e| format!("{} is not a saved game: {e}", args.file.display()))?;
    let db = crate::load_db_for_saved(root, set, &saved.cards_version)?;
    let game = saved.replay(db).map_err(|e| e.to_string())?;
    let seat = |s: Seat| s.index();
    match game.outcome() {
        Some(o) => match o.winner {
            Some(w) => println!(
                "seat {} wins by {:?} on turn {} after {} decisions",
                seat(w),
                o.reason,
                game.turn(),
                saved.choices.len()
            ),
            None => println!(
                "draw by {:?} on turn {} after {} decisions",
                o.reason,
                game.turn(),
                saved.choices.len()
            ),
        },
        None => println!(
            "not finished: stopped on turn {} after {} decisions",
            game.turn(),
            saved.choices.len()
        ),
    }
    Ok(ExitCode::SUCCESS)
}
