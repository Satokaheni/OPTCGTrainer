use std::collections::BTreeSet;
use std::fs;

use optcg_cards::repo_path;

use optcg_cards::testing::{real_db, test_db};
use optcg_cards::{CardDb, CardIdx, CardKind, CardSets, Deck, NOT_TESTED, check_deck, check_pieces, load_deck, settings_of};
use serde_json::{Value, json};

const ROCKS: &str = "decks/rocks.txt";
const BUGGY: &str = "decks/buggy_user.txt";

#[test]
fn loads_whole_dump() {
    assert_eq!(real_db().len(), 2940);
}

#[test]
fn alvida_stats() {
    let db = real_db();
    let alvida = db.def(db.idx("EB05-021").unwrap());
    assert_eq!(alvida.kind, CardKind::Character);
    assert_eq!(alvida.cost, 9);
    assert_eq!(alvida.power, 7000);
    assert_eq!(alvida.counter, 1000);
}

#[test]
fn text_joined() {
    let db = real_db();
    let alvida = db.def(db.idx("EB05-021").unwrap());
    let text = alvida.text.as_ref().expect("EB05-021 has card text");
    assert!(text.effect.starts_with("[On Play] Draw 2 cards"));
}

/// The `actionV3s` of one card, straight from the dump.
fn raw_actions(id: &str) -> Vec<Value> {
    let dump = fs::read_to_string(repo_path("data/cards_dump.jsonl")).unwrap();
    let prefix = format!("{id}\t");
    let line = dump.lines().find_map(|l| l.strip_prefix(&prefix)).unwrap_or_else(|| panic!("{id} is not in the dump"));
    let entry: Value = serde_json::from_str(line).unwrap();
    entry["cardDefinition"]["actionV3s"].as_array().cloned().unwrap_or_default()
}

fn raw_settings(id: &str) -> BTreeSet<String> {
    raw_actions(id).iter().flat_map(settings_of).collect()
}

#[test]
fn settings_of_alvida() {
    let settings = raw_settings("EB05-021");
    assert!(settings.contains("proc.OnPlay"));
    assert!(settings.contains("effect.DrawCards"));
    assert!(!settings.contains("proc.Description"));
}

fn rocks_buggy_settings() -> BTreeSet<String> {
    let db = real_db();
    let mut all = BTreeSet::new();
    for deck in [ROCKS, BUGGY] {
        let deck = load_deck(&repo_path(deck), &db).unwrap();
        for idx in std::iter::once(deck.leader).chain(deck.cards.iter().copied()) {
            all.extend(raw_settings(&db.def(idx).id));
        }
    }
    all
}

#[test]
fn rocks_buggy_settings_total() {
    let total = rocks_buggy_settings().len();
    assert_eq!(total, 104, "settings in Rocks+Buggy (sanity range 95..=110)");
}

#[test]
fn temp_is_a_setting() {
    assert!(raw_settings("OP09-048").contains("action.temp"));
}

#[test]
fn minus_one_is_a_setting() {
    assert!(raw_settings("EB01-046").contains("effect.ChangeCost"));
}

#[test]
fn deck_loads() {
    let db = real_db();
    let deck = load_deck(&repo_path(ROCKS), &db).unwrap();
    assert_eq!(deck.leader, db.idx("OP17-039").unwrap());
    assert_eq!(deck.cards.len(), 50);
    assert_eq!(deck.cards[0], db.idx("OP08-051").unwrap());
}

#[test]
fn rocks_passive_and_replacement_cards_are_typed() {
    let db = real_db();
    let deck = load_deck(&repo_path(ROCKS), &db).unwrap();
    if let Err(refusal) = check_deck(&deck, &db) {
        panic!("{refusal}");
    }
}

#[test]
fn zero_and_text_are_not_settings() {
    let raw = json!({
        "InternalDesc": "x",
        "StatusText": "shown on the card",
        "temp": false,
        "proc": {"Description": "d", "OnPlay": true, "OncePerTurn": false, "XMyDonIsReturned": 0, "OnlyOppActions": false},
        "steps": [{
            "InternalDescription": "y",
            "details": {"Required": true, "HandXOrLess": 0, "ConfirmAction": false},
            "target": [{"TargetCount": 2, "OnlyNames": [], "OnlyTypes": ["Cross Guild"]}],
            "targetOverrides": [],
            "effect": {
                "DrawCards": 2,
                "GrantEffect": {"rid": -2},
                "Choices": [{"ButtonText": "ok", "JumpToStep": 4}]
            }
        }]
    });
    let got: Vec<String> = settings_of(&raw).into_iter().collect();
    assert_eq!(
        got,
        [
            "details.Required",
            "effect.Choices",
            "effect.Choices.JumpToStep",
            "effect.DrawCards",
            "proc.OnPlay",
            "target.OnlyTypes",
            "target.TargetCount",
        ]
    );
}

#[test]
fn minus_one_counts_wherever_it_appears() {
    let raw = json!({"proc": {}, "steps": [{"details": {"HandXOrLess": -1}, "target": [], "effect": {}}]});
    assert_eq!(settings_of(&raw).into_iter().collect::<Vec<_>>(), ["details.HandXOrLess"]);
}

#[test]
fn unknown_action_and_step_keys_are_reported() {
    let raw = json!({
        "InternalDesc": "x",
        "temp": true,
        "newFlag": 3,
        "newSection": {"Inner": 1, "Quiet": 0},
        "proc": {},
        "steps": [{
            "InternalDescription": "y",
            "stepFlag": true,
            "stepList": [{"Field": 2}, {"Field": 0}],
            "details": {}, "target": [], "targetOverrides": [], "effect": {}
        }]
    });
    let got: Vec<String> = settings_of(&raw).into_iter().collect();
    assert_eq!(got, ["action.newFlag", "action.temp", "newSection.Inner", "step.stepFlag", "stepList.Field"]);
}

#[test]
fn text_keys_only_count_as_text_in_their_own_section() {
    let raw = json!({
        "proc": {"Description": "d"},
        "steps": [{"details": {"Description": "not text here"}, "target": [], "effect": {"Choices": [{"ButtonText": "ok"}]}}]
    });
    let got: Vec<String> = settings_of(&raw).into_iter().collect();
    assert_eq!(got, ["details.Description", "effect.Choices"]);
}

#[test]
fn grant_effect_counts_once_it_has_a_real_id() {
    let raw = json!({"proc": {}, "steps": [{"details": {}, "target": [], "effect": {"GrantEffect": {"rid": 7}}}]});
    assert!(settings_of(&raw).contains("effect.GrantEffect"));
}

#[test]
fn legacy_card_actions_refuse_the_card() {
    let db = test_db(
        "T-001\t{\"cardDefinition\":{\"cardType\":1,\"cardCost\":1,\"cardActions\":[{\"x\":1}]}}\n\
         T-002\t{\"cardDefinition\":{\"cardType\":1,\"cardCost\":1}}\n",
    );
    let legacy = db.def(db.idx("T-001").unwrap());
    assert!(legacy.legacy_only);
    assert!(legacy.unsupported.contains("legacy.cardActions"));
    let vanilla = db.def(db.idx("T-002").unwrap());
    assert!(vanilla.unsupported.is_empty());
}

#[test]
fn unknown_deck_card_is_an_error() {
    let db = test_db("T-001\t{\"cardDefinition\":{\"cardType\":0}}\n");
    let path = std::env::temp_dir().join(format!("optcg_cards_unknown_deck_{}.txt", std::process::id()));
    fs::write(&path, "1xT-001\n50xNOPE-999\n").unwrap();
    let err = load_deck(&path, &db).unwrap_err();
    let _ = fs::remove_file(&path);
    assert!(err.to_string().contains("NOPE-999"));
}

#[test]
fn extra_strike_types_join_the_attributes() {
    let db = test_db(
        "T-001\t{\"cardDefinition\":{\"cardType\":1,\"strikeType\":1,\"extraStrikeTypes\":[3,1,4]}}\n\
         T-002\t{\"cardDefinition\":{\"cardType\":1,\"strikeType\":2}}\n",
    );
    assert_eq!(db.def(db.idx("T-001").unwrap()).attributes, [1, 3, 4]);
    assert_eq!(db.def(db.idx("T-002").unwrap()).attributes, [2]);
}

const OLD_LIST: &str = include_str!("../../../cards/tested-1.44a.txt");

/// A temporary folder with one set, `9.9z`, and its tested list when `tested` is given.
struct Folder(std::path::PathBuf);

impl Folder {
    fn with_set(name: &str, cards: &str, tested: Option<&str>) -> Folder {
        let root = std::env::temp_dir().join(format!("optcg-tested-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("data/9.9z")).unwrap();
        fs::write(root.join("data/9.9z/cards.jsonl"), cards).unwrap();
        fs::write(
            root.join("data/9.9z/rules.json"),
            r#"{"formats":[],"blocks":{},"any_number":[],"leader_refuses":{},"categories":{}}"#,
        )
        .unwrap();
        let folder = Folder(root);
        if let Some(list) = tested {
            folder.write_list(list);
        }
        folder
    }

    fn write_list(&self, list: &str) {
        fs::create_dir_all(self.0.join("engine/cards")).unwrap();
        fs::write(self.0.join("engine/cards/tested-9.9z.txt"), list).unwrap();
    }

    fn db(&self) -> std::sync::Arc<CardDb> {
        CardSets::find(&self.0).named("9.9z").expect("the set loads")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const DRAW: &str = r#"{"proc":{"OnPlay":true},"steps":[{"details":{},"target":[],"effect":{"DrawCards":1}}]}"#;
const LACKS_A_PIECE: &str = r#"{"newFlag":3,"proc":{"OnPlay":true},"steps":[{"details":{},"target":[],"effect":{"DrawCards":1}}]}"#;

fn set_cards() -> String {
    let leader = "T-LEAD\t{\"cardDefinition\":{\"cardType\":0,\"cardLife\":4}}\n";
    let plain = "T-PLAIN\t{\"cardDefinition\":{\"cardType\":1,\"cardCost\":1}}\n";
    let works = format!("T-WORKS\t{{\"cardDefinition\":{{\"cardType\":1,\"cardCost\":1,\"actionV3s\":[{DRAW}]}}}}\n");
    let lacks = format!("T-LACKS\t{{\"cardDefinition\":{{\"cardType\":1,\"cardCost\":1,\"actionV3s\":[{LACKS_A_PIECE}]}}}}\n");
    format!("{leader}{plain}{works}{lacks}")
}

fn deck_of(db: &CardDb, ids: &[&str]) -> Deck {
    Deck {
        name: String::new(),
        leader: db.idx("T-LEAD").unwrap(),
        cards: ids.iter().map(|id| db.idx(id).unwrap_or_else(|| panic!("{id}"))).collect(),
    }
}

fn refusal(db: &CardDb, ids: &[&str]) -> std::collections::BTreeMap<String, Vec<String>> {
    match check_deck(&deck_of(db, ids), db) {
        Ok(()) => Default::default(),
        Err(u) => u.cards.into_iter().map(|(card, why)| (card, why.into_iter().collect())).collect(),
    }
}

/// A card with effect data plays when the engine has every piece it uses and its id is on the
/// set's tested list. The two are separate reasons, and both are named.
#[test]
fn a_card_needs_its_pieces_and_its_place_on_the_list() {
    let folder = Folder::with_set("gate", &set_cards(), Some("# nothing yet\n"));
    let db = folder.db();
    assert_eq!(NOT_TESTED, "not tested against the sim yet");

    let refused = refusal(&db, &["T-WORKS", "T-LACKS", "T-PLAIN"]);
    assert_eq!(refused.keys().collect::<Vec<_>>(), ["T-LACKS", "T-WORKS"], "{refused:?}");
    assert_eq!(refused["T-WORKS"], [NOT_TESTED]);
    assert_eq!(refused["T-LACKS"], ["action.newFlag", NOT_TESTED]);

    folder.write_list("T-WORKS\nT-LACKS\n");
    let db = folder.db();
    let refused = refusal(&db, &["T-WORKS", "T-LACKS", "T-PLAIN"]);
    assert_eq!(refused.keys().collect::<Vec<_>>(), ["T-LACKS"], "being listed does not supply a missing piece: {refused:?}");
    assert_eq!(refused["T-LACKS"], ["action.newFlag"]);
}

/// The replay test checks pieces alone: a card earns its place by being replayed first.
#[test]
fn replays_need_the_pieces_but_not_the_place_on_the_list() {
    let folder = Folder::with_set("pieces", &set_cards(), None);
    let db = folder.db();
    let deck = deck_of(&db, &["T-WORKS", "T-PLAIN"]);
    assert!(check_deck(&deck, &db).is_err());
    check_pieces(&deck, &db).expect("every piece is there");
    let refused = check_pieces(&deck_of(&db, &["T-WORKS", "T-LACKS"]), &db).expect_err("a piece is missing").cards;
    assert_eq!(refused.keys().collect::<Vec<_>>(), ["T-LACKS"]);
    assert_eq!(refused["T-LACKS"].iter().collect::<Vec<_>>(), ["action.newFlag"]);
}

/// A card with no effect data has no rule of its own to test.
#[test]
fn a_card_with_no_effect_data_plays() {
    let folder = Folder::with_set("plain", &set_cards(), Some(""));
    let db = folder.db();
    assert!(!db.def(db.idx("T-PLAIN").unwrap()).tested);
    assert!(refusal(&db, &["T-PLAIN"]).is_empty());
    assert!(refusal(&db, &["T-PLAIN", "T-WORKS"]).contains_key("T-WORKS"));
}

/// A set with no tested list has no card with effect data that plays.
#[test]
fn a_set_with_no_tested_list_plays_only_cards_with_no_effect_data() {
    let folder = Folder::with_set("nolist", &set_cards(), None);
    let db = folder.db();
    assert!(refusal(&db, &["T-PLAIN"]).is_empty());
    assert_eq!(refusal(&db, &["T-WORKS"])["T-WORKS"], [NOT_TESTED]);
}

#[test]
fn rocks_and_buggy_still_play_on_the_old_list() {
    let db = real_db();
    for deck in [ROCKS, BUGGY] {
        let deck = load_deck(&repo_path(deck), &db).unwrap();
        check_deck(&deck, &db).unwrap_or_else(|u| panic!("{u}"));
    }
    let sets = CardSets::find(&repo_path(""));
    let old = sets.named("1.44a").expect("the old set");
    assert_eq!(old.version(), db.version(), "the set 1.44a is the old pair of files");
    for deck in [ROCKS, BUGGY] {
        let deck = load_deck(&repo_path(deck), &old).unwrap();
        check_deck(&deck, &old).unwrap_or_else(|u| panic!("{u}"));
    }
    let listed = optcg_cards::tested_ids(OLD_LIST);
    assert_eq!(listed.len(), 30, "the 30 cards `verified.txt` held");
    let in_decks: BTreeSet<String> = [ROCKS, BUGGY]
        .iter()
        .flat_map(|d| {
            let deck = load_deck(&repo_path(d), &db).unwrap();
            std::iter::once(deck.leader).chain(deck.cards).map(|i| db.def(i).id.clone()).collect::<Vec<_>>()
        })
        .filter(|id| !db.def(db.idx(id).unwrap()).actions.is_empty())
        .collect();
    assert_eq!(in_decks, listed.iter().map(|s| s.to_string()).collect::<BTreeSet<_>>());
}

/// Gecko Moria, Shiryu and Kidd play wrongly from data that disagrees with the card, so a card
/// the list leaves out stays refused.
#[test]
fn cards_off_the_list_stay_refused() {
    let db = real_db();
    let rocks = load_deck(&repo_path(ROCKS), &db).unwrap();
    for id in ["OP07-042", "OP14-048", "P-067"] {
        let mut deck = rocks.clone();
        deck.cards[0] = db.idx(id).unwrap();
        let refused = check_deck(&deck, &db).expect_err(id).cards;
        assert_eq!(refused.keys().collect::<Vec<_>>(), [id], "{refused:?}");
        assert!(refused[id].contains(NOT_TESTED), "{id}: {:?}", refused[id]);
    }
}

/// The whole gate, card by card: alone, a card passes only if every setting it uses runs and it
/// either has no effect data or is on the list. Every listed id is a card.
#[test]
fn only_listed_cards_with_effects_pass_the_gate() {
    let db = real_db();
    let listed = optcg_cards::tested_ids(OLD_LIST);
    let mut passed_with_effect = Vec::new();
    for i in 0..db.len() as u16 {
        let idx = CardIdx(i);
        let def = db.def(idx);
        let deck = Deck { name: String::new(), leader: idx, cards: Vec::new() };
        let passes = check_deck(&deck, &db).is_ok();
        assert_eq!(passes, def.unsupported.is_empty() && (def.actions.is_empty() || listed.contains(&def.id.as_str())), "{}", def.id);
        if passes && !def.actions.is_empty() {
            passed_with_effect.push(def.id.clone());
        }
    }
    let missing: Vec<&&str> = listed.iter().filter(|id| db.idx(id).is_none()).collect();
    assert!(missing.is_empty(), "listed ids not in the dump: {missing:?}");
    assert_eq!(passed_with_effect.len(), 30, "the Rocks and Buggy cards: {passed_with_effect:?}");
}
