//! Wave 8a cases that need the table itself: a mark set by hand, an effect queued by hand, a seat copy.

use std::collections::BTreeSet;

use optcg_cards::testing::set_db;

use crate::actions::{Action, ButtonKind};
use crate::ids::{Seat, ZoneKind};
use crate::keywords::has_trigger;
use crate::state::Game;
use crate::testing::{Scenario, uid};

const FILLER: &str = "OP02-060";
const ROCKS: &str = "OP17-039";

fn button(kind: ButtonKind) -> Action {
    Action::Button { kind, choice: -1 }
}

/// P1's EB03-055 Nico Robin on the field, its "[On K.O.] You may deal 1 damage to your opponent" queued by
/// hand in P0's turn and said yes to. P0's Life is `life`, P0's deck `deck`.
fn robin_damage(life: &[&str], deck: &[&str]) -> Game {
    let mut g = Scenario::new(set_db("1.46b"), [ROCKS, ROCKS])
        .deck(Seat::P0, deck)
        .deck(Seat::P1, &[FILLER; 4])
        .life(Seat::P0, life)
        .field(Seat::P1, &["EB03-055"])
        .build();
    let robin = uid(&g, Seat::P1, ZoneKind::Characters, "EB03-055");
    g.card_mut(robin).banish = true;
    g.card_mut(robin).double_attack = true;
    g.queue_effect(robin, 1, Seat::P1);
    let mut ev = Vec::new();
    g.run_effects(&mut ev);
    g.decision = g.decide();
    g.apply(&button(ButtonKind::UseV3OnPlay)).expect("the yes is offered");
    g
}

/// Test 9: the damage of an effect knows no [Banish] and no [Double Attack], even on the card that deals it
/// (Q&A EB03-055: "No" to both): one Life card, to the hand.
#[test]
fn robin_on_ko_ignores_banish_and_double_attack() {
    let g = robin_damage(&[FILLER, FILLER, FILLER], &[FILLER; 4]);
    assert_eq!(g.zone_uids(Seat::P0, ZoneKind::Life).len(), 2, "one damage");
    assert_eq!(g.zone_uids(Seat::P0, ZoneKind::Hand).len(), 1, "to the hand");
    assert!(g.zone_uids(Seat::P0, ZoneKind::Trash).is_empty(), "nothing trashed");
}

/// The question of a [Trigger] that effect damage put in the hand names its card (the sim's order, Zach's ruling of
/// 2026-12-26), which the other seat doesn't know: a seat copy for that seat deals a card with a [Trigger] into its place
/// in the hand, never always the real one, and the copy's question asks about the card dealt there.
#[test]
fn a_seat_copy_hides_the_card_of_a_trigger_question() {
    let deck = ["OP16-119", "EB05-055", "OP16-119", FILLER, "EB05-055", FILLER];
    let g = robin_damage(&["EB05-052", FILLER], &deck);
    let card = g.trigger_chance().expect("the question is asked");
    assert_eq!(g.card(card).owner, Seat::P0);
    assert!(!g.card(card).known[Seat::P1.index()].identity);
    let place = g.zone_uids(Seat::P0, ZoneKind::Hand).iter().position(|&u| u == card).expect("in the hand");
    let mut dealt = BTreeSet::new();
    for seed in 0..40 {
        let c = g.seat_copy(Seat::P1, seed);
        let there = c.zone_uids(Seat::P0, ZoneKind::Hand)[place];
        assert_eq!(c.trigger_chance(), Some(there), "the copy asks about the card in that place");
        assert!(has_trigger(&c, there), "seed {seed}");
        assert!(c.decision().options.contains(&button(ButtonKind::TriggerOutOfOrder)));
        dealt.insert(c.card(there).card);
    }
    assert!(dealt.len() > 1, "every copy holds the real card: {dealt:?}");
}
