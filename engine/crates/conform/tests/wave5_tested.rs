//! What counts as a use of the wave 5 cards on the tested list (checks 1.4 and 1.5): a Life card
//! taken or turned up as the price is never the use itself, and a step no button reaches is never
//! asked for.

use optcg_cards::CardDef;
use optcg_cards::testing::set_db;
use optcg_conform::tested::{counts, steps_to_see};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Action, ButtonKind, Game, Seat, ZoneKind};

const FILLER: &str = "OP02-060";
const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;

fn def(id: &str) -> CardDef {
    let db = set_db("1.46b");
    db.def(db.idx(id).unwrap_or_else(|| panic!("no card {id}"))).clone()
}

fn scenario(leaders: [&str; 2]) -> Scenario {
    let deck = [FILLER; 6];
    Scenario::new(set_db("1.46b"), leaders)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[FILLER, "OP02-061", "OP02-062"])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

/// The steps of ability `action` of `id` that acted while `g` ran `moves`.
fn acted_steps(g: &mut Game, id: &str, action: u8, moves: &[Action]) -> Vec<usize> {
    let card = g.db().idx(id).expect("the card");
    g.set_track_acts(true);
    for m in moves {
        g.apply(m).unwrap_or_else(|e| panic!("{m:?}: {e}"));
    }
    g.take_acted().iter().filter(|a| a.card == card && a.action == action).map(|a| usize::from(a.step)).collect()
}

/// OP07-110 York: "You may add 1 card from the top or bottom of your Life cards to your hand: K.O. up
/// to 1 of your opponent's Characters with a cost of 2 or less." On either branch, taking the Life
/// card and finding nothing to K.O. is a price paid, not a use; the K.O. is.
#[test]
fn taking_the_life_card_alone_is_not_using_york() {
    let york = def("OP07-110");
    for choice in [0, 1] {
        let mut g = scenario(["OP17-039", "OP09-042"]).hand(P0, &["OP07-110"]).build();
        let card = uid(&g, P0, ZoneKind::Hand, "OP07-110");
        let steps = acted_steps(&mut g, "OP07-110", 0, &[Action::Deploy(card), Action::Button { kind: ButtonKind::V3Choice, choice }]);
        assert!(!counts(&york.actions[0], |s| steps.contains(&s)), "branch {choice}: the take alone acted {steps:?}");
    }
    for choice in [0, 1] {
        let mut g = scenario(["OP17-039", "OP09-042"]).hand(P0, &["OP07-110"]).field(P1, &[FILLER]).build();
        let (card, victim) = (uid(&g, P0, ZoneKind::Hand, "OP07-110"), uid(&g, P1, ZoneKind::Characters, FILLER));
        let steps = acted_steps(
            &mut g,
            "OP07-110",
            0,
            &[Action::Deploy(card), Action::Button { kind: ButtonKind::V3Choice, choice }, Action::Pick(victim)],
        );
        assert!(counts(&york.actions[0], |s| steps.contains(&s)), "branch {choice}: the K.O. acted {steps:?}");
    }
}

/// OP17-101 Caribou: the choice has only the top button, so its bottom take (step 1) and the
/// power step after it (step 2) are reached by nothing and can't be asked for.
#[test]
fn a_step_no_button_reaches_is_not_asked_for() {
    let caribou = def("OP17-101");
    let seen = steps_to_see(&caribou);
    assert!(seen.contains(&(0, 4)), "the power step of the top branch: {seen:?}");
    assert!(!seen.contains(&(0, 1)) && !seen.contains(&(0, 2)), "nothing reaches the bottom branch: {seen:?}");
}

/// The nine cards that turn Life cards up as a price need the step after it to act.
#[test]
fn a_flip_alone_is_not_using_its_card() {
    for id in ["EB01-040", "EB02-060", "OP10-099", "OP11-022", "OP11-117", "OP13-114", "ST20-001"] {
        let card = def(id);
        for (n, action) in card.actions.iter().enumerate() {
            let Some(flip) = action.steps.iter().position(|s| s.effect.flip_top_life_up > 0) else { continue };
            assert!(!counts(action, |s| s <= flip), "{id} ability {n}: the flip alone");
            assert!(counts(action, |s| s > flip), "{id} ability {n}: the step after it");
        }
    }
    let pudding = def("OP08-058");
    let steps = steps_to_see(&pudding);
    assert!(steps.contains(&(0, 1)), "the step that flips and adds the DON!! is the one to see: {steps:?}");
    let mut g = scenario(["OP08-058", "OP09-042"]).don(P0, 10, 0, 0).build();
    let (me, them) = (uid(&g, P0, ZoneKind::Leader, "OP08-058"), uid(&g, P1, ZoneKind::Leader, "OP09-042"));
    let steps = acted_steps(&mut g, "OP08-058", 0, &[Action::Attack(me), Action::Pick(them)]);
    assert!(steps.is_empty(), "asked, not yet used: {steps:?}");
    let yes = g
        .decision()
        .options
        .iter()
        .copied()
        .find(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay, .. }))
        .expect("the question");
    let steps = acted_steps(&mut g, "OP08-058", 0, &[yes]);
    assert!(!counts(&pudding.actions[0], |s| steps.contains(&s)), "with the DON!! deck empty the flip is all that happened: {steps:?}");
}

/// A take that is the effect itself ("Then, add 1 card ...") acts: OP06-024 Ikaros takes the top Life
/// card even when there is no {Fish-Man} to play.
#[test]
fn a_take_that_is_the_effect_acts() {
    let ikaros = def("OP06-024");
    let mut g = scenario(["OP06-020", "OP09-042"]).hand(P0, &["OP06-024"]).build();
    let card = uid(&g, P0, ZoneKind::Hand, "OP06-024");
    let steps = acted_steps(
        &mut g,
        "OP06-024",
        0,
        &[Action::Deploy(card), Action::Button { kind: ButtonKind::SelectFriendlyTargets, choice: 0 }],
    );
    assert!(steps.contains(&1), "the take acted: {steps:?}");
    assert!(counts(&ikaros.actions[0], |s| steps.contains(&s)));
}
