//! Reviewer: what a player's board shows while the OTHER player looks at cards of their own deck.
use optcg_cards::testing::set_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};
use optcg_play::board::build_board;

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const F: &str = "OP02-060";

fn act(g: &mut Game, a: Action) { g.apply(&a).unwrap_or_else(|e| panic!("{a:?}: {e}; {:?}", g.decision().labels)); }
fn picks(g: &Game) -> Vec<Uid> { g.decision().options.iter().filter_map(|a| if let Action::Pick(u) = *a { Some(u) } else { None }).collect() }

/// P0 plays Brook: P1 (the bot) puts 3 cards of its trash at the bottom, in an order P0 doesn't know. P1's
/// deck has 3 other cards. On P1's turn it plays a card that looks at 5: 2 of the 3 are among them.
#[test]
fn rv_the_other_players_look_shows_nothing_to_me() {
    let mut g = Scenario::new(set_db("1.46b"), ["OP17-039", "OP09-042"]).turn(3, P0)
        .deck(P0, &[F; 8]).deck(P1, &[F; 4]).life(P0, &[F; 2]).life(P1, &[F; 2])
        .don(P0, 10, 0, 0).don(P1, 10, 0, 0)
        .hand(P0, &["OP06-092"]).hand(P1, &["OP06-050"])
        .trash(P1, &["OP02-061", "OP02-062", "OP02-063"]).build();
    let b = uid(&g, P0, ZoneKind::Hand, "OP06-092");
    act(&mut g, Action::Deploy(b));
    let c = g.decision().options.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::V3Choice, choice: 1 })).unwrap();
    act(&mut g, c);
    for _ in 0..3 { let p = *picks(&g).last().unwrap(); act(&mut g, Action::Pick(p)); }
    act(&mut g, Action::EndTurn);
    for _ in 0..5 { if g.decision().actor == P1 && g.decision().options.contains(&Action::EndTurn) { break; } let a = g.decision().options[0]; act(&mut g, a); }
    let t = uid(&g, P1, ZoneKind::Hand, "OP06-050");
    act(&mut g, Action::Deploy(t));
    println!("the bot looks at {:?}", g.shown().iter().map(|&u| (g.db().def(g.card(u).card).name.clone(), g.card(u).known[0])).collect::<Vec<_>>());
    let names = |g: &Game| build_board(g, P0, false).tray.map(|t| (t.title, t.cards.iter().map(|c| c.name.clone()).collect::<Vec<_>>()));
    println!("my board's tray: {:?}", names(&g));
    let mut other = std::collections::BTreeSet::new();
    for s in 0..40 { other.insert(format!("{:?}", names(&g.seat_copy(P0, s)))); }
    println!("the trays of 40 copies as I see the game: {other:#?}");
    assert_eq!(other.len(), 1, "my tray depends on an order I can't know");
}
