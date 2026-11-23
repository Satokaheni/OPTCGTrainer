use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Args as ClapArgs;
use optcg_cards::{NO_OFFICIAL_TEXT, NOT_TEXT_CHECKED, check_deck, load_deck};

#[derive(ClapArgs)]
pub struct Args {
    /// A deck file of `NxCARDID` lines, the leader first.
    #[arg(long)]
    deck: PathBuf,
}

pub fn run(root: &Path, args: Args) -> Result<ExitCode, String> {
    let db = crate::load_db(root)?;
    let deck = load_deck(&args.deck, &db).map_err(|e| e.to_string())?;
    let refused = check_deck(&deck, &db)
        .err()
        .map(|u| u.cards)
        .unwrap_or_default();

    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for &idx in std::iter::once(&deck.leader).chain(&deck.cards) {
        *counts.entry(db.def(idx).id.as_str()).or_default() += 1;
    }
    for (id, count) in &counts {
        let name = db.idx(id).map_or("", |i| db.def(i).name.as_str());
        match refused.get(*id) {
            None => println!("{count}x {id} {name}: playable"),
            Some(refusals) => {
                let (gate, settings): (Vec<&str>, Vec<&str>) = refusals
                    .iter()
                    .map(String::as_str)
                    .partition(|s| [NO_OFFICIAL_TEXT, NOT_TEXT_CHECKED].contains(s));
                let mut parts = Vec::new();
                if !settings.is_empty() {
                    parts.push(format!("missing settings {}", settings.join(", ")));
                }
                parts.extend(gate.iter().map(|s| s.to_string()));
                println!("{count}x {id} {name}: {}", parts.join("; "));
            }
        }
    }
    println!(
        "{} of {} distinct cards playable",
        counts.len() - refused.len(),
        counts.len()
    );
    if refused.is_empty() {
        return Ok(ExitCode::SUCCESS);
    }
    println!(
        "Refused: the engine can't play this deck ({} cards above aren't playable).",
        refused.len()
    );
    Ok(ExitCode::FAILURE)
}
