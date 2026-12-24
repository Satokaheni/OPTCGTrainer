//! Cards that follow their printed text (`engine/cards/by-text.jsonl`, D068, D069, D074), where a test needs
//! a mark or a cost that no card of ours gives in a short game, so it sets the card's state itself.

use optcg_cards::testing::set_db;

use crate::actions::{Action, ButtonKind};
use crate::ids::{Seat, ZoneKind};
use crate::state::Game;
use crate::testing::{Scenario, uid};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const YAMA: &str = "EB01-018";

fn act(g: &mut Game, a: Action) {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}; offered {:?}", g.decision().labels));
}

fn press(g: &mut Game, kind: ButtonKind) {
    let a = g
        .decision()
        .options
        .iter()
        .copied()
        .find(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind))
        .unwrap_or_else(|| panic!("no {kind:?} button in {:?}", g.decision().labels));
    act(g, a);
}

fn picks(g: &Game) -> Vec<crate::ids::Uid> {
    g.decision()
        .options
        .iter()
        .filter_map(|a| match *a {
            Action::Pick(u) => Some(u),
            _ => None,
        })
        .collect()
}

fn leader(g: &Game, seat: Seat) -> crate::ids::Uid {
    g.zone(seat, ZoneKind::Leader)[0].0
}

/// OP06-013 Monkey.D.Luffy and EB05-025 Domino: "[Trigger] Activate this card's [On Play] effect." With
/// the owner's [On Play] effects negated (the mark OP09-081's effect leaves on a Leader), nothing happens:
/// the official answer on OP09-081 with OP08-106 Nami, whose words are the same.
#[test]
fn a_trigger_that_activates_the_on_play_does_nothing_while_on_plays_are_negated() {
    for id in ["OP06-013", "EB05-025"] {
        for negated in [false, true] {
            let mut g = Scenario::new(set_db("1.46b"), ["OP17-039", "OP09-042"])
                .turn(4, P1)
                .deck(P0, &["OP06-013", "EB05-025", FILLER, FILLER, FILLER])
                .deck(P1, &[FILLER; 8])
                .life(P0, &[id, FILLER, FILLER])
                .don(P0, 10, 0, 0)
                .don(P1, 10, 0, 0)
                .field(P1, &[YAMA])
                .build();
            if negated {
                let me = leader(&g, P0);
                g.card_mut(me).no_on_play = true;
            }
            let (attacker, me) = (uid(&g, P1, ZoneKind::Characters, YAMA), leader(&g, P0));
            act(&mut g, Action::Attack(attacker));
            act(&mut g, Action::Pick(me));
            press(&mut g, ButtonKind::NoBlocker);
            press(&mut g, ButtonKind::ResolveAttack);
            press(&mut g, ButtonKind::Trigger);
            assert_eq!(g.shown().is_empty(), negated, "{id}, negated {negated}: {:?}", g.decision().labels);
        }
    }
}

/// ST38-001 Mr.0 (Crocodile): "[Activate: Main] [Once Per Turn] You may K.O. 1 of your "Baroque Works"
/// Characters with a base cost of 3 or more: Draw 1 card." The printed cost counts, not the cost now: a
/// Character printed at 4 that costs 0 now is taken, one printed at 1 that costs 4 now is not.
#[test]
fn st38_001_reads_the_base_cost() {
    let mut g = Scenario::new(set_db("1.46b"), ["ST38-001", "OP09-042"])
        .turn(3, P0)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .don(P0, 10, 0, 0)
        .field(P0, &["OP05-073", "OP02-063"])
        .build();
    let (dear, cheap) = (uid(&g, P0, ZoneKind::Characters, "OP05-073"), uid(&g, P0, ZoneKind::Characters, "OP02-063"));
    g.card_mut(dear).cost_change = -4;
    g.card_mut(cheap).cost_change = 3;
    let me = leader(&g, P0);
    act(&mut g, Action::Activate { card: me, choice: 1 });
    let found = picks(&g);
    assert!(found.contains(&dear), "printed 4, costs 0 now: {:?}", g.decision().labels);
    assert!(!found.contains(&cheap), "printed 1, costs 4 now");
}

/// ST06-006 Tashigi: "[Activate: Main] You may rest this Character: Give up to 1 of your opponent's Characters
/// -2 cost during this turn." There is no [Once Per Turn]: active again, she may be used again.
#[test]
fn st06_006_has_no_once_per_turn() {
    let g = Scenario::new(set_db("1.46b"), ["OP17-039", "OP09-042"])
        .turn(3, P0)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .don(P0, 10, 0, 0)
        .field(P0, &["ST06-006"])
        .field(P1, &[FILLER])
        .build();
    let tashigi = uid(&g, P0, ZoneKind::Characters, "ST06-006");
    assert!(g.activatable().contains(&(tashigi, 0)));
    let mut g = g;
    g.card_mut(tashigi).used = 1;
    assert!(g.activatable().contains(&(tashigi, 0)), "used this turn, and still offered");
    let _ = P1;
}
