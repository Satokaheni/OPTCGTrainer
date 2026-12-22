use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Args as ClapArgs;
use optcg_cards::{CardDb, CardDef, CardIdx, Format};

#[derive(ClapArgs)]
pub struct Args {
    /// Count only cards legal in this format: `Standard` (the sim's Western), or a format name
    /// the set's rules have.
    #[arg(long)]
    format: Option<String>,
    /// The folder of decks whose cards come first.
    #[arg(long, value_name = "DIR")]
    mine: Option<PathBuf>,
    /// Print only this many pieces.
    #[arg(long)]
    top: Option<usize>,
    /// Rank bundles of pieces instead: the ones that together let the most cards be shown working,
    /// with a Leader that lets their effects act. `--top` is then the most pieces in all.
    #[arg(long)]
    bundles: bool,
    /// Leave out the cards that lack this piece, such as `legacy.cardActions`. With `--bundles`.
    #[arg(long, value_name = "PIECE", requires = "bundles")]
    skip: Vec<String>,
}

/// The sim's name for the format a deck builder calls Standard.
fn format_named<'a>(db: &'a CardDb, name: &str) -> Result<&'a Format, String> {
    let wanted = if name.eq_ignore_ascii_case("standard") { "Western" } else { name };
    db.rules().formats.iter().find(|f| f.name.eq_ignore_ascii_case(wanted)).ok_or_else(|| {
        let known: Vec<&str> = db.rules().formats.iter().map(|f| f.name.as_str()).collect();
        if known.is_empty() {
            format!("the set {} has no deck rules, so it has no format {name:?}", db.set_name())
        } else {
            format!("there is no format {name:?}: the set has {}, and Standard is Western", known.join(", "))
        }
    })
}

/// Not banned in the format by block, set or card. A card's set is the part of its id before the
/// dash, and its block is its own override or its set's.
pub(crate) fn legal_in(db: &CardDb, def: &CardDef, format: &Format) -> bool {
    let set = def.id.split('-').next().unwrap_or("");
    let block = if def.block_override != 0 { def.block_override } else { db.rules().blocks.get(set).copied().unwrap_or(0) };
    !format.banned_blocks.contains(&block)
        && !format.banned_sets.iter().any(|s| s == set)
        && !format.banned_cards.contains(&def.id)
}

struct Piece<'a> {
    name: &'a str,
    /// Cards whose only missing piece this is.
    frees: usize,
    lacked_by: usize,
    in_mine: usize,
}

pub fn run(root: &Path, set: Option<&str>, args: Args) -> Result<ExitCode, String> {
    let db = crate::load_db(root, set)?;
    let format = args.format.as_deref().map(|name| format_named(&db, name)).transpose()?;
    let mine = crate::sets::mine(&args.mine.unwrap_or_else(|| root.join("decks/mine")));

    if args.bundles {
        let wanted = |d: &CardDef| {
            format.is_none_or(|f| legal_in(&db, d, f)) && !args.skip.iter().any(|p| d.unsupported.contains(p))
        };
        let of = args.format.as_deref().map_or(String::new(), |f| format!(", cards legal in {f}"));
        println!("Set {}{of}, in bundles.", db.set_name());
        for line in crate::bundles::describe(&db, wanted, &mine, args.top.unwrap_or(usize::MAX))? {
            println!("{line}");
        }
        return Ok(ExitCode::SUCCESS);
    }

    let blocked: Vec<&CardDef> = (0..db.len())
        .map(|i| db.def(CardIdx(i as u16)))
        .filter(|d| !d.id.is_empty() && !d.unsupported.is_empty())
        .filter(|d| format.is_none_or(|f| legal_in(&db, d, f)))
        .collect();
    let mut table: BTreeMap<&str, Piece> = BTreeMap::new();
    for def in &blocked {
        for piece in &def.unsupported {
            let entry = table.entry(piece).or_insert(Piece { name: piece, frees: 0, lacked_by: 0, in_mine: 0 });
            entry.lacked_by += 1;
            entry.frees += usize::from(def.unsupported.len() == 1);
            entry.in_mine += usize::from(mine.contains(&def.id));
        }
    }
    let mut ranked: Vec<&Piece> = table.values().collect();
    ranked.sort_by_key(|p| (std::cmp::Reverse(p.in_mine), std::cmp::Reverse(p.frees), std::cmp::Reverse(p.lacked_by), p.name));

    let place: BTreeMap<&str, usize> = ranked.iter().enumerate().map(|(i, p)| (p.name, i)).collect();
    let mut done_at = vec![0usize; ranked.len()];
    for def in &blocked {
        if let Some(last) = def.unsupported.iter().filter_map(|p| place.get(p.as_str())).max() {
            done_at[*last] += 1;
        }
    }

    let of = args.format.as_deref().map_or(String::new(), |f| format!(" legal in {f}"));
    println!("Set {}: {} blocked cards{of}, {} pieces missing.", db.set_name(), blocked.len(), ranked.len());
    println!("Pieces of cards in your decks come first, then the pieces that free the most cards on their own.");
    let mut working = 0;
    for (n, piece) in ranked.iter().enumerate() {
        working += done_at[n];
        if args.top.is_some_and(|top| n >= top) {
            continue;
        }
        let yours = if piece.in_mine > 0 { format!(", {} in your decks", piece.in_mine) } else { String::new() };
        println!(
            "{:>3}. {}: frees {} cards on its own, lacked by {} cards{yours}; with this and the ones above, {working} cards work",
            n + 1,
            piece.name,
            piece.frees,
            piece.lacked_by
        );
    }
    Ok(ExitCode::SUCCESS)
}
