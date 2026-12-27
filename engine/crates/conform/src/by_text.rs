//! D068, D069 and D053: cards that follow their printed text where the sim's data says something
//! else, and the Characters at negative power that "if you have a [name]" counts.
//!
//! A card that follows its words keeps the sim's own actions beside its corrected ones
//! (`CardDef::sim_actions`), so no matcher here names a card: what the file corrected is read by
//! comparing the two.

use optcg_cards::v3;
use serde_json::Value;

use crate::differences::{EngineEffect, chosen_of, later_table, prompt_span, FIELD, MatchCtx, Site, actor_of, card_uid, cards, find_card, is_button, kind_of, with_recorded_off_field_sick};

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
    // OP06-014 Ratchet: "{FILM} type cards from your hand", where the sim's data names no type: a card of any area without
    // the words' type (rec11 run 4 game 147 at 171: OP08-004 from the hand).
    if !words.only_categories.is_empty() && words.only_categories != sim.only_categories {
        let id = find_card(ctx.recorded_table, uid, &crate::differences::AREAS).and_then(|(_, _, c)| c["id"].as_str());
        if id.and_then(|id| ctx.db.idx(id)).is_some_and(|i| !words.only_categories.iter().any(|w| ctx.db.def(i).categories.contains(w))) {
            return true;
        }
    }
    let Some((seat, _, card)) = find_card(ctx.recorded_table, uid, &FIELD) else { return false };
    let cost = recorded_cost(card);
    words.enemy_only && !sim.enemy_only && seat == asker
        || words.friendly_only && !sim.friendly_only && seat != asker
        || words.cost_or_less != sim.cost_or_less && cost.is_some_and(|c| c > i64::from(words.cost_or_less))
        || words.cost_or_more != sim.cost_or_more && cost.is_some_and(|c| c < i64::from(words.cost_or_more))
        // OP06-103: "with 0 power" (the official answer: a Character below 0 can't be chosen), where the sim's 0 or less lets it be.
        || words.by_text_power_is_zero && !sim.by_text_power_is_zero && card["power"].as_i64().is_some_and(|p| p < 0)
        // OP09-014: "[Blocker] Character", where the sim reads the power only: the card has no [Blocker] passive in force.
        || words.has_blocker && !sim.has_blocker && !has_blocker_passive_in_force(ctx, card, seat) && !engine_says_blocker(ctx, uid)
}

/// Whether the engine's own game says an effect gave the card [Blocker] now (OP10-099 Kid's "gains [Blocker] until the end
/// of your opponent's next turn": run 5 game 80 at 72, ST36-001) and nothing took it away: the table doesn't show a given one.
/// A passive [Blocker] is read from the table only, as an independent check on the engine's own. Without a game (a unit test
/// with none) the table's passives are all there is.
fn engine_says_blocker(ctx: &MatchCtx, uid: i64) -> bool {
    ctx.game.zip(optcg_core::Uid::try_from(uid).ok()).is_some_and(|(g, u)| g.card(u).blocker_to_opp_end && !g.card(u).lose_blocker)
}

/// Whether the card has a [Blocker] passive in force on the recorded table, read as the engine reads it: not negated, its
/// owner's Leader as the passive asks, and the passive's own condition that the table shows (the card's power and given
/// DON!!, the DON!! on the two fields, the hand, the turn). A [Blocker] an effect gave, and a `LoseBlocker` mark, aren't
/// shown by the table: the engine, which reads those, offers or refuses the card (`engine_says_blocker` asks it), and a
/// game where it refuses a card whose mark the recording never shows stops as unexplained.
pub(crate) fn has_blocker_passive_in_force(ctx: &MatchCtx, card: &Value, seat: usize) -> bool {
    let negated = card["silenced"] == true;
    let t = ctx.recorded_table;
    let leader = cards(t, seat, "leader").first().and_then(|l| l["id"].as_str()).unwrap_or_default().to_owned();
    let field_don = |s: usize| 10 - t["players"][s]["don_deck"].as_i64().unwrap_or(0);
    let hand = cards(t, seat, "hand").len() as i64;
    let my_turn = t["turn_player"].as_u64().is_some_and(|p| p as usize == seat);
    card["id"].as_str().is_some_and(|id| {
        crate::differences::actions_of(ctx.db, id).iter().any(|a| {
            let p = &a.proc;
            a.proc.passive
                && a.steps.first().is_some_and(|s| s.effect.blocker)
                && crate::differences::passive_in_force(ctx.db, a, negated, &leader)
                && (p.power_x_or_more == 0 || card["power"].as_i64().is_some_and(|n| n >= i64::from(p.power_x_or_more)))
                && (p.don_x == 0 || card["don"].as_i64().is_some_and(|n| n >= i64::from(p.don_x)))
                && (p.don_x_less_than_opp == 0 || field_don(seat) + i64::from(p.don_x_less_than_opp) <= field_don(1 - seat))
                && (p.don_x_or_less == 0 || field_don(seat) <= i64::from(p.don_x_or_less))
                && (p.hand_x_or_more == 0 || hand >= i64::from(p.hand_x_or_more))
                && !(p.your_turn && !my_turn)
                && !(p.opponent_turn && my_turn)
        })
    })
}

/// Whether the card the engine is resolving, or the card the move names, follows its printed text
/// where the sim's data says something else, in the step or the setting this decision is about. The
/// same game on the sim's own cards then gives the recorded decision (`ctx.sim_line`), which no
/// engine slip alone does.
fn by_text_explains(ctx: &MatchCtx, action: &Value) -> bool {
    if !ctx.sim_line {
        return false;
    }
    let def_of = |id: &str| ctx.db.idx(id).map(|i| ctx.db.def(i));
    let step_differs = ctx.engine_effect.is_some_and(|e| {
        steps_of(ctx, e).is_some_and(|(ours, sim)| ours.details != sim.details || ours.targets != sim.targets || ours.effect != sim.effect)
            || def_of(&e.card_id).is_some_and(|d| d.sim_actions.as_ref().is_some_and(|sim| sim.len() != d.actions.len() || d.actions.get(usize::from(e.action)).zip(sim.get(usize::from(e.action))).is_some_and(|(o, s)| o.steps.len() != s.steps.len())))
    });
    let named = action["card"].as_i64().is_some_and(|uid| {
        [ctx.recorded_table, ctx.engine_table].into_iter().any(|t| {
            find_card(t, uid, &crate::differences::AREAS).and_then(|(_, _, c)| c["id"].as_str()).and_then(def_of).is_some_and(|d| d.sim_card.is_some() || d.sim_actions.as_ref().is_some_and(|sim| *sim != d.actions))
        })
    });
    step_differs || named
}

/// The printed name `name` has more than one spelling in the sim's data (`cards/split-names.txt`).
fn is_split(db: &optcg_cards::CardDb, name: &str) -> bool {
    let mut seen: Option<&str> = None;
    (0..db.len()).filter_map(|i| u16::try_from(i).ok()).map(|i| db.def(optcg_cards::CardIdx(i))).filter(|d| d.name == name).any(|d| match seen {
        Some(first) => first != d.data_name,
        None => {
            seen = Some(&d.data_name);
            false
        }
    })
}

/// D073 for a look list: the cards the sim shows for an "other than [X]" step, where the engine leaves out the
/// card of another spelling of X's name. The recorded table is the engine's but for those cards in `shown`.
fn d073_look_lists_the_other_spelling(ctx: &MatchCtx) -> bool {
    let Some(e) = ctx.engine_effect else { return false };
    let Some(step) = ctx.db.idx(&e.card_id).and_then(|i| ctx.db.def(i).actions.get(usize::from(e.action))).and_then(|a| a.steps.get(usize::from(e.step))) else {
        return false;
    };
    let (rec, eng) = (ctx.recorded_table["shown"].as_array(), ctx.engine_table["shown"].as_array());
    let (Some(rec), Some(eng)) = (rec, eng) else { return false };
    let engine_has = |c: &Value| eng.iter().any(|x| card_uid(x) == card_uid(c));
    let extra: Vec<&Value> = rec.iter().filter(|c| !engine_has(c)).collect();
    if extra.is_empty() || extra.len() != rec.len() - eng.len() {
        return false;
    }
    // As for the option: the sim lists the card only where its own spelling is not among the step's raw names.
    let Some(card) = ctx.db.idx(&e.card_id).map(|i| ctx.db.def(i)) else { return false };
    let raw = |t: usize| card.sim_names.iter().find(|n| n.action == usize::from(e.action) && n.step == usize::from(e.step) && n.target == t);
    let spelled_other = extra.iter().all(|c| {
        c["id"].as_str().and_then(|id| ctx.db.idx(id)).map(|i| ctx.db.def(i)).is_some_and(|d| {
            is_split(ctx.db, &d.name)
                && step.targets.iter().enumerate().any(|(i, t)| t.not_names.contains(&d.name) && raw(i).is_some_and(|r| !r.not.contains(&d.data_name)))
        })
    });
    let mut same = ctx.recorded_table.clone();
    same["shown"] = ctx.engine_table["shown"].clone();
    spelled_other && same == *ctx.engine_table
}

/// D073: a printed name the sim's data spells two ways is one name here and two there. The sim lists a card
/// the words of an "other than [X]" rule out (RecordedExtra), or the engine lists one that a "named [X]" rule
/// takes and the sim's spelling misses (EngineExtra), at the step of an effect that names it.
pub(crate) fn d073(ctx: &MatchCtx) -> bool {
    if matches!(ctx.site, Site::Table) {
        return d073_look_lists_the_other_spelling(ctx);
    }
    let (action, theirs) = match &ctx.site {
        Site::RecordedExtra { action } => (*action, true),
        Site::EngineExtra { action } => (*action, false),
        _ => return false,
    };
    let Some(e) = ctx.engine_effect else { return false };
    if kind_of(action) != "click" || !same_effect(ctx, e) {
        return false;
    }
    let Some(step) = ctx.db.idx(&e.card_id).and_then(|i| ctx.db.def(i).actions.get(usize::from(e.action))).and_then(|a| a.steps.get(usize::from(e.step))) else {
        return false;
    };
    let Some(option) = action["card"]
        .as_i64()
        .and_then(|uid| [ctx.recorded_table, ctx.engine_table].into_iter().find_map(|t| find_card(t, uid, &crate::differences::AREAS)))
        .and_then(|(_, _, c)| c["id"].as_str())
        .and_then(|id| ctx.db.idx(id))
        .map(|i| ctx.db.def(i))
    else {
        return false;
    };
    // The sim's spelling of the step's names, kept from before they were printed: the sim leaves the card out
    // of its look only when the card's own spelling is among them, and takes it only when it is.
    let Some(card) = ctx.db.idx(&e.card_id).map(|i| ctx.db.def(i)) else { return false };
    let spelled = |t: usize| card.sim_names.iter().find(|n| n.action == usize::from(e.action) && n.step == usize::from(e.step) && n.target == t);
    let named = step.targets.iter().enumerate().any(|(i, t)| {
        let raw = spelled(i);
        if theirs {
            t.not_names.contains(&option.name) && raw.is_some_and(|r| !r.not.contains(&option.data_name))
        } else {
            (t.only_names.contains(&option.name) || t.name_overrides.contains(&option.name))
                && raw.is_some_and(|r| !r.only.contains(&option.data_name) && !r.overrides.contains(&option.data_name))
        }
    });
    named && is_split(ctx.db, &option.name)
}

/// Whether `table`'s deck of `seat`, as uids from the top, and its trash.
fn deck_and_trash(table: &Value, seat: usize) -> (Vec<i64>, Vec<i64>) {
    let uids = |zone: &str| cards(table, seat, zone).into_iter().filter_map(card_uid).collect::<Vec<_>>();
    (uids("deck"), uids("trash"))
}

/// D074 for a card that trashes more than the sim's data does (OP10-081 Usopp: "trash 2 cards from the top of
/// your deck", the data's 1): the engine's deck is one card short of the recorded one and its trash holds that
/// card more. The same game on the sim's cards gives the recorded decision, and the game stops there.
fn d074_one_card_more_in_the_trash(ctx: &MatchCtx) -> bool {
    ctx.sim_line
        && (0..2).any(|seat| {
            let ((rec_deck, rec_trash), (eng_deck, eng_trash)) = (deck_and_trash(ctx.recorded_table, seat), deck_and_trash(ctx.engine_table, seat));
            let extra: Vec<i64> = rec_deck.iter().copied().filter(|u| !eng_deck.contains(u)).collect();
            extra.len() == 1
                && rec_deck.len() == eng_deck.len() + 1
                && eng_deck.iter().all(|u| rec_deck.contains(u))
                && eng_trash.len() == rec_trash.len() + 1
                && rec_trash.iter().all(|u| eng_trash.contains(u))
                && eng_trash.contains(&extra[0])
        })
}

/// D074: the engine offers a card, a button or an ability that the sim's data lacks and the card's
/// words allow. No recording can show what the sim's data leaves out, so this is what the cards'
/// tests say; the replay only lets it through where the same game on the sim's cards is the recording.
pub(crate) fn d074(ctx: &MatchCtx) -> bool {
    match &ctx.site {
        Site::EngineExtra { action } => by_text_explains(ctx, action),
        Site::WholeDecision => d074_one_card_more_in_the_trash(ctx),
        Site::EngineOnlyDecision => d074_nothing_to_choose(ctx),
        _ => false,
    }
}

/// D074 for a step whose words say "add up to 1 card ..." (ST11-001 Uta) where the sim's data takes every match by
/// itself (`AutoAllMatchingTargets`): with none to take the sim goes on to the next step, and the engine asks the
/// player to press "Done choosing", the only option. The recording is at the next step of the same effect, so
/// the replay presses it (run 2 game 163, decision 72).
fn d074_nothing_to_choose(ctx: &MatchCtx) -> bool {
    let (Some(e), Some(next)) = (ctx.engine_effect, ctx.rec.moves.get(ctx.index)) else { return false };
    let Some((ours, sim)) = steps_of(ctx, e) else { return false };
    let (ours, sim) = (ours.targets.first(), sim.targets.first());
    let rec = &next.state["effect"];
    ours.zip(sim).is_some_and(|(w, s)| s.auto_all_matching_targets && !w.auto_all_matching_targets)
        && matches!(ctx.engine_options, [optcg_core::Action::Button { kind: optcg_core::ButtonKind::SelectFriendlyTargets, .. }])
        && rec["card"].as_i64() == Some(i64::from(e.card))
        && rec["step"].as_u64() == Some(u64::from(e.step) + 1)
}

/// D068: the sim offers a card or a button the words don't allow, where the engine doesn't. And the
/// other way: an engine that offers such a card or button fails the replay.
pub(crate) fn d068(ctx: &MatchCtx) -> bool {
    let action = match &ctx.site {
        Site::RecordedExtra { action } | Site::Forbidden { action } => *action,
        _ => return false,
    };
    if matches!(ctx.site, Site::RecordedExtra { .. }) && by_text_explains(ctx, action) {
        return true;
    }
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
    /// The owner's Leader or Characters would have gained this much power, the Leader if `leader` and the
    /// Characters if `characters`: the skipped step's own number, on its own targets.
    power: i32,
    leader: bool,
    characters: bool,
    /// The sim would have drawn this many cards for the owner (the hand and the deck differ by those cards).
    draws: usize,
    /// The sim would have let the card's own Character attack the turn it was played (its `sick` mark differs).
    rush: bool,
}

/// Whether `ours` is a step the words stop here, and what the sim's steps from it on would have
/// done. `leader` is the owner's Leader in the recorded table.
fn forbidden_here(ctx: &MatchCtx, seat: usize, action: (&v3::Action, &v3::Action), at: usize, found: &mut Forbidden) -> bool {
    let (ours_action, sim_action) = action;
    let (ours, sim, rest) = (&ours_action.steps[at], &sim_action.steps[at], &sim_action.steps[at + 1..]);
    let procs = (&ours_action.proc, &sim_action.proc);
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
    let (words_proc, sim_proc) = procs;
    let first = at == 0;
    // "Your opponent has a Character with a cost of 0" (EB01-045, OP07-087, OP08-086, P-065): the sim looks at both
    // sides, and an own Character at cost 0 with none of the opponent's is what it counts and the words don't.
    if first && words_proc.by_text_opp_cost_zero_exists && !sim_proc.by_text_opp_cost_zero_exists && sim_proc.cost_zero_exists {
        let at_zero = |s: usize| cards(table, s, "characters").iter().any(|c| recorded_cost(c).is_some_and(|n| n <= 0));
        stopped |= at_zero(seat) && !at_zero(1 - seat);
    }
    // "If you have a Character with a cost of 10 or more" (OP17-066): the owner's own Characters, where the sim counts
    // both sides.
    if o.ally_cost_or_more > 0 && s.ally_cost_or_more == 0 && s.character_cost_x_or_more > 0 {
        let own = cards(table, seat, "characters").iter().any(|c| recorded_cost(c).is_some_and(|n| n >= i64::from(o.ally_cost_or_more)));
        let any = (0..2).any(|side| cards(table, side, "characters").iter().any(|c| recorded_cost(c).is_some_and(|n| n >= i64::from(s.character_cost_x_or_more))));
        stopped |= !own && any;
    }
    // "If ... your opponent has 2 or more Characters with a base cost of 4 or more" (ST38-013): the sim checks the Leader only.
    // The printed cost counts, as the recorded table's card ids give it.
    if first && words_proc.by_text_opp_two_base_cost_or_more > 0 && sim_proc.by_text_opp_two_base_cost_or_more == 0 {
        let x = i16::from(words_proc.by_text_opp_two_base_cost_or_more);
        let dear = cards(table, 1 - seat, "characters")
            .iter()
            .filter(|c| c["id"].as_str().and_then(|id| ctx.db.idx(id)).is_some_and(|i| i16::from(ctx.db.def(i).cost) >= x))
            .count();
        stopped |= dear < 2;
    }
    if stopped {
        for step in std::iter::once(sim).chain(rest) {
            found.draws += usize::from(step.effect.draw_cards);
            found.rush |= step.effect.gain_rush;
            found.asks |= !step.effect.choices.is_empty()
                || step.details.confirm_action
                || step.effect.start_top_deck > 0
                || step.targets.iter().any(|t| t.target_count > 0 && !t.auto_self && !t.auto_all_matching_targets);
            found.reveals |= step.effect.start_top_deck > 0 || step.effect.reveal_top_deck_to_opponent;
        }
        let own = [sim.effect.buff_power_to_opp_end, sim.effect.buff_power, sim.effect.passive_power_change].into_iter().max_by_key(|n| n.abs()).unwrap_or(0);
        if own != 0 {
            found.power = own;
            found.leader = sim.targets.iter().any(|t| t.leader);
            found.characters = sim.targets.iter().any(|t| t.deployed_character || t.auto_self) || sim.effect.passive_power_change != 0;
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
    if found.draws > 0 {
        let (rec_hand, eng_hand) = (cards(rec, owner, "hand"), cards(&engine, owner, "hand"));
        let (rec_deck, eng_deck) = (cards(rec, owner, "deck"), cards(&engine, owner, "deck"));
        if rec_hand.len() == eng_hand.len() + found.draws && eng_deck.len() == rec_deck.len() + found.draws {
            for key in ["hand", "deck"] {
                engine["players"][owner][key] = rec["players"][owner][key].clone();
            }
        }
    }
    if found.rush {
        let sick: Vec<(i64, Value)> = cards(rec, owner, "characters").iter().filter_map(|c| Some((card_uid(c)?, c["sick"].clone()))).collect();
        if let Value::Array(list) = &mut engine["players"][owner]["characters"] {
            for card in list {
                if let Some((_, now)) = card_uid(card).and_then(|uid| sick.iter().find(|(u, _)| *u == uid)) {
                    card["sick"] = now.clone();
                }
            }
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
        for area in ["leader", "characters"].into_iter().filter(|a| if *a == "leader" { found.leader } else { found.characters }) {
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

/// The recorded decision is a step of an effect of a card that follows its words (where the sim's own cards
/// give this very decision, which `ctx.sim_line` says), and the engine isn't at that effect: the sim opened
/// what the words don't allow, such as the replacement question of OP07-042 Moria under a Leader of another
/// type, or the look of OP06-013's [Trigger] while the owner's [On Play] effects are negated.
fn opened_by_a_card_that_follows_its_words(ctx: &MatchCtx) -> bool {
    let Some(uid) = ctx.recorded_table["effect"]["card"].as_i64() else { return false };
    if ctx.engine_effect.is_some_and(|e| i64::from(e.card) == uid) {
        return false;
    }
    [ctx.recorded_table, ctx.engine_table]
        .into_iter()
        .find_map(|t| find_card(t, uid, &crate::differences::AREAS))
        .and_then(|(_, _, c)| c["id"].as_str())
        .and_then(|id| ctx.db.idx(id))
        .map(|i| ctx.db.def(i))
        .is_some_and(|d| {
            let step = ctx.recorded_table["effect"]["step"].as_u64().map_or(0, |n| n as usize);
            d.sim_actions.as_ref().is_some_and(|sim| {
                // The recording doesn't number the ability; the same game on the sim's cards runs that very effect, and
                // `sim_action` is its ability. Without one (no such effect resolving) every ability with the step counts,
                // and the step is the changed one only if all of them changed there.
                let own: Vec<_> = d
                    .actions
                    .iter()
                    .zip(sim)
                    .enumerate()
                    .filter(|(n, (o, t))| ctx.sim_action.is_none_or(|a| usize::from(a) == *n) && o.steps.get(step).is_some() && t.steps.get(step).is_some())
                    .map(|(_, pair)| pair)
                    .collect();
                !own.is_empty()
                    && own.iter().all(|(ours, theirs)| {
                        // The four "your opponent has a Character with a cost of 0" cards and Orochi are read by the step of
                        // `forbidden_here`, which says what the sim's skipped step may have changed in the table.
                        let (mut a, mut b) = (ours.proc.clone(), theirs.proc.clone());
                        for p in [&mut a, &mut b] {
                            p.cost_zero_exists = false;
                            p.by_text_opp_cost_zero_exists = false;
                            p.by_text_opp_two_base_cost_or_more = 0;
                        }
                        let (o, t) = (&ours.steps[step], &theirs.steps[step]);
                        a != b || o.details != t.details && !is_orochi_side(o, t) || o.targets != t.targets || o.effect != t.effect
                    })
            })
        })
}

/// OP17-066's change: the owner's own side where the data reads both (`forbidden_here` reads it).
fn is_orochi_side(ours: &v3::Step, sim: &v3::Step) -> bool {
    ours.details.ally_cost_or_more > 0 && sim.details.ally_cost_or_more == 0 && sim.details.character_cost_x_or_more > 0
}

/// OP10-048 Sai: "Return up to 1 of your opponent's Characters with a cost of 1 or less to the owner's hand", where the
/// sim's data sends the Character to the bottom of the deck (`SendToDeckBottom`). The decision before is the pick of that
/// Character at Sai's step 1 (a click on a card of the opponent), and the engine's table is the recorded one but that
/// card lies in its owner's hand and the recorded table has it first in its owner's deck list (the bottom), with the card as
/// the sim shows it there.
fn sai_sent_to_the_deck_bottom(ctx: &MatchCtx) -> bool {
    let Some(before) = ctx.index.checked_sub(1).and_then(|p| ctx.rec.moves.get(p)) else { return false };
    let b = &before.state;
    let (Some(source), Some(1)) = (b["effect"]["card"].as_i64(), b["effect"]["step"].as_u64()) else { return false };
    if find_card(b, source, &FIELD).is_none_or(|(_, _, c)| c["id"] != "OP10-048") {
        return false;
    }
    let Some(x) = crate::differences::chosen_of(before).filter(|a| kind_of(a) == "click").and_then(|a| a["card"].as_i64()) else {
        return false;
    };
    let (rec, eng) = (ctx.recorded_table, ctx.engine_table);
    let owner = usize::from(x < 0);
    if owner == usize::from(source < 0) {
        return false;
    }
    let (rec_deck, eng_hand) = (cards(rec, owner, "deck"), cards(eng, owner, "hand"));
    let (Some(card), true) = (rec_deck.first().filter(|c| card_uid(c) == Some(x)), eng_hand.iter().any(|c| card_uid(c) == Some(x))) else {
        return false;
    };
    let mut adjusted = eng.clone();
    if let Value::Array(hand) = &mut adjusted["players"][owner]["hand"] {
        hand.retain(|c| card_uid(c) != Some(x));
    }
    if let Value::Array(deck) = &mut adjusted["players"][owner]["deck"] {
        deck.insert(0, (*card).clone());
    }
    with_recorded_off_field_sick(rec, &adjusted) == *rec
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
    if opened_by_a_card_that_follows_its_words(ctx) || sai_sent_to_the_deck_bottom(ctx) {
        return true;
    }
    for seat in 0..2 {
        for area in ["leader", "characters", "stage", "hand", "trash"] {
            for card in cards(ctx.recorded_table, seat, area) {
                let Some(def) = card["id"].as_str().and_then(|id| ctx.db.idx(id)).map(|i| ctx.db.def(i)) else { continue };
                let Some(sim) = &def.sim_actions else { continue };
                for (ours, theirs) in def.actions.iter().zip(sim) {
                    for i in 0..ours.steps.len().min(theirs.steps.len()) {
                        let mut found = Forbidden::default();
                        if forbidden_here(ctx, seat, (ours, theirs), i, &mut found) && comes_from_its_own_step(&ctx.recorded_table["effect"], card_uid(card), area, i, found.asks, found.power) && with_recorded_off_field_sick(ctx.recorded_table, &as_the_words_allow(ctx, seat, &found)) == *ctx.recorded_table {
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

/// D086: the K.O. question of ST38-013 Mr.5 (Gem) that the print doesn't allow (the opponent has fewer than 2 Characters of
/// printed cost 4 or more, D069) and the sim asks all the same. Where the player picked nothing (Select with no target), the
/// K.O. never happened, and the sim's next table is the one the engine has: the question is skipped with the decisions of the
/// effect, and the game goes on. Where something was picked the sim K.O.'d a Character the print forbids: D069 stops the game.
/// What `d086` reads before the decisions after the question: how many decisions the effect lasts.
pub(crate) fn d086_asked(ctx: &MatchCtx) -> Option<usize> {
    let t = ctx.recorded_table;
    if !matches!(ctx.site, Site::RecordedOnly) || ctx.engine_effect.is_some() {
        return None;
    }
    let (Some(uid), Some(0)) = (t["effect"]["card"].as_i64(), t["effect"]["step"].as_u64()) else { return None };
    if t["effect"]["targets"].as_array().is_none_or(|x| !x.is_empty()) {
        return None;
    }
    let (seat, _, card) = find_card(t, uid, &FIELD)?;
    if card["id"] != "ST38-013" || actor_of(t) != seat {
        return None;
    }
    let def = ctx.db.def(ctx.db.idx("ST38-013")?);
    let (ours, sim) = (def.actions.first()?, def.sim_actions.as_ref()?.first()?);
    forbidden_here(ctx, seat, (ours, sim), 0, &mut Forbidden::default()).then(|| prompt_span(ctx, uid))
}

/// D086's skip: every decision of the effect chose nothing (a Select or Cancel button, the step's targets empty), and the
/// table after it has the players the engine's table has now.
pub(crate) fn d086(ctx: &MatchCtx) -> bool {
    let Some(span) = d086_asked(ctx) else { return false };
    let nothing_picked = ctx.rec.moves[ctx.index..ctx.index + span].iter().all(|m| {
        m.state["effect"]["targets"].as_array().is_some_and(Vec::is_empty)
            && chosen_of(m).is_some_and(|a| is_button(a, "Cancel") || a["button"].as_str().is_some_and(|b| b.starts_with("Select")))
    });
    nothing_picked && later_table(ctx, span).is_some_and(|after| after["players"] == ctx.engine_table["players"])
}
