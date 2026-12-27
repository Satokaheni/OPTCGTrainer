//! The step flow of the resolving effect (sim `NextV3ActionStep` 15983, `DoV3ActionStep` 634,
//! `CanUseV3ActionStep` 3612, `V3FullTargets` 16246, `FinalizeV3Action` 15919). What each typed
//! effect setting does is in `order::FLAGS`, in the order `DoV3ActionStep` runs them.

use optcg_cards::{CardKind, v3};

use super::{ActiveEffect, PendingEffect, Suspended, order};
use crate::events::Event;
use crate::ids::ZoneKind;
use crate::phase::Step;
use crate::state::Game;

/// How far below its own number an effect that steps aside is renumbered (sim 15973), so it goes
/// on right after the replacement effects, which are 20 below (sim 10545).
pub(super) const ASIDE_STACK: u32 = 10;

/// The parts of the table that a step's settings change, kept to see whether one did.
#[derive(PartialEq)]
struct Marks {
    cards: Vec<crate::state::CardState>,
    zones: [[Vec<crate::ids::Uid>; 7]; 2],
    don: [crate::state::DonCounts; 2],
    history: [super::history::TurnFlags; 2],
    /// The card being attacked: an effect that changes it changes nothing else.
    defender: Option<crate::ids::Uid>,
}

/// Where the step machine goes next. Each arm is one of the sim's step functions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Flow {
    /// `NextV3ActionStep(n)`: end after a step marked `end_after_step`, else move to step `n`.
    Enter(usize),
    /// `NextV3ActionStep(n, bForcedStep: true)` (17099): the effect the other player now resolves
    /// starts on step `n` and keeps the cards already remembered.
    EnterForced(usize),
    /// `SetupPendingActionTargets`, then `DoV3ActionStep` when it asks nothing.
    Setup,
    /// After a pick (`AttemptAddTargetV3`): ask again, or `V3FullTargets` when nothing is left.
    Retarget,
    /// `V3FullTargets`: the next target slot, or run the step.
    FullTargets,
    /// `DoV3ActionStep`.
    Do,
    /// `FinalizeV3Action`: the effect ends, and a replacement effect saves the moves it covers
    /// (`DoV3AllyCharacterPreKOEffects` 19306, `DoV3SelfPreKOEffects` 19291).
    Finish,
    /// `FinalizeV3Action` with `bSkipQueueClears` (743): a required step that can't run ends the
    /// effect, and the moves it would have saved still happen.
    Abandon,
    /// A prompt waits for an answer (the step's cards are being put in order).
    Wait,
    /// The effect stepped aside for a replacement effect and waits among the others.
    Aside,
    /// The effect had ended already and came back only to have cards put in order.
    Ended,
}

impl Game {
    pub(super) fn active(&self) -> &ActiveEffect {
        self.effects
            .active
            .as_ref()
            .expect("an effect is resolving")
    }

    pub(super) fn active_mut(&mut self) -> &mut ActiveEffect {
        self.effects
            .active
            .as_mut()
            .expect("an effect is resolving")
    }

    /// Runs the resolving effect until it asks something or ends.
    pub(crate) fn drive(&mut self, mut flow: Flow, ev: &mut Vec<Event>) {
        loop {
            flow = match flow {
                Flow::Enter(n) => self.enter_step(n, false, ev),
                Flow::EnterForced(n) => self.enter_step(n, true, ev),
                Flow::Setup => match self.setup_prompt() {
                    Some(_) => return,
                    None => Flow::Do,
                },
                Flow::Retarget => match self.setup_prompt() {
                    Some(_) => return,
                    None => Flow::FullTargets,
                },
                Flow::FullTargets => {
                    let targets = self.step_of(self.active()).targets.len();
                    let a = self.active_mut();
                    if a.slot + 1 < targets {
                        a.slot += 1;
                        Flow::Setup
                    } else {
                        Flow::Do
                    }
                }
                Flow::Do => self.do_step(ev),
                Flow::Finish => {
                    let a = self.active().clone();
                    if self.action_of(a.source, a.action).proc.is_replacement() {
                        self.apply_replacement(&a);
                    }
                    self.end_effect(true, ev);
                    return;
                }
                Flow::Abandon => {
                    self.end_effect(true, ev);
                    return;
                }
                Flow::Ended => {
                    self.effects.active = None;
                    return;
                }
                Flow::Wait | Flow::Aside => return,
            };
        }
    }

    /// The step before is done, so the Characters it K.O.'d go to the trash now (CR 10-2-1-2, 2-8-3), unless a K.O.
    /// replacement still waits: the step's replacements come first (Q&A OP11-001).
    fn enter_step(&mut self, n: usize, forced: bool, ev: &mut Vec<Event>) -> Flow {
        self.carry_out_kos(ev);
        let a = self.active();
        let action = self.action_of(a.source, a.action).clone();
        if action.steps[a.step].details.end_after_step
            || n >= action.steps.len()
            || self.effects.stop_after.is_some_and(|stop| n >= stop)
        {
            return Flow::Finish;
        }
        if self.replacement_waits(&action) {
            self.step_aside(n);
            return Flow::Aside;
        }
        let next = &action.steps[n];
        let names = if next.targets.first().is_some_and(|t| t.no_duplicate_names) {
            a.prev.clone()
        } else {
            Vec::new()
        };
        let a = self.active_mut();
        a.prev_names.extend(names);
        if !forced {
            a.prev = a.picked.first().cloned().unwrap_or_default();
            a.prev_dons = a.dons.first().map_or(0, Vec::len);
        }
        a.picked = vec![Vec::new(); next.slots()];
        a.dons = vec![Vec::new(); next.slots()];
        a.slot = 0;
        a.step = n;
        Flow::Setup
    }

    /// The resolving effect waits among the others, numbered so that it goes on at step `next` right after what made
    /// it wait (a replacement, sim 15973).
    pub(super) fn step_aside(&mut self, next: usize) {
        let mut effect = self.effects.active.take().expect("an effect is resolving");
        // 10 below its own number. The replacement it waits for is numbered below that (`offer_save`), so the effect
        // comes back right after it, the second time too (CR 8-1-3-4, 8-6-1-1); the stack starts at 100 and only
        // `queue_trigger` lowers it, one at a time, so the number doesn't wrap in play.
        effect.stack = effect.stack.wrapping_sub(ASIDE_STACK);
        self.effects.pending.push(PendingEffect {
            source: effect.source,
            action: effect.action,
            seat: effect.seat,
            stack: effect.stack,
            resume: Some(Box::new(Suspended { effect, next })),
            chance: false,
        });
    }

    /// Sim `V3ActionSwitchedToReplacementEffect` 15961: a replacement waits, so this effect, not
    /// one itself, steps aside before its next step.
    fn replacement_waits(&self, action: &optcg_cards::v3::Action) -> bool {
        !action.proc.is_replacement()
            && self.effects.pending.iter().any(|p| {
                p.resume.is_none() && self.action_of(p.source, p.action).proc.is_replacement()
            })
    }

    fn do_step(&mut self, ev: &mut Vec<Event>) -> Flow {
        let a = self.active().clone();
        let step = self.step_of(&a);
        if a.step == 0 && self.event_condition_unmet(&a) {
            // An Event pays for itself in its first step and is used whatever its conditions say (CR 8-5-2): it is
            // paid and trashed, and the effect ends there.
            for run in [Self::rest_don_cost, Self::trash_self] {
                run(self, &a, &step, ev);
            }
            ev.push(Event::ConditionUnmet { uid: a.source });
            return Flow::Abandon;
        }
        if !self.can_use_step(&a) {
            let action = self.action_of(a.source, a.action);
            // An Event that was paid and whose later step its Leader's name or type stops does nothing: say so (CR 8-5-2).
            if a.step > 0
                && self.is_event_use(a.source, action)
                && !ev.iter().any(|e| matches!(e, Event::ConditionUnmet { .. }))
                && (0..a.step).all(|i| !order::step_can_act(action, i) || self.price_like(action, i))
                && self.leader_condition_unmet(&a)
            {
                ev.push(Event::ConditionUnmet { uid: a.source });
            }
            // A price of resting DON!! that none is active to pay (only a later step: the first is the Event's own cost).
            if a.step > 0
                && self.is_event_use(a.source, action)
                && (0..a.step).all(|i| !order::step_can_act(action, i) || self.price_like(action, i))
                && step.details.required
                && step.effect.don_tap > self.don(a.seat).active
            {
                ev.push(Event::PriceUnpaid { uid: a.source });
                return Flow::Abandon;
            }
            return if step.details.required || self.price_short_at(action, a.step, a.seat, a.source) {
                if self.db.def(self.card(a.source).card).kind == CardKind::Event && self.price_unpaid_at(&a) {
                    ev.push(Event::PriceUnpaid { uid: a.source });
                }
                Flow::Abandon
            } else {
                Flow::Enter(a.step + 1)
            };
        }
        if [ZoneKind::Leader, ZoneKind::Characters, ZoneKind::Stage]
            .into_iter()
            .any(|z| self.in_zone(a.source, z))
        {
            self.card_mut(a.source).used |= 1 << a.action;
        }
        let watch = self.track_acts && order::can_act(&step.effect);
        let counted: Vec<&str> = if watch {
            let action = self.action_of(a.source, a.action);
            order::ACTS.iter().copied().filter(|&n| !order::is_idle(action, a.step, n)).collect()
        } else {
            Vec::new()
        };
        for &(name, run) in order::FLAGS.iter() {
            // A setting may change what the next one sees (the look list, the chosen cards).
            let now = self.active().clone();
            let before = counted.contains(&name).then(|| self.marks());
            let flow = run(self, &now, &step, ev);
            if let Some(before) = before
                && self.did_something(name, &step, &before)
            {
                self.note_acted(a.source, a.action, a.step as u8);
            }
            if let Some(flow) = flow {
                return flow;
            }
        }
        if self.active().arrange.is_some() {
            return Flow::Wait;
        }
        Flow::Enter(a.step + 1)
    }

    /// The sim's `CanUseV3ActionStep`, for the conditions typed so far. A `temp` action's steps
    /// run on a negated card (3616). The Leader and the trash are the resolving player's, read when
    /// the step starts: a trash paid by an earlier step counts (3620, 3628, 3922).
    pub(crate) fn can_use_step(&self, a: &ActiveEffect) -> bool {
        !self.step_blocked(a, true)
    }

    /// Whether the Event whose [Main] or [Counter] starts with `a` is used while a condition of its effect (the
    /// action's, or its first step's, price aside) isn't met. Such an Event is offered all the same (OP01-089).
    fn event_condition_unmet(&self, a: &ActiveEffect) -> bool {
        let act = self.action_of(a.source, a.action);
        self.is_event_use(a.source, act)
            && act.steps.first().is_some_and(|first| first.effect.trash_self)
            && self.in_zone(a.source, ZoneKind::Hand)
            && (!self.conditions_hold(a.source, act) || self.step_blocked(a, false))
    }

    /// Whether step `i` only pays for the effect: DON!! rested or returned, cards from the deck, the card itself, or
    /// cards of the owner's hand, trash or field.
    fn price_like(&self, action: &optcg_cards::v3::Action, i: usize) -> bool {
        let step = &action.steps[i];
        let e = &step.effect;
        let own_cards = !step.targets.is_empty() && step.targets.iter().all(|t| t.friendly_only);
        e.don_tap > 0 || e.don_minus > 0 || e.mill_deck > 0 || e.trash_self || e.rest_self || (own_cards && step.details.required)
    }

    /// Whether the step `a` has reached is stopped by what its Leader is called or has for a type.
    fn leader_condition_unmet(&self, a: &ActiveEffect) -> bool {
        let d = &self.action_of(a.source, a.action).steps[a.step].details;
        let leader = self.zone_uids(a.seat, ZoneKind::Leader)[0];
        !d.leader_name_required.is_empty() && !self.has_any_name(leader, &d.leader_name_required)
            || !d.leader_category_required.is_empty() && !self.has_any_category(leader, &d.leader_category_required)
    }

    /// [`Game::can_use_step`] turned round. With `priced` false a price that can't be paid doesn't
    /// count: the step is looked at as an Event's first step is, which pays the Event itself and
    /// doesn't depend on what its effect then asks for (CR 8-5-2).
    fn step_blocked(&self, a: &ActiveEffect, priced: bool) -> bool {
        let step = &self.action_of(a.source, a.action).steps[a.step];
        let d = &step.details;
        let hand = |s| self.zone_uids(s, ZoneKind::Hand).len();
        let (me, opp) = (a.seat, a.seat.other());
        let leader = self.zone_uids(me, ZoneKind::Leader)[0];
        let below = |have: usize, need: u8| need > 0 && have < usize::from(need);
        let temp = self.action_of(a.source, a.action).temp;
        let queued = self.action_of(a.source, a.action).proc.queued_end_of_turn;
        self.card(a.source).silenced && !temp && !queued
            || step.effect.rest_self && self.cant_rest(a.source)
            || d.hand_x_or_less > 0 && hand(me) > usize::from(d.hand_x_or_less)
            || below(hand(me), d.hand_x_or_more)
            || below(hand(opp), d.opp_hand_x_or_more)
            || !d.leader_name_required.is_empty()
                && !self.has_any_name(leader, &d.leader_name_required)
            || !d.leader_category_required.is_empty()
                && !self.has_any_category(leader, &d.leader_category_required)
            || priced && self.price_short_at(self.action_of(a.source, a.action), a.step, me, a.source)
            || priced && self.old_hand_price_unpaid_at(a)
            || below(self.zone_uids(me, ZoneKind::Trash).len(), d.trash_x_or_more)
            || d.ally_name_not_in_play
                .iter()
                .any(|name| self.other_ally_named(a.source, name))
            || d.life_x_or_less > 0
                && self.zone_uids(me, ZoneKind::Life).len() > usize::from(d.life_x_or_less)
            || below(self.zone_uids(me, ZoneKind::Life).len(), d.life_x_or_more)
            || d.opp_life_x_or_less > 0
                && self.zone_uids(opp, ZoneKind::Life).len() > usize::from(d.opp_life_x_or_less)
            || below(usize::from(self.don(me).active), d.available_don)
            || d.less_than_x_available_don > 0 && self.don(me).active > d.less_than_x_available_don
            // Sim 3983, 3975. A step that returns DON!! is asked once, before the first one goes:
            // the sim asks again after each pick and so needs 2 left for "DON!! -2" (D037).
            || !(step.effect.don_minus > 0 && Self::picked_n(a) > 0)
                && below(usize::from(self.don_on_field(me)), d.don_x_or_more)
            || d.less_or_eq_don && self.don_on_field(me) > self.don_on_field(opp)
            || step.effect.don_tap > self.don(me).active
            || priced && self.don_price_unpaid_at(a)
            || self.don_x_gone_after_its_price(a)
            || self.action_of(a.source, a.action).proc.by_text_activates_on_play
                && self.on_plays_negated(self.card(a.source).owner)
            || d.has_previous_targets && a.prev.is_empty() && a.prev_dons == 0
            || d.board_less_than_cost_x > 0 && self.board_all_cost(me, d.board_less_than_cost_x)
            || !d.category_in_play_required.is_empty()
                && self.characters_with_any_category(me, &d.category_in_play_required)
                    < usize::from(d.category_in_play_count.max(1))
            || !d.field_is_only_category.is_empty()
                && !self.field_is_only_categories(me, &d.field_is_only_category)
            || below(self.leader_color_count(self.card(a.source).owner), d.leader_color_count_or_more)
            || d.character_cost_x_or_more > 0 && !self.any_character_costs(d.character_cost_x_or_more)
            || below(self.rested_characters(me), d.self_rested_characters)
            || d.opp_power_x_or_more > 0 && !self.opp_character_power(me, d.opp_power_x_or_more)
            || d.can_use_on_plays && self.on_plays_negated(me)
            || below(self.top_facedown_life(me), d.facedown_life)
            || d.ally_cost_or_more > 0 && !self.ally_character_costs(me, d.ally_cost_or_more)
            || below(a.shown.len(), d.top_deck_count_or_more)
            || !d.top_deck_has_category.is_empty()
                && !a
                    .shown
                    .iter()
                    .any(|&uid| self.has_any_category(uid, &d.top_deck_has_category))
    }

    /// [DON!! xN] is read again after a "DON!! -N" step of the ability returned the DON!! it needed
    /// from its own card (the official answer on OP10-069 Fighting Fish: no K.O. then).
    fn don_x_gone_after_its_price(&self, a: &ActiveEffect) -> bool {
        let action = self.action_of(a.source, a.action);
        action.proc.don_x > 0
            && self.card(a.source).don < action.proc.don_x
            && action.steps[..a.step].iter().any(|s| s.effect.don_minus > 0)
    }

    /// Whether the step `a` has reached returns more DON!! than the field holds (CR 8-3-1-3, D025).
    fn don_price_unpaid_at(&self, a: &ActiveEffect) -> bool {
        let step = &self.action_of(a.source, a.action).steps[a.step];
        step.effect.don_minus > 0
            && self.remaining(&self.step_of(a), a) > step.targets.first().map_or(0, |t| self.don_pool(t, a.seat))
    }

    /// Whether the effect has stopped at a price it can't pay: DON!! to return, cards from the top
    /// of the deck or the hand, a Life card to turn up, or the Life cards a "use this?" asks for.
    /// An Event is used all the same: paid, trashed, and nothing happens (CR 8-5-2, 8-3-1-3).
    fn price_unpaid_at(&self, a: &ActiveEffect) -> bool {
        let action = self.action_of(a.source, a.action);
        let d = &action.steps[a.step].details;
        self.price_short_at(action, a.step, a.seat, a.source)
            || self.old_hand_price_unpaid_at(a)
            || self.don_price_unpaid_at(a)
            || d.confirm_action && d.life_x_or_more > 0 && self.zone_uids(a.seat, ZoneKind::Life).len() < usize::from(d.life_x_or_more)
    }

    /// Records that a step of `source`'s action acted, when a replay asked to see that.
    pub(crate) fn note_acted(&mut self, source: crate::ids::Uid, action: u8, step: u8) {
        if !self.track_acts {
            return;
        }
        let acted = crate::state::ActedStep { card: self.card(source).card, action, step };
        if !self.acted.contains(&acted) {
            self.acted.push(acted);
        }
    }

    /// What a setting can change that makes a step count as acting: the cards and their marks, the
    /// zones, the DON!! counts and the turn's flags.
    fn marks(&self) -> Marks {
        Marks {
            cards: self.cards.clone(),
            zones: self.zones.clone(),
            don: self.don,
            history: self.history,
            defender: self.defender(),
        }
    }

    /// Whether the setting `name` just did something. A look counts when it has at least one card
    /// in the list; every other setting, when something in [`Marks`] changed. A removal that waits
    /// for a replacement effect or the end of the effect changed nothing yet, and is noted when it
    /// happens.
    fn did_something(&self, name: &str, step: &optcg_cards::v3::Step, before: &Marks) -> bool {
        let looked = || self.effects.active.as_ref().is_some_and(|a| !a.shown.is_empty());
        match name {
            "StartTopDeck" => step.effect.start_top_deck > 0 && looked(),
            "StartTopDeckFromTrash" => step.effect.start_top_deck_from_trash && looked(),
            _ => self.marks() != *before,
        }
    }

    /// Sim `EntireBoardCostXOrMore` 25423: 5 Characters, each of cost `x` or more.
    fn board_all_cost(&self, seat: crate::ids::Seat, x: u8) -> bool {
        let chars = self.zone_uids(seat, ZoneKind::Characters);
        chars.len() >= 5
            && chars
                .iter()
                .all(|&uid| i32::from(self.cost(uid)) >= i32::from(x))
    }

    /// The bridge's `FirstStepRuns`: an ability whose first step is required and can't run ends
    /// at once, so it isn't offered. Neither is one that waits for a type in play and none of whose
    /// steps can run (OP08-021 Carrot, check 1.10, entry D050): the sim offers her with no {Minks}
    /// Character, and it does nothing and leaves [Once Per Turn] unspent, so the same button would
    /// come back for ever. Every other ability whose steps all stop is offered, as the sim offers it
    /// (the recordings press them).
    pub(crate) fn first_step_runs(&self, source: crate::ids::Uid, action: u8) -> bool {
        let act = self.action_of(source, action);
        let Some(first) = act.steps.first() else {
            return true;
        };
        let can_run = |step: usize| {
            let mut fresh = self.fresh_effect(source, action);
            fresh.step = step;
            self.can_use_step(&fresh)
        };
        if first.details.required {
            return can_run(0);
        }
        first.details.category_in_play_required.is_empty() || (0..act.steps.len()).any(can_run)
    }

    /// Ends the resolving effect (sim `FinalizeV3Action`, or `EndActionEarlyV3` on Cancel). When
    /// the attacked player is the one acting as it finishes (their own effect, or the turn
    /// player's handed to them by `ForceOpponent`) with more waiting, the sim's state becomes
    /// `Attack_BeforeBlocker` (`ResolveAction` 14907); Cancel doesn't go through there.
    pub(crate) fn end_effect(&mut self, finished: bool, ev: &mut Vec<Event>) {
        let a = self.effects.active.take().expect("an effect is resolving");
        self.effects.stop_after = None;
        ev.push(Event::EffectEnded { uid: a.source });
        self.end_look();
        if let Step::Blocker { attacker, target } = self.step
            && finished
            && a.seat != self.turn_player
            && !self.effects.pending.is_empty()
        {
            self.step = Step::BeforeBlocker { attacker, target };
        }
    }

    /// On a copy: the resolving effect ends as soon as `steps` of its steps are done, as if the
    /// card's data had no more. The board uses it to see what an effect's cost alone does.
    pub fn end_effect_after(&mut self, steps: usize) {
        self.effects.stop_after = Some(steps);
    }

    pub(crate) fn fresh_effect(&self, source: crate::ids::Uid, action: u8) -> ActiveEffect {
        let act = self.action_of(source, action);
        ActiveEffect {
            source,
            action,
            seat: self.card(source).owner,
            stack: self.effects.stack,
            step: 0,
            slot: 0,
            picked: vec![Vec::new(); act.steps.first().map_or(0, v3::Step::slots)],
            dons: vec![Vec::new(); act.steps.first().map_or(0, v3::Step::slots)],
            prev: Vec::new(),
            prev_dons: 0,
            prev_names: Vec::new(),
            shown: Vec::new(),
            forced: false,
            arrange: None,
            chance: false,
        }
    }

    pub(crate) fn kind_of(&self, uid: crate::ids::Uid) -> CardKind {
        self.db.def(self.card(uid).card).kind
    }
}
