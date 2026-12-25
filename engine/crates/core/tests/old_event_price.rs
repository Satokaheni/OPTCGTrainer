//! An Event of the sim's older format whose effect has a price of hand cards (CR 8-5-2, 8-3-1-3; the
//! official answers to OP01-055, OP01-089 and OP18-117): the Event may be used whatever the hand holds,
//! is paid and goes to the trash, and then nothing happens. An older card's ability is refused at the
//! same hand (the sim lists neither, 27640). No pinned Event has a price of more than 1 card, so the
//! cards here are made up: `old_format_db` gives them the flag a pinned translation gives.

use std::sync::Arc;

use optcg_cards::CardDb;
use optcg_cards::testing::old_format_db;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Action, Event, Game, Seat, ZoneKind};
use serde_json::{Value, json};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;

/// "You may trash 2 cards from your hand: draw 1 card", as the translation writes a price: the card
/// first, then the required step with full targets that trashes the hand cards, then the effect.
fn price_of_two(proc: Value) -> Value {
    json!([{ "proc": proc, "steps": [
        { "details": {}, "effect": { "TrashSelf": true }, "target": [] },
        { "details": { "Required": true, "FullTargetsRequired": [0] }, "effect": { "TrashCard": true },
          "target": [{ "FriendlyOnly": true, "HandCard": true, "TargetCount": 2 }] },
        { "details": { "NoCancel": true }, "effect": { "DrawCards": 1 }, "target": [] },
    ] }])
}

fn db() -> Arc<CardDb> {
    let mut lines = String::new();
    let mut add = |id: &str, def: Value| lines.push_str(&format!("{id}\t{}\n", json!({ "cardDefinition": def })));
    add("L1", json!({ "cardType": 0, "characterName": "Leader One", "cardLife": 5, "cardPower": 5000 }));
    add("L2", json!({ "cardType": 0, "characterName": "Leader Two", "cardLife": 5, "cardPower": 5000 }));
    add("C1", json!({ "cardType": 1, "characterName": "Plain", "cardCost": 1, "cardPower": 3000 }));
    add("OLDEVENT", json!({ "cardType": 2, "characterName": "Old Event", "cardCost": 1,
        "actionV3s": price_of_two(json!({ "ActivateMain": true })) }));
    add("OLDSTAGE", json!({ "cardType": 3, "characterName": "Old Stage", "cardCost": 1,
        "actionV3s": price_of_two(json!({ "ActivateMain": true })) }));
    add("OLDCHAR", json!({ "cardType": 1, "characterName": "Old Character", "cardCost": 1, "cardPower": 3000,
        "actionV3s": price_of_two(json!({ "ActivateMain": true })) }));
    old_format_db(&lines, &["OLDEVENT", "OLDSTAGE", "OLDCHAR"])
}

fn scenario(hand: &[&str]) -> Scenario {
    Scenario::new(db(), ["L1", "L2"])
        .turn(3, P0)
        .deck(P0, &["C1"; 6])
        .deck(P1, &["C1"; 6])
        .life(P0, &["C1"; 2])
        .life(P1, &["C1"; 2])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .hand(P0, hand)
}

fn ids(g: &Game, z: ZoneKind) -> Vec<optcg_core::Uid> {
    g.zone(P0, z).into_iter().map(|(u, _)| u).collect()
}

fn offered(g: &Game, card: optcg_core::Uid) -> bool {
    g.decision().options.contains(&Action::Activate { card, choice: 0 })
}

/// The Event alone in the hand, a price of 2 cards: the sim counts the Event itself and lists nothing
/// (27640); the rules let the Event be used and nothing happens (the official answer to OP01-055).
#[test]
fn an_old_event_with_a_price_of_two_hand_cards_is_used_with_a_hand_of_one() {
    let mut g = scenario(&["OLDEVENT"]).build();
    let event = uid(&g, P0, ZoneKind::Hand, "OLDEVENT");
    assert!(offered(&g, event), "an Event may always be used: {:?}", g.decision().labels);
    let ev = g.apply(&Action::Activate { card: event, choice: 0 }).unwrap();
    assert!(ids(&g, ZoneKind::Trash).contains(&event), "the Event was paid and is in the trash");
    assert!(ids(&g, ZoneKind::Hand).is_empty() && ids(&g, ZoneKind::Characters).is_empty(), "no draw");
    let log: Vec<String> = ev.iter().map(|e| e.describe(&g, P0)).collect();
    assert!(log.iter().any(|l| l.contains("nothing happens")), "the log says it plainly: {log:?}");
    assert!(ev.iter().any(|e| matches!(e, Event::EffectEnded { .. })));
    assert_eq!(g.decision().actor, P0, "the turn goes on: {:?}", g.decision().labels);
}

/// One other card in the hand: the sim lists the Event (the hand holds 2), the price needs 2 cards besides
/// the Event, so nothing is trashed and nothing happens, and the other card stays.
#[test]
fn an_old_event_with_a_price_of_two_hand_cards_pays_nothing_with_one_other_card() {
    let mut g = scenario(&["OLDEVENT", "C1"]).build();
    let event = uid(&g, P0, ZoneKind::Hand, "OLDEVENT");
    assert!(offered(&g, event));
    let ev = g.apply(&Action::Activate { card: event, choice: 0 }).unwrap();
    assert!(ids(&g, ZoneKind::Trash).contains(&event));
    assert_eq!(ids(&g, ZoneKind::Hand).len(), 1, "the other card stays");
    let log: Vec<String> = ev.iter().map(|e| e.describe(&g, P0)).collect();
    assert!(log.iter().any(|l| l.contains("nothing happens")), "{log:?}");
}

#[test]
fn an_old_character_or_stage_ability_with_that_price_is_not_offered_with_one_other_card() {
    let g = scenario(&["C1"]).field(P0, &["OLDCHAR", "OLDSTAGE"]).build();
    let character = uid(&g, P0, ZoneKind::Characters, "OLDCHAR");
    assert!(!offered(&g, character), "the Character with one card in the hand");
    let stage = uid(&g, P0, ZoneKind::Stage, "OLDSTAGE");
    assert!(!offered(&g, stage));
    let g = scenario(&["C1", "C1"]).field(P0, &["OLDCHAR"]).build();
    assert!(offered(&g, uid(&g, P0, ZoneKind::Characters, "OLDCHAR")), "two cards pay it");
}
