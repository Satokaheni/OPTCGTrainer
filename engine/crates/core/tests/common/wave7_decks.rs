//! Decks for the twin tests that are full of the cards wave 7 freed (the twenty-two pieces of
//! `wave7_freed.rs`), wave 6 (the fourteen pieces of `wave6_freed.rs`) and the cards wave 5 freed (its ten Life pieces), with the cards that make like
//! copies, from every card the engine plays that isn't held back. One file, used by `twin_like.rs` and
//! (through its path) by `play/tests/twin_board.rs`, as `wave5_decks.rs` is, so those cards are really in
//! the twins (the tested list holds none of them).
use std::sync::Arc;

use optcg_cards::v3::Action;
use optcg_cards::{CardDb, CardIdx, CardKind, Deck};
use optcg_core::rng::Rng;

fn uses_a_wave_5_or_6_piece(a: &Action) -> bool {
    uses_a_wave_7_piece(a) || uses_a_wave_5_or_6_piece_only(a)
}

fn uses_a_wave_5_or_6_piece_only(a: &Action) -> bool {
    let p = &a.proc;
    p.life_x_or_less > 0
        || p.facedown_life > 0
        || p.pre_ko
        || p.on_ko_effect_only
        || !p.name_in_your_deploy.is_empty()
        || p.self_attached_don > 0
        || a.steps.iter().any(|s| {
            let (e, d) = (&s.effect, &s.details);
            e.take_top_life
                || e.take_bottom_life
                || e.flip_top_life_up > 0
                || e.forced_face_up
                || e.send_to_top_life
                || e.send_to_bottom_life
                || e.trash_top_life
                || e.gain_can_attack_active
                || e.double_attack
                || d.life_x_or_more > 0
                || d.opp_life_x_or_less > 0
                || !d.category_in_play_required.is_empty()
                || !d.field_is_only_category.is_empty()
                || d.leader_color_count_or_more > 0
                || d.character_cost_x_or_more > 0
                || s.targets.iter().any(|t| t.cost_don_or_less || t.original_power_x_or_more > 0)
        })
}

fn uses_a_wave_7_piece(a: &Action) -> bool {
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
                || s.targets.iter().any(|t| t.override_ui_target_count > 0 || !t.only_strike_types.is_empty() || t.power_zero || t.by_text_power_is_zero || t.has_blocker)
        })
}

pub fn decks(db: &Arc<CardDb>, list: &[String], r: &mut Rng) -> [Deck; 2] {
    let _ = list;
    let held: Vec<String> = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../cards/held-back.txt"))
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_owned)
        .collect();
    let plays = |i: CardIdx| {
        let d = db.def(i);
        d.unsupported.is_empty() && !d.actions.is_empty() && !held.contains(&d.id)
    };
    let wave5 = |i: CardIdx| db.def(i).actions.iter().any(uses_a_wave_5_or_6_piece);
    let all: Vec<CardIdx> = (0..db.len() as u16).map(CardIdx).filter(|&i| plays(i)).collect();
    let leaders: Vec<CardIdx> = all.iter().copied().filter(|&i| db.def(i).kind == CardKind::Leader).collect();
    let cards: Vec<CardIdx> = all.iter().copied().filter(|&i| db.def(i).kind != CardKind::Leader).collect();
    let mut one = || {
        // Half the decks lead with a Leader of the wave, the rest with any Leader that has cards of the
        // wave to play.
        let leader = loop {
            let l = leaders[r.below(leaders.len() as u32) as usize];
            let fits = |c: &CardIdx| optcg_cards::fits_leader(db.def(l), db.def(*c), optcg_cards::DeckFormat::Unlimited, db);
            let own = wave5(l);
            if cards.iter().copied().filter(|c| fits(c) && wave5(*c)).count() >= 6 && (own || r.below(2) == 0) {
                break l;
            }
        };
        let fits = |c: &CardIdx| optcg_cards::fits_leader(db.def(leader), db.def(*c), optcg_cards::DeckFormat::Unlimited, db);
        let mut wave: Vec<CardIdx> = cards.iter().copied().filter(|c| fits(c) && wave5(*c)).collect();
        let mut rest: Vec<CardIdx> = cards.iter().copied().filter(|c| fits(c) && !wave5(*c)).collect();
        r.shuffle(&mut wave);
        r.shuffle(&mut rest);
        let mut pool: Vec<CardIdx> = wave.into_iter().take(9).collect();
        pool.extend(rest.into_iter().take(13 - pool.len().min(13)));
        while pool.len() < 13 {
            let c = cards[r.below(cards.len() as u32) as usize];
            if fits(&c) {
                pool.push(c);
            }
        }
        let mut v: Vec<CardIdx> = (0..50).map(|i| pool[i % pool.len().min(13)]).collect();
        v.sort();
        Deck { name: "twin".into(), leader, cards: v }
    };
    [one(), one()]
}
