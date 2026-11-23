//! The step flow of the resolving effect (sim `NextV3ActionStep` 15983, `DoV3ActionStep` 634,
//! `CanUseV3ActionStep` 3612, `V3FullTargets` 16246, `FinalizeV3Action` 15919). What each typed
//! effect setting does is in `order::FLAGS`, in the order `DoV3ActionStep` runs them.

use optcg_cards::CardKind;

use super::{ActiveEffect, PendingEffect, Suspended, order};
use crate::events::Event;
use crate::ids::ZoneKind;
use crate::phase::Step;
use crate::state::Game;

/// How far below its own number an effect that steps aside is renumbered (sim 15973), so it goes
/// on right after the replacement effects, which are 20 below (sim 10545).
const ASIDE_STACK: u32 = 10;

/// Where the step machine goes next. Each arm is one of the sim's step functions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Flow {
    /// `NextV3ActionStep(n)`: end after a step marked `end_after_step`, else move to step `n`.
    Enter(usize),
    /// `SetupPendingActionTargets`, then `DoV3ActionStep` when it asks nothing.
    Setup,
    /// After a pick (`AttemptAddTargetV3`): ask again, or `V3FullTargets` when nothing is left.
    Retarget,
    /// `V3FullTargets`: the next target slot, or run the step.
    FullTargets,
    /// `DoV3ActionStep`.
    Do,
    /// `FinalizeV3Action`.
    Finish,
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
                Flow::Enter(n) => self.enter_step(n),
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

    fn enter_step(&mut self, n: usize) -> Flow {
        let a = self.active();
        let action = self.action_of(a.source, a.action).clone();
        if action.steps[a.step].details.end_after_step || n >= action.steps.len() {
            return Flow::Finish;
        }
        if self.replacement_waits(&action) {
            let mut effect = self.effects.active.take().expect("an effect is resolving");
            effect.stack -= ASIDE_STACK;
            self.effects.pending.push(PendingEffect {
                source: effect.source,
                action: effect.action,
                seat: effect.seat,
                stack: effect.stack,
                resume: Some(Box::new(Suspended { effect, next: n })),
            });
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
        a.prev = a.picked.first().cloned().unwrap_or_default();
        a.picked = vec![Vec::new(); next.targets.len()];
        a.slot = 0;
        a.step = n;
        Flow::Setup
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
        if !self.can_use_step(&a) {
            return if step.details.required {
                Flow::Finish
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
        for &(_, run) in order::FLAGS.iter() {
            // A setting may change what the next one sees (the look list, the chosen cards).
            let now = self.active().clone();
            if let Some(flow) = run(self, &now, &step, ev) {
                return flow;
            }
        }
        if self.action_of(a.source, a.action).proc.is_replacement() {
            self.apply_replacement(&a);
        }
        if self.active().arrange.is_some() {
            return Flow::Wait;
        }
        Flow::Enter(a.step + 1)
    }

    /// The sim's `CanUseV3ActionStep`, for the conditions typed so far. A `temp` action's steps
    /// run on a negated card (3616).
    pub(crate) fn can_use_step(&self, a: &ActiveEffect) -> bool {
        let step = &self.action_of(a.source, a.action).steps[a.step];
        let d = &step.details;
        let hand = |s| self.zone_uids(s, ZoneKind::Hand).len();
        let (me, opp) = (a.seat, a.seat.other());
        let below = |have: usize, need: u8| need > 0 && have < usize::from(need);
        let temp = self.action_of(a.source, a.action).temp;
        !(self.card(a.source).silenced && !temp
            || d.hand_x_or_less > 0 && hand(me) > usize::from(d.hand_x_or_less)
            || below(hand(me), d.hand_x_or_more)
            || below(hand(opp), d.opp_hand_x_or_more)
            || below(usize::from(self.don(me).active), d.available_don)
            || step.effect.don_tap > self.don(me).active
            || d.has_previous_targets && a.prev.is_empty()
            || d.board_less_than_cost_x > 0 && self.board_all_cost(me, d.board_less_than_cost_x)
            || below(a.shown.len(), d.top_deck_count_or_more)
            || !d.top_deck_has_category.is_empty()
                && !a
                    .shown
                    .iter()
                    .any(|&uid| self.has_any_category(uid, &d.top_deck_has_category)))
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
    /// at once, so it isn't offered.
    pub(crate) fn first_step_runs(&self, source: crate::ids::Uid, action: u8) -> bool {
        let act = self.action_of(source, action);
        let Some(first) = act.steps.first() else {
            return true;
        };
        !first.details.required || self.can_use_step(&self.fresh_effect(source, action))
    }

    /// Ends the resolving effect (sim `FinalizeV3Action`, or `EndActionEarlyV3` on Cancel). When
    /// the attacked player's effect finishes with more waiting, the sim's state becomes
    /// `Attack_BeforeBlocker` (`ResolveAction` 13858); Cancel doesn't go through there.
    pub(crate) fn end_effect(&mut self, finished: bool, ev: &mut Vec<Event>) {
        let a = self.effects.active.take().expect("an effect is resolving");
        ev.push(Event::EffectEnded { uid: a.source });
        if let Step::Blocker { attacker, target } = self.step
            && finished
            && self.card(a.source).owner != self.turn_player
            && !self.effects.pending.is_empty()
        {
            self.step = Step::BeforeBlocker { attacker, target };
        }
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
            picked: vec![Vec::new(); act.steps.first().map_or(0, |s| s.targets.len())],
            prev: Vec::new(),
            prev_names: Vec::new(),
            shown: Vec::new(),
            forced: false,
            arrange: None,
        }
    }

    pub(crate) fn kind_of(&self, uid: crate::ids::Uid) -> CardKind {
        self.db.def(self.card(uid).card).kind
    }
}
