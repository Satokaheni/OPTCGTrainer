//! A click on a DON!! card in a recording: its number is read through the table's `don_cards`, the
//! table's DON!! cards are compared on their own, and a recording without them is refused.

use optcg_cards::testing::real_db;
use optcg_core::testing::Scenario;
use optcg_core::{Action, DonSpot, Seat};
use optcg_simfmt::{
    TranslateError, canonical_don_clicks, don_cards_difference, don_number_of, don_spot_of,
    from_sim_action, from_sim_action_with, normalize, to_sim_action_with,
};
use serde_json::{Value, json};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;

/// Seat 0: two active, one rested and held, one given to the Leader (uid 1). Seat 1: one rested.
fn don_cards() -> Value {
    json!([
        [
            {"uid": 10003, "rested": false, "held": false, "on": null},
            {"uid": 10001, "rested": false, "held": false, "on": null},
            {"uid": 10002, "rested": true, "held": true, "on": null},
            {"uid": 10000, "rested": false, "held": false, "on": 1}
        ],
        [{"uid": -10004, "rested": true, "held": false, "on": null}]
    ])
}

fn game() -> optcg_core::Game {
    let deck = ["OP02-060"; 8];
    Scenario::new(real_db(), ["OP17-039", "OP09-042"])
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &["OP02-060"; 2])
        .life(P1, &["OP02-060"; 2])
        .don(P0, 2, 1, 7)
        .don(P1, 0, 1, 9)
        .held_don(P0, 0, 1)
        .build()
}

#[test]
fn a_recorded_click_names_a_kind_of_don_by_the_table() {
    let t = don_cards();
    assert_eq!(don_spot_of(&t, 10001), Some(DonSpot::Active { seat: P0, held: false }));
    assert_eq!(don_spot_of(&t, 10002), Some(DonSpot::Rested { seat: P0, held: true }));
    assert_eq!(don_spot_of(&t, 10000), Some(DonSpot::Given(1)));
    assert_eq!(don_spot_of(&t, -10004), Some(DonSpot::Rested { seat: P1, held: false }));
    assert_eq!(don_spot_of(&t, 10009), None, "a number the table doesn't list");
    assert_eq!(don_number_of(&t, DonSpot::Active { seat: P0, held: false }), Some(10003), "the first of its kind");
    let g = game();
    let click = json!({"kind": "click", "card": 10001});
    assert_eq!(
        from_sim_action_with(&g, &click, Some(&t)),
        Ok(Action::PickDon(DonSpot::Active { seat: P0, held: false }))
    );
    assert_eq!(
        to_sim_action_with(&g, &Action::PickDon(DonSpot::Active { seat: P0, held: false }), Some(&t)),
        json!({"kind": "click", "card": 10003})
    );
}

/// A recording made before the bridge wrote `don_cards` can't say which DON!! a click names.
#[test]
fn a_don_click_in_a_recording_without_the_table_is_an_error() {
    let g = game();
    let click = json!({"kind": "click", "card": 10001});
    assert_eq!(from_sim_action(&g, &click), Err(TranslateError::DonWithoutTable(10001)));
    assert!(from_sim_action_with(&g, &click, Some(&don_cards())).is_ok());
    assert_eq!(
        from_sim_action_with(&g, &json!({"kind": "click", "card": 10009}), Some(&don_cards())),
        Err(TranslateError::DonWithoutTable(10009))
    );
    let words = Action::PickDon(DonSpot::Rested { seat: P1, held: true });
    let json = optcg_simfmt::to_sim_action(&g, &words);
    assert_eq!(from_sim_action(&g, &json), Ok(words), "the engine's own words read back");
    // A card's click and an effect-order handle are not DON!!.
    assert_eq!(from_sim_action(&g, &json!({"kind": "click", "card": 1_000_000})), Ok(Action::Pick(1_000_000)));
    assert_eq!(from_sim_action(&g, &json!({"kind": "click", "card": 120})), Ok(Action::Pick(120)));
}

#[test]
fn the_recorded_options_are_compared_by_kind() {
    let actions = vec![
        json!({"kind": "click", "card": 10003}),
        json!({"kind": "click", "card": 10001}),
        json!({"kind": "click", "card": 10002}),
        json!({"kind": "click", "card": 1_000_001}),
        json!({"kind": "button", "button": "Cancel", "choice": -1}),
    ];
    let canonical = canonical_don_clicks(&actions, Some(&don_cards()));
    assert_eq!(canonical.len(), 4, "the two active DON!! are one kind");
    assert_eq!(canonical[0], json!({"kind": "click", "card": 10003}));
    assert_eq!(canonical[1], json!({"kind": "click", "card": 10002}));
}

#[test]
fn the_tables_don_cards_are_compared_with_the_games_don() {
    let g = game();
    assert!(don_cards_difference(&g, &don_cards()).expect("a difference").contains("given"));
    // The game has none given: the same table without the given DON!! agrees.
    let mut t = don_cards();
    t[0].as_array_mut().expect("a list").pop();
    t[0][0]["uid"] = json!(10003);
    t[0].as_array_mut().expect("a list").truncate(3);
    assert_eq!(don_cards_difference(&g, &t), None);
    let mut off = t.clone();
    off[0][2]["held"] = json!(false);
    assert!(don_cards_difference(&g, &off).expect("a difference").contains("held"));
}

/// The table's DON!! cards and the DON!! numbers among an effect's targets are not part of the
/// table the replay compares.
#[test]
fn the_normal_table_has_no_don_cards_and_no_don_targets() {
    let table = json!({
        "don_cards": don_cards(),
        "effect": {"card": 10, "step": 0, "targets": [20, 10003, -10004]},
        "players": [],
    });
    let n = normalize(&table, optcg_simfmt::RecordVersion::V3);
    assert!(n.get("don_cards").is_none());
    assert_eq!(n["effect"]["targets"], json!([20]));
}

/// What `don_cards_difference` says of a list it can't read: each case names what is wrong.
#[test]
fn a_don_cards_list_that_cant_be_read_is_a_difference_that_names_it() {
    let g = game();
    let say = |t: &Value| don_cards_difference(&g, t).expect("a difference");
    let mut t = don_cards();
    t[0][0]["uid"] = json!(10050);
    assert!(say(&t).contains("10050"), "a number no DON!! card has");
    let mut t = don_cards();
    t[0][1]["uid"] = json!(10003);
    assert!(say(&t).contains("10003") && say(&t).contains("twice"), "a number twice");
    let mut t = don_cards();
    t[1][0]["uid"] = json!(10004);
    assert!(say(&t).contains("10004"), "seat 1's DON!! are negative");
    let mut t = don_cards();
    t[0][2].as_object_mut().expect("an entry").remove("held");
    assert!(say(&t).contains("held") && say(&t).contains("10002"), "an entry without held");
    let mut t = don_cards();
    t[0][2]["rested"] = json!("yes");
    assert!(say(&t).contains("rested"), "a rested that isn't true or false");
    assert!(say(&json!([[], [], []])).contains("two lists"), "three lists");
    assert!(say(&json!([])).contains("two lists"), "an empty list");
    assert!(say(&json!({"a": 1})).contains("two lists"), "not a list at all");
    assert!(say(&json!([[{"uid": "x", "rested": true, "held": false, "on": null}], []])).contains("no readable number"));
    let mut t = don_cards();
    t[0][3]["on"] = json!("the Leader");
    assert!(say(&t).contains("10000"), "a holder that isn't a number");
    let mut t = don_cards();
    t[0][0].as_object_mut().expect("an entry").remove("on");
    assert!(say(&t).contains("`on`") && say(&t).contains("10003"), "an entry without on");
    assert_eq!(don_cards_difference(&g, &json!([[], []])).map(|d| d.contains("active")), Some(true), "an empty list reads, and disagrees with the game");
}

/// A Character K.O.'d whose own effect returns it to the hand, in one batch of events: the sim
/// records two moves, the field to the trash and the trash to the hand (game 20 of the mixed
/// sample, decision 256). The first line must name the trash, not where the card is by now, or the
/// tracker that reads the lines counts the card into the hand twice.
#[test]
fn a_card_moved_twice_in_one_batch_is_recorded_with_each_zone_it_went_to() {
    use optcg_core::{Event, ZoneKind};
    let g = Scenario::new(real_db(), ["OP17-039", "OP09-042"])
        .deck(P0, &["OP02-060"; 8])
        .deck(P1, &["OP02-060"; 8])
        .life(P0, &["OP02-060"; 2])
        .life(P1, &["OP02-060"; 2])
        .hand(P1, &["OP15-042"])
        .build();
    let kyros = g.zone(P1, ZoneKind::Hand)[0].0;
    let events = [
        Event::Moved { uid: kyros, from: ZoneKind::Characters, to: ZoneKind::Trash, visible_to: [true, true] },
        Event::Moved { uid: kyros, from: ZoneKind::Trash, to: ZoneKind::Hand, visible_to: [true, true] },
    ];
    let mut seq = 0;
    let lines = optcg_simfmt::log_lines(&g, &events, &mut seq);
    let zones: Vec<(String, String)> = lines
        .iter()
        .filter(|l| l.starts_with("RZ1|") && l.contains("OP15-042"))
        .map(|l| {
            let f: Vec<&str> = l.split('|').collect();
            (f[4].to_owned(), f[6].to_owned())
        })
        .collect();
    assert_eq!(zones, [("2".to_owned(), "6".to_owned()), ("6".to_owned(), "1".to_owned())], "{lines:?}");
}
