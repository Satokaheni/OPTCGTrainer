//! Repairs after the review of the new cards (sim 1.46b): the board shows a seat only the cards of
//! the other seat's look that it knows are there.

use optcg_cards::testing::set_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};
use optcg_play::board::build_board;

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";

fn act(g: &mut Game, a: Action) {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?}: {e}; offered {:?}", g.decision().labels));
}

fn picks(g: &Game) -> Vec<Uid> {
    g.decision().options.iter().filter_map(|a| if let Action::Pick(u) = *a { Some(u) } else { None }).collect()
}

fn tray(g: &Game, me: Seat) -> Option<(String, Vec<String>)> {
    build_board(g, me, false).tray.map(|t| (t.title, t.cards.iter().map(|c| c.name.clone()).collect()))
}

/// P1 plays `card` on its own turn, and the effect of it asks P1 something.
fn p1_plays(card: &str) -> Game {
    let mut g = Scenario::new(set_db("1.46b"), ["OP17-039", "OP09-042"])
        .turn(3, P1)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .life(P0, &[FILLER; 2])
        .life(P1, &[FILLER; 2])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .hand(P1, &[card])
        .build();
    let c = uid(&g, P1, ZoneKind::Hand, card);
    act(&mut g, Action::Deploy(c));
    g
}

#[test]
fn the_bot_looking_at_its_deck_puts_nothing_on_my_tray() {
    let g = p1_plays("OP06-050");
    assert_eq!(g.shown().len(), 5);
    assert_eq!(tray(&g, P0), None);
    assert_eq!(tray(&g, P1).map(|t| (t.0, t.1.len())), Some(("Cards you're looking at".to_owned(), 5)));
}

#[test]
fn a_card_the_bot_reveals_is_on_my_tray_as_shown_to_me() {
    let g = p1_plays("ST12-010");
    let shown = g.shown().to_vec();
    assert_eq!(shown.len(), 1);
    let name = g.db().def(g.card(shown[0]).card).name.clone();
    assert_eq!(tray(&g, P0), Some(("Cards shown to you".to_owned(), vec![name.clone()])));
    assert_eq!(tray(&g, P1), Some(("Cards you're looking at".to_owned(), vec![name])));
}

/// P0 plays OP06-092 Brook, so that P1 puts 3 cards of its trash at the bottom of its deck, in an
/// order P0 can't know. P1 then plays a card that looks at 5: 2 of the 3 are among them.
#[test]
fn cards_i_know_by_name_but_not_by_place_stay_off_my_tray_in_every_copy_of_the_game() {
    let mut g = Scenario::new(set_db("1.46b"), ["OP17-039", "OP09-042"])
        .turn(3, P0)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 4])
        .life(P0, &[FILLER; 2])
        .life(P1, &[FILLER; 2])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .hand(P0, &["OP06-092"])
        .hand(P1, &["OP06-050"])
        .trash(P1, &["OP02-061", "OP02-062", "OP02-063"])
        .build();
    let brook = uid(&g, P0, ZoneKind::Hand, "OP06-092");
    act(&mut g, Action::Deploy(brook));
    let second = g.decision().options.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::V3Choice, choice: 1 })).expect("the second choice");
    act(&mut g, second);
    while g.effect().is_some() {
        let p = *picks(&g).last().expect("a card to place");
        act(&mut g, Action::Pick(p));
    }
    act(&mut g, Action::EndTurn);
    for _ in 0..6 {
        if g.decision().actor == P1 && g.decision().options.contains(&Action::EndTurn) {
            break;
        }
        let a = g.decision().options[0];
        act(&mut g, a);
    }
    let tashigi = uid(&g, P1, ZoneKind::Hand, "OP06-050");
    act(&mut g, Action::Deploy(tashigi));
    assert_eq!(tray(&g, P0), None);
    for seed in 0..40 {
        assert_eq!(tray(&g.seat_copy(P0, seed), P0), None, "seed {seed}");
        assert_eq!(build_board(&g.seat_copy(P0, seed), P0, false), build_board(&g, P0, false), "seed {seed}");
    }
}
