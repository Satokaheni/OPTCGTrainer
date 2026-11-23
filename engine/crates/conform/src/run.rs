//! The command: expand the globs, replay every game, write the report, say whether it all passed.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use optcg_cards::CardDb;
use optcg_cards::repo_path;

use crate::differences::Differences;
use crate::load::load_games;
use crate::replay::{GameReport, Mismatch, MismatchKind, ReplayOptions, replay_all};
use crate::report::Report;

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
    pub data_dir: PathBuf,
    pub decks_dir: PathBuf,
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
            data_dir: repo_path("data"),
            decks_dir: repo_path("decks"),
        }
    }
}

/// Runs the replay test. `Ok(1)` means a game has an unexplained failure, `Ok(0)` that none has.
pub fn run(config: &Config) -> Result<i32, String> {
    let files = expand_globs(&config.games)?;
    if files.is_empty() {
        return Err(format!("no game files match {:?}", config.games));
    }
    let loaded = load_games(&files);
    let db = CardDb::load(&config.data_dir.join("cards_dump.jsonl"), &config.data_dir.join("card_text.jsonl"))
        .map_err(|e| format!("can't load the card data: {e}"))?;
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
    let mut reports = replay_all(Arc::new(db), &loaded.games, &diffs, &opts, threads);
    for (path, why) in &loaded.unreadable {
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
    let report = Report::new(&stamp, reports, diffs.entries().to_vec());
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
    Ok(i32::from(report.has_failures()))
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
