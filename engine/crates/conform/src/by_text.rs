//! D068, D069 and D053: cards that follow their printed text where the sim's data says something
//! else, and the Characters at negative power that "if you have a [name]" counts.
//!
//! A card that follows its words keeps the sim's own actions beside its corrected ones
//! (`CardDef::sim_actions`), so no matcher here names a card: what the file corrected is read by
//! comparing the two.

use optcg_cards::v3;
use serde_json::Value;

use crate::differences::{EngineEffect, FIELD, MatchCtx, Site, actor_of, card_uid, cards, find_card, is_button, kind_of, with_recorded_off_field_sick};

/// The sim's actions and ours for the step the engine is resolving, if the card follows its words.
fn steps_of<'a>(ctx: &'a MatchCtx, e: &EngineEffect) -> Option<(&'a v3::Step, &'a v3::Step)> {
    let def = ctx.db.def(ctx.db.idx(&e.card_id)?);
    let sim = def.sim_actions.as_ref()?;
    let (action, step) = (usize::from(e.action), usize::from(e.step));
    Some((def.actions.get(action)?.steps.get(step)?, sim.get(action)?.steps.get(step)?))
}

/// Whether the recorded effect is the engine's: the same card at the same step, with the same picks so far.
fn same_effect(ctx: &MatchCtx, e: &EngineEffect) -> bool {
    let rec = &ctx.recorded_table["effect"];
    let mut picks: Vec<i64> = rec["targets"].as_array().map_or_else(Vec::new, |l| l.iter().filter_map(Value::as_i64).collect());
    picks.sort_unstable();
    let mut ours: Vec<i64> = e.targets.iter().map(|&u| i64::from(u)).collect();
    ours.sort_unstable();
    rec["card"].as_i64() == Some(i64::from(e.card)) && rec["step"].as_u64() == Some(u64::from(e.step)) && picks == ours
}

/// The card's current cost as the recorded table has it.
fn recorded_cost(card: &Value) -> Option<i64> {
    card["cost"].as_i64()
}

/// Whether the card with `uid`, which lies on the field in the recorded table, fails what the
/// words say about this target and the sim's data doesn't.
fn fails_the_words(ctx: &MatchCtx, words: &v3::Target, sim: &v3::Target, uid: i64, asker: usize) -> bool {
    let Some((seat, _, card)) = find_card(ctx.recorded_table, uid, &FIELD) else { return false };
    let cost = recorded_cost(card);
    words.enemy_only && !sim.enemy_only && seat == asker
        || words.friendly_only && !sim.friendly_only && seat != asker
        || words.cost_or_less != sim.cost_or_less && cost.is_some_and(|c| c > i64::from(words.cost_or_less))
        || words.cost_or_more != sim.cost_or_more && cost.is_some_and(|c| c < i64::from(words.cost_or_more))
}

/// D068: the sim offers a card or a button the words don't allow, where the engine doesn't. And the
/// other way: an engine that offers such a card or button fails the replay.
pub(crate) fn d068(ctx: &MatchCtx) -> bool {
    let action = match &ctx.site {
        Site::RecordedExtra { action } | Site::Forbidden { action } => *action,
        _ => return false,
    };
    let Some(e) = ctx.engine_effect else { return false };
    if !same_effect(ctx, e) {
        return false;
    }
    let Some((ours, sim)) = steps_of(ctx, e) else { return false };
    match kind_of(action) {
        "click" => {
            let Some(uid) = action["card"].as_i64() else { return false };
            let asker = actor_of(ctx.recorded_table);
            ours.targets.iter().zip(&sim.targets).any(|(w, s)| fails_the_words(ctx, w, s, uid, asker))
        }
        "button" if is_button(action, "V3Choice") => action["choice"]
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .and_then(|n| ours.effect.choices.get(n))
            .is_some_and(|c| c.by_text_not_offered),
        _ => false,
    }
}

/// What the words forbid in one card of the table, from where the sim's data and ours differ.
#[derive(Default)]
struct Forbidden {
    /// A step that asks or reveals would have run: the effect and the shown cards may differ.
    asks: bool,
    /// The sim would have turned the top card of the owner's deck face up.
    reveals: bool,
    /// The owner's Leader or Characters would have gained this much power.
    power: i32,
}

/// Whether `ours` is a step the words stop here, and what the sim's steps from it on would have
/// done. `leader` is the owner's Leader in the recorded table.
fn forbidden_here(ctx: &MatchCtx, seat: usize, ours: &v3::Step, sim: &v3::Step, rest: &[v3::Step], found: &mut Forbidden) -> bool {
    let table = ctx.recorded_table;
    let leader = cards(table, seat, "leader").first().and_then(|l| l["id"].as_str()).and_then(|id| ctx.db.idx(id)).map(|i| ctx.db.def(i));
    let (o, s) = (&ours.details, &sim.details);
    let mut stopped = false;
    if o.leader_name_required != s.leader_name_required && !o.leader_name_required.is_empty() {
        stopped |= !leader.is_some_and(|d| o.leader_name_required.iter().any(|n| d.name == *n || d.extra_names.contains(n)));
    }
    if o.leader_category_required != s.leader_category_required && !o.leader_category_required.is_empty() {
        stopped |= !leader.is_some_and(|d| o.leader_category_required.iter().any(|c| d.categories.contains(c)));
    }
    for (w, t) in ours.targets.iter().zip(&sim.targets) {
        if w.only_categories != t.only_categories && w.leader && !w.only_categories.is_empty() {
            stopped |= !leader.is_some_and(|d| w.only_categories.iter().any(|c| d.categories.contains(c)));
        }
    }
    if stopped {
        for step in std::iter::once(sim).chain(rest) {
            found.asks |= !step.effect.choices.is_empty()
                || step.details.confirm_action
                || step.effect.start_top_deck > 0
                || step.targets.iter().any(|t| t.target_count > 0 && !t.auto_self && !t.auto_all_matching_targets);
            found.reveals |= step.effect.start_top_deck > 0 || step.effect.reveal_top_deck_to_opponent;
            found.power = found.power.max(step.effect.buff_power_to_opp_end).max(step.effect.buff_power);
        }
    }
    stopped
}

/// The engine's table, brought to the recorded one by what the words forbid and no more: the
/// effect and the shown cards, the face of the owner's deck cards a revealing step would have turned, and the power of the owner's Leader and Characters by exactly the
/// amount a step the words stop would have given.
fn as_the_words_allow(ctx: &MatchCtx, owner: usize, found: &Forbidden) -> Value {
    let mut engine = ctx.engine_table.clone();
    let rec = ctx.recorded_table;
    if found.asks {
        for key in ["effect", "shown", "action_choices"] {
            engine[key] = rec[key].clone();
        }
    }
    if found.reveals {
        let want: Vec<(i64, Value)> = cards(rec, owner, "deck").iter().filter_map(|c| Some((card_uid(c)?, c["face_up"].clone()))).collect();
        if let Value::Array(list) = &mut engine["players"][owner]["deck"] {
            for card in list {
                if let Some((_, up)) = card_uid(card).and_then(|uid| want.iter().find(|(u, _)| *u == uid)) {
                    card["face_up"] = up.clone();
                }
            }
        }
    }
    if found.power != 0 {
        for area in ["leader", "characters"] {
            let want: Vec<(i64, i64)> = cards(rec, owner, area).iter().filter_map(|c| Some((card_uid(c)?, c["power"].as_i64()?))).collect();
            let list = match &mut engine["players"][owner][area] {
                Value::Array(list) => list.iter_mut().collect::<Vec<_>>(),
                one @ Value::Object(_) => vec![one],
                _ => Vec::new(),
            };
            for card in list {
                let (Some(uid), Some(now)) = (card_uid(card), card["power"].as_i64()) else { continue };
                if want.iter().any(|&(u, p)| u == uid && p - now == i64::from(found.power)) {
                    card["power"] = Value::from(now + i64::from(found.power));
                }
            }
        }
    }
    engine
}

/// Whether a difference comes from the card's own step: what the sim asks (`asks`) is the effect of
/// this very card (`uid`), at this step or a later one, and a power it gives (`power`) is given by a
/// card that was played, not one still in the hand.
pub fn comes_from_its_own_step(effect: &Value, uid: Option<i64>, area: &str, step: usize, asks: bool, power: i32) -> bool {
    let asked = !asks || (uid.is_some() && effect["card"].as_i64() == uid && effect["step"].as_u64().is_some_and(|s| s as usize >= step));
    asked && (power == 0 || area != "hand")
}

/// D069: the sim does something the words don't allow, and the game stops there. It stops only if
/// the sim's own line for the cards of this entry, played from the same table with the same pick
/// (`ctx.sim_line`), gives the recorded decision, the words stop a step of a card on the table (the
/// Leader of its owner lacks the name or the type), and the engine's table is the recorded one but
/// for what that step would have done, and for the sick mark of cards that left the field (D015).
pub(crate) fn d069(ctx: &MatchCtx) -> bool {
    if !matches!(ctx.site, Site::WholeDecision) || !ctx.sim_line {
        return false;
    }
    for seat in 0..2 {
        for area in ["leader", "characters", "stage", "hand", "trash"] {
            for card in cards(ctx.recorded_table, seat, area) {
                let Some(def) = card["id"].as_str().and_then(|id| ctx.db.idx(id)).map(|i| ctx.db.def(i)) else { continue };
                let Some(sim) = &def.sim_actions else { continue };
                for (ours, theirs) in def.actions.iter().zip(sim) {
                    for (i, (w, s)) in ours.steps.iter().zip(&theirs.steps).enumerate() {
                        let mut found = Forbidden::default();
                        if forbidden_here(ctx, seat, w, s, &theirs.steps[i + 1..], &mut found) && comes_from_its_own_step(&ctx.recorded_table["effect"], card_uid(card), area, i, found.asks, found.power) && with_recorded_off_field_sick(ctx.recorded_table, &as_the_words_allow(ctx, seat, &found)) == *ctx.recorded_table {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}

/// D053: a Character at negative power is a Character with its name (CR 1-3-6-1). The sim doesn't
/// count it for another card's "if you have a [name]". The replay stops where the same game on the
/// sim's reading of that condition gives the recorded decision (`ctx.names_line`, asked only after
/// the gap search has failed), and the recorded table holds what makes the two readings differ.
pub(crate) fn d053(ctx: &MatchCtx) -> bool {
    ctx.names_line && matches!(ctx.site, Site::WholeDecision) && reads_a_name(ctx.db, ctx.recorded_table, false)
}

/// Whether `table` holds a Character below 0 power with a name that no Character of its owner has
/// at 0 or more (nor a Stage), and a card of the same player, in any zone, that asks for that name
/// and lacks it itself: the only situation where the sim's reading and ours part. With `any_power`
/// the Character's power and the others of its name don't count: where the situation could arise.
pub fn reads_a_name(db: &optcg_cards::CardDb, table: &Value, any_power: bool) -> bool {
    let def_of = |card: &Value| card["id"].as_str().and_then(|id| db.idx(id)).map(|i| db.def(i));
    for seat in 0..2 {
        let characters = cards(table, seat, "characters");
        for &named in &characters {
            let (Some(power), Some(def)) = (named["power"].as_i64(), def_of(named)) else { continue };
            if power >= 0 && !any_power {
                continue;
            }
            let names: Vec<&String> = std::iter::once(&def.name).chain(&def.extra_names).collect();
            let kept = |n: &String| {
                !any_power && characters.iter().copied().chain(cards(table, seat, "stage")).any(|c| {
                    card_uid(c) != card_uid(named)
                        && c["power"].as_i64().is_none_or(|p| p >= 0)
                        && def_of(c).is_some_and(|d| d.name == *n || d.extra_names.contains(n))
                })
            };
            for area in ["leader", "characters", "stage", "hand", "trash"] {
                for asker in cards(table, seat, area) {
                    if card_uid(asker) == card_uid(named) {
                        continue;
                    }
                    let Some(asker) = def_of(asker) else { continue };
                    let wanted = |n: &&String| !asker.name.eq(*n) && !asker.extra_names.contains(*n) && !kept(n);
                    let reads = asker.actions.iter().any(|a| {
                        a.proc.name_in_your_deploy.iter().chain(a.steps.iter().flat_map(|s| &s.details.ally_name_not_in_play)).any(|n| names.contains(&n) && wanted(&n))
                    });
                    if reads {
                        return true;
                    }
                }
            }
        }
    }
    false
}
