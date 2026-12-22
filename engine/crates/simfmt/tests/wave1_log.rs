//! The move records the wave 1 deeds write: DON!! given from the cost area, DON!! added rested,
//! cards trashed from the top of the deck, and a [Trigger] card that plays itself.

use optcg_cards::testing::real_db;
use optcg_core::testing::{Scenario, uid};
use optcg_core::actions::ButtonKind;
use optcg_core::{Action, Event, Game, Seat, Uid, ZoneKind};
use optcg_simfmt::log::{LogMemory, log_lines_tracked};
use optcg_simfmt::log_lines;

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const ROCKS: &str = "OP17-039";
const BUGGY: &str = "OP09-042";

fn scene() -> Scenario {
    let deck = [FILLER; 8];
    Scenario::new(real_db(), [ROCKS, BUGGY])
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 6, 2, 2)
        .don(P1, 10, 0, 0)
}

/// The numbered move records of `lines`, split into their fields.
fn records(lines: &[String]) -> Vec<Vec<String>> {
    lines
        .iter()
        .filter(|l| l.starts_with("RZ1|"))
        .map(|l| l.split('|').map(str::to_owned).collect())
        .collect()
}

fn apply(g: &mut Game, a: Action) -> Vec<Event> {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}"))
}

fn button(kind: ButtonKind) -> Action {
    Action::Button { kind, choice: -1 }
}

/// A rested DON!! under the Leader: one record from the cost area (code 5) to the DON!! given to
/// the Leader (code 9, parent 99), not tapped, and no "Attach" line that a DON!! drag would be.
#[test]
fn a_rested_don_given_to_a_leader_is_one_record_from_the_cost_area() {
    let mut g = scene().field(P0, &["EB01-007"]).build();
    let yamato = uid(&g, P0, ZoneKind::Characters, "EB01-007");
    let me = g.zone(P0, ZoneKind::Leader)[0].0;
    apply(&mut g, Action::Activate { card: yamato, choice: 0 });
    let events = apply(&mut g, Action::Pick(me));
    assert!(events.contains(&Event::RestedDonAttached { target: me, by: P0 }));
    let lines = log_lines(&g, &events, &mut 0);
    let rec = records(&lines);
    assert_eq!(rec.len(), 1, "{lines:?}");
    // seat, "Don", from area, from slot, to area, to slot, ..., tapped
    assert_eq!(rec[0][2..5], ["1", "Don", "5"]);
    assert_eq!(rec[0][6..8], ["9", "9900"]);
    assert_eq!(rec[0][10], "0", "it stands active under the card");
    assert!(lines.iter().all(|l| !l.contains("Attach")), "{lines:?}");
}

/// Two cards trashed from the top of the deck: a record each, from the deck (code 0) to the trash
/// (code 6), the top card first, both seats seeing it.
#[test]
fn cards_milled_are_recorded_from_the_deck_to_the_trash_seen_by_both() {
    let mut g = scene().hand(P0, &["EB02-046"]).build();
    let events = {
        let hildon = uid(&g, P0, ZoneKind::Hand, "EB02-046");
        apply(&mut g, Action::Deploy(hildon))
    };
    let lines = log_lines(&g, &events, &mut 0);
    let moved: Vec<Vec<String>> = records(&lines)
        .into_iter()
        .filter(|r| r[3] == FILLER && r[4] == "0")
        .collect();
    assert_eq!(moved.len(), 2, "{lines:?}");
    for r in &moved {
        assert_eq!(r[6], "6", "to the trash");
        assert_eq!(r[8..10], ["1", "1"], "seen by both");
    }
    assert_eq!(
        moved.iter().map(|r| r[5].parse::<usize>().unwrap()).collect::<Vec<_>>(),
        [7, 6],
        "the top slot first: the deck had 8"
    );
}

/// DON!! added rested go in front of the cost area, from the DON!! deck (code 4), tapped.
#[test]
fn don_added_rested_is_recorded_from_the_don_deck_to_the_front_tapped() {
    let mut g = scene()
        .turn(4, P1)
        .rested_field(P0, &["OP08-066"])
        .field(P1, &["OP01-094"])
        .build();
    let (kaido, brulee) = (
        uid(&g, P1, ZoneKind::Characters, "OP01-094"),
        uid(&g, P0, ZoneKind::Characters, "OP08-066"),
    );
    let (a, d) = (kaido, brulee);
    apply(&mut g, Action::Attack(a));
    apply(&mut g, Action::Pick(d));
    apply(&mut g, button(ButtonKind::NoBlocker));
    apply(&mut g, button(ButtonKind::ResolveAttack));
    let events = apply(&mut g, button(ButtonKind::UseV3OnPlay));
    assert!(events.contains(&Event::RestedDonAdded { seat: P0, n: 1 }));
    let lines = log_lines(&g, &events, &mut 0);
    let rec = records(&lines);
    assert_eq!(rec.len(), 1, "{lines:?}");
    assert_eq!(rec[0][2..5], ["1", "Don", "4"]);
    assert_eq!(rec[0][6..8], ["5", "0"], "the front of the cost area");
    assert_eq!(rec[0][10], "1", "tapped");
}

/// A [Trigger] card played from no area: its record starts at Life (code 3) and ends in the
/// Character area (code 2), and the writer keeps its memory of the field in step.
#[test]
fn a_trigger_card_that_plays_itself_is_recorded_from_life_to_the_field() {
    let mut g = scene()
        .turn(4, P1)
        .life(P0, &["OP07-008", FILLER])
        .field(P1, &["OP01-094"])
        .build();
    let mut memory = LogMemory::new(&g);
    let kaido: Uid = uid(&g, P1, ZoneKind::Characters, "OP01-094");
    let me = g.zone(P0, ZoneKind::Leader)[0].0;
    apply(&mut g, Action::Attack(kaido));
    apply(&mut g, Action::Pick(me));
    apply(&mut g, button(ButtonKind::NoBlocker));
    apply(&mut g, button(ButtonKind::ResolveAttack));
    let events = apply(&mut g, button(ButtonKind::Trigger));
    let tanaka = uid(&g, P0, ZoneKind::Characters, "OP07-008");
    assert!(events.contains(&Event::Played { uid: tanaka, from: ZoneKind::Life }));
    let lines = log_lines_tracked(&g, &events, &mut 0, &mut memory);
    let played: Vec<Vec<String>> = records(&lines).into_iter().filter(|r| r[3] == "OP07-008").collect();
    assert!(!played.is_empty(), "{lines:?}");
    assert!(played.iter().any(|r| r[6] == "2"), "it ends in the Character area: {played:?}");
}
