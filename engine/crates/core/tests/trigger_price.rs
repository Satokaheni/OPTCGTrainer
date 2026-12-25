//! A [Trigger] whose price ("You may trash 1 card from your hand:", "You may return 1 of your Characters ...:")
//! can't be paid, in the generic shape of the data and in OP07-055's and OP10-113's, which a by-text line gives
//! that shape.
use optcg_cards::testing::set_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const YAMA: &str = "EB01-018";

/// P1 attacks P0's Leader and the Life card is `id`: what P0 is asked, with `own` Characters and `hand` cards.
fn at_the_trigger(id: &str, own: usize, hand: usize) -> Game {
    let mut g = Scenario::new(set_db("1.46b"), ["OP17-039", "OP09-042"])
        .turn(4, P1)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .life(P0, &[id, FILLER, FILLER])
        .life(P1, &[FILLER; 2])
        .hand(P0, &vec![FILLER; hand])
        .field(P0, &vec![FILLER; own])
        .field(P1, &[YAMA, FILLER])
        .don(P0, 3, 0, 7)
        .build();
    let attacker = uid(&g, P1, ZoneKind::Characters, YAMA);
    let me = g.zone(P0, ZoneKind::Leader)[0].0;
    for a in [Action::Attack(attacker), Action::Pick(me), Action::Button { kind: ButtonKind::NoBlocker, choice: -1 }, Action::Button { kind: ButtonKind::ResolveAttack, choice: -1 }] {
        g.apply(&a).unwrap_or_else(|e| panic!("{a:?}: {e}"));
    }
    g
}

fn trigger_button(g: &Game) -> Option<Action> {
    g.decision().options.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::Trigger, .. }))
}

/// What the question after "Activate the [Trigger]" offers.
fn asked(id: &str, own: usize, hand: usize) -> (bool, Vec<String>) {
    let mut g = at_the_trigger(id, own, hand);
    let Some(t) = trigger_button(&g) else { return (false, Vec::new()) };
    g.apply(&t).expect("the [Trigger] starts");
    (true, g.decision().labels.clone())
}

/// A [Trigger] whose price can't be paid is offered and then asks only whether to go on ("Don't use it"):
/// the same for the generic cards of the data (EB03-054, OP08-104) and for OP07-055 and OP10-113, whose
/// by-text lines give them the same shape. With the price payable the cards to pay with are listed too.
#[test]
fn a_trigger_whose_price_cant_be_paid_asks_only_for_the_way_out_whichever_the_card() {
    for (id, own, hand) in [("EB03-054", 0, 0), ("OP08-104", 0, 0), ("OP10-113", 0, 0), ("OP07-055", 0, 0)] {
        let (offered, labels) = asked(id, own, hand);
        assert!(offered, "{id}: the card is revealed and its [Trigger] is offered");
        assert_eq!(labels, ["Don't use it"], "{id}");
    }
    for (id, own, hand) in [("EB03-054", 0, 1), ("OP08-104", 0, 1), ("OP10-113", 0, 1), ("OP07-055", 1, 0)] {
        let (_, labels) = asked(id, own, hand);
        assert!(labels.len() == 2 && labels[0] == "Don't use it", "{id}: {labels:?}");
    }
}

/// Taking the way out ends the effect: the [Trigger] card is trashed (CR 10-1-5-3), not added to the hand.
#[test]
fn the_way_out_of_an_unpayable_trigger_price_ends_the_effect_with_the_card_in_the_trash() {
    for id in ["OP10-113", "OP07-055", "EB03-054"] {
        let mut g = at_the_trigger(id, 0, 0);
        let card = uid(&g, P0, ZoneKind::Life, id);
        let t = trigger_button(&g).expect("offered");
        g.apply(&t).unwrap();
        let out = g.decision().options[0];
        g.apply(&out).unwrap();
        assert!(g.zone(P0, ZoneKind::Trash).iter().any(|x| x.0 == card), "{id}: trashed");
        assert!(g.zone(P0, ZoneKind::Hand).is_empty(), "{id}: not added to the hand");
    }
}
