//! What the log writes for the 900 games recorded on 2026-12-21 whose reveal windows the engine's
//! lines shifted.

use optcg_cards::testing::set_db;
use optcg_core::testing::Scenario;
use optcg_core::{Action, Seat, ZoneKind};
use optcg_simfmt::log::{LogMemory, log_lines_tracked};

const F: &str = "OP02-060";

/// Edward Newgate's [On Play] ends with "Attach 1 Rested Don to this Character" (game 22 of the
/// 900, decisions 93 to 96: one record `RZ1|366|1|Don|5|0|9|100` and none after it). The DON!! that leaves the rested
/// DON!! of the cost area is no DON!! standing up, and the sim writes no record for it: a second
/// record moves the reveal tracker's window of 3 records past the draw that a later "revealed" line
/// is matched with.
#[test]
fn a_rested_don_given_to_a_card_is_one_record() {
    let mut g = Scenario::new(set_db("1.46b"), ["ST22-001", "OP17-039"])
        .turn(6, Seat::P0)
        .hand(Seat::P0, &["OP13-042"])
        .deck(Seat::P0, &[F; 10])
        .deck(Seat::P1, &[F; 10])
        .life(Seat::P0, &[F; 3])
        .life(Seat::P1, &[F; 3])
        .don(Seat::P0, 10, 0, 0)
        .build();
    let newgate = g.zone(Seat::P0, ZoneKind::Hand)[0].0;
    let mut mem = LogMemory::new(&g);
    let mut seq = 0;
    let mut lines = Vec::new();
    let mut play = |g: &mut optcg_core::Game, a: Action| {
        let events = g.apply(&a).expect("an offered move");
        lines.extend(log_lines_tracked(g, &events, &mut seq, &mut mem));
    };
    play(&mut g, Action::Deploy(newgate));
    for _ in 0..8 {
        if g.decision().options.contains(&Action::EndTurn) {
            break;
        }
        let d = g.decision().clone();
        let pick = *d.options.iter().find(|o| matches!(o, Action::Pick(_))).unwrap_or(&d.options[0]);
        play(&mut g, pick);
    }
    let is_don = |l: &&String| l.starts_with("RZ1|") && l.contains("|Don|");
    let dons: Vec<&String> = lines.iter().filter(is_don).collect();
    let attach = dons.iter().position(|l| l.split('|').nth(6) == Some("9")).expect("the attach's record");
    let standing: Vec<&&String> = dons[attach..].iter().filter(|l| l.split('|').nth(6) == Some("5")).collect();
    assert!(standing.is_empty(), "no record of a DON!! standing up follows the attach: {lines:?}");
}
