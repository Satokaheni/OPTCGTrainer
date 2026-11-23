use optcg_cards::testing::real_db;
use optcg_cards::CardIdx;

#[test]
fn probe_supported_cards() {
    let db = real_db();
    for i in 0..db.len() {
        let d = db.def(CardIdx(i as u16));
        if d.id.is_empty() || !d.unsupported.is_empty() || d.actions.is_empty() { continue; }
        let mut tags = vec![];
        for a in &d.actions {
            let p = &a.proc;
            if p.only_opp_actions { tags.push("only_opp"); }
            if p.pre_trash || p.pre_bounce || p.pre_deck_bottom || p.pre_ally_trash || p.pre_ally_bounce || p.pre_ally_deck_bottom { tags.push("pre_move"); }
            if p.pre_ko_effect_only || p.pre_ally_ko_effect_only || p.pre_send_to_top_life || p.pre_send_to_bottom_life || p.pre_ally_send_to_top_life || p.pre_ally_send_to_bottom_life { tags.push("pre_ko_life"); }
            if p.ally_base_cost_or_more > 0 { tags.push("ally_base"); }
            if p.field_is_only_counterless { tags.push("only_counterless"); }
            if p.my_hand_trashed { tags.push("hand_trashed"); }
            if p.active { tags.push("active"); }
            if p.rested { tags.push("rested"); }
            if let Some(s) = a.steps.first() {
                let e = &s.effect;
                if e.passive_cost_change != 0 { tags.push("pass_cost"); }
                if e.hand_cost_change != 0 { tags.push("hand_cost"); }
                if e.hand_counter_change != 0 { tags.push("hand_ctr"); }
                if e.passive_power_change != 0 && p.passive { tags.push("pass_pow"); }
                if e.passive_cant_attack { tags.push("pass_cant"); }
                if e.opponent_can_only_attack_my_name { tags.push("only_name"); }
                if e.rush_characters { tags.push("rush_chars"); }
            }
        }
        if !tags.is_empty() {
            tags.sort(); tags.dedup();
            let t = d.text.as_ref().map(|t| t.effect.clone()).unwrap_or_default();
            println!("CARD {} {} cost {} {:?} :: {}", d.id, d.name, d.cost, tags, t);
        }
    }
}
