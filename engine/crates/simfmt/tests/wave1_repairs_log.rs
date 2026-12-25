//! The record of a [Trigger] card that plays itself, fed move by move as a saved game is.

use optcg_cards::testing::real_db;
use optcg_core::actions::ButtonKind;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Action, Seat, ZoneKind};
use optcg_simfmt::log::{LogMemory, log_lines_tracked};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";

/// OP07-008 Tanaka-San: "[Trigger] Play this card." The sim moves the hit card from Life to hand,
/// from hand to the trash as it is used (D010), and plays it from the trash (`MoveTrashCardToDeploy`
/// 26102): Life is left once, and the next [Trigger] of the game is recorded in full again.
#[test]
fn a_trigger_card_that_plays_itself_leaves_life_once_and_the_next_trigger_is_recorded() {
    let mut g = Scenario::new(real_db(), ["OP17-039", "OP09-042"])
        .turn(4, P1)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .life(P0, &["OP07-008", "OP07-008", FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .field(P1, &["OP01-094"])
        .build();
    let (mut memory, mut seq) = (LogMemory::new(&g), 0);
    let kaido = uid(&g, P1, ZoneKind::Characters, "OP01-094");
    let buggy = g.zone(P1, ZoneKind::Leader)[0].0;
    let me = g.zone(P0, ZoneKind::Leader)[0].0;
    let button = |kind| Action::Button { kind, choice: -1 };
    for (n, attacker) in [kaido, buggy].into_iter().enumerate() {
        let mut lines = Vec::new();
        for a in [Action::Attack(attacker), Action::Pick(me), button(ButtonKind::NoBlocker), button(ButtonKind::ResolveAttack), button(ButtonKind::Trigger)] {
            let ev = g.apply(&a).unwrap_or_else(|e| panic!("{a:?}: {e}"));
            lines.extend(log_lines_tracked(&g, &ev, &mut seq, &mut memory));
        }
        let moves: Vec<Vec<&str>> = lines
            .iter()
            .filter(|l| l.starts_with("RZ1|") && l.contains("|OP07-008|"))
            .map(|l| l.split('|').collect())
            .collect();
        let path: Vec<(&str, &str)> = moves.iter().map(|r| (r[4], r[6])).collect();
        // Zone codes: Life 3, hand 1, trash 6, Character area 2.
        assert_eq!(path, [("3", "1"), ("1", "6"), ("6", "2")], "Trigger {}: {lines:#?}", n + 1);
    }
}
