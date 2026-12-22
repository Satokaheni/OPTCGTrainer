//! What the log writes for the effect `RevealCard` (sim 1602): "SOURCE revealed: CARD" for each card,
//! as a solo recording has it, and no record of the hand slot (the sim writes that only on the
//! other player's client, 3657).

use optcg_cards::testing::real_db;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Action, ButtonKind, Seat, ZoneKind};
use optcg_simfmt::log::{LogMemory, log_lines_tracked};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;

#[test]
fn a_reveal_from_the_hand_is_one_line_per_card_and_no_record() {
    let deck = ["OP02-060"; 8];
    let mut g = Scenario::new(real_db(), ["OP17-039", "OP09-042"])
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &["OP02-060"; 2])
        .life(P1, &["OP02-060"; 2])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .field(P0, &["OP12-004"])
        .hand(P0, &["OP01-026", "OP01-027", "OP02-063"])
        .build();
    let oden = uid(&g, P0, ZoneKind::Characters, "OP12-004");
    let (a, b) = (uid(&g, P0, ZoneKind::Hand, "OP01-026"), uid(&g, P0, ZoneKind::Hand, "OP01-027"));
    let mut fields = LogMemory::new(&g);
    let mut seq = 0;
    let mut lines = Vec::new();
    for action in [
        Action::Activate { card: oden, choice: 0 },
        Action::Pick(a),
        Action::Pick(b),
        Action::Button { kind: ButtonKind::V3Choice, choice: 0 },
    ] {
        let events = g.apply(&action).expect("legal");
        lines.extend(log_lines_tracked(&g, &events, &mut seq, &mut fields));
    }
    let revealed: Vec<&String> = lines.iter().filter(|l| l.contains(" revealed: ")).collect();
    assert_eq!(revealed.len(), 2, "{lines:?}");
    assert!(revealed[0].contains("Gum Gum Red Hawk") && revealed[1].contains("Round Table"), "{revealed:?}");
    let in_hand = lines.iter().filter(|l| l.starts_with("RZ1|") && (l.contains("|OP01-026|") || l.contains("|OP01-027|"))).count();
    assert_eq!(in_hand, 0, "a solo recording has no hand record: {lines:?}");
    assert_eq!(g.decision().actor, P0);
    let _ = P1;
}

/// An Event with `RevealCard` (OP16-020, ST22-017) is shown from the hand when it is used, before its
/// effect starts; the sim writes "SOURCE revealed: CARD" only for the cards its step chose (1609), so
/// the Event is never "revealed" by itself.
#[test]
fn an_event_that_reveals_cards_does_not_reveal_itself_in_the_log() {
    let deck = ["OP02-060"; 8];
    for (event, shown) in [("OP16-020", vec!["EB01-041"]), ("ST22-017", vec!["OP08-047", "OP08-047"])] {
        let mut hand = vec![event];
        hand.extend(shown.iter().copied());
        let mut g = Scenario::new(real_db(), ["OP17-039", "OP09-042"])
            .turn(3, P0)
            .deck(P0, &deck)
            .deck(P1, &deck)
            .life(P0, &["OP02-060"; 2])
            .life(P1, &["OP02-060"; 2])
            .don(P0, 10, 0, 0)
            .don(P1, 10, 0, 0)
            .hand(P0, &hand)
            .build();
        let card = uid(&g, P0, ZoneKind::Hand, event);
        let picks: Vec<_> = g.zone(P0, ZoneKind::Hand).into_iter().filter(|&(u, _)| u != card).map(|(u, _)| u).collect();
        let mut fields = LogMemory::new(&g);
        let mut seq = 0;
        let mut lines = Vec::new();
        let mut script = vec![Action::Activate { card, choice: 0 }];
        script.extend(picks.iter().map(|&u| Action::Pick(u)));
        script.push(Action::Button { kind: ButtonKind::V3Choice, choice: 0 });
        for action in script {
            let events = g.apply(&action).expect("legal");
            lines.extend(log_lines_tracked(&g, &events, &mut seq, &mut fields));
        }
        let revealed: Vec<&String> = lines.iter().filter(|l| l.contains(" revealed: ")).collect();
        assert_eq!(revealed.len(), shown.len(), "{event}: one line for each chosen card: {lines:?}");
        assert!(revealed.iter().all(|l| !l.split("revealed:").nth(1).unwrap_or("").contains(event)), "{event}: {revealed:?}");
    }
}
