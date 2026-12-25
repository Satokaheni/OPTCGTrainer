//! Which steps of an effect acted: the step could run, and it took at least one card when it takes
//! cards. The replay test reads this to see what a card's effects did. Nothing a seat sees depends
//! on it.

use std::sync::Arc;

use optcg_cards::CardDb;
use optcg_cards::testing::test_db;
use optcg_core::effects::order::REPLACED;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{ActedStep, Action, ButtonKind, Game, Seat, ZoneKind};
use serde_json::{Value, json};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;

fn step(details: Value, target: Value, effect: Value) -> Value {
    json!({ "details": details, "target": target, "effect": effect })
}

fn draw(n: u8) -> Value {
    step(json!({}), json!([]), json!({ "DrawCards": n }))
}

fn db() -> Arc<CardDb> {
    let mut lines = String::new();
    let mut add = |id: &str, def: Value| {
        lines.push_str(&format!("{id}\t{}\n", json!({ "cardDefinition": def })));
    };
    let character = |name: &str, actions: Value| {
        json!({ "cardType": 1, "characterName": name, "cardCost": 1, "cardPower": 3000, "actionV3s": actions })
    };
    add("L1", json!({ "cardType": 0, "characterName": "Leader One", "cardLife": 5, "cardPower": 5000 }));
    add("L2", json!({ "cardType": 0, "characterName": "Leader Two", "cardLife": 5, "cardPower": 5000 }));
    add("C1", character("Plain", json!([])));
    add("DRAWER", character("Drawer", json!([{ "proc": { "OnPlay": true }, "steps": [draw(1)] }])));
    // On Play: trash up to 1 of the opponent's Characters.
    add(
        "TAKER",
        character(
            "Taker",
            json!([{ "proc": { "OnPlay": true }, "steps": [
                step(json!({ "NoCancel": true }),
                     json!([{ "TargetCount": 1, "DeployedCharacter": true, "EnemyOnly": true }]),
                     json!({ "TrashCard": true }))
            ] }]),
        ),
    );
    // On Play: a choice between drawing 1 (step 1) and drawing 2 (step 2).
    add(
        "CHOOSER",
        character(
            "Chooser",
            json!([{ "proc": { "OnPlay": true }, "steps": [
                step(json!({ "NoCancel": true }), json!([]), json!({ "Choices": [
                    { "ButtonText": "one", "JumpToStep": 1 }, { "ButtonText": "two", "JumpToStep": 2 }
                ] })),
                step(json!({ "EndAfterStep": true }), json!([]), json!({ "DrawCards": 1 })),
                draw(2)
            ] }]),
        ),
    );
    // On Play: one setting each, none of which is more than a price, a clean-up or a handover.
    for (id, setting) in [
        ("PAYER", json!({ "DonTap": 1 })),
        ("TRASHER", json!({ "TrashSelf": true })),
        ("RESTER", json!({ "RestSelf": true })),
        ("CLEANER", json!({ "CleanUpTopDeck": true })),
        ("HANDER", json!({ "ForceOpponent": true })),
    ] {
        add(id, character(id, json!([{ "proc": { "OnPlay": true }, "steps": [step(json!({}), json!([]), setting)] }])));
    }
    // On Play: look at the top 2 cards of the deck.
    add("LOOKER", character("Looker", json!([{ "proc": { "OnPlay": true }, "steps": [step(json!({}), json!([]), json!({ "StartTopDeck": 2 }))] }])));
    // On Play: look through the trash for cards named Plain.
    add(
        "DIGGER",
        character(
            "Digger",
            json!([{ "proc": { "OnPlay": true }, "steps": [
                step(json!({}), json!([{ "TargetCount": 0, "TrashCard": true, "OnlyNames": ["Plain"] }]),
                     json!({ "StartTopDeckFromTrash": true }))
            ] }]),
        ),
    );
    // On Play: K.O. up to 1 of the opponent's Characters.
    add(
        "KOER",
        character(
            "Koer",
            json!([{ "proc": { "OnPlay": true }, "steps": [
                step(json!({ "NoCancel": true }),
                     json!([{ "TargetCount": 1, "DeployedCharacter": true, "EnemyOnly": true }]),
                     json!({ "KOCard": true }))
            ] }]),
        ),
    );
    // Instead of being K.O.'d by an effect: nothing else. Its effect is its timing.
    add(
        "SAVER",
        character("Saver", json!([{ "proc": { "PreKOEffectOnly": true }, "steps": [step(json!({}), json!([]), json!({}))] }])),
    );
    // The same, but its owner is asked first.
    add(
        "ASKER",
        character("Asker", json!([{ "proc": { "PreKOEffectOnly": true }, "steps": [step(json!({ "ConfirmAction": true }), json!([]), json!({}))] }])),
    );
    // On Play: a step with no setting at all.
    add("EMPTY", character("Empty", json!([{ "proc": { "OnPlay": true }, "steps": [step(json!({}), json!([]), json!({}))] }])));
    test_db(&lines)
}

fn scenario(db: &Arc<CardDb>) -> Scenario {
    Scenario::new(db.clone(), ["L1", "L2"])
        .don(P0, 5, 0, 5)
        .deck(P0, &["C1"; 6])
        .deck(P1, &["C1"; 6])
}

fn play(g: &mut Game, id: &str) {
    let card = uid(g, P0, ZoneKind::Hand, id);
    g.apply(&Action::Deploy(card)).expect("deploy");
}

fn acted(db: &CardDb, id: &str, steps: &[u8]) -> Vec<ActedStep> {
    steps.iter().map(|&s| ActedStep { card: db.idx(id).expect("a card"), action: 0, step: s }).collect()
}

#[test]
fn a_step_that_draws_acted() {
    let db = db();
    let mut g = scenario(&db).hand(P0, &["DRAWER"]).build();
    g.set_track_acts(true);
    play(&mut g, "DRAWER");
    assert_eq!(g.take_acted(), acted(&db, "DRAWER", &[0]));
    assert!(g.take_acted().is_empty(), "each step is given once");
}

#[test]
fn nothing_is_kept_unless_asked_for() {
    let db = db();
    let mut g = scenario(&db).hand(P0, &["DRAWER"]).build();
    play(&mut g, "DRAWER");
    assert!(g.take_acted().is_empty());
}

#[test]
fn a_step_that_takes_cards_acts_only_when_a_card_was_chosen() {
    let db = db();
    let victim = |g: &Game| uid(g, P1, ZoneKind::Characters, "C1");

    let mut none = scenario(&db).hand(P0, &["TAKER"]).build();
    none.set_track_acts(true);
    play(&mut none, "TAKER");
    assert!(none.take_acted().is_empty(), "there was nothing to take: {:?}", none.effect());

    let mut chose_none = scenario(&db).hand(P0, &["TAKER"]).field(P1, &["C1"]).build();
    chose_none.set_track_acts(true);
    play(&mut chose_none, "TAKER");
    assert!(chose_none.effect().is_some(), "a target waits to be chosen");
    let done = *chose_none
        .decision()
        .options
        .iter()
        .find(|a| matches!(a, Action::Button { kind, .. } if *kind != ButtonKind::Cancel))
        .expect("a Done choosing button");
    chose_none.apply(&done).expect("done choosing");
    assert!(chose_none.take_acted().is_empty(), "the player chose no card");

    let mut took = scenario(&db).hand(P0, &["TAKER"]).field(P1, &["C1"]).build();
    took.set_track_acts(true);
    play(&mut took, "TAKER");
    let target = victim(&took);
    took.apply(&Action::Pick(target)).expect("pick");
    while took.effect().is_some() {
        let next = took.decision().options[0];
        took.apply(&next).expect("answer");
    }
    assert_eq!(took.take_acted(), acted(&db, "TAKER", &[0]));
}

#[test]
fn each_branch_of_a_choice_is_a_step_that_acts_when_it_is_taken() {
    let db = db();
    let take = |button: i8| {
        let mut g = scenario(&db).hand(P0, &["CHOOSER"]).build();
        g.set_track_acts(true);
        play(&mut g, "CHOOSER");
        g.apply(&Action::Button { kind: ButtonKind::V3Choice, choice: button }).expect("a choice");
        g.take_acted()
    };
    assert_eq!(take(0), acted(&db, "CHOOSER", &[1]), "the branch it jumped to; the choice itself changes nothing");
    assert_eq!(take(1), acted(&db, "CHOOSER", &[2]));
}

#[test]
fn a_step_with_no_setting_never_acts() {
    let db = db();
    let mut g = scenario(&db).hand(P0, &["EMPTY"]).build();
    g.set_track_acts(true);
    play(&mut g, "EMPTY");
    assert!(g.take_acted().is_empty());
}

/// What a seat sees and the game's own decisions are the same with the record on and off.
#[test]
fn recording_the_steps_changes_nothing_a_seat_sees() {
    let db = db();
    let run = |track: bool| {
        let mut g = scenario(&db).hand(P0, &["DRAWER", "CHOOSER"]).field(P1, &["C1"]).build();
        g.set_track_acts(track);
        let mut seen = Vec::new();
        for id in ["DRAWER", "CHOOSER"] {
            let card = uid(&g, P0, ZoneKind::Hand, id);
            seen.push(format!("{:?}", g.apply(&Action::Deploy(card)).expect("deploy")));
            while g.effect().is_some() {
                let next = *g.decision().options.last().expect("an option");
                seen.push(format!("{:?}", g.apply(&next).expect("answer")));
            }
            seen.push(format!("{:?}", g.decision().options));
        }
        seen
    };
    assert_eq!(run(true), run(false));
}

#[test]
fn a_price_a_clean_up_and_a_handover_never_act() {
    let db = db();
    for id in ["PAYER", "TRASHER", "RESTER", "CLEANER", "HANDER"] {
        let mut g = scenario(&db).hand(P0, &[id]).build();
        g.set_track_acts(true);
        play(&mut g, id);
        while g.effect().is_some() {
            let next = g.decision().options[0];
            g.apply(&next).expect("answer");
        }
        assert!(g.take_acted().is_empty(), "{id} only paid, cleaned up or handed over");
    }
}

#[test]
fn a_look_acts_only_when_it_saw_a_card() {
    let db = db();
    let mut full = scenario(&db).hand(P0, &["LOOKER"]).build();
    full.set_track_acts(true);
    play(&mut full, "LOOKER");
    assert_eq!(full.take_acted(), acted(&db, "LOOKER", &[0]));

    let mut none = scenario(&db).hand(P0, &["DIGGER"]).build();
    none.set_track_acts(true);
    play(&mut none, "DIGGER");
    assert!(none.take_acted().is_empty(), "an empty trash has nothing to look through");

    let mut some = scenario(&db).hand(P0, &["DIGGER"]).trash(P0, &["C1"]).build();
    some.set_track_acts(true);
    play(&mut some, "DIGGER");
    assert_eq!(some.take_acted(), acted(&db, "DIGGER", &[0]));
}

/// Plays KOER against the Character `saver`, picks it, and answers what follows: the replacement is
/// used, or with `cancel` declined.
fn ko_a_saver(db: &Arc<CardDb>, saver: &str, cancel: bool) -> (Vec<ActedStep>, bool) {
    let mut g = scenario(db).hand(P0, &["KOER"]).field(P1, &[saver]).build();
    g.set_track_acts(true);
    play(&mut g, "KOER");
    let target = uid(&g, P1, ZoneKind::Characters, saver);
    g.apply(&Action::Pick(target)).expect("pick");
    for _ in 0..20 {
        if g.effect().is_none() {
            break;
        }
        let options = g.decision().options.clone();
        let cancel_button = options.iter().find(|a| matches!(a, Action::Button { kind: ButtonKind::Cancel, .. }));
        let other = options.iter().find(|a| matches!(a, Action::Button { kind, .. } if *kind != ButtonKind::Cancel));
        let answer = *if cancel { cancel_button.or(other) } else { other.or(cancel_button) }.unwrap_or(&options[0]);
        g.apply(&answer).expect("answer");
    }
    assert!(g.effect().is_none(), "the effects ended");
    let gone = g.zone(P1, ZoneKind::Characters).is_empty();
    (g.take_acted(), gone)
}

#[test]
fn a_removal_a_replacement_kept_has_not_acted_and_the_replacement_has() {
    let db = db();
    let (acted_steps, gone) = ko_a_saver(&db, "SAVER", false);
    assert!(!gone, "the replacement kept the Character");
    assert_eq!(acted_steps, acted(&db, "SAVER", &[REPLACED, 0]), "only the replacement acted: it replaced a move");
}

#[test]
fn a_removal_the_replacement_was_declined_for_acted_when_it_happened() {
    let db = db();
    let (kept, _) = ko_a_saver(&db, "ASKER", false);
    assert_eq!(kept, acted(&db, "ASKER", &[REPLACED, 0]), "used, the replacement acted and the removal didn't");
    let (acted_steps, gone) = ko_a_saver(&db, "ASKER", true);
    assert!(gone, "the replacement was declined, so the Character was K.O.'d");
    assert_eq!(acted_steps, acted(&db, "KOER", &[0]));
}

#[test]
fn a_removal_nothing_replaces_acts_once_the_effect_ends() {
    let db = db();
    let mut g = scenario(&db).hand(P0, &["KOER"]).field(P1, &["C1"]).build();
    g.set_track_acts(true);
    play(&mut g, "KOER");
    let target = uid(&g, P1, ZoneKind::Characters, "C1");
    g.apply(&Action::Pick(target)).expect("pick");
    while g.effect().is_some() {
        let next = g.decision().options[0];
        g.apply(&next).expect("answer");
    }
    assert!(g.zone(P1, ZoneKind::Characters).is_empty());
    assert_eq!(g.take_acted(), acted(&db, "KOER", &[0]));
}
