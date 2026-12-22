//! What the log writes for the Life effects of wave 6: the line of a Life card trashed and the record of
//! its move, and the slot of a card added at the bottom.

use optcg_cards::testing::set_db;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Action, ButtonKind, Game, Seat, ZoneKind};
use optcg_simfmt::log::{LogMemory, log_lines_tracked};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const LIFE: [&str; 3] = ["OP02-061", "OP02-062", "OP02-063"];

fn scenario(leaders: [&str; 2]) -> Scenario {
    let deck = [FILLER; 8];
    Scenario::new(set_db("1.46b"), leaders)
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &LIFE)
        .life(P1, &[FILLER; 2])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

fn log_of(g: &mut Game, moves: &[Action]) -> Vec<String> {
    let mut memory = LogMemory::new(g);
    let mut seq = 0;
    let mut lines = Vec::new();
    for m in moves {
        let events = g.apply(m).unwrap_or_else(|e| panic!("{m:?}: {e}"));
        lines.extend(log_lines_tracked(g, &events, &mut seq, &mut memory));
    }
    lines
}

fn records<'a>(lines: &'a [String], id: &str) -> Vec<Vec<&'a str>> {
    lines
        .iter()
        .filter(|l| l.starts_with("RZ1|") && !l.starts_with("RZ1|SEM") && !l.starts_with("RZ1|CHK"))
        .map(|l| l.split('|').skip(2).collect::<Vec<_>>())
        .filter(|f| f[1] == id)
        .collect()
}

/// EB03-054 Nico Robin: the trash of the top Life card is one line "Trashes Top Life" (the sim's
/// `Log.TrashTopLife`, seen in the ranked games for OP15-116) and a record from the top Life slot (2 of 3) to
/// the trash, seen by both.
#[test]
fn a_life_card_trashed_is_a_line_and_a_record_from_its_slot() {
    let mut g = scenario(["OP17-039", "OP09-042"]).hand(P0, &["EB03-054"]).build();
    let robin = uid(&g, P0, ZoneKind::Hand, "EB03-054");
    let yes = Action::Button { kind: ButtonKind::UseV3OnPlay, choice: -1 };
    let lines = log_of(&mut g, &[Action::Deploy(robin), yes]);
    assert_eq!(lines.iter().filter(|l| l.contains(": Trashes Top Life")).count(), 1, "{lines:?}");
    let top = records(&lines, LIFE[0]);
    assert_eq!(top.len(), 1, "{lines:?}");
    assert_eq!((top[0][2], top[0][3]), ("3", "2"), "from the Life slot 2 of 3: {lines:?}");
    assert_eq!(top[0][4], "6", "to the trash: {lines:?}");
    let _ = (P1,);
}

/// OP11-116: a Character added to the bottom of its owner's Life is a record into slot 0 of the Life pile.
#[test]
fn a_character_added_at_the_bottom_of_the_life_cards_lands_in_slot_zero() {
    let mut g = scenario(["OP17-039", "OP09-042"]).hand(P0, &["OP11-116"]).field(P0, &["OP03-101"]).build();
    let (event, mine) = (uid(&g, P0, ZoneKind::Hand, "OP11-116"), uid(&g, P0, ZoneKind::Characters, "OP03-101"));
    let lines = log_of(
        &mut g,
        &[Action::Activate { card: event, choice: 0 }, Action::Pick(mine), Action::Button { kind: ButtonKind::V3Choice, choice: 0 }],
    );
    let moved = records(&lines, "OP03-101");
    assert_eq!(moved.len(), 1, "{lines:?}");
    assert_eq!(moved[0][4], "3", "into the Life pile: {lines:?}");
    assert_eq!(moved[0][5], "0", "at the bottom, slot 0: {lines:?}");
}
