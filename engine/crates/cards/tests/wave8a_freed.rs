//! The cards that wave 8a frees: every card that has all its pieces and uses one of the seventeen
//! (`effect.BuffCombatXPerPrevTargets`, `AddToLifeIsHidden`, `DealDamage`, `QueueUpEndOfTurnAction`, `EndCombat`;
//! `proc.LeaderColorCountOrMore`, `LeaderStrikeTypeRequired`, `YourCharacterMatchingTargetKOd`, `QueuedEndOfTurn`,
//! `PreTakeDamage`; `details.LessThanXAvailableDon`; `target.NotBlocker`; the five fields of `targetOverrides`).
//! With `WAVE8A_FREED=<file>` the ids are written there, one per line. They are the 24 of
//! `est/wave8a-cards.txt`; the held-back file keeps five of them off the lists.

use optcg_cards::testing::set_db;
use optcg_cards::v3::Action;
use optcg_cards::{CardIdx, DeckFormat, banned};

fn uses_a_wave8a_piece(a: &Action) -> bool {
    let p = &a.proc;
    p.leader_color_count_or_more > 0
        || !p.leader_strike_type_required.is_empty()
        || p.your_character_matching_target_k_od
        || p.queued_end_of_turn
        || p.pre_take_damage
        || a.steps.iter().any(|s| {
            let (e, d) = (&s.effect, &s.details);
            d.less_than_x_available_don > 0
                || e.buff_combat_x_per_prev_targets != 0
                || e.add_to_life_is_hidden
                || e.deal_damage
                || e.queue_up_end_of_turn_action > 0
                || e.end_combat
                || !s.target_overrides.is_empty()
                || s.targets.iter().any(|t| t.not_blocker)
        })
}

const WAVE: [&str; 24] = [
    "EB03-044", "EB03-055", "EB05-010", "EB05-052", "EB05-055", "OP06-006", "OP06-014", "OP06-106", "OP06-116",
    "OP11-054", "OP13-001", "OP13-066", "OP14-031", "OP14-103", "OP14-108", "OP16-119", "OP18-041", "P-051", "P-059",
    "ST07-001", "ST16-002", "ST32-001", "ST32-004", "ST32-005",
];

#[test]
fn the_seventeen_pieces_free_the_24_cards() {
    let db = set_db("1.46b");
    let (mut freed, mut standard) = (Vec::new(), Vec::new());
    for i in 0..db.len() {
        let def = db.def(CardIdx(u16::try_from(i).expect("few cards")));
        if def.unsupported.is_empty() && def.actions.iter().any(uses_a_wave8a_piece) {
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
    if let Ok(path) = std::env::var("WAVE8A_FREED") {
        std::fs::write(path, freed.join("\n")).expect("the list is written");
    }
    assert_eq!(freed, WAVE, "the cards of the 1.46b set that have all their pieces and use one of the seventeen");
    assert_eq!(standard.len(), 22, "of them, the Standard ones");
}

/// Check 1.2 and test 15: `targetOverrides` takes only the five fields ST32-001 needs. The seven other cards
/// whose overrides hold more stay refused, each for a field of its override.
#[test]
fn override_cards_stay_refused() {
    let db = set_db("1.46b");
    for id in ["EB02-059", "EB03-012", "EB06-055", "OP16-001", "P-118", "PRB02-017", "ST32-003"] {
        let def = db.def(db.idx(id).expect("in the set"));
        assert!(
            def.unsupported.iter().any(|s| s.starts_with("targetOverrides.")),
            "{id} lacks a field of its override: {:?}",
            def.unsupported
        );
    }
    let kinemon = db.def(db.idx("ST32-001").expect("in the set"));
    assert!(kinemon.unsupported.is_empty(), "{:?}", kinemon.unsupported);
}
