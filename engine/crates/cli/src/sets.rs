use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args as ClapArgs, Subcommand};
use optcg_cards::{Added, CardSets, tested_ids};
use serde_json::Value;

#[derive(ClapArgs)]
pub struct Args {
    #[command(subcommand)]
    action: Option<Action>,
}

#[derive(Subcommand)]
enum Action {
    /// File a dump from the sim (a folder with `cards.jsonl` and `rules.json`) as a new card set.
    /// The same bytes add nothing, and other bytes of a version already filed make `<version>.2`.
    Add {
        /// The sim version the dump came from, such as 1.46a.
        #[arg(long)]
        version: String,
        /// The folder with `cards.jsonl` and `rules.json`.
        #[arg(long, value_name = "DIR")]
        from: PathBuf,
    },
    /// Print the new cards of set B, the cards whose data changed from set A, and the effect
    /// pieces the engine lacks for them. Cards in `decks/mine/` come first. With no names it
    /// compares the newest set with the one before it.
    Compare {
        a: Option<String>,
        b: Option<String>,
        /// The folder of decks whose cards come first.
        #[arg(long, value_name = "DIR")]
        mine: Option<PathBuf>,
    },
}

pub fn run(root: &Path, args: Args) -> Result<ExitCode, String> {
    match args.action {
        None => list(root),
        Some(Action::Add { version, from }) => add(root, &version, &from),
        Some(Action::Compare { a, b, mine }) => {
            let mine = mine.unwrap_or_else(|| root.join("decks/mine"));
            compare(root, a.as_deref(), b.as_deref(), &mine)
        }
    }
}

fn list(root: &Path) -> Result<ExitCode, String> {
    let sets = CardSets::find(root);
    let current = sets.current_name();
    if sets.names().is_empty() {
        println!("no card sets under {}", root.join("data").display());
        return Ok(ExitCode::SUCCESS);
    }
    for name in sets.names() {
        let tested = match fs::read_to_string(sets.tested_list(name)) {
            Ok(list) => format!("{} tested cards", tested_ids(&list).len()),
            Err(_) => "no tested list".to_owned(),
        };
        println!(
            "{name:<10} sim {:<7} cards {}  {tested}{}",
            sets.sim_version(name).unwrap_or_default(),
            sets.cards_version(name).unwrap_or_default(),
            if current == Some(name) { "  (current)" } else { "" }
        );
    }
    Ok(ExitCode::SUCCESS)
}

fn add(root: &Path, version: &str, from: &Path) -> Result<ExitCode, String> {
    match CardSets::add(root, version, from).map_err(|e| e.to_string())? {
        Added::New { name, carried } => {
            println!("added the set {name} as data/{name}");
            println!("{carried} tested cards carried over from an earlier set of sim {version}");
        }
        Added::Same { name } => println!("nothing added: the set {name} holds these bytes already"),
        Added::Listed { name, carried } => {
            println!("nothing added: the set {name} holds these bytes already");
            println!("it had no tested list: {carried} tested cards carried over from an earlier set of sim {version}");
        }
    }
    let sets = CardSets::find(root);
    println!("the current set is {}", sets.current_name().unwrap_or("none (no set has a tested list)"));
    Ok(ExitCode::SUCCESS)
}

/// A card's data with every value that is the type's default taken out, so a field the sim added
/// at its default value is no change. Array items keep their places.
fn without_defaults(value: &Value) -> Option<Value> {
    match value {
        Value::Null | Value::Bool(false) => None,
        Value::Number(n) if n.as_f64() == Some(0.0) => None,
        Value::String(s) if s.is_empty() => None,
        Value::Array(items) => {
            (!items.is_empty()).then(|| Value::Array(items.iter().map(|v| without_defaults(v).unwrap_or(Value::Null)).collect()))
        }
        Value::Object(fields) => {
            let kept: serde_json::Map<String, Value> =
                fields.iter().filter_map(|(k, v)| without_defaults(v).map(|v| (k.clone(), v))).collect();
            (!kept.is_empty()).then_some(Value::Object(kept))
        }
        other => Some(other.clone()),
    }
}

/// Each card's id and its data without defaults, as one line of JSON. The blank card the sim also
/// holds is left out.
fn card_data(path: &Path) -> Result<HashMap<String, String>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let workers = std::thread::available_parallelism().map_or(1, usize::from);
    let chunk = lines.len().div_ceil(workers).max(1);
    let parts: Vec<Result<Vec<(String, String)>, String>> = std::thread::scope(|scope| {
        let handles: Vec<_> = lines
            .chunks(chunk)
            .map(|part| {
                scope.spawn(move || {
                    part.iter()
                        .filter_map(|line| {
                            let (id, json) = line.split_once('\t')?;
                            (!id.is_empty()).then_some((id, json))
                        })
                        .map(|(id, json)| {
                            let entry: Value =
                                serde_json::from_str(json).map_err(|e| format!("{}: card {id}: {e}", path.display()))?;
                            let data = entry.get("cardDefinition").unwrap_or(&entry);
                            let pruned = without_defaults(data).unwrap_or(Value::Null);
                            Ok((id.to_owned(), pruned.to_string()))
                        })
                        .collect()
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().expect("card reader panicked")).collect()
    });
    let mut out = HashMap::new();
    for part in parts {
        out.extend(part?);
    }
    Ok(out)
}

/// The card ids of the decks in `dir`, which may not exist.
pub fn mine(dir: &Path) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.extension().is_none_or(|e| e != "txt") {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else { continue };
        for line in text.lines().map(str::trim).filter(|l| !l.starts_with('#')) {
            if let Some((count, id)) = line.split_once('x')
                && count.trim().chars().all(|c| c.is_ascii_digit())
                && !id.trim().is_empty()
            {
                ids.insert(id.trim().to_owned());
            }
        }
    }
    ids
}

fn compare(root: &Path, a: Option<&str>, b: Option<&str>, mine_dir: &Path) -> Result<ExitCode, String> {
    let sets = CardSets::find(root);
    let (a, b) = match (a, b) {
        (Some(a), Some(b)) => (a.to_owned(), b.to_owned()),
        (None, None) => match sets.names().as_slice() {
            [newest, before, ..] => ((*before).to_owned(), (*newest).to_owned()),
            _ => return Err("there are fewer than two card sets to compare".to_owned()),
        },
        _ => return Err("give two set names, or none".to_owned()),
    };
    let path = |name: &str| sets.set(name).map(optcg_cards::CardSet::cards_path).ok_or_else(|| format!("there is no card set {name:?}"));
    let (path_a, path_b) = (path(&a)?, path(&b)?);
    let (before, after) = std::thread::scope(|scope| {
        let first = scope.spawn(|| card_data(&path_a));
        let after = card_data(&path_b);
        (first.join().expect("card reader panicked"), after)
    });
    let (before, after) = (before?, after?);
    let db = sets.named(&b).map_err(|e| e.to_string())?;
    let mine = mine(mine_dir);

    let mut new: Vec<&str> = after.keys().filter(|id| !before.contains_key(*id)).map(String::as_str).collect();
    let mut changed: Vec<&str> =
        after.iter().filter(|(id, data)| before.get(*id).is_some_and(|old| old != *data)).map(|(id, _)| id.as_str()).collect();
    new.sort_by_key(|id| (!mine.contains(*id), *id));
    changed.sort_by_key(|id| (!mine.contains(*id), *id));
    let removed = before.keys().filter(|id| !after.contains_key(*id)).count();

    println!("Comparing {a} with {b}.");
    println!("{} cards in {a}, {} in {b}. Cards in {}/ come first, marked [mine].", before.len(), after.len(), mine_dir.display());
    let mut lacking: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (title, ids) in [("New cards", &new), ("Cards whose data changed", &changed)] {
        println!();
        println!("{title}: {}", ids.len());
        for &id in ids {
            let def = db.def(db.idx(id).ok_or_else(|| format!("{id} is in the dump but not in the loaded set"))?);
            let mark = if mine.contains(id) { " [mine]" } else { "" };
            if def.unsupported.is_empty() {
                println!("  {id} {}{mark}: no missing piece", def.name);
            } else {
                let pieces: Vec<&str> = def.unsupported.iter().map(String::as_str).collect();
                println!("  {id} {}{mark}: lacks {}", def.name, pieces.join(", "));
                for piece in pieces {
                    lacking.entry(piece).or_default().push(id);
                }
            }
        }
    }
    if removed > 0 {
        println!();
        println!("{removed} cards of {a} are not in {b}.");
    }
    println!();
    println!("Pieces the engine lacks, for the new and changed cards, most cards first:");
    let mut ranked: Vec<(&&str, &Vec<&str>)> = lacking.iter().collect();
    ranked.sort_by_key(|(piece, cards)| (std::cmp::Reverse(cards.len()), **piece));
    if ranked.is_empty() {
        println!("  none");
    }
    for (piece, cards) in ranked {
        let yours = cards.iter().filter(|id| mine.contains(**id)).count();
        let note = if yours > 0 { format!(", {yours} in your decks") } else { String::new() };
        println!("  {piece}: {} cards{note}", cards.len());
    }
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_field_at_its_default_is_no_change() {
        let old = json!({"cardCost": 2, "actionV3s": [{"proc": {"OnPlay": true}}]});
        let new = json!({"cardCost": 2, "newFlag": false, "newCount": 0, "newText": "", "newList": [],
                         "actionV3s": [{"proc": {"OnPlay": true, "OncePerTurn": false}, "temp": false}]});
        assert_eq!(without_defaults(&old), without_defaults(&new));
    }

    #[test]
    fn a_real_change_shows() {
        let old = json!({"cardCost": 2, "actionV3s": [{"proc": {"OnPlay": true}}]});
        for new in [
            json!({"cardCost": 3, "actionV3s": [{"proc": {"OnPlay": true}}]}),
            json!({"cardCost": 2, "actionV3s": [{"proc": {"OnPlay": true}}, {"proc": {}}]}),
            json!({"cardCost": 2, "actionV3s": [{"proc": {"OnKO": true}}]}),
            json!({"cardCost": 2, "actionV3s": [{"proc": {"OnPlay": true}}], "newFlag": true}),
        ] {
            assert_ne!(without_defaults(&old), without_defaults(&new), "{new}");
        }
    }
}
