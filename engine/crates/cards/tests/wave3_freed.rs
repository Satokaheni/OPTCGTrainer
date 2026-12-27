//! The cards that wave 3 frees: every card that has all its pieces and uses one of the eleven pieces
//! (`effect.Rush`, `RevealCard`, `BuffPowerToOppEnd`; `target.OriginalPowerXOrLess`,
//! `RequirePreviousTargets`, `PowerXOrMore`, `HasTrigger`, `NotSelf`, `NameOverrides`;
//! `details.DonXOrMore`, `LessOrEqDon`). With `WAVE3_FREED=<file>` the ids are written there, one
//! per line. The 171 are the ones that Standard allows.

use optcg_cards::testing::set_db;
use optcg_cards::v3::Action;
use optcg_cards::{CardIdx, DeckFormat, banned};

fn uses_a_wave3_piece(a: &Action) -> bool {
    a.steps.iter().any(|s| {
        let e = &s.effect;
        let d = &s.details;
        e.rush
            || e.reveal_card
            || e.buff_power_to_opp_end != 0
            || d.don_x_or_more > 0
            || d.less_or_eq_don
            || s.targets.iter().any(|t| {
                t.original_power_x_or_less > 0
                    || t.require_previous_targets
                    || t.power_x_or_more > 0
                    || t.has_trigger
                    || t.not_self
                    || !t.name_overrides.is_empty()
            })
    })
}

#[test]
fn the_eleven_pieces_free_a_known_number_of_cards() {
    let db = set_db("1.46b");
    let mut freed = Vec::new();
    for i in 0..db.len() {
        let def = db.def(CardIdx(u16::try_from(i).expect("few cards")));
        if def.unsupported.is_empty() && !def.legacy && def.actions.iter().any(uses_a_wave3_piece) && !banned(def, DeckFormat::Standard, &db) {
            freed.push(def.id.clone());
        }
    }
    freed.sort();
    freed.dedup();
    if let Ok(path) = std::env::var("WAVE3_FREED") {
        std::fs::write(path, freed.join("\n")).expect("the list is written");
    }
    assert_eq!(freed.len(), 235, "the Standard cards of the 1.46b set that have all their pieces and use one of the eleven (171 before wave 4 freed 14 that need one of its pieces too, wave 5 13 more, wave 6 18 more, wave 7 16 more, and wave 8a 3 more)");
    for leader in ["OP12-001", "OP14-040", "P-086"] {
        assert!(freed.iter().any(|f| f == leader), "{leader} has every piece");
    }
}
