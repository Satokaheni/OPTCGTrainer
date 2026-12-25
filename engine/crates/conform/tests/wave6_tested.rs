//! What counts as a use of the wave 6 cards on the tested list (check 1.11): a Life card trashed as
//! the price is never the use, a Life card trashed as the effect is, a [Double Attack] is used when its
//! second damage is dealt, and a replacement whose only step trashes a Life card is a timing.

use optcg_cards::CardDef;
use optcg_cards::testing::set_db;
use optcg_conform::tested::counts;
use optcg_core::effects::order::effect_is_timing;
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
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &["OP02-061", "OP02-062"])
        .life(P1, &["OP02-063", "OP02-062", "OP02-061"])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

fn acted_steps(g: &mut Game, id: &str, action: u8, moves: &[Action]) -> Vec<usize> {
    let card = g.db().idx(id).expect("the card");
    g.set_track_acts(true);
    for m in moves {
        g.apply(m).unwrap_or_else(|e| panic!("{m:?}: {e}"));
    }
    g.take_acted().iter().filter(|a| a.card == card && a.action == action).map(|a| usize::from(a.step)).collect()
}

/// EB03-054 Nico Robin: "You may trash 1 card from the top of your Life cards: Add up to 1 card from the top of
/// your deck to the top of your Life cards." The trash is the price (the step is `Required` and asks), the
/// Life card added is the use.
#[test]
fn trashing_the_life_card_alone_is_not_using_robin() {
    let robin = def("EB03-054");
    let mut g = scenario(["OP17-039", "OP09-042"]).hand(P0, &["EB03-054"]).build();
    let card = uid(&g, P0, ZoneKind::Hand, "EB03-054");
    let used = Action::Button { kind: ButtonKind::UseV3OnPlay, choice: -1 };
    let steps = acted_steps(&mut g, "EB03-054", 0, &[Action::Deploy(card), used]);
    assert!(!counts(&robin.actions[0], |s| steps.contains(&s)), "the price alone acted {steps:?}");
    let steps = acted_steps(&mut g, "EB03-054", 0, &[Action::Button { kind: ButtonKind::V3Choice, choice: 1 }]);
    assert!(counts(&robin.actions[0], |s| steps.contains(&s)), "the Life card added acted {steps:?}");
}

/// ST20-002 Cracker: "If this Character would be K.O.'d by an effect, you may trash 1 card from the top of your
/// Life cards instead." The trash is the replacement's price, so the replacement is a timing: it counts when it
/// replaced a move (the engine notes `REPLACED`, and the last step).
#[test]
fn cracker_is_a_timing_and_counts_when_it_replaced_a_move() {
    let cracker = def("ST20-002");
    assert!(effect_is_timing(&cracker.actions[0]));
    assert!(counts(&cracker.actions[0], |s| s == usize::from(optcg_core::effects::order::REPLACED)));
    assert!(!counts(&cracker.actions[0], |_| false));
}

/// OP15-116 Gum-Gum Golden Rifle: "If your Leader has the {Straw Hat Crew} type, trash 1 card from the top of your
/// Life cards. Then, add up to 1 card ..." The trash is the effect: it acts, and counts.
#[test]
fn the_trash_of_a_then_clause_is_the_use() {
    let rifle = def("OP15-116");
    let mut g = scenario(["EB02-010", "OP09-042"]).hand(P0, &["OP15-116"]).build();
    let event = uid(&g, P0, ZoneKind::Hand, "OP15-116");
    let steps = acted_steps(&mut g, "OP15-116", 0, &[Action::Activate { card: event, choice: 0 }]);
    assert!(steps.contains(&2), "the trash step acted: {steps:?}");
    assert!(counts(&rifle.actions[0], |s| steps.contains(&s)));
}

/// A [Double Attack] in force is not a use; the engine notes the passive when its second damage is dealt.
#[test]
fn a_double_attack_counts_when_its_second_damage_is_dealt_and_not_when_it_stands_in_force() {
    let doberman = def("OP18-106");
    let mut g = scenario(["OP17-039", "OP09-042"]).field(P0, &["OP18-106"]).build();
    let (hitter, them) = (uid(&g, P0, ZoneKind::Characters, "OP18-106"), uid(&g, P1, ZoneKind::Leader, "OP09-042"));
    let mut notes = optcg_conform::tested::GameUses::new();
    optcg_conform::tested::note_passives(&g, &mut notes);
    assert!(notes.get("OP18-106").is_none_or(|u| u.abilities.is_empty()), "in force alone: {notes:?}");
    let steps = acted_steps(
        &mut g,
        "OP18-106",
        0,
        &[
            Action::Attack(hitter),
            Action::Pick(them),
            Action::Button { kind: ButtonKind::NoBlocker, choice: -1 },
            Action::Button { kind: ButtonKind::ResolveAttack, choice: -1 },
        ],
    );
    assert!(counts(&doberman.actions[0], |s| steps.contains(&s)), "two damages: {steps:?}");
}
