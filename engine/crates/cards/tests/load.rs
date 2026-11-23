use std::collections::BTreeSet;
use std::fs;

use optcg_cards::repo_path;

use optcg_cards::testing::{real_db, test_db};
use optcg_cards::{CardKind, check_deck, load_deck, settings_of};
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

/// A card whose sim data runs is still refused until its data has been checked against its
/// official text: Gecko Moria, Shiryu and Kidd play wrongly from data that disagrees with the card.
#[test]
fn cards_with_effects_must_be_text_checked() {
    let db = real_db();
    for deck in [ROCKS, BUGGY] {
        let deck = load_deck(&repo_path(deck), &db).unwrap();
        check_deck(&deck, &db).unwrap_or_else(|u| panic!("{u}"));
    }
    let rocks = load_deck(&repo_path(ROCKS), &db).unwrap();
    for id in ["OP07-042", "OP14-048", "P-067"] {
        let mut deck = rocks.clone();
        deck.cards[0] = db.idx(id).unwrap();
        let refused = check_deck(&deck, &db).expect_err(id).cards;
        assert_eq!(refused.keys().collect::<Vec<_>>(), [id], "{refused:?}");
        assert!(refused[id].contains(optcg_cards::NOT_TEXT_CHECKED), "{id}: {:?}", refused[id]);
    }
    // A card with no effect at all needs no check.
    let vanilla = (0..db.len() as u16)
        .map(optcg_cards::CardIdx)
        .find(|&i| {
            let d = db.def(i);
            d.kind == CardKind::Character
                && d.actions.is_empty()
                && d.unsupported.is_empty()
                && d.text.as_ref().is_some_and(|t| t.effect.is_empty() && t.trigger.is_empty())
        })
        .expect("a vanilla Character");
    let mut deck = rocks;
    deck.cards[0] = vanilla;
    assert!(check_deck(&deck, &db).is_ok());
}

/// A card with no official text entry can't be checked against its text, so it is refused unless
/// it is on `verified.txt`. These cards have none, and each would otherwise pass.
#[test]
fn cards_with_no_official_text_are_refused() {
    let db = real_db();
    let rocks = load_deck(&repo_path(ROCKS), &db).unwrap();
    for id in ["OP18-003", "P-064", "P-080", "P-087", "P-123", "P-124", "P-125", "P-127", "P-131", "P-161"] {
        let idx = db.idx(id).unwrap_or_else(|| panic!("{id} is in the dump"));
        assert!(db.def(idx).text.is_none(), "{id} has a text entry");
        let mut deck = rocks.clone();
        if db.def(idx).kind == CardKind::Leader {
            deck.leader = idx;
        } else {
            deck.cards[0] = idx;
        }
        let refused = check_deck(&deck, &db).expect_err(id).cards;
        assert_eq!(refused.keys().collect::<Vec<_>>(), [id], "{refused:?}");
        assert!(refused[id].contains(optcg_cards::NO_OFFICIAL_TEXT), "{id}: {:?}", refused[id]);
    }
}

/// The whole gate, card by card: alone, a card passes only if every setting it uses runs and,
/// unless it is on `verified.txt`, it has official text and no effect. Every listed id is a card.
#[test]
fn only_text_checked_cards_with_effects_pass_the_gate() {
    let db = real_db();
    let verified: Vec<&str> = include_str!("../verified.txt")
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    let mut passed_with_effect = Vec::new();
    for i in 0..db.len() as u16 {
        let idx = optcg_cards::CardIdx(i);
        let def = db.def(idx);
        let deck = optcg_cards::Deck { name: String::new(), leader: idx, cards: Vec::new() };
        if check_deck(&deck, &db).is_err() {
            continue;
        }
        let listed = verified.contains(&def.id.as_str());
        assert!(def.text.is_some() || listed, "{} passes with no official text", def.id);
        let effect = !def.actions.is_empty() || def.text.as_ref().is_some_and(|t| !t.effect.is_empty() || !t.trigger.is_empty());
        if effect {
            assert!(listed, "{} passes with an effect nobody checked", def.id);
            passed_with_effect.push(def.id.clone());
        }
    }
    let missing: Vec<&&str> = verified.iter().filter(|id| db.idx(id).is_none()).collect();
    assert!(missing.is_empty(), "verified ids not in the dump: {missing:?}");
    assert_eq!(passed_with_effect.len(), 30, "the Rocks and Buggy cards: {passed_with_effect:?}");
}
