//! The cards that wave 6 frees: every card that has all its pieces and uses one of the fourteen
//! (`effect.DoubleAttack`, `SendToBottomLife`, `TrashTopLife`, `GainCanAttackActive`;
//! `proc.NameInYourDeploy`, `PreKO`, `SelfAttachedDon`, `OnKOEffectOnly`;
//! `details.CategoryInPlayRequired`, `FieldIsOnlyCategory`, `LeaderColorCountOrMore`,
//! `CharacterCostXOrMore`; `target.OriginalPowerXOrMore`). With `WAVE6_FREED=<file>` the ids are written
//! there, one per line. The 103 are the ones the pieces were built for, 96 of them legal in Standard,
//! five of them Leaders.

use optcg_cards::testing::set_db;
use optcg_cards::v3::Action;
use optcg_cards::{CardIdx, DeckFormat, banned};

fn uses_a_wave6_piece(a: &Action) -> bool {
    let p = &a.proc;
    p.pre_ko
        || p.on_ko_effect_only
        || !p.name_in_your_deploy.is_empty()
        || p.self_attached_don > 0
        || a.steps.iter().any(|s| {
            let (e, d) = (&s.effect, &s.details);
            e.double_attack
                || e.send_to_bottom_life
                || e.trash_top_life
                || e.gain_can_attack_active
                || !d.category_in_play_required.is_empty()
                || !d.field_is_only_category.is_empty()
                || d.leader_color_count_or_more > 0
                || d.character_cost_x_or_more > 0
                || s.targets.iter().any(|t| t.original_power_x_or_more > 0)
        })
}

#[test]
fn the_fourteen_pieces_free_103_cards() {
    let db = set_db("1.46b");
    let (mut freed, mut standard) = (Vec::new(), Vec::new());
    for i in 0..db.len() {
        let def = db.def(CardIdx(u16::try_from(i).expect("few cards")));
        if def.unsupported.is_empty() && def.actions.iter().any(uses_a_wave6_piece) {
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
    if let Ok(path) = std::env::var("WAVE6_FREED") {
        std::fs::write(path, freed.join("\n")).expect("the list is written");
    }
    assert_eq!(freed.len(), 110, "the cards of the 1.46b set that have all their pieces and use one of the fourteen (103 when the wave was built, wave 7 freed 3 that need one of its pieces too, wave 8a 4)");
    assert_eq!(standard.len(), 102, "of them, the Standard ones (98 before wave 8a)");
    for leader in ["EB02-010", "OP06-022", "OP07-059", "OP08-021", "P-163"] {
        assert!(freed.iter().any(|f| f == leader), "{leader} has every piece");
    }
}
