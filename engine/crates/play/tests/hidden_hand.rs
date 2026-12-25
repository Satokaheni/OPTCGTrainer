//! The reviewer's two leaks on Zach's own board (P0 = Zach, P1 = the bot), with the board as the
//! test: what the board shows of the bot's hand must not depend on which of two like cards it played
//! or drew.
use optcg_cards::testing::set_db;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Action, Game, Seat, Uid, ZoneKind};
use optcg_play::board::build_board;
const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const F: &str = "OP02-060";
fn hand(g: &Game) -> Vec<String> { build_board(g, P0, false).opp.hand.iter().map(|b| g.db().def(b.card).id.clone()).collect() }
fn go(g: &mut Game, a: Action) { g.apply(&a).unwrap_or_else(|e| panic!("{a:?}: {e}; offered {:?} {:?}", g.decision().options, g.decision().labels)); }
fn finish(g: &mut Game, until: impl Fn(&Game) -> bool) {
    for _ in 0..30 {
        if until(g) { return }
        let d = g.decision();
        let i = d.labels.iter().position(|l| l.contains("Done choosing") || l.contains("Don't") || l.contains("Keep") || l.contains("Add ") || l.contains("No ")).unwrap_or(0);
        let a = d.options[i]; println!("   ({:?} {})", d.actor, d.labels[i]); go(g, a);
    }
    panic!("not reached: {:?}", g.decision().labels);
}
fn main_of(s: Seat) -> impl Fn(&Game) -> bool { move |g| g.effect().is_none() && g.turn_player() == s && g.decision().actor == s && g.decision().options.contains(&Action::EndTurn) }

#[test]
fn a_full_field_gives_away_no_second_copy() {
    for returned in [true, false] {
        let x = "OP10-052";
        let mut g = Scenario::new(set_db("1.46b"), ["OP09-042", "OP17-039"]).turn(5, P0)
            .deck(P0, &[F; 10]).deck(P1, &[F; 10]).life(P0, &[F; 3]).life(P1, &[F; 3]).don(P0, 10, 0, 0).don(P1, 10, 0, 0)
            .hand(P0, &["ST03-009"]).field(P1, &[x, F, F, F, F]).hand(P1, &[x, F]).build();
        let (back, old) = (uid(&g, P1, ZoneKind::Characters, x), uid(&g, P1, ZoneKind::Hand, x));
        let st = uid(&g, P0, ZoneKind::Hand, "ST03-009");
        go(&mut g, Action::Deploy(st));
        finish(&mut g, |g| g.decision().options.contains(&Action::Pick(back)));
        go(&mut g, Action::Pick(back));
        finish(&mut g, main_of(P0));
        println!("returned={returned}: after my return, the bot's hand as I see it: {:?} of {}", hand(&g), g.zone(P1, ZoneKind::Hand).len());
        go(&mut g, Action::EndTurn);
        finish(&mut g, main_of(P1));
        let f = uid(&g, P1, ZoneKind::Hand, F);
        go(&mut g, Action::Deploy(f));
        finish(&mut g, main_of(P1));
        let who: Uid = if returned { back } else { old };
        go(&mut g, Action::Deploy(who));
        println!("   revealed, room to make: {:?}", hand(&g));
        let a = g.decision().options[0]; go(&mut g, a);
        finish(&mut g, main_of(P1));
        println!("   after it played one {x} (the copy that came back: {returned}): I see {:?} of {}", hand(&g), g.zone(P1, ZoneKind::Hand).len());
        assert_eq!(hand(&g), Vec::<String>::new(), "returned={returned}: the board must not tell which copy went");
    }
}
#[test]
fn a_card_known_by_name_only_does_not_show_when_it_is_drawn() {
    for x_on_top in [true, false] {
        let x = "OP10-052";
        let mut g = Scenario::new(set_db("1.46b"), ["OP09-042", "OP09-042"]).turn(5, P0)
            .deck(P0, &[F; 10]).deck(P1, [F, "OP09-051", "OP09-043"].as_slice()).life(P0, &[F; 3]).life(P1, &[F; 3]).don(P0, 10, 0, 0).don(P1, 10, 0, 0)
            .hand(P0, &["OP17-046"]).field(P1, &[x]).hand(P1, &["ST17-003"]).build();
        let xu = uid(&g, P1, ZoneKind::Characters, x);
        let st = uid(&g, P0, ZoneKind::Hand, "OP17-046");
        go(&mut g, Action::Deploy(st));
        finish(&mut g, |g| g.decision().options.contains(&Action::Pick(xu)));
        go(&mut g, Action::Pick(xu));
        finish(&mut g, main_of(P0));
        go(&mut g, Action::EndTurn);
        finish(&mut g, main_of(P1));
        let b = uid(&g, P1, ZoneKind::Hand, "ST17-003");
        go(&mut g, Action::Deploy(b));
        finish(&mut g, |g| g.arranging(P1).is_some());
        let left = g.arranging(P1).unwrap().0;
        let first = if x_on_top { xu } else { *left.iter().find(|&&u| u != xu).unwrap() };
        go(&mut g, Action::Pick(first));
        finish(&mut g, main_of(P1));
        println!("x_on_top={x_on_top}: the bot put {} cards back in an order I can't see; known {:?}", left.len(), g.card(xu).known[0]);
        go(&mut g, Action::EndTurn);
        finish(&mut g, main_of(P0));
        go(&mut g, Action::EndTurn);
        finish(&mut g, main_of(P1));
        println!("   the bot drew; I see {:?} of {}", hand(&g), g.zone(P1, ZoneKind::Hand).len());
        assert_eq!(hand(&g), Vec::<String>::new(), "x_on_top={x_on_top}: the board must not tell the hidden order");
    }
}
