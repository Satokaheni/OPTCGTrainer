//! The two read-only calls the screen builds on: what a seat may see of the effect that is
//! resolving. The scenario is the one of `cards_buggy.rs`'s OP09-056 test.

use optcg_cards::testing::real_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
/// Mohji, a vanilla cost-1 Character that is neither {Cross Guild} nor "Baroque Works".
const FILLER: &str = "OP02-060";

fn base() -> Scenario {
    let deck = [FILLER; 8];
    Scenario::new(real_db(), ["OP09-042", "OP17-039"])
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .don(P0, 10, 0, 0)
}

fn act(g: &mut Game, a: Action) {
    g.apply(&a)
        .unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
}

fn deck_uids(g: &Game, seat: Seat) -> Vec<Uid> {
    g.zone(seat, ZoneKind::Deck)
        .into_iter()
        .map(|(u, _)| u)
        .collect()
}

fn finalize() -> Action {
    Action::Button {
        kind: ButtonKind::FinalizeTopDeck,
        choice: -1,
    }
}

#[test]
fn shown_to_lists_the_look_for_the_looker_only() {
    let deck = [
        FILLER, "OP02-053", "OP16-056", "EB05-021", FILLER, FILLER, FILLER,
    ];
    let mut g = base().hand(P0, &["OP09-056"]).deck(P0, &deck).build();
    let mr3 = uid(&g, P0, ZoneKind::Hand, "OP09-056");
    let look: Vec<Uid> = deck_uids(&g, P0)[..4].to_vec();
    assert!(g.shown_to(P0).is_empty(), "nothing is being looked at yet");

    act(&mut g, Action::Deploy(mr3));
    assert_eq!(g.shown_to(P0), look, "the four former top cards, in order");
    assert!(g.shown_to(P1).is_empty(), "the other seat saw none of them");

    // Take one into hand, then place the rest: the list shrinks to the cards still to arrange.
    act(&mut g, Action::Pick(look[3]));
    assert_eq!(g.shown_to(P0), look[..3]);
    act(&mut g, Action::Pick(look[2]));
    assert_eq!(
        g.shown_to(P0),
        look[..2],
        "the cards left to place, in look order"
    );
    assert!(g.shown_to(P1).is_empty());
    act(&mut g, finalize());
    assert!(g.shown_to(P0).is_empty(), "every card is placed");
    assert!(g.shown_to(P1).is_empty());
}

#[test]
fn resolving_for_names_the_source_once_known() {
    let mut g = base()
        .hand(P0, &["OP09-056"])
        .deck(P0, &[FILLER, "OP02-053", "OP16-056", "EB05-021", FILLER])
        .build();
    let mr3 = uid(&g, P0, ZoneKind::Hand, "OP09-056");
    assert_eq!(g.resolving_for(P0), None, "no effect before the play");
    assert_eq!(g.resolving_for(P1), None);

    act(&mut g, Action::Deploy(mr3));
    assert_eq!(g.resolving_for(P0), Some(mr3));
    assert_eq!(
        g.resolving_for(P1),
        Some(mr3),
        "it was played face up, so both seats know it"
    );
}
