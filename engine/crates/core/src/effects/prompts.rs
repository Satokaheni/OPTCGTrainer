//! What the resolving effect asks (sim `SetupPendingActionTargets` 31826, `PopulateV3Choice`
//! 31699, `V3StepCantCancel` 31681) and the answers, as decisions.

use optcg_cards::v3;

use super::steps::Flow;
use super::{ActiveEffect, OptionalUse};
use crate::actions::{Action, ButtonKind, Decision, DonSpot};
use crate::events::Event;
use crate::ids::Seat;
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
    /// Whether to use the [Trigger] of a card effect damage put in the hand (a `chance`).
    Chance,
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
    /// Sim `V3StepCantCancel` 31681. The second part of a price that starts with "DON!! -N" has no
    /// way out either: the first part is paid by then, and a price paid in part is not paid
    /// (CR 8-3-1-3, D025). Four of the five cards of that shape say so in their data
    /// (`NoCancel`); OP06-062 Judge's lacks it.
    pub(super) fn cant_cancel(&self, step: &v3::Step, a: &ActiveEffect) -> bool {
        step.details.no_cancel
            || super::order::hand_price(self.action_of(a.source, a.action), a.step) > 0
            || (a.slot > 0 && step.details.full_targets_required.contains(&(a.slot as u8)))
            // Sim 32989: once a DON!! is returned the price is being paid and there is no way out.
            || (step.effect.don_minus > 0 && Self::picked_n(a) > 0)
    }

    /// Whether the step is paid for what follows ("You may trash 2 cards: ..."): the player may say
    /// no to it here, or said yes to the action's "use this?" before it. A price is all or nothing.
    /// Any other step that must be done in full takes as many cards as there are (CR 1-3-2), which
    /// the sim doesn't (`V3NextStep` 17326 ends the effect: D027).
    fn is_price(&self, step: &v3::Step, a: &ActiveEffect) -> bool {
        !self.cant_cancel(step, a)
            || self.action_of(a.source, a.action).steps[..a.step]
                .iter()
                .any(|s| s.details.confirm_action)
    }

    /// The button that confirms a short choice, by the sim's precedence. It is named from the
    /// sim's own data where a card follows its words instead: the recordings name the button
    /// that way, and the number of the step and the target is the same in both.
    fn select_button(&self, step: &v3::Step, a: &ActiveEffect) -> ButtonKind {
        let sim = self
            .db
            .def(self.card(a.source).card)
            .sim_actions
            .as_ref()
            .and_then(|actions| actions.get(usize::from(a.action))?.steps.get(a.step)?.targets.get(a.slot));
        let t = sim.unwrap_or(&step.targets[a.slot]);
        if step.effect.optional_return_don {
            ButtonKind::SelectOptionalReturnDon
        } else if step.effect.trash_card {
            ButtonKind::SelectTrashTargets
        } else if t.friendly_only {
            ButtonKind::SelectFriendlyTargets
        } else if t.enemy_only && t.deployed_character && !t.leader {
            ButtonKind::SelectEnemyCharacters
        } else if t.enemy_only && t.leader && !t.deployed_character {
            ButtonKind::SelectEnemyLeaders
        } else if t.enemy_only && t.stage_card && !t.don_area_card && !t.deployed_character {
            ButtonKind::SelectEnemyStage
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
        if a.chance {
            return Some(Prompt::Chance);
        }
        if !self.can_use_step(a) {
            return None;
        }
        let step = self.step_of(a);
        let cant_cancel = self.cant_cancel(&step, a);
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
        if self.needs_self_deploy_swap(&step, a) {
            // Sim 32053: the Characters to choose from, and Cancel.
            return Some(Prompt::Targets {
                cancel: true,
                select: None,
            });
        }
        if step.effect.don_minus > 0 {
            // A price is paid in full: no Select button, as the sim shows one once nothing is left
            // to pick (33152), which ends the effect with the price half paid (D028).
            return Some(Prompt::Targets { cancel: !cant_cancel, select: None });
        }
        let populate = Prompt::Targets {
            cancel: !cant_cancel,
            select: Some(self.select_button(&step, a)),
        };
        if self.needs_deploy_swap(&step, a) {
            return Some(Prompt::Targets {
                cancel: false,
                select: None,
            });
        }
        // "Select your Leader or 1 of your Characters": the redirect that was paid for can't be
        // declined, though the data leaves out `FullTargetsRequired` and the sim shows Select
        // with nothing chosen (D042).
        if step.details.full_targets_required.contains(&(a.slot as u8)) || step.effect.become_defender_character {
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

    /// `Some` only while `seat` is at the first question of an effect the game raised ([On Play],
    /// [When Attacking], [On Your Opponent's Attack] and the like), nothing is chosen yet, and it
    /// may be answered with no. Never for an effect the player started themselves with Activate
    /// or Counter, which is a click and not a question, nor for a [Trigger] they pressed, nor for a
    /// replacement ("instead") effect, whose no changes what happens to the card it covers.
    pub fn optional_use(&self, seat: Seat) -> Option<OptionalUse> {
        let a = self.effects.active.as_ref()?;
        let fresh = a.step == 0
            && a.slot == 0
            && !a.forced
            && a.arrange.is_none()
            && a.prev.is_empty()
            && a.shown.is_empty()
            && a.picked.iter().all(Vec::is_empty)
            && a.dons.iter().all(Vec::is_empty);
        if self.outcome().is_some()
            || !fresh
            || self.decision.actor != seat
            || a.seat != seat
            || !self.card(a.source).known[seat.index()].identity
        {
            return None;
        }
        let action = self.action_of(a.source, a.action);
        let proc = &action.proc;
        if proc.activate_main
            || proc.counter
            || proc.trigger
            || proc.passive
            || proc.is_replacement()
        {
            return None;
        }
        let may_say_no = matches!(
            self.prompt(a),
            Some(
                Prompt::Confirm { cancel: true }
                    | Prompt::Choose { cancel: true }
                    | Prompt::Targets { cancel: true, .. }
            )
        );
        may_say_no.then(|| OptionalUse {
            source: a.source,
            card: self.card(a.source).card,
            action: a.action,
            cost_steps: action
                .steps
                .iter()
                .take_while(|step| step.details.required)
                .count(),
        })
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
                    let damage = self.action_of(a.source, a.action).proc.pre_take_damage;
                    d.offer(CANCEL, if damage { "Take the damage" } else { "Don't use it" });
                }
                d.offer(CONFIRM, format!("Use {name}'s effect"));
            }
            Prompt::Choose { cancel } => {
                if cancel {
                    // Cancel after a step that did something ends the effect where it stands (EB05-033 Robin's "up to
                    // 4"): what was done before stays done, so it is no "don't use it".
                    let acted = self.action_of(a.source, a.action).steps[..a.step].iter().any(|s| super::order::can_act(&s.effect));
                    d.offer(CANCEL, if acted { "Stop here" } else { "Don't use it" });
                }
                for (i, c) in step.effect.offered_choices() {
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
            Prompt::Chance => {
                d.offer(Action::Button { kind: ButtonKind::NoTriggerOutOfOrder, choice: -1 }, format!("Keep {name} in your hand"));
                // As at a hit (`trigger_decision`): an old card whose price is hand cards isn't asked about with too few.
                let askable = self.db.def(self.card(a.source).card).actions.iter().any(|x| x.proc.trigger && !self.old_hand_price_short(a.source, x));
                if askable {
                    d.offer(Action::Button { kind: ButtonKind::TriggerOutOfOrder, choice: -1 }, format!("Activate the [Trigger] of {name}"));
                }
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
                for spot in self.viable_dons(&step, a) {
                    d.offer(Action::PickDon(spot), self.don_label(spot, a.seat));
                }
            }
        }
        d
    }

    /// The words of a DON!! pick for `seat`, who is picking.
    fn don_label(&self, spot: DonSpot, seat: crate::ids::Seat) -> String {
        let whose = |s| if s == seat { "your" } else { "your opponent's" };
        match spot {
            DonSpot::Active { seat: s, held: false } => format!("Choose an active DON!! of {}", whose(s)),
            DonSpot::Active { seat: s, held: true } => {
                format!("Choose an active DON!! of {} that stays as it is next turn", whose(s))
            }
            DonSpot::Rested { seat: s, held: false } => format!("Choose a rested DON!! of {}", whose(s)),
            DonSpot::Rested { seat: s, held: true } => {
                format!("Choose a rested DON!! of {} that stays rested next turn", whose(s))
            }
            DonSpot::Given(uid) => format!(
                "Choose a DON!! given to {}",
                self.db.def(self.card(uid).card).name
            ),
        }
    }

    /// Runs the player's answer to the current prompt; it is one of the decision's options.
    pub(crate) fn answer_prompt(&mut self, act: Action, ev: &mut Vec<Event>) {
        let flow = match act {
            Action::Button { kind: ButtonKind::NoTriggerOutOfOrder, .. } => {
                // `NoTrigger(bOutOfOrder)` 30122: the card stays in the hand, unrevealed.
                self.effects.active = None;
                return;
            }
            Action::Button { kind: ButtonKind::TriggerOutOfOrder, .. } => {
                let card = self.active().source;
                self.effects.active = None;
                self.use_trigger_from_hand(card, ev);
                return;
            }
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
                let step = self.step_of(a);
                let jump = step.effect.choices[choice as usize].jump_to_step;
                Flow::Enter(usize::from(jump))
            }
            Action::Button { .. } => {
                let a = self
                    .effects
                    .active
                    .as_ref()
                    .expect("an effect is resolving");
                let step = self.step_of(a);
                if step.details.required && self.remaining(&step, a) > 0 && self.is_price(&step, a) {
                    Flow::Finish
                } else {
                    Flow::FullTargets
                }
            }
            Action::PickDon(spot) => {
                let a = self.effects.active.as_mut().expect("an effect is resolving");
                let slot = a.slot;
                a.dons[slot].push(spot);
                let a = self.active().clone();
                let e = self.step_of(&a).effect;
                if e.don_minus > 0 || e.optional_return_don {
                    let seat = self.return_don(spot, ev);
                    if super::order::forced_return(self.action_of(a.source, a.action), a.step) {
                        self.note_acted(a.source, a.action, a.step as u8);
                    }
                    self.queue_don_returned(seat);
                }
                Flow::Retarget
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
                    self.show_hand_cards(&[uid], ev);
                }
                Flow::Retarget
            }
            _ => unreachable!("an effect prompt offers buttons and picks only: {act:?}"),
        };
        self.drive(flow, ev);
    }
}
