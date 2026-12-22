//! The command: expand the globs, replay every game, write the report, say whether it all passed.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use optcg_cards::repo_path;
use optcg_cards::{CardDb, CardSets, LoadError, tested_ids};
use serde::Deserialize;

use crate::differences::Differences;
use crate::load::{Stamp, load_games, stamp_games};
use crate::replay::{GameReport, Mismatch, MismatchKind, ReplayOptions, replay_all};
use crate::report::Report;
use crate::tested::{earned, grow_list, held_by_name, listed_in_failures, short_of, tally, used_in_failures};

#[derive(Clone, Debug)]
pub struct Config {
    /// Files or globs (`*` and `?` in any part of the path).
    pub games: Vec<String>,
    pub diffs: PathBuf,
    /// The report goes to `<out>.md` and `<out>.json`.
    pub out: String,
    pub allow_unsupported: bool,
    /// 0 means as many as the machine has.
    pub threads: usize,
    pub search_depth: usize,
    pub search_nodes: usize,
    /// The folder that holds `data/`, `decks/` and `engine/`.
    pub root: PathBuf,
    /// The card set to replay on, such as `1.45b`. `None` is the current set.
    pub set: Option<String>,
    /// A folder with the old pair of files `cards_dump.jsonl` and `card_text.jsonl`, read instead
    /// of a set.
    pub data_dir: Option<PathBuf>,
    pub decks_dir: PathBuf,
    /// Add the cards that earned a place to this tested list, keeping every line it has.
    pub tested_out: Option<PathBuf>,
    /// The recordings the sim's own changes made unreplayable, with the reason for each.
    pub retired: PathBuf,
    /// How many recordings are read and replayed together. A run holds that many parsed games at a time, not
    /// all of them; the report is the same for any size.
    pub part: usize,
}

impl Config {
    /// The same run with another root: its `decks/` and its retired recordings move with it.
    pub fn with_root(self, root: PathBuf) -> Config {
        Config {
            decks_dir: root.join("decks"),
            retired: root.join("engine/docs/retired_recordings.json"),
            root,
            ..self
        }
    }
}

impl Default for Config {
    fn default() -> Config {
        Config {
            games: Vec::new(),
            diffs: PathBuf::from("docs/known_differences.json"),
            out: String::new(),
            allow_unsupported: false,
            threads: 0,
            search_depth: 6,
            search_nodes: 20_000,
            root: repo_path(""),
            set: None,
            data_dir: None,
            decks_dir: repo_path("decks"),
            tested_out: None,
            retired: repo_path("engine/docs/retired_recordings.json"),
            part: 60,
        }
    }
}

/// A recording the sim's own changes made unreplayable, as `retired_recordings.json` lists it.
#[derive(Clone, Debug, Deserialize)]
struct Retired {
    /// The end of the file's path, from a folder name on: `recordings/17.json.gz`.
    file: String,
    reason: String,
}

fn read_retired(path: &Path) -> Result<Vec<Retired>, String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("can't read the retired recordings {}: {e}", path.display())),
    };
    serde_json::from_str(&text).map_err(|e| format!("the retired recordings {} aren't a list of file and reason: {e}", path.display()))
}

/// The cards games are replayed on: the folder, a set named for the run, a set a game names, or
/// else the current set.
struct Cards {
    folder: Option<Arc<CardDb>>,
    sets: CardSets,
    set: Option<String>,
}

impl Cards {
    /// The name that groups a game with the others replayed on the same cards: the set the run
    /// names, else the set the game names, else the current set. `None` is for a run with no game.
    fn key_of(&self, game_set: Option<&str>) -> Result<String, String> {
        if self.folder.is_some() {
            return Ok(String::new());
        }
        match self.set.as_deref().or(game_set) {
            Some(name) => Ok(name.to_owned()),
            None => self
                .sets
                .current_name()
                .map(str::to_owned)
                .ok_or_else(|| format!("can't load the card data: {}", LoadError::NoCurrentSet)),
        }
    }

    fn load(&self, key: &str, first: Option<&Stamp>) -> Result<Arc<CardDb>, String> {
        if let Some(db) = &self.folder {
            return Ok(db.clone());
        }
        self.sets.named(key).map_err(|e| match first {
            Some(g) if self.set.is_none() && g.set.is_some() => {
                format!("can't load the card data: game {} ({}) names the set {key}: {e}", g.game, g.source)
            }
            _ => format!("can't load the card data: {e}"),
        })
    }
}

/// Runs the replay test. `Ok(1)` means a game has an unexplained failure, `Ok(0)` that none has.
pub fn run(config: &Config) -> Result<i32, String> {
    let files = expand_globs(&config.games)?;
    if files.is_empty() {
        return Err(format!("no game files match {:?}", config.games));
    }
    let retired = read_retired(&config.retired)?;
    let (files, skipped): (Vec<PathBuf>, Vec<PathBuf>) =
        files.into_iter().partition(|f| !retired.iter().any(|r| f.ends_with(&r.file)));
    if files.is_empty() {
        return Err(format!("every game file named is a retired recording ({}), so nothing was replayed", skipped.len()));
    }
    let retired: Vec<(String, String)> = skipped
        .iter()
        .filter_map(|f| retired.iter().find(|r| f.ends_with(&r.file)).map(|r| (f.display().to_string(), r.reason.clone())))
        .collect();
    let folder = match (&config.data_dir, &config.set) {
        (Some(dir), None) => Some(
            CardDb::load(&dir.join("cards_dump.jsonl"), &dir.join("card_text.jsonl"))
                .map(Arc::new)
                .map_err(|e| format!("can't load the card data: {e}"))?,
        ),
        (Some(_), Some(_)) => return Err("--data-dir and --set both say where the cards are".to_owned()),
        (None, _) => None,
    };
    let cards = Cards { folder, sets: CardSets::find(&config.root), set: config.set.clone() };
    let diffs = Differences::load(&config.diffs).map_err(|e| e.to_string())?;
    let opts = ReplayOptions {
        allow_unsupported: config.allow_unsupported,
        search_depth: config.search_depth,
        search_nodes: config.search_nodes,
        decks_dir: config.decks_dir.clone(),
        ..ReplayOptions::default()
    };
    let threads = if config.threads == 0 {
        std::thread::available_parallelism().map_or(1, usize::from)
    } else {
        config.threads
    };
    // Each file is looked at once for its game and its card set, and let go. The card sets and the
    // `--tested-out` name are settled with that, before the first game is replayed.
    let (stamps, mut unreadable) = stamp_games(&files);
    let mut firsts: BTreeMap<String, Option<&Stamp>> = BTreeMap::new();
    for stamp in &stamps {
        let key = cards.key_of(stamp.set.as_deref())?;
        firsts.entry(key).or_insert(Some(stamp));
    }
    if firsts.is_empty() {
        firsts.insert(cards.key_of(None)?, None);
    }
    let mut dbs: BTreeMap<String, Arc<CardDb>> = BTreeMap::new();
    for (key, first) in &firsts {
        dbs.insert(key.clone(), cards.load(key, *first)?);
    }
    if let Some(list) = &config.tested_out {
        if dbs.len() > 1 {
            return Err(format!("--tested-out needs the games of one card set, and these name {} sets", dbs.len()));
        }
        let set = dbs.keys().next().map_or("", String::as_str);
        if set.is_empty() {
            return Err("--tested-out needs a card set: --data-dir reads the old pair of files, which no list is named for".to_owned());
        }
        let wanted = format!("tested-{set}.txt");
        if list.file_name().is_none_or(|name| name.to_string_lossy() != wanted) {
            return Err(format!(
                "the games are replayed on the set {set}, so --tested-out must be a file named {wanted}, not {}",
                list.display()
            ));
        }
    }
    // The recordings are then read and replayed a part at a time, and each part is let go once its reports
    // are made: a parsed recording is some 14 MB, and all 3,600 of them held together are tens of GB.
    let mut reports: Vec<GameReport> = Vec::new();
    let mut unreadable_later = 0;
    for part in stamps.chunks(config.part.max(1)) {
        let paths: Vec<PathBuf> = part.iter().map(|s| s.path.clone()).collect();
        let loaded = load_games(&paths);
        unreadable_later += loaded.unreadable.len();
        unreadable.extend(loaded.unreadable);
        let games = loaded.games;
        let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (i, game) in games.iter().enumerate() {
            groups.entry(cards.key_of(game.set.as_deref())?).or_default().push(i);
        }
        for (key, at) in &groups {
            let these = dbs[key].clone();
            let replayed = if at.len() == games.len() {
                replay_all(these, &games, &diffs, &opts, threads)
            } else {
                let some = at.iter().map(|&i| games[i].clone()).collect::<Vec<_>>();
                replay_all(these, &some, &diffs, &opts, threads)
            };
            reports.extend(replayed);
        }
    }
    check_counts(stamps.len(), reports.len(), unreadable_later)?;
    let (db, set_name) = dbs.iter().next_back().map(|(k, d)| (Some(d.clone()), k.clone())).unwrap_or((None, String::new()));
    reports.sort_by(|a, b| (a.game, &a.source).cmp(&(b.game, &b.source)));
    for (path, why) in &unreadable {
        let mut r = GameReport::new(&path.display().to_string(), 0, 0);
        r.failure = Some(Mismatch {
            decision: 0,
            step: 0,
            what: MismatchKind::Load,
            cause: "load: the file can't be read".to_owned(),
            detail: why.clone(),
            expected: serde_json::Value::Null,
            got: serde_json::Value::Null,
        });
        reports.push(r);
    }
    let stamp = Path::new(&config.out)
        .file_name()
        .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
    let mut report = Report::new(&stamp, reports, diffs.entries().to_vec());
    report.retired = retired;
    if let Some(dir) = Path::new(&config.out).parent().filter(|d| !d.as_os_str().is_empty()) {
        fs::create_dir_all(dir).map_err(|e| format!("can't create {}: {e}", dir.display()))?;
    }
    let write = |ext: &str, text: String| {
        let path = format!("{}.{ext}", config.out);
        fs::write(&path, text).map_err(|e| format!("can't write {path}: {e}"))
    };
    write("md", report.to_markdown())?;
    write("json", report.to_json())?;
    let failed = report.games.iter().filter(|g| g.failure.is_some()).count();
    println!(
        "{} games replayed, {failed} with an unexplained failure. Report: {}.md",
        report.games.len(),
        config.out
    );
    if !report.retired.is_empty() {
        println!("{} retired recordings skipped (engine/docs/retired_recordings.json)", report.retired.len());
    }
    if let (Some(list), Some(db)) = (&config.tested_out, db) {
        let summary = grow_tested_list(&db, list, &set_name, &report.games)?;
        println!("{}", summary.headline);
        for line in &summary.failures {
            println!("{line}");
        }
        write("tested.md", summary.markdown)?;
    }
    Ok(i32::from(report.has_failures()))
}

/// The first look counted `first_look` games. The replay must have replayed that many, or found the
/// file unreadable the second time (it says so in the report): a recording that changed in between, or
/// became the same as another one of its part, would otherwise drop out without a word.
fn check_counts(first_look: usize, replayed: usize, unreadable_later: usize) -> Result<(), String> {
    if first_look == replayed + unreadable_later {
        return Ok(());
    }
    Err(format!(
        "the first look at the recordings counted {first_look} games, and the replay got {replayed} (and {unreadable_later} that couldn't be read the second time): a recording changed while the run went on, so no report is written"
    ))
}

struct TestedSummary {
    headline: String,
    failures: Vec<String>,
    markdown: String,
}

/// Adds the cards that earned a place to the list at `list`, and says who is still short.
fn grow_tested_list(db: &CardDb, list: &Path, set: &str, games: &[GameReport]) -> Result<TestedSummary, String> {
    let counted = tally(games, set);
    let earned_all = earned(db, &counted);
    let blamed = used_in_failures(games);
    let (held_back, earned): (Vec<String>, Vec<String>) = earned_all.into_iter().partition(|id| blamed.contains_key(id));
    let added = grow_list(list, &earned)?;
    let other_sim: Vec<&GameReport> =
        games.iter().filter(|g| g.failure.is_none() && !g.recorded.counts_for(set)).collect();
    let on_list: BTreeSet<String> = fs::read_to_string(list)
        .map(|text| tested_ids(&text).into_iter().map(str::to_owned).collect())
        .unwrap_or_default();
    let failures = listed_in_failures(db, &on_list, games);

    let mut md = String::from("# The tested list\n\n");
    md.push_str(&format!(
        "{} cards used in clean games have earned a place: {} are new on `{}`.\n\n",
        earned.len() + held_back.len(),
        added.len(),
        list.display()
    ));
    md.push_str("## Added\n\n");
    for id in &added {
        md.push_str(&format!("- {id} {}\n", name_of(db, id)));
    }
    md.push_str("\n## Held back: used in a game that failed in this run\n\n");
    for id in &held_back {
        md.push_str(&format!("- {id} {}: used in {}\n", name_of(db, id), blamed[id]));
    }
    md.push_str("\n## Held back by name: engine/cards/held-back.txt\n\n");
    let by_name = held_by_name();
    for id in &earned {
        if let Some(why) = by_name.get(id.as_str()) {
            md.push_str(&format!("- {id} {}: {why}\n", name_of(db, id)));
        }
    }
    md.push_str(&format!("\n## Games that count for no card of {set}\n\n"));
    let clashing = other_sim.iter().filter(|g| g.recorded.disagrees()).count();
    md.push_str(&format!(
        "{} clean games were recorded on another sim or card set, or say which they were recorded on nowhere, so they count for no card. {clashing} of them name a set and a sim label that disagree, which counts for nothing either.\n",
        other_sim.len()
    ));
    for game in other_sim.iter().take(10) {
        md.push_str(&format!("- game {} ({}): {}\n", game.game, game.source, game.recorded.describe()));
    }
    md.push_str("\n## Listed cards in games that failed\n\n");
    for line in &failures {
        md.push_str(&format!("- {line}\n"));
    }
    md.push_str("\n## Used, and still short\n\n");
    let mut short = 0;
    for (id, uses) in &counted {
        let Some(idx) = db.idx(id) else { continue };
        if on_list.contains(id) {
            continue;
        }
        if let Some(why) = short_of(db.def(idx), uses) {
            short += 1;
            md.push_str(&format!("- {id} {}: {why}\n", name_of(db, id)));
        }
    }
    let headline = format!(
        "tested list: {} cards earned a place, {} added to {}, {} held back by failing games, {short} used and still short, {} games recorded on another sim or with a set and label that disagree not counted",
        earned.len() + held_back.len(),
        added.len(),
        list.display(),
        held_back.len(),
        other_sim.len(),
    );
    Ok(TestedSummary { headline, failures, markdown: md })
}

fn name_of(db: &CardDb, id: &str) -> String {
    db.idx(id).map(|i| db.def(i).name.clone()).unwrap_or_default()
}

/// Matches one path component against a pattern with `*` (any run) and `?` (one character).
fn wildcard(pattern: &[char], text: &[char]) -> bool {
    match pattern.split_first() {
        None => text.is_empty(),
        Some(('*', rest)) => (0..=text.len()).any(|k| wildcard(rest, &text[k..])),
        Some(('?', rest)) => !text.is_empty() && wildcard(rest, &text[1..]),
        Some((c, rest)) => text.first() == Some(c) && wildcard(rest, &text[1..]),
    }
}

/// Every file the patterns name, sorted, once each. A pattern with no wildcard names a file, or a
/// folder whose `.json` and `.json.gz` files it means. A pattern matching nothing adds nothing.
pub fn expand_globs(patterns: &[String]) -> Result<Vec<PathBuf>, String> {
    let mut out: Vec<PathBuf> = Vec::new();
    for pattern in patterns {
        let wild = pattern.contains(['*', '?']);
        let mut found: Vec<PathBuf> = if wild {
            let mut level = vec![if pattern.starts_with('/') { PathBuf::from("/") } else { PathBuf::new() }];
            for part in pattern.split('/').filter(|p| !p.is_empty()) {
                let mut next = Vec::new();
                for base in &level {
                    if part.contains(['*', '?']) {
                        let dir = if base.as_os_str().is_empty() { Path::new(".") } else { base.as_path() };
                        let Ok(entries) = fs::read_dir(dir) else { continue };
                        let pat: Vec<char> = part.chars().collect();
                        for e in entries.flatten() {
                            let name: Vec<char> = e.file_name().to_string_lossy().chars().collect();
                            if wildcard(&pat, &name) {
                                next.push(base.join(e.file_name()));
                            }
                        }
                    } else {
                        let p = base.join(part);
                        if p.exists() {
                            next.push(p);
                        }
                    }
                }
                level = next;
            }
            level.into_iter().filter(|p| p.is_file()).collect()
        } else {
            let p = PathBuf::from(pattern);
            if p.is_dir() {
                fs::read_dir(&p)
                    .map_err(|e| format!("can't read {pattern}: {e}"))?
                    .flatten()
                    .map(|e| e.path())
                    .filter(|f| {
                        let n = f.to_string_lossy();
                        n.ends_with(".json") || n.ends_with(".json.gz")
                    })
                    .collect()
            } else if p.is_file() {
                vec![p]
            } else {
                return Err(format!("{pattern} is not a file, a folder or a pattern"));
            }
        };
        found.sort();
        out.extend(found);
    }
    out.sort();
    out.dedup();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::check_counts;

    #[test]
    fn a_game_the_second_reading_lost_is_said_and_fails_the_run() {
        assert!(check_counts(14, 14, 0).is_ok());
        assert!(check_counts(14, 13, 1).is_ok(), "an unreadable one is in the report, as a failure");
        let lost = check_counts(14, 13, 0).expect_err("one game fewer than the first look counted");
        assert!(lost.contains("counted 14 games") && lost.contains("got 13"), "{lost}");
        assert!(check_counts(14, 15, 0).is_err(), "and one more");
    }
}

