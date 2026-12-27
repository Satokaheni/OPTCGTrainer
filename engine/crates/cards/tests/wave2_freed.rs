//! The cards that wave 2 frees: every card that has all its pieces and uses one of the eleven pieces
//! (`Activate`, `DonMinus`, `GainActiveDon`, `Freeze`, `GainRush`, `Heal`, `proc.EndOfTurn`,
//! `proc.MyDonIsReturned`, `target.AttachedDon`, `target.DonAreaCard`, `target.StageCard`). With
//! `WAVE2_FREED=<file>` the ids are written there, one per line.

use optcg_cards::testing::set_db;
use optcg_cards::v3::Action;
use optcg_cards::CardIdx;

fn uses_a_wave2_piece(a: &Action) -> bool {
    a.proc.end_of_turn
        || a.proc.my_don_is_returned
        || a.steps.iter().any(|s| {
            let e = &s.effect;
            e.activate
                || e.don_minus > 0
                || e.gain_active_don > 0
                || e.freeze
                || e.gain_rush
                || e.heal > 0
                || s.targets.iter().any(|t| t.stage_card || t.don_area_card || t.attached_don)
        })
}

#[test]
fn the_eleven_pieces_free_a_known_number_of_cards() {
    let db = set_db("1.46b");
    let mut freed = Vec::new();
    for i in 0..db.len() {
        let def = db.def(CardIdx(u16::try_from(i).expect("few cards")));
        if def.unsupported.is_empty() && !def.legacy && def.actions.iter().any(uses_a_wave2_piece) {
            freed.push(def.id.clone());
        }
    }
    freed.sort();
    freed.dedup();
    if let Ok(path) = std::env::var("WAVE2_FREED") {
        std::fs::write(path, freed.join("\n")).expect("the list is written");
    }
    assert_eq!(
        freed.len(),
        381,
        "the cards of the 1.46b set that have all their pieces and use one of the eleven (257 before wave 3 freed 31 that need one of its pieces too, wave 4 12 more, wave 5 20 more, wave 6 19 more, wave 7 35 more, and wave 8a 7 more)"
    );
    for leader in ["EB01-021", "OP06-042", "OP08-057", "OP11-021", "OP14-080", "OP16-060", "OP17-020", "OP17-058", "OP18-022", "OP18-079", "ST12-001"] {
        assert!(freed.iter().any(|f| f == leader), "{leader} has every piece");
    }
}
