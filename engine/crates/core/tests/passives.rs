//! Passive (permanent) effects are read from the table as it stands (CR 8-1-3-3), so one whose
//! condition stops holding stops applying at once.

use std::sync::Arc;

use optcg_cards::CardDb;
use optcg_cards::testing::test_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::keywords;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Seat, ZoneKind};
use serde_json::{Value, json};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;

fn passive(proc: Value, effect: Value) -> Value {
    json!({ "proc": proc, "steps": [{ "details": {}, "target": [], "effect": effect }] })
}

/// `L1`, `L2`: Leaders. `C1`, `C5`, `C9`: vanilla Characters of that cost. `GROW`: cost 3, +1 cost
/// with 2 Characters of base cost 5 or more. `SMALL`: [Blocker] with 2 or fewer cards in hand.
/// `NIGHT`: +2000 power during its owner's opponent's turn.
fn db() -> Arc<CardDb> {
    let mut lines = String::new();
    let mut add = |id: &str, def: Value| {
        lines.push_str(&format!("{id}\t{}\n", json!({ "cardDefinition": def })));
    };
    add(
        "L1",
        json!({ "cardType": 0, "characterName": "Leader One", "cardLife": 5, "cardPower": 5000 }),
    );
    add(
        "L2",
        json!({ "cardType": 0, "characterName": "Leader Two", "cardLife": 5, "cardPower": 5000 }),
    );
    for n in [1u32, 5, 9] {
        add(
            &format!("C{n}"),
            json!({ "cardType": 1, "characterName": format!("Char {n}"), "cardCost": n, "cardPower": 1000 * n + 1000 }),
        );
    }
    add(
        "GROW",
        json!({ "cardType": 1, "characterName": "Grower", "cardCost": 3, "cardPower": 4000, "actionV3s": [
            passive(json!({ "Passive": true, "AllyBaseCostOrMore": 5, "AllyCostCount": 2 }),
                    json!({ "PassiveCostChange": 1 }))
        ] }),
    );
    add(
        "SMALL",
        json!({ "cardType": 1, "characterName": "Small", "cardCost": 2, "cardPower": 3000, "actionV3s": [
            passive(json!({ "Passive": true, "HandXOrLess": 2 }), json!({ "Blocker": true }))
        ] }),
    );
    add(
        "NIGHT",
        json!({ "cardType": 1, "characterName": "Night", "cardCost": 2, "cardPower": 3000, "actionV3s": [
            passive(json!({ "Passive": true, "OpponentTurn": true }), json!({ "PassivePowerChange": 2000 }))
        ] }),
    );
    test_db(&lines)
}

fn button(kind: ButtonKind) -> Action {
    Action::Button { kind, choice: -1 }
}

#[test]
fn passive_recomputed_after_condition_change() {
    let mut g = Scenario::new(db(), ["L1", "L2"])
        .turn(4, P1)
        .deck(P0, &["C1"; 4])
        .deck(P1, &["C1"; 4])
        .life(P0, &["C1"])
        .field(P0, &["GROW", "C5"])
        .rested_field(P0, &["C5"])
        .field(P1, &["C9"])
        .build();
    let grow = uid(&g, P0, ZoneKind::Characters, "GROW");
    let rested = g
        .zone(P0, ZoneKind::Characters)
        .into_iter()
        .map(|(u, _)| u)
        .find(|&u| g.card(u).rested)
        .expect("a rested C5");
    assert_eq!(g.cost(grow), 4);
    let attacker = uid(&g, P1, ZoneKind::Characters, "C9");
    for a in [
        Action::Attack(attacker),
        Action::Pick(rested),
        button(ButtonKind::NoBlocker),
        button(ButtonKind::ResolveAttack),
    ] {
        g.apply(&a).unwrap_or_else(|e| panic!("{a:?}: {e}"));
    }
    assert_eq!(
        g.zone(P0, ZoneKind::Characters).len(),
        2,
        "the rested C5 was K.O.'d"
    );
    assert_eq!(g.cost(grow), 3, "one Character of base cost 5 is left");
}

#[test]
fn a_hand_size_blocker_turns_off_as_the_hand_grows() {
    let mut g = Scenario::new(db(), ["L1", "L2"])
        .deck(P0, &["C1"; 6])
        .deck(P1, &["C1"; 6])
        .hand(P1, &["C1", "C1"])
        .field(P1, &["SMALL"])
        .build();
    let small = uid(&g, P1, ZoneKind::Characters, "SMALL");
    assert!(keywords::has_blocker(&g, small));
    g.apply(&Action::EndTurn).expect("end turn");
    assert_eq!(g.zone(P1, ZoneKind::Hand).len(), 3, "drew for the turn");
    assert!(!keywords::has_blocker(&g, small));
}

#[test]
fn an_opponents_turn_buff_follows_the_turn() {
    let mut g = Scenario::new(db(), ["L1", "L2"])
        .deck(P0, &["C1"; 6])
        .deck(P1, &["C1"; 6])
        .field(P0, &["NIGHT"])
        .build();
    let night = uid(&g, P0, ZoneKind::Characters, "NIGHT");
    assert_eq!(g.power(night), 3000);
    g.apply(&Action::EndTurn).expect("end turn");
    assert_eq!(g.power(night), 5000);
    g.apply(&Action::EndTurn).expect("end turn");
    assert_eq!(g.power(night), 3000);
}
