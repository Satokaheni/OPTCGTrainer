//! The rules of play. [`Game::apply`] is the only way a game moves forward: it checks the action
//! against the current decision, runs it, runs the rule check (CR 9) and rebuilds the decision.

mod battle;
pub(crate) mod checks;
mod life;
mod main;
mod turn;

#[cfg(test)]
mod double_attack;
#[cfg(test)]
mod tests;

use crate::actions::{Action, ButtonKind, Decision};
use crate::events::Event;
use crate::phase::{Phase, Step};
use crate::state::Game;
use crate::whynot::Illegal;

impl Game {
    /// The choice the game is waiting for. It is the whole table's choice: a seat that must not see
    /// hidden cards decides from [`Game::seat_copy`] and maps its answer back by uid.
    pub fn decision(&self) -> &Decision {
        &self.decision
    }

    pub(crate) fn decide(&self) -> Decision {
        if let Step::Over(_) = self.step {
            return Decision::new(self.turn_player, Phase::GameOver);
        }
        if let Some(a) = &self.effects.active {
            return self.effect_decision(a);
        }
        if !self.effects.pending.is_empty() && !matches!(self.step, Step::LifeTrigger { .. }) {
            return self.order_decision();
        }
        match self.step {
            Step::Mulligan { seat } => self.mulligan_decision(seat),
            Step::Main => self.main_decision(),
            Step::DeploySwap { .. } => self.swap_decision(),
            Step::AttackTarget { attacker } => self.target_decision(attacker),
            Step::Blocker { attacker, target } | Step::BeforeBlocker { attacker, target } => {
                self.blocker_decision(attacker, target)
            }
            Step::Counter { defender, .. } => self.counter_decision(defender),
            Step::LifeTrigger { card, .. } => self.trigger_decision(card),
            Step::TriggerResolving { .. }
            | Step::KoResolving { .. }
            | Step::DamageWaits { .. }
            | Step::EndingTurn
            | Step::Over(_) => {
                unreachable!(
                    "a resolving Trigger or K.O. always has its effect or none left: {:?}",
                    self.step
                )
            }
        }
    }

    /// Runs one of the current decision's options. Anything else is refused with the reason and
    /// leaves the game as it was.
    pub fn apply(&mut self, a: &Action) -> Result<Vec<Event>, Illegal> {
        if let Some(why) = self.why_not(a) {
            return Err(Illegal { why });
        }
        let before = self.phase();
        let mut ev = Vec::new();
        if self.effects.active.is_some() {
            self.answer_prompt(*a, &mut ev);
        } else if !self.effects.pending.is_empty() && !matches!(self.step, Step::LifeTrigger { .. }) {
            self.answer_order(*a, &mut ev);
        } else {
            self.answer_step(*a, &mut ev);
        }
        self.run_effects(&mut ev);
        self.check_rules(&mut ev);
        debug_assert!(self.held_within_counts(), "a hold is left on a DON!! that is not there: {:?} {:?}", self.don, self.held);
        self.decision = self.decide();
        let after = self.phase();
        if after != before && after != Phase::GameOver {
            ev.push(Event::PhaseChanged(after));
        }
        Ok(ev)
    }

    fn answer_step(&mut self, a: Action, ev: &mut Vec<Event>) {
        match (self.step, a) {
            (
                Step::Mulligan { seat },
                Action::Button {
                    kind: ButtonKind::StartingHandKeep,
                    ..
                },
            ) => {
                self.answer_mulligan(seat, false, ev);
            }
            (
                Step::Mulligan { seat },
                Action::Button {
                    kind: ButtonKind::StartingHandMulligan,
                    ..
                },
            ) => {
                self.answer_mulligan(seat, true, ev);
            }
            (Step::Main, Action::Deploy(uid)) => self.deploy(uid, ev),
            (Step::Main, Action::Activate { card, choice }) => self.activate_main(card, choice, ev),
            (Step::Main, Action::AttachDon(uid)) => self.attach_don(uid, ev),
            (Step::Main, Action::Attack(uid)) => self.declare_attack(uid, ev),
            (Step::Main, Action::EndTurn) => self.end_turn(ev),
            (Step::DeploySwap { card }, Action::Pick(uid)) => {
                self.finish_deploy_swap(card, uid, ev)
            }
            (Step::AttackTarget { attacker }, Action::Pick(target)) => {
                self.choose_target(attacker, target, ev)
            }
            (
                Step::Blocker { attacker, target },
                Action::Button {
                    kind: ButtonKind::NoBlocker,
                    ..
                },
            ) => self.decline_block(attacker, target),
            (Step::Blocker { attacker, .. }, Action::Pick(blocker)) => {
                self.block(attacker, blocker, ev)
            }
            (Step::Counter { .. }, Action::Pick(card)) => self.use_counter(card, ev),
            (
                Step::Counter { attacker, defender },
                Action::Button {
                    kind: ButtonKind::ResolveAttack,
                    ..
                },
            ) => self.resolve_attack(attacker, defender, ev),
            (
                Step::LifeTrigger { card, .. },
                Action::Button {
                    kind: ButtonKind::Trigger,
                    ..
                },
            ) => self.answer_trigger(card, true, ev),
            (
                Step::LifeTrigger { card, .. },
                Action::Button {
                    kind: ButtonKind::NoTrigger,
                    ..
                },
            ) => self.answer_trigger(card, false, ev),
            _ => unreachable!("only offered actions pass why_not: {a:?}"),
        }
    }
}
