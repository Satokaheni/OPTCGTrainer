//! What the log writes for the Life effects of wave 5 (check 1.9): the slot a taken Life card
//! leaves from, a flip's line and its self-move records, and the flags of a face-up add.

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

/// The log lines of `moves`, the records as their `|` fields after "RZ1|seq|".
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

/// OP07-110 York: a top take is the record `3|2|1|…` with 3 Life cards, a bottom take `3|0|1|…`
/// (ranked games 69aca6af and b3eb4be0): the sim numbers a Life slot from the bottom, and the card
/// leaves from the end it was taken from. The line before it says which.
#[test]
fn a_take_leaves_from_the_slot_of_its_end() {
    for (choice, taken, slot, words) in [(1i8, LIFE[0], "2", "Takes Top Life"), (0, LIFE[2], "0", "Takes Bottom Life")] {
        let mut g = scenario(["OP17-039", "OP09-042"]).hand(P0, &["OP07-110"]).build();
        let york = uid(&g, P0, ZoneKind::Hand, "OP07-110");
        let lines = log_of(&mut g, &[Action::Deploy(york), Action::Button { kind: ButtonKind::V3Choice, choice }]);
        assert!(lines.iter().any(|l| l.contains(words)), "{words}: {lines:?}");
        let mine = records(&lines, taken);
        assert_eq!(mine.len(), 1, "{lines:?}");
        assert_eq!((mine[0][2], mine[0][3], mine[0][4]), ("3", slot, "1"), "from Life slot {slot} to the hand: {lines:?}");
    }
}

/// OP08-058 Pudding: "Flip 2 Life Face Up" once, then one record per card, the top card first, each
/// from its slot to the same slot, seen by both (`3|2|3|2|1|1`).
#[test]
fn a_flip_is_one_line_and_a_record_per_card() {
    let mut g = scenario(["OP08-058", "OP09-042"]).build();
    let (me, them) = (uid(&g, P0, ZoneKind::Leader, "OP08-058"), uid(&g, P1, ZoneKind::Leader, "OP09-042"));
    let yes = |g: &Game| {
        g.decision().options.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay, .. })).unwrap()
    };
    let mut lines = log_of(&mut g, &[Action::Attack(me), Action::Pick(them)]);
    let yes = yes(&g);
    lines.extend(log_of(&mut g, &[yes]));
    assert_eq!(lines.iter().filter(|l| l.contains("Flip 2 Life Face Up")).count(), 1, "{lines:?}");
    let (first, second) = (records(&lines, LIFE[0]), records(&lines, LIFE[1]));
    assert_eq!((first.len(), second.len()), (1, 1), "{lines:?}");
    assert_eq!(first[0][2..8], ["3", "2", "3", "2", "1", "1"], "the top card, slot 2, seen by both");
    assert_eq!(second[0][2..8], ["3", "1", "3", "1", "1", "1"]);
    let at = |id: &str| lines.iter().position(|l| l.starts_with("RZ1|") && l.contains(&format!("|{id}|"))).unwrap();
    assert!(at(LIFE[0]) < at(LIFE[1]), "the top card first");
}

/// OP10-103 Capone: a Character added face up is seen by both players, `…|3|3|1|1|…` in the
/// record (the flags of a card that lies face down are 1|0 for the first player).
#[test]
fn a_face_up_add_is_seen_by_both_and_a_face_down_add_is_not() {
    let mut g = scenario(["OP17-039", "OP09-042"]).hand(P0, &["OP10-103", "OP02-043"]).build();
    let (capone, zoro) = (uid(&g, P0, ZoneKind::Hand, "OP10-103"), uid(&g, P0, ZoneKind::Hand, "OP02-043"));
    let lines = log_of(&mut g, &[Action::Deploy(capone), Action::Button { kind: ButtonKind::V3Choice, choice: 1 }, Action::Pick(zoro)]);
    let added = records(&lines, "OP02-043");
    assert_eq!(added.len(), 1, "{lines:?}");
    assert_eq!((added[0][2], added[0][4], added[0][6], added[0][7]), ("1", "3", "1", "1"), "{lines:?}");

    let mut g = scenario(["OP17-039", "OP09-042"]).hand(P0, &["OP10-119", "OP02-043"]).build();
    let (law, zoro) = (uid(&g, P0, ZoneKind::Hand, "OP10-119"), uid(&g, P0, ZoneKind::Hand, "OP02-043"));
    let lines = log_of(&mut g, &[Action::Deploy(law), Action::Pick(zoro)]);
    let added = records(&lines, "OP02-043");
    assert_eq!(added.len(), 1, "{lines:?}");
    assert_eq!((added[0][4], added[0][6], added[0][7]), ("3", "1", "0"), "face down: seen by its owner only: {lines:?}");
    let _ = P1;
}
