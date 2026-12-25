//! Names by the printed card: one printed name is one name, whatever the sim's data spells.

use std::collections::BTreeSet;

use optcg_cards::names::{Names, printed_names};
use optcg_cards::testing::{real_db, set_db};
use optcg_cards::{CardDb, repo_path};

const SETS: [&str; 3] = ["1.44a", "1.45b", "1.46b"];

fn dump_of(set: &str) -> String {
    let path = if set == "1.44a" { "data/cards_dump.jsonl".to_owned() } else { format!("data/{set}/cards.jsonl") };
    std::fs::read_to_string(repo_path(&path)).unwrap()
}

/// `(id, the sim's name)` of every card of a set, read from the dump.
fn data_names(set: &str) -> Vec<(String, String)> {
    dump_of(set)
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .filter_map(|(id, json)| {
            let v: serde_json::Value = serde_json::from_str(json).ok()?;
            Some((id.to_owned(), v["cardDefinition"]["characterName"].as_str()?.to_owned()))
        })
        .collect()
}

fn name(db: &CardDb, id: &str) -> String {
    db.def(db.idx(id).unwrap_or_else(|| panic!("{id}"))).name.clone()
}

/// The sim's data spells "Mr.2.Bon.Kurei(Bentham)" two ways, "Ms. All Sunday" as "Miss All Sunday" on some
/// printings, and "Eustass "Captain" Kid" with two kinds of quotes: in print each is one name.
#[test]
fn two_spellings_of_one_printed_name_are_one_name() {
    let db = set_db("1.46b");
    for group in [
        ["OP14-091", "OP18-049", "EB01-061"].as_slice(),
        &["ST38-003", "OP12-075", "OP04-064", "OP18-041"],
        &["P-067", "OP05-074", "OP01-051", "ST10-003"],
        &["OP17-071", "OP08-091", "OP04-051"],
        &["OP16-083", "OP01-031"],
    ] {
        let names: BTreeSet<String> = group.iter().map(|id| name(&db, id)).collect();
        assert_eq!(names.len(), 1, "{group:?}: {names:?}");
    }
    assert_eq!(name(&db, "OP14-091"), "Mr.2.Bon.Kurei(Bentham)");
    assert_ne!(name(&db, "ST38-008"), name(&db, "OP01-079"), "Mr.0(Crocodile) is not Crocodile");
}

/// "other than [Mr.2.Bon.Kurei(Bentham)]" names the printed name, which the card's own printings share.
#[test]
fn a_name_a_card_asks_for_is_the_printed_one() {
    let db = set_db("1.46b");
    let ko = &db.def(db.idx("OP14-091").unwrap()).actions;
    let asked: Vec<&String> = ko.iter().flat_map(|a| &a.steps).flat_map(|s| &s.targets).flat_map(|t| &t.not_names).collect();
    assert!(!asked.is_empty() && asked.iter().all(|n| **n == name(&db, "OP18-049")), "{asked:?}");
}

/// Every card that has a printed name in the file has it in the engine, and the others keep the sim's.
#[test]
fn every_card_carries_its_printed_name() {
    let printed = printed_names();
    for set in SETS {
        let db = if set == "1.44a" { real_db() } else { set_db(set) };
        let data = data_names(set);
        let names = Names::new(data.iter().map(|(i, n)| (i.as_str(), n.as_str())));
        for (id, spelling) in &data {
            let Some(idx) = db.idx(id) else { continue };
            // A card with no printed name takes the printed name its spelling stands for, where it has one.
            let want = printed.get(id.as_str()).map_or_else(|| names.of(spelling), |p| (*p).to_owned());
            assert_eq!(db.def(idx).name, want, "{set} {id}");
        }
    }
}

/// A new set that brings a printed name the sim spells two ways is for a person to look at: the list of
/// every such name, in `cards/split-names.txt`, has to stay as it is (D073).
#[test]
fn no_set_brings_a_split_name_nobody_has_looked_at() {
    let mut split: std::collections::BTreeMap<String, BTreeSet<String>> = Default::default();
    for set in SETS {
        for (name, spellings) in Names::split(data_names(set)) {
            split.entry(name).or_default().extend(spellings);
        }
    }
    // A name split across sets only (spelled one way in each) shows in no set alone.
    let all: Vec<(String, String)> = SETS.iter().flat_map(|s| data_names(s)).collect();
    for (name, spellings) in Names::split(all) {
        split.entry(name).or_default().extend(spellings);
    }
    let found: BTreeSet<String> = split
        .into_iter()
        .map(|(name, spellings)| format!("{name}\t{}", spellings.into_iter().collect::<Vec<_>>().join("\t")))
        .collect();
    let file = std::fs::read_to_string(repo_path("engine/cards/split-names.txt")).unwrap();
    let listed: BTreeSet<String> = file.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).map(str::to_owned).collect();
    assert_eq!(found, listed, "a printed name the sim spells two ways: put it in cards/split-names.txt after reading what asks for it");
}

/// A spelling that stands for several printed names (the sim's "Stussy" is two cards') is read as itself
/// when it is one of them, so a card that asks for [Stussy] gets the card of that name and no other.
#[test]
fn a_spelling_of_several_printed_names_is_itself() {
    for set in SETS {
        let data = data_names(set);
        let names = Names::new(data.iter().map(|(i, n)| (i.as_str(), n.as_str())));
        let printed = printed_names();
        let mut of: std::collections::BTreeMap<&str, BTreeSet<&str>> = Default::default();
        for (id, spelling) in &data {
            if let Some(&p) = printed.get(id.as_str()) {
                of.entry(spelling.as_str()).or_default().insert(p);
            }
        }
        for (spelling, stands_for) in of.into_iter().filter(|(_, s)| s.len() > 1) {
            assert!(stands_for.contains(spelling), "{set}: {spelling} stands for {stands_for:?}, none of them itself");
            assert_eq!(names.of(spelling), spelling);
        }
    }
}

/// Two printed names that differ only by spaces, dots, punctuation or case are one name in the data of the card
/// texts ("Mr. 9" and "Mr.9" of the same card in two printings): the file spells each once. The names below are
/// really different cards, which the review of round 2 read one by one.
#[test]
fn no_two_printed_names_differ_only_by_spaces_dots_or_punctuation() {
    const DIFFERENT: [&[&str]; 2] = [
        &["Charlotte Pudding", "Charlotte Pudding!!"],
        &["The Weak Do Not Have the Right to Choose How They Die", "The Weak Do Not Have the Right to Choose How They Die!!!"],
    ];
    let mut by_shape: std::collections::BTreeMap<String, BTreeSet<&str>> = Default::default();
    for &name in printed_names().values() {
        let shape: String = name.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect();
        by_shape.entry(shape).or_default().insert(name);
    }
    let found: BTreeSet<Vec<&str>> = by_shape.into_values().filter(|s| s.len() > 1).map(|s| s.into_iter().collect()).collect();
    let allowed: BTreeSet<Vec<&str>> = DIFFERENT.iter().map(|g| g.to_vec()).collect();
    assert_eq!(found, allowed, "one spelling for each of these (tools/printed_names.py ONE_SPELLING), or an allow-list entry for a real pair");
}
