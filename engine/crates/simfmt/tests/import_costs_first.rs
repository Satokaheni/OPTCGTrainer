//! An imported table shows the power it lists. A passive that reads a cost on the other side, such
//! as OP17-095 Zoro's "a Character with a cost of 12 or more", must see every cost of both seats,
//! so every cost is set before the first power.

use optcg_cards::testing::real_db;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Action, Game, Seat, Uid, ZoneKind};
use optcg_simfmt::{export_state, import_table};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const ZORO: &str = "OP17-095";
const STRONGER: &str = "OP09-089";
const RODO: &str = "OP17-094";
/// Teach has the {Blackbeard Pirates} type Stronger's draw needs, and Luffy the {Elbaph} type Rodo's +12 needs.
const TEACH: &str = "OP09-081";
const ELBAPH: &str = "OP17-079";

fn act(g: &mut Game, a: Action) {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?} refused: {e}"));
}

/// Zoro and Stronger on `me`'s side, Rodo on the other. Rodo costs 13 under an {Elbaph} leader, so
/// Zoro has +3000; Stronger takes 2 off it this turn, so no Character costs 12 and Zoro is back at
/// 2000. Returns the game, Zoro and Rodo.
fn after_stronger(me: Seat, stronger_on_rodo: bool) -> (Game, Uid, Uid) {
    let opp = me.other();
    let leaders = if me == P0 { [TEACH, ELBAPH] } else { [ELBAPH, TEACH] };
    let mut g = Scenario::new(real_db(), leaders)
        .turn(3 + u32::from(me == P1), me)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .life(P0, &[FILLER])
        .life(P1, &[FILLER])
        .don(me, 10, 0, 0)
        .field(me, &[ZORO, STRONGER])
        .hand(me, &[FILLER])
        .field(opp, &[RODO])
        .build();
    let zoro = uid(&g, me, ZoneKind::Characters, ZORO);
    let stronger = uid(&g, me, ZoneKind::Characters, STRONGER);
    let pay = uid(&g, me, ZoneKind::Hand, FILLER);
    let rodo = uid(&g, opp, ZoneKind::Characters, RODO);
    if stronger_on_rodo {
        act(&mut g, Action::Activate { card: stronger, choice: 0 });
        act(&mut g, Action::Pick(pay));
        act(&mut g, Action::Pick(rodo));
    }
    (g, zoro, rodo)
}

#[test]
fn a_power_that_reads_a_cost_on_the_other_seat_is_set_after_both_costs() {
    for me in [P0, P1] {
        let (g, zoro, rodo) = after_stronger(me, true);
        assert_eq!((g.cost(rodo), g.power(zoro)), (11, 2000), "{me:?}: Stronger took 2 off 13");
        let back = import_table(optcg_core::import::card_db(&g).clone(), &export_state(&g), P0, 1)
            .expect("the table imports");
        assert_eq!(back.cost(rodo), g.cost(rodo), "{me:?}: Rodo's cost");
        assert_eq!(back.power(zoro), g.power(zoro), "{me:?}: Zoro's power");
    }
}

/// The near miss: with no cost change Rodo costs 13 and the imported Zoro keeps +3000.
#[test]
fn an_imported_power_keeps_the_bonus_while_a_character_costs_12() {
    for me in [P0, P1] {
        let (g, zoro, rodo) = after_stronger(me, false);
        assert_eq!((g.cost(rodo), g.power(zoro)), (13, 5000));
        let back = import_table(optcg_core::import::card_db(&g).clone(), &export_state(&g), P0, 1)
            .expect("the table imports");
        assert_eq!((back.cost(rodo), back.power(zoro)), (13, 5000), "{me:?}");
    }
}
