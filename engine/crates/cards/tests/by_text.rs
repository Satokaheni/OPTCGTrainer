//! Cards that follow their printed text: the file, the loader and the hash that guards it.

use std::collections::BTreeSet;

use optcg_cards::by_text::{self, Lines, definition_hash};
use optcg_cards::testing::{real_db, set_db, test_db};
use optcg_cards::{CardDb, convert, repo_path};
use serde_json::{Value, json};

const CARDS: [&str; 10] = [
    "OP07-062", "OP14-048", "ST34-005", "ST07-009", "EB05-006", "OP08-032", "EB03-029", "OP12-058", "EB03-037", "P-060",
];

fn dump_of(set: &str) -> String {
    let path = if set == "1.44a" { "data/cards_dump.jsonl".to_owned() } else { format!("data/{set}/cards.jsonl") };
    std::fs::read_to_string(repo_path(&path)).unwrap()
}

/// The actions without the names they ask for, which the engine reads by their printed spelling
/// (`names.rs`), where a line of `by-text.jsonl` is about something else.
fn without_names(mut actions: Vec<optcg_cards::v3::Action>) -> Vec<optcg_cards::v3::Action> {
    for a in &mut actions {
        a.proc.leader_name_required.clear();
        a.proc.name_in_your_deploy.clear();
        for s in &mut a.steps {
            s.details.leader_name_required.clear();
            s.details.ally_name_not_in_play.clear();
            for t in &mut s.targets {
                t.only_names.clear();
                t.not_names.clear();
                t.name_overrides.clear();
            }
        }
    }
    actions
}

fn definition(set: &str, id: &str) -> Value {
    let dump = dump_of(set);
    let line = dump.lines().find(|l| l.starts_with(&format!("{id}\t"))).expect("the card");
    let entry: Value = serde_json::from_str(line.split_once('\t').unwrap().1).unwrap();
    entry["cardDefinition"].clone()
}

fn db_line(id: &str, def: &Value) -> String {
    format!("{id}\t{}\n", json!({"cardDefinition": def}))
}

fn first_target(def: &mut Value) -> &mut Value {
    &mut def["actionV3s"][0]["steps"][0]["target"][0]
}

#[test]
fn a_card_whose_data_changed_is_refused_and_its_line_is_not_applied() {
    let mut def = definition("1.46b", "OP07-062");
    first_target(&mut def)["CostOrLess"] = json!(5);
    let db = test_db(&db_line("OP07-062", &def));
    let card = db.def(db.idx("OP07-062").unwrap());
    assert!(card.unsupported.contains("byText.dataChanged"), "{:?}", card.unsupported);
    assert_eq!(card.actions[0].steps[0].targets[0].cost_or_less, 5, "the sim's data, not the line's cost of 1");
    assert_eq!(card.actions[0].steps[0].targets[0].cost_or_more, 0);
    assert!(card.sim_actions.is_none());
}

#[test]
fn a_setting_a_later_sim_writes_with_its_default_changes_nothing() {
    let mut def = definition("1.46b", "OP07-062");
    first_target(&mut def)["BrandNewSetting"] = json!(false);
    let db = test_db(&db_line("OP07-062", &def));
    let card = db.def(db.idx("OP07-062").unwrap());
    assert!(card.unsupported.is_empty(), "{:?}", card.unsupported);
    assert_eq!(card.actions[0].steps[0].targets[0].cost_or_less, 1);
    assert_eq!(card.actions[0].steps[0].targets[0].cost_or_more, 1);
}

#[test]
fn a_path_that_is_not_there_and_a_value_that_changes_nothing_are_refused_by_name() {
    let def = definition("1.46b", "OP07-062");
    let hash = definition_hash(&def);
    let refused = |at: &str, to: Value| {
        let line = json!({"id": "OP07-062", "data": hash, "set": [{"at": at, "to": to, "words": "x"}], "source": "t"});
        Lines::parse(&line.to_string()).unwrap().apply("OP07-062", &def).refused
    };
    let bad = BTreeSet::from(["byText.badPath".to_owned()]);
    assert_eq!(refused("0.steps.0.target.3.CostOrLess", json!(1)), bad, "no such target");
    assert_eq!(refused("0.steps.4.target.0.CostOrLess", json!(1)), bad, "no such step");
    assert_eq!(refused("2.steps.0.target.0.CostOrLess", json!(1)), bad, "no such ability");
    assert_eq!(refused("0.steps.0.target.0.CostOrLess", json!(0)), bad, "already 0");
    assert_eq!(refused("0.steps.0.target.0.TargetCount", json!(1)), bad, "already 1");
    assert_eq!(refused("0.steps.0.target.0.CostOrLess", json!(1)), BTreeSet::new());
    // An unknown setting is written, and `convert` then refuses the card for it.
    let line = json!({"id": "OP07-062", "data": hash, "set": [{"at": "0.steps.0.target.0.NoSuchSetting", "to": true, "words": "x"}], "source": "t"});
    let applied = Lines::parse(&line.to_string()).unwrap().apply("OP07-062", &def);
    assert!(applied.refused.is_empty());
    let (_, missing) = convert(&applied.actions[0]);
    assert!(missing.contains("target.NoSuchSetting"), "{missing:?}");
}

#[test]
fn a_line_with_no_change_says_the_data_is_right_and_two_lines_may_cover_two_versions() {
    let def = definition("1.46b", "OP07-062");
    let hash = definition_hash(&def);
    let lines = format!(
        "{}\n{}\n",
        json!({"id": "OP07-062", "data": hash, "set": [], "source": "t"}),
        json!({"id": "OP07-062", "data": "0000000000000000", "set": [{"at": "0.steps.0.target.0.CostOrLess", "to": 1, "words": "x"}], "source": "t"}),
    );
    let applied = Lines::parse(&lines).unwrap().apply("OP07-062", &def);
    assert!(applied.refused.is_empty() && applied.sim.is_none());
    assert_eq!(applied.actions, def["actionV3s"].as_array().unwrap().clone());
    let twice = format!("{}\n{}\n", lines.lines().next().unwrap(), lines.lines().next().unwrap());
    assert!(Lines::parse(&twice).is_err(), "one version, two lines");
}

#[test]
fn every_line_fits_the_current_set_and_the_older_ones() {
    let ids: BTreeSet<&str> = by_text::lines().ids().collect();
    let sets: [(&str, std::sync::Arc<CardDb>); 3] =
        [("1.46b", set_db("1.46b")), ("1.45b", set_db("1.45b")), ("1.44a", real_db())];
    for (name, db) in &sets {
        for id in CARDS {
            assert!(ids.contains(id), "{id} has a line");
            let card = db.def(db.idx(id).unwrap());
            let sim = card.sim_actions.as_ref().unwrap_or_else(|| panic!("{name} {id}: no sim_actions"));
            let raw = definition(name, id);
            let converted: Vec<_> = raw["actionV3s"].as_array().unwrap().iter().map(|a| convert(a).0).collect();
            assert_eq!(without_names(sim.clone()), without_names(converted.clone()), "{name} {id}: the sim's actions are the raw data");
            assert_ne!(card.actions, converted, "{name} {id}: the line changed something");
        }
        for &id in &ids {
            let Some(idx) = db.idx(id) else { continue };
            let card = db.def(idx);
            assert!(!card.unsupported.iter().any(|u| u.starts_with("byText.")), "{name} {id}: {:?}", card.unsupported);
            assert!(card.sim_actions.is_some() || card.sim_card.is_some(), "{name} {id}: its line changed nothing");
            if let Some(sim) = &card.sim_actions {
                let raw = definition(name, id);
                let converted: Vec<_> = raw["actionV3s"].as_array().unwrap().iter().map(|a| convert(a).0).collect();
                assert_eq!(without_names(sim.clone()), without_names(converted), "{name} {id}: the sim's actions are the raw data");
            }
        }
        for i in 0..db.len() {
            let card = db.def(optcg_cards::CardIdx(i as u16));
            assert!(ids.contains(card.id.as_str()) || (card.sim_actions.is_none() && card.sim_card.is_none()), "{name} {}", card.id);
        }
    }
}

#[test]
fn a_card_as_the_sim_has_it_plays_the_sims_actions_and_nothing_else_changes() {
    let db = set_db("1.46b");
    let sim = db.as_the_sim();
    assert_eq!(sim.len(), db.len());
    for id in CARDS {
        let (ours, theirs) = (db.def(db.idx(id).unwrap()), sim.def(sim.idx(id).unwrap()));
        assert_eq!(db.idx(id), sim.idx(id), "{id}: the same number in both");
        assert_eq!(Some(&theirs.actions), ours.sim_actions.as_ref(), "{id}");
        assert_ne!(ours.actions, theirs.actions, "{id}");
    }
    let (a, b) = (db.def(db.idx("OP01-001").unwrap()), sim.def(sim.idx("OP01-001").unwrap()));
    assert_eq!(a.actions, b.actions);
    assert_eq!(db.version(), sim.version());
}

/// What the words of a line stand for must be in the card's text, in the official list first.
#[test]
fn every_words_stands_in_the_cards_text() {
    let read = |file: &str| -> std::collections::HashMap<String, String> {
        std::fs::read_to_string(repo_path(file))
            .unwrap()
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| {
                let v: Value = serde_json::from_str(l).unwrap();
                (v["id"].as_str().unwrap().to_owned(), format!("{} {}", v["effect"].as_str().unwrap_or(""), v["trigger"].as_str().unwrap_or("")))
            })
            .collect()
    };
    let checks = read("data/card_text_checks.jsonl");
    let text = read("data/card_text_1.46b.jsonl");
    for line in by_text::lines().all() {
        let words = checks.get(&line.id).or_else(|| text.get(&line.id)).expect("the card has a text");
        // The types and attributes the print gives (`card.<Field>`) are not words of the effect.
        for change in line.set.iter().filter(|c| !c.at.starts_with("card.")) {
            assert!(words.contains(&change.words), "{}: {:?} is not in {words:?}", line.id, change.words);
        }
    }
}

/// A line changes one setting: its path ends in the setting's own name, never in a step, a target, a
/// list of choices or an index, so no line can add or replace a whole piece of the data.
#[test]
fn every_path_ends_in_a_setting() {
    for line in by_text::lines().all() {
        for change in &line.set {
            let last = change.at.rsplit('.').next().unwrap();
            assert!(
                !last.is_empty() && last.parse::<usize>().is_err() && !["steps", "target", "targets", "Choices", "effect", "details", "proc", "actions", "card"].contains(&last),
                "{}: {} ends in {last}",
                line.id,
                change.at
            );
        }
    }
}

#[test]
fn the_hashes_in_the_file_are_the_hashes_of_the_data_in_every_set() {
    let sets = ["1.46b", "1.45b", "1.44a"];
    let hashes_of = |id: &str| -> Vec<String> {
        sets.iter()
            .filter_map(|set| {
                let dump = dump_of(set);
                let line = dump.lines().find(|l| l.starts_with(&format!("{id}\t")))?;
                let entry: Value = serde_json::from_str(line.split_once('\t')?.1).ok()?;
                Some(definition_hash(&entry["cardDefinition"]))
            })
            .collect()
    };
    let lines: Vec<_> = by_text::lines().all().collect();
    for line in &lines {
        assert!(hashes_of(&line.id).contains(&line.data), "{}: its hash is no set's", line.id);
    }
    for id in by_text::lines().ids() {
        for hash in hashes_of(id) {
            assert!(lines.iter().any(|l| l.id == id && l.data == hash), "{id}: a set's data has no line ({hash})");
        }
    }
}

#[test]
fn no_card_in_the_file_is_held_back_and_no_set_has_a_setting_of_ours() {
    let held = std::fs::read_to_string(repo_path("engine/cards/held-back.txt")).unwrap();
    let held: std::collections::BTreeMap<&str, &str> = held
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once(' '))
        .collect();
    // OP10-058: the line settles what the Q&A says, and the card stays held back for its reveal, which no setting
    // can say. A card held back for hidden information (OP17-047, whose line is its attribute) stays held back.
    for id in by_text::lines().ids().filter(|id| *id != "OP10-058") {
        assert!(!held.get(id).is_some_and(|why| !why.contains("Hidden information")), "{id} is in held-back.txt and in by-text.jsonl");
    }
    for set in ["1.46b", "1.45b", "1.44a"] {
        assert!(!dump_of(set).contains("ByText"), "{set} has a setting named like ours");
    }
}
