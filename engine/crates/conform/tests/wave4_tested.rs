//! What counts as a use of the wave 4 cards on the tested list: a passive [Banish] only by a hit, a
//! field buff only with a card to buff, a card put on top of the deck as a price never alone, and an
//! effect that moves nothing never as the step to see.

use optcg_cards::testing::set_db;
use optcg_cards::CardDef;
use optcg_conform::tested::{GameUses, counts, note_passives, steps_to_see};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Action, ButtonKind, Seat, ZoneKind};

const FILLER: &str = "OP02-060";

fn def(id: &str) -> CardDef {
    let db = set_db("1.46b");
    db.def(db.idx(id).unwrap_or_else(|| panic!("no card {id}"))).clone()
}

fn scenario(leaders: [&str; 2]) -> Scenario {
    let deck = [FILLER; 6];
    Scenario::new(set_db("1.46b"), leaders)
        .deck(Seat::P0, &deck)
        .deck(Seat::P1, &deck)
        .life(Seat::P1, &[FILLER, FILLER])
        .don(Seat::P0, 10, 0, 0)
        .don(Seat::P1, 10, 0, 0)
}

fn used(uses: &GameUses, id: &str, action: u8) -> bool {
    uses.get(id).is_some_and(|u| u.abilities.contains(&action))
}

/// OP06-057's last step puts the rest of the look on top of the deck, where it already lies: it
/// moves nothing, so no game needs to see it act. The step before, to the bottom, moves a card.
#[test]
fn a_step_that_puts_the_look_list_back_on_top_moves_nothing() {
    let seen = steps_to_see(&def("OP06-057"));
    assert!(!seen.contains(&(0, 6)), "{seen:?}");
    assert!(seen.contains(&(0, 5)), "{seen:?}");
}

/// ST17-005: "You may place 1 card from your hand at the top of your deck: Give up to 2 rested DON!!
/// cards ...". The card put on top is the price: an ability that stopped there has done nothing.
#[test]
fn placing_the_card_on_top_alone_is_not_using_the_ability() {
    let teach = def("ST17-005");
    let action = &teach.actions[0];
    assert!(!counts(action, |s| s == 0), "the price alone");
    assert!(counts(action, |s| s == 1), "the DON!! given");
}

/// A passive [Banish] in force isn't a use; the hit it banished is.
#[test]
fn a_passive_banish_is_used_by_a_hit() {
    let mut g = scenario(["OP17-039", "OP09-042"]).turn(3, Seat::P0).field(Seat::P0, &["OP17-024"]).build();
    let mut uses = GameUses::new();
    note_passives(&g, &mut uses);
    assert!(!used(&uses, "OP17-024", 0), "in force is not used");
    let gab = uid(&g, Seat::P0, ZoneKind::Characters, "OP17-024");
    let them = uid(&g, Seat::P1, ZoneKind::Leader, "OP09-042");
    g.set_track_acts(true);
    for a in [Action::Attack(gab), Action::Pick(them)] {
        g.apply(&a).expect("the attack goes on");
    }
    for kind in [ButtonKind::NoBlocker, ButtonKind::ResolveAttack] {
        g.apply(&Action::Button { kind, choice: -1 }).expect("the battle goes on");
    }
    let card = set_db("1.46b").idx("OP17-024").expect("Gab");
    let acted = g.take_acted();
    assert!(acted.iter().any(|a| a.card == card && a.action == 0 && a.step == 0), "{acted:?}");
}

/// A field buff in force with no card it buffs isn't a use. OP08-020 Drum Kingdom buffs {Drum Kingdom}
/// Characters in the opponent's turn.
#[test]
fn a_field_buff_is_used_only_with_a_card_to_buff() {
    for (with, counted) in [(&["OP08-020"][..], false), (&["OP08-020", "OP08-009"][..], true)] {
        let g = scenario(["OP17-039", "OP09-042"]).turn(4, Seat::P1).field(Seat::P0, with).build();
        let mut uses = GameUses::new();
        note_passives(&g, &mut uses);
        assert_eq!(used(&uses, "OP08-020", 0), counted, "{with:?}");
    }
}
