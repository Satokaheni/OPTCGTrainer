//! The cards that wave 4 frees: every card that has all its pieces and uses one of the ten pieces
//! (`effect.Banish`, `SendToDeckTop`, `ChangeCostToOppEnd`, `BecomeDefenderCharacter`,
//! `AllyFieldCostChange`, `CantRest`, `FieldPowerBuff`; `proc.TrashXOrMore`, `AllyCostOrMore`,
//! `LifeXOrMore`). With `WAVE4_FREED=<file>` the ids are written there, one per line. The 70 are
//! the ones the pieces were built for, 68 of them legal in Standard.

use optcg_cards::testing::set_db;
use optcg_cards::v3::Action;
use optcg_cards::{CardIdx, DeckFormat, banned};

fn uses_a_wave4_piece(a: &Action) -> bool {
    let p = &a.proc;
    p.trash_x_or_more > 0
        || p.ally_cost_or_more > 0
        || p.life_x_or_more > 0
        || a.steps.iter().any(|s| {
            let e = &s.effect;
            e.banish
                || e.send_to_deck_top
                || e.change_cost_to_opp_end != 0
                || e.become_defender_character
                || e.ally_field_cost_change != 0
                || e.cant_rest
                || e.field_power_buff != 0
        })
}

#[test]
fn the_ten_pieces_free_70_cards() {
    let db = set_db("1.46b");
    let (mut freed, mut standard) = (Vec::new(), Vec::new());
    for i in 0..db.len() {
        let def = db.def(CardIdx(u16::try_from(i).expect("few cards")));
        if def.unsupported.is_empty() && !def.legacy && def.actions.iter().any(uses_a_wave4_piece) {
            freed.push(def.id.clone());
            if !banned(def, DeckFormat::Standard, &db) {
                standard.push(def.id.clone());
            }
        }
    }
    freed.sort();
    freed.dedup();
    standard.sort();
    standard.dedup();
    if let Ok(path) = std::env::var("WAVE4_FREED") {
        std::fs::write(path, freed.join("\n")).expect("the list is written");
    }
    assert_eq!(freed.len(), 86, "the cards of the 1.46b set that have all their pieces and use one of the ten (70 before wave 5 freed 6 that need one of its pieces too, wave 6 2 more, the cards by their text 1 more, wave 7 6 more, and wave 8a 1 more)");
    assert_eq!(standard.len(), 83, "of them, the Standard ones (68 before wave 5 freed 5 more that need one of its pieces too, wave 6 2 more, the cards by their text 1 more, wave 7 6 more, and wave 8a 1 more)");
    for leader in ["OP08-002", "OP09-062", "OP13-004", "OP14-060", "OP16-080", "ST10-003", "ST14-001", "ST22-001"] {
        assert!(freed.iter().any(|f| f == leader), "{leader} has every piece");
    }
}
