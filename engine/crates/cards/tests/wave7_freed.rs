//! The cards that wave 7 frees: every card that has all its pieces and uses one of the twenty-two
//! (`details.SelfRestedCharacters`, `OppPowerXOrMore`, `CanUseOnPlays`, `FacedownLife`, `AllyCostOrMore`;
//! `proc.SelfRestedCharacters`, `PreAllyOriginalPowerOrLower`, `CostZeroOrXOrMoreExists`, `CostZeroExists`,
//! `DonXLessThanOpp`, `DonXOrLess`, `OnRest`, `PowerXOrMore`, `HandXOrMore`; `target.OverrideUITargetCount`,
//! `OnlyStrikeTypes`, `PowerZero`; `effect.LoseBlocker`, `OptionalReturnDon`, `BuffPowerToOwnersEnd`,
//! `TrashOppLife`, `Unblockable`; the five cards that follow their print there read `ByTextOppCostZeroExists` and
//! `ByTextPowerIsZero` instead of two of them). With `WAVE7_FREED=<file>` the ids are written there, one per line. The 131
//! are the ones the pieces were built for, 124 of them legal in Standard, one of them a Leader.

use optcg_cards::testing::set_db;
use optcg_cards::v3::Action;
use optcg_cards::{CardIdx, DeckFormat, banned};

fn uses_a_wave7_piece(a: &Action) -> bool {
    let p = &a.proc;
    p.self_rested_characters > 0
        || p.pre_ally_original_power_or_lower > 0
        || p.cost_zero_or_x_or_more_exists > 0
        || p.cost_zero_exists
        || p.by_text_opp_cost_zero_exists
        || p.don_x_less_than_opp > 0
        || p.don_x_or_less > 0
        || p.on_rest
        || p.power_x_or_more > 0
        || p.hand_x_or_more > 0
        || a.steps.iter().any(|s| {
            let (e, d) = (&s.effect, &s.details);
            d.self_rested_characters > 0
                || d.opp_power_x_or_more > 0
                || d.can_use_on_plays
                || d.facedown_life > 0
                || d.ally_cost_or_more > 0
                || e.lose_blocker
                || e.optional_return_don
                || e.buff_power_to_owners_end != 0
                || e.trash_opp_life > 0
                || e.unblockable
                || s.targets.iter().any(|t| t.override_ui_target_count > 0 || !t.only_strike_types.is_empty() || t.power_zero || t.by_text_power_is_zero)
        })
}

#[test]
fn the_twenty_two_pieces_free_131_cards() {
    let db = set_db("1.46b");
    let (mut freed, mut standard) = (Vec::new(), Vec::new());
    for i in 0..db.len() {
        let def = db.def(CardIdx(u16::try_from(i).expect("few cards")));
        if def.unsupported.is_empty() && def.actions.iter().any(uses_a_wave7_piece) {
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
    if let Ok(path) = std::env::var("WAVE7_FREED") {
        std::fs::write(path, freed.join("\n")).expect("the list is written");
    }
    assert_eq!(freed.len(), 134, "the cards of the 1.46b set that have all their pieces and use one of the twenty-two (131 when the wave was built, wave 8a freed 3 that need one of its pieces too)");
    assert_eq!(standard.len(), 127, "of them, the Standard ones (124 before wave 8a)");
    assert!(freed.iter().any(|f| f == "ST04-001"), "the Leader ST04-001 has every piece");
}
