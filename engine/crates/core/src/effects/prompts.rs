//! What the resolving effect asks (sim `SetupPendingActionTargets` 31826, `PopulateV3Choice`
//! 31699, `V3StepCantCancel` 31681) and the answers, as decisions.

use optcg_cards::v3;

use super::ActiveEffect;
use super::steps::Flow;
use crate::actions::{Action, ButtonKind, Decision};
use crate::events::Event;
use crate::state::Game;

/// One prompt of a step. Which cards may be picked is computed live, as the bridge does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Prompt {
    /// `ConfirmAction`: use this step or not.
    Confirm { cancel: bool },
    /// `Choices`: one button per branch.
    Choose { cancel: bool },
    /// Choose cards. `select` confirms fewer than asked; without it only picks (and Cancel) end
    /// the prompt.
    Targets {
        cancel: bool,
        select: Option<ButtonKind>,
    },
    /// Put cards in order in a deck (D003), asked of their owner.
    Arrange,
}

const CANCEL: Action = Action::Button {
    kind: ButtonKind::Cancel,
    choice: -1,
};
const CONFIRM: Action = Action::Button {
    kind: ButtonKind::UseV3OnPlay,
    choice: -1,
};

impl Game {
    /// Sim `V3StepCantCancel` 31681.
    pub(super) fn cant_cancel(step: &v3::Step, a: &ActiveEffect) -> bool {
        step.details.no_cancel
            || (a.slot > 0 && step.details.full_targets_required.contains(&(a.slot as u8)))
    }

    /// The button that confirms a short choice, by the sim's precedence.
    fn select_button(step: &v3::Step, a: &ActiveEffect) -> ButtonKind {
        let t = &step.targets[a.slot];
        if step.effect.trash_card {
            ButtonKind::SelectTrashTargets
        } else if t.friendly_only {
            ButtonKind::SelectFriendlyTargets
        } else if t.enemy_only && t.deployed_character && !t.leader {
            ButtonKind::SelectEnemyCharacters
        } else if t.enemy_only && t.leader && !t.deployed_character {
            ButtonKind::SelectEnemyLeaders
        } else if t.enemy_only {
            ButtonKind::SelectEnemyTargets
        } else {
            ButtonKind::SelectTargets
        }
    }

    /// The prompt the current step shows, or `None` when it runs without asking. Fills automatic
    /// targets first, as the sim's count of remaining targets does.
    pub(crate) fn setup_prompt(&mut self) -> Option<Prompt> {
        self.fill_auto_targets();
        let a = self.effects.active.as_ref()?;
        if let Some(p) = self.prompt(a) {
            return Some(p);
        }
        (self.can_use_step(a) && self.arrange_look_list()).then_some(Prompt::Arrange)
    }

    pub(crate) fn prompt(&self, a: &ActiveEffect) -> Option<Prompt> {
        if a.arrange.is_some() {
            return Some(Prompt::Arrange);
        }
        if !self.can_use_step(a) {
            return None;
        }
        let step = self.step_of(a);
        let cant_cancel = Self::cant_cancel(&step, a);
        if step.details.confirm_action {
            return Some(Prompt::Confirm {
                cancel: !step.details.no_cancel,
            });
        }
        if !step.effect.choices.is_empty() {
            return Some(Prompt::Choose {
                cancel: !cant_cancel,
            });
        }
        if self.remaining(&step, a) == 0 {
            return None;
        }
        let populate = Prompt::Targets {
            cancel: !cant_cancel,
            select: Some(Self::select_button(&step, a)),
        };
        if self.needs_deploy_swap(&step, a) {
            return Some(Prompt::Targets {
                cancel: false,
                select: None,
            });
        }
        if step.details.full_targets_required.contains(&(a.slot as u8)) {
            return Some(if cant_cancel && !self.any_viable(&step, a) {
                populate
            } else {
                Prompt::Targets {
                    cancel: !cant_cancel,
                    select: None,
                }
            });
        }
        Some(populate)
    }

    pub(crate) fn effect_decision(&self, a: &ActiveEffect) -> Decision {
        let actor = a.arrange.as_ref().and_then(|r| self.arrange_owner(r)).unwrap_or(a.seat);
        let mut d = Decision::new(actor, self.phase());
        let prompt = self.prompt(a).expect("an effect waits only at a prompt");
        let step = self.step_of(a);
        let name = self.db.def(self.card(a.source).card).name.clone();
        match prompt {
            Prompt::Confirm { cancel } => {
                if cancel {
                    d.offer(CANCEL, "Don't use it");
                }
                d.offer(CONFIRM, format!("Use {name}'s effect"));
            }
            Prompt::Choose { cancel } => {
                if cancel {
                    d.offer(CANCEL, "Don't use it");
                }
                for (i, c) in step.effect.choices.iter().enumerate() {
                    d.offer(
                        Action::Button {
                            kind: ButtonKind::V3Choice,
                            choice: i as i8,
                        },
                        format!("Choose {}", c.button_text),
                    );
                }
            }
            Prompt::Arrange => {
                let arrange = a.arrange.as_ref().expect("the prompt is an arrangement");
                self.arrange_decision(arrange, &mut d);
            }
            Prompt::Targets { cancel, select } => {
                if cancel {
                    d.offer(CANCEL, "Don't use it");
                }
                if let Some(kind) = select {
                    d.offer(Action::Button { kind, choice: 0 }, "Done choosing");
                }
                for uid in self.viable_targets(&step, a) {
                    let label = if self.card(uid).known[a.seat.index()].identity {
                        format!("Choose {}", self.db.def(self.card(uid).card).name)
                    } else {
                        "Choose a card".to_owned()
                    };
                    d.offer(Action::Pick(uid), label);
                }
            }
        }
        d
    }

    /// Runs the player's answer to the current prompt; it is one of the decision's options.
    pub(crate) fn answer_prompt(&mut self, act: Action, ev: &mut Vec<Event>) {
        let flow = match act {
            Action::Button {
                kind: ButtonKind::Cancel,
                ..
            } => {
                self.end_effect(false, ev);
                return;
            }
            Action::Button {
                kind: ButtonKind::UseV3OnPlay,
                ..
            } => Flow::FullTargets,
            Action::Button {
                kind: ButtonKind::FinalizeTopDeck,
                ..
            } => {
                self.finish_arrange(ev);
                return;
            }
            Action::Pick(uid)
                if self
                    .effects
                    .active
                    .as_ref()
                    .is_some_and(|a| a.arrange.is_some()) =>
            {
                if self.place_next(uid) {
                    self.finish_arrange(ev);
                }
                return;
            }
            Action::Button {
                kind: ButtonKind::V3Choice,
                choice,
            } => {
                let a = self
                    .effects
                    .active
                    .as_ref()
                    .expect("an effect is resolving");
                let jump = self.step_of(a).effect.choices[choice as usize].jump_to_step;
                Flow::Enter(usize::from(jump))
            }
            Action::Button { .. } => {
                let a = self
                    .effects
                    .active
                    .as_ref()
                    .expect("an effect is resolving");
                let step = self.step_of(a);
                if step.details.required && self.remaining(&step, a) > 0 {
                    Flow::Finish
                } else {
                    Flow::FullTargets
                }
            }
            Action::Pick(uid) => {
                let a = self
                    .effects
                    .active
                    .as_mut()
                    .expect("an effect is resolving");
                let slot = a.slot;
                a.picked[slot].push(uid);
                let a = self
                    .effects
                    .active
                    .as_ref()
                    .expect("an effect is resolving");
                if self.needs_deploy_swap(&self.step_of(a), a) && a.picked[a.slot].len() == 1 {
                    // CR 3-7-6-1: the card to play into a full field is revealed before the
                    // Character to trash is chosen, as in the Main Phase.
                    self.card_mut(uid).known = [crate::knowledge::Knowledge::FULL; 2];
                    ev.push(Event::Revealed { uid });
                }
                Flow::Retarget
            }
            _ => unreachable!("an effect prompt offers buttons and picks only: {act:?}"),
        };
        self.drive(flow, ev);
    }
}
