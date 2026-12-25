//! Card sets: one card list per sim version, each in its own folder under `data/` that is never
//! rewritten. The old pair of files in `data/` is the set `1.44a`. A saved game finds its set by
//! the card-list hash it carries.

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use serde::Deserialize;

use crate::def::{CardDb, LoadError, Tested};
use crate::rules::Rules;

/// Makes the temporary folder of each add its own, within one process.
static PART_COUNTER: AtomicU64 = AtomicU64::new(0);

/// The name of the card list in `data/cards_dump.jsonl` and `data/card_text.jsonl`.
pub const OLD_SET: &str = "1.44a";

/// `data/<name>/{cards.jsonl, rules.json, source.json}`. `1.44a` is the old pair of files in `data/`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardSet {
    pub name: String,
    pub dir: PathBuf,
}

impl CardSet {
    /// The file with the set's card lines.
    pub fn cards_path(&self) -> PathBuf {
        if self.is_old() { self.dir.join("cards_dump.jsonl") } else { self.dir.join("cards.jsonl") }
    }

    fn is_old(&self) -> bool {
        self.name == OLD_SET && self.dir.join("cards_dump.jsonl").is_file()
    }
}

/// What `CardSets::add` did.
#[derive(Debug, PartialEq, Eq)]
pub enum Added {
    /// Filed as the set `name`, with `carried` tested cards taken over from an earlier set of the
    /// same sim version.
    New { name: String, carried: usize },
    /// The set `name` already holds these bytes.
    Same { name: String },
    /// The set `name` already held these bytes but had no tested list, and now has one with
    /// `carried` cards.
    Listed { name: String, carried: usize },
}

/// What `source.json` says: the sim version and the hash of `cards.jsonl`, so finding a set
/// doesn't load it.
#[derive(Deserialize)]
struct Source {
    sim_version: Option<String>,
    cards_version: Option<String>,
}

struct Entry {
    set: CardSet,
    sim_version: String,
    /// The set's `CardDb::version()`, read from `source.json` or else worked out from the file.
    hash: OnceLock<String>,
    db: Mutex<Option<Arc<CardDb>>>,
}

pub struct CardSets {
    /// Newest first.
    entries: Vec<Entry>,
    tested_dir: PathBuf,
}

/// A set's place among the others: `1.46a` is `(1, 46, "a", 1)` and `1.46a.2` is `(1, 46, "a", 2)`.
fn order_key(name: &str) -> Option<(u32, u32, String, u32)> {
    let mut parts = name.split('.');
    let (major, rest) = (parts.next()?, parts.next()?);
    let revision = match parts.next() {
        None => 1,
        Some(n) => n.parse::<u32>().ok().filter(|&n| n >= 2)?,
    };
    if parts.next().is_some() {
        return None;
    }
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let (minor, letters) = rest.split_at(digits);
    if minor.is_empty() || !letters.bytes().all(|b| b.is_ascii_lowercase()) {
        return None;
    }
    Some((major.parse().ok()?, minor.parse().ok()?, letters.to_owned(), revision))
}

/// `1.46a` for `1.46a` and for `1.46a.2`.
fn sim_version_of(name: &str) -> String {
    order_key(name).map_or_else(|| name.to_owned(), |(major, minor, letters, _)| format!("{major}.{minor}{letters}"))
}

/// Whether `version` is a sim version such as `1.46a`, with no revision.
fn is_sim_version(version: &str) -> bool {
    order_key(version).is_some_and(|(_, _, _, revision)| revision == 1) && sim_version_of(version) == version
}

fn read_source(dir: &Path) -> Option<Source> {
    serde_json::from_slice(&fs::read(dir.join("source.json")).ok()?).ok()
}

impl CardSets {
    /// The sets under `root` (the folder that holds `data/`, `decks/` and `engine/`), newest first.
    /// Nothing is loaded.
    pub fn find(root: &Path) -> CardSets {
        let data = root.join("data");
        let mut found: Vec<((u32, u32, String, u32), Entry)> = Vec::new();
        let old = CardSet { name: OLD_SET.to_owned(), dir: data.clone() };
        if old.is_old() && data.join("card_text.jsonl").is_file() {
            let key = order_key(OLD_SET).expect("the old set's name is a version");
            found.push((key, Entry::new(old, OLD_SET.to_owned(), None)));
        }
        for dir in fs::read_dir(&data).into_iter().flatten().flatten() {
            let path = dir.path();
            let name = dir.file_name().to_string_lossy().into_owned();
            let Some(key) = order_key(&name) else { continue };
            if (name == OLD_SET && !found.is_empty()) || !path.join("cards.jsonl").is_file() {
                continue;
            }
            let source = read_source(&path);
            let sim_version = source.as_ref().and_then(|s| s.sim_version.clone()).unwrap_or_else(|| sim_version_of(&name));
            let hash = source.and_then(|s| s.cards_version);
            found.push((key, Entry::new(CardSet { name, dir: path }, sim_version, hash)));
        }
        found.sort_by(|a, b| b.0.cmp(&a.0));
        CardSets { entries: found.into_iter().map(|(_, e)| e).collect(), tested_dir: root.join("engine/cards") }
    }

    pub fn names(&self) -> Vec<&str> {
        self.entries.iter().map(|e| e.set.name.as_str()).collect()
    }

    pub fn set(&self, name: &str) -> Option<&CardSet> {
        self.entry(name).map(|e| &e.set)
    }

    /// The sim version a set came from: `1.46a` for the set `1.46a.2`.
    pub fn sim_version(&self, name: &str) -> Option<String> {
        self.entry(name).map(|e| e.sim_version.clone())
    }

    /// The set's `CardDb::version()`, without loading it.
    pub fn cards_version(&self, name: &str) -> Option<String> {
        self.entry(name).map(Entry::hash)
    }

    /// Where the set's tested list is, whether or not there is one.
    pub fn tested_list(&self, name: &str) -> PathBuf {
        self.tested_dir.join(format!("tested-{name}.txt"))
    }

    /// The name of the newest set that has a tested list.
    pub fn current_name(&self) -> Option<&str> {
        self.names().into_iter().find(|name| self.tested_list(name).is_file())
    }

    /// The newest set that has a tested list.
    pub fn current(&self) -> Result<Arc<CardDb>, LoadError> {
        let name = self.current_name().ok_or(LoadError::NoCurrentSet)?;
        self.named(name)
    }

    /// The set called `name`. Each set loads once, on first use, and later calls get the same cards.
    pub fn named(&self, name: &str) -> Result<Arc<CardDb>, LoadError> {
        let entry = self.entry(name).ok_or_else(|| LoadError::NoSuchSet(name.to_owned()))?;
        let mut loaded = entry.db.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(db) = &*loaded {
            return Ok(Arc::clone(db));
        }
        let tested = fs::read_to_string(self.tested_list(name)).ok();
        let (dump, text) = (entry.set.dir.join("cards_dump.jsonl"), entry.set.dir.join("card_text.jsonl"));
        let db = Arc::new(match (entry.set.is_old(), tested) {
            (true, Some(list)) => CardDb::load_old(&dump, &text, &list)?,
            (true, None) => CardDb::load(&dump, &text)?,
            (false, list) => CardDb::load_set(
                name,
                &entry.set.dir.join("cards.jsonl"),
                &entry.set.dir.join("rules.json"),
                list.as_deref().unwrap_or(""),
            )?,
        });
        *loaded = Some(Arc::clone(&db));
        Ok(db)
    }

    /// The name of the set a saved game was played with: the set whose card-list hash it carries,
    /// else `1.44a`, so a file no set knows opens as it always has.
    pub fn name_for_saved(&self, cards_version: &str) -> Option<&str> {
        self.entries
            .iter()
            .filter(|e| !e.set.is_old())
            .find(|e| e.hash() == cards_version)
            .or_else(|| self.entries.iter().find(|e| e.set.is_old()))
            .map(|e| e.set.name.as_str())
    }

    pub fn for_saved(&self, cards_version: &str) -> Result<Arc<CardDb>, LoadError> {
        self.named(self.name_for_saved(cards_version).unwrap_or(OLD_SET))
    }

    /// Loads these sets at once, each on its own thread. A set that fails to load fails again, with
    /// its error, when it is asked for.
    pub fn load_together(&self, names: &[&str]) {
        std::thread::scope(|scope| {
            for &name in names {
                scope.spawn(move || {
                    let _ = self.named(name);
                });
            }
        });
    }

    fn entry(&self, name: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.set.name == name)
    }

    /// Files the dump in `from` (`cards.jsonl` and `rules.json`, as the bridge writes them) as a
    /// set of sim version `version`. The set is built in a folder of its own and renamed into place
    /// whole, so it is there complete or not at all, and two adds at once can't mix. A version
    /// already filed with other bytes becomes `<version>.2`, then `.3`, and the first stays as it
    /// was. The same bytes add nothing, except a tested list the set lacks and can carry.
    ///
    /// Tested cards carry over from the newest set of the same sim version that has a tested list,
    /// and only those whose card line is the same. The list is written before the set can be seen.
    pub fn add(root: &Path, version: &str, from: &Path) -> Result<Added, LoadError> {
        if !is_sim_version(version) {
            return Err(LoadError::BadSetName(version.to_owned()));
        }
        let io = |path: &Path| {
            let shown = path.display().to_string();
            move |source| LoadError::Io { path: shown, source }
        };
        let (cards_path, rules_path) = (from.join("cards.jsonl"), from.join("rules.json"));
        let cards = fs::read(&cards_path).map_err(io(&cards_path))?;
        let rules = fs::read(&rules_path).map_err(io(&rules_path))?;
        let parse_error = |path: &Path, message: String| LoadError::Parse { source: path.display().to_string(), line: 0, message };
        let cards_text = std::str::from_utf8(&cards).map_err(|e| parse_error(&cards_path, e.to_string()))?;
        CardDb::from_sources(&cards_path.display().to_string(), cards_text, "<no text>", "", Tested::List(""))?;
        let rules_text = std::str::from_utf8(&rules).map_err(|e| parse_error(&rules_path, e.to_string()))?;
        Rules::parse(rules_text).map_err(|message| parse_error(&rules_path, message))?;

        let hash = CardDb::version_of(&cards, b"");
        let data = root.join("data");
        let unique = format!("{}-{}", std::process::id(), PART_COUNTER.fetch_add(1, Ordering::Relaxed));
        let building = data.join(format!("{version}.part-{unique}"));
        let _ = fs::remove_dir_all(&building);
        let build = || -> Result<(), LoadError> {
            let write = |path: PathBuf, bytes: &[u8]| fs::write(&path, bytes).map_err(|source| LoadError::Write { path: path.display().to_string(), source });
            fs::create_dir_all(&building).map_err(|source| LoadError::Write { path: building.display().to_string(), source })?;
            write(building.join("cards.jsonl"), &cards)?;
            write(building.join("rules.json"), &rules)?;
            write(building.join("source.json"), format!("{{\"sim_version\":\"{version}\",\"cards_version\":\"{hash}\"}}\n").as_bytes())
        };
        if let Err(e) = build() {
            let _ = fs::remove_dir_all(&building);
            return Err(e);
        }

        let list_dir = root.join("engine/cards");
        let result = loop {
            let sets = CardSets::find(root);
            let same = sets.entries.iter().filter(|e| e.sim_version == version && !e.set.is_old()).find(|e| {
                e.hash() == hash
                    && fs::read(e.set.cards_path()).is_ok_and(|bytes| bytes == cards)
                    && fs::read(e.set.dir.join("rules.json")).is_ok_and(|bytes| bytes == rules)
            });
            if let Some(entry) = same {
                let name = entry.set.name.clone();
                if sets.tested_list(&name).is_file() {
                    break Ok(Added::Same { name });
                }
                break match sets.carried_list(version, cards_text) {
                    Ok(Some((text, carried))) => {
                        let target = sets.tested_list(&name);
                        write_list(&list_dir, &target, &text, &unique).map(|()| Added::Listed { name, carried })
                    }
                    Ok(None) => Ok(Added::Same { name }),
                    Err(e) => Err(e),
                };
            }
            let name = std::iter::once(version.to_owned())
                .chain((2..).map(|n| format!("{version}.{n}")))
                .find(|name| sets.entry(name).is_none() && !data.join(name).exists())
                .expect("a free name");
            let carried = match sets.carried_list(version, cards_text) {
                Ok(c) => c,
                Err(e) => break Err(e),
            };
            let target = sets.tested_list(&name);
            let staged = match &carried {
                Some((text, _)) => match stage_list(&list_dir, &target, text, &unique) {
                    Ok(path) => Some(path),
                    Err(e) => break Err(e),
                },
                None => None,
            };
            match fs::rename(&building, data.join(&name)) {
                Ok(()) => {
                    if let Some(path) = staged
                        && let Err(source) = fs::rename(&path, &target)
                    {
                        let _ = fs::remove_file(&path);
                        break Err(LoadError::Write { path: target.display().to_string(), source });
                    }
                    break Ok(Added::New { name, carried: carried.map_or(0, |(_, n)| n) });
                }
                Err(_) if data.join(&name).exists() => {
                    // Another add took the name while this one was built: look again.
                    if let Some(path) = staged {
                        let _ = fs::remove_file(path);
                    }
                }
                Err(source) => {
                    if let Some(path) = staged {
                        let _ = fs::remove_file(path);
                    }
                    break Err(LoadError::Write { path: data.join(&name).display().to_string(), source });
                }
            }
        };
        let _ = fs::remove_dir_all(&building);
        result
    }

    /// The text of the tested list a new set of `version` would start with: the cards of the
    /// newest tested set of this sim version whose line in `new_cards` is the same, and how many.
    /// `None` when there is nothing to carry.
    fn carried_list(&self, version: &str, new_cards: &str) -> Result<Option<(String, usize)>, LoadError> {
        let Some(base) = self.entries.iter().find(|e| e.sim_version == version && self.tested_list(&e.set.name).is_file())
        else {
            return Ok(None);
        };
        let list_path = self.tested_list(&base.set.name);
        let list = fs::read_to_string(&list_path)
            .map_err(|source| LoadError::Io { path: list_path.display().to_string(), source })?;
        let base_path = base.set.cards_path();
        let base_cards = fs::read_to_string(&base_path)
            .map_err(|source| LoadError::Io { path: base_path.display().to_string(), source })?;
        let lines = |text: &str| -> HashMap<String, String> {
            text.lines().filter_map(|l| l.split_once('\t').map(|(id, _)| (id.to_owned(), l.to_owned()))).collect()
        };
        let (before, after) = (lines(&base_cards), lines(new_cards));
        let same: Vec<&str> = tested_ids(&list)
            .into_iter()
            .filter(|id| before.get(*id).is_some_and(|line| after.get(*id) == Some(line)))
            .collect();
        if same.is_empty() {
            return Ok(None);
        }
        let mut out = format!("# Carried over from {} by `optcg sets add`: the cards whose card line is the same.\n", base.set.name);
        for id in &same {
            out.push_str(id);
            out.push('\n');
        }
        Ok(Some((out, same.len())))
    }
}

/// Writes `text` next to `target` under a name no list has, ready to be renamed into place.
fn stage_list(dir: &Path, target: &Path, text: &str, unique: &str) -> Result<PathBuf, LoadError> {
    let staged = dir.join(format!(".{}.part-{unique}", target.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned())));
    let fail = |path: &Path| {
        let shown = path.display().to_string();
        move |source| LoadError::Write { path: shown, source }
    };
    fs::create_dir_all(dir).map_err(fail(dir))?;
    fs::write(&staged, text).map_err(|source| {
        let _ = fs::remove_file(&staged);
        LoadError::Write { path: staged.display().to_string(), source }
    })?;
    Ok(staged)
}

fn write_list(dir: &Path, target: &Path, text: &str, unique: &str) -> Result<(), LoadError> {
    let staged = stage_list(dir, target, text, unique)?;
    fs::rename(&staged, target).map_err(|source| {
        let _ = fs::remove_file(&staged);
        LoadError::Write { path: target.display().to_string(), source }
    })
}

impl Entry {
    fn new(set: CardSet, sim_version: String, hash: Option<String>) -> Entry {
        let cell = OnceLock::new();
        if let Some(hash) = hash {
            let _ = cell.set(hash);
        }
        Entry { set, sim_version, hash: cell, db: Mutex::new(None) }
    }

    fn hash(&self) -> String {
        self.hash
            .get_or_init(|| {
                let text = if self.set.is_old() { fs::read(self.set.dir.join("card_text.jsonl")).unwrap_or_default() } else { Vec::new() };
                fs::read(self.set.cards_path()).map(|cards| CardDb::version_of(&cards, &text)).unwrap_or_default()
            })
            .clone()
    }
}

/// The newest of some sim versions or set names, such as `1.46a` among `1.45b` and `1.46a`.
/// Names that are no version are left out.
pub fn newest_version<'a>(names: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    names.into_iter().filter_map(|n| Some((order_key(n)?, n))).max_by(|a, b| a.0.cmp(&b.0)).map(|(_, n)| n)
}

/// The card ids of a tested list: one per line, with blank lines and `#` comments left out.
pub fn tested_ids(list: &str) -> Vec<&str> {
    let mut seen = BTreeSet::new();
    list.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#') && seen.insert(*l)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_sort_by_number_then_letter_then_revision() {
        let mut names = vec!["1.9a", "1.46a.2", "1.46a", "1.46b", "2.0a", "1.45b", "1.44a"];
        names.sort_by_key(|n| std::cmp::Reverse(order_key(n)));
        assert_eq!(names, ["2.0a", "1.46b", "1.46a.2", "1.46a", "1.45b", "1.44a", "1.9a"]);
    }

    #[test]
    fn only_set_names_have_a_place() {
        for no in ["expert", "rules", "1.46a.1", "1.46a.2.3", "1.46a.x", "1.a", "1", ".1", "1.46A", "1.46a.part", "1.46a.0"] {
            assert!(order_key(no).is_none(), "{no}");
        }
        assert_eq!(sim_version_of("1.46a.3"), "1.46a");
        assert!(is_sim_version("1.46a") && is_sim_version("2.0"));
        assert!(!is_sim_version("1.46a.2") && !is_sim_version("../1.46a") && !is_sim_version(""));
    }

    #[test]
    fn the_newest_version_is_found() {
        assert_eq!(newest_version(["1.45b", "1.9a", "1.46a", "notes"]), Some("1.46a"));
        assert_eq!(newest_version(["notes"]), None);
    }

    #[test]
    fn a_tested_list_skips_comments_and_repeats() {
        assert_eq!(tested_ids("# a\n\nT-001\n  T-002  \nT-001\n"), ["T-001", "T-002"]);
    }
}
