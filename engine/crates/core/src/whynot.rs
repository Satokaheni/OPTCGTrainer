use std::fmt;

use crate::actions::{Action, ButtonKind};
use crate::ids::{Seat, Uid, ZoneKind};
use crate::keywords::{has_blocker, has_rush, has_rush_characters, has_trigger};
use crate::phase::Step;
use crate::state::Game;
use optcg_cards::CardKind;

/// Why an action isn't allowed: a stable `rule` id and a plain sentence for the player.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WhyNot {
    pub rule: &'static str,
    pub text: String,
}

/// An action `apply` refused, with the reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Illegal {
    pub why: WhyNot,
}

impl fmt::Display for Illegal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.why.text, self.why.rule)
    }
}

impl std::error::Error for Illegal {}

fn why(rule: &'static str, text: impl Into<String>) -> Option<WhyNot> {
    Some(WhyNot {
        rule,
        text: text.into(),
    })
}

impl Game {
    /// `None` when `a` is one of the current decision's options, which `apply` accepts.
    pub fn why_not(&self, a: &Action) -> Option<WhyNot> {
        if matches!(self.step, Step::Over(_)) {
            return why("game_over", "The game is over.");
        }
        if self.decision.options.contains(a) {
            return None;
        }
        self.explain(a)
    }

    /// As [`Game::why_not`], for `seat` asking: anyone but the deciding player isn't up.
    pub fn why_not_for(&self, seat: Seat, a: &Action) -> Option<WhyNot> {
        if matches!(self.step, Step::Over(_)) {
            return self.why_not(a);
        }
        if seat != self.decision.actor {
            return why("not_your_turn", "It is not your turn to decide.");
        }
        self.why_not(a)
    }

    fn explain(&self, a: &Action) -> Option<WhyNot> {
        let actor = self.decision.actor;
        let wrong_phase = || why("wrong_phase", "That can't be done right now.");
        if let Some(e) = &self.effects.active {
            if let Action::Pick(uid) = *a
                && let Some(w) = self.explain_override_leader(e, uid)
            {
                return Some(w);
            }
            return match a {
                Action::Pick(_) => why("bad_target", "That card can't be chosen for this effect."),
                Action::PickDon(_) => why("bad_target", "That DON!! can't be chosen for this effect."),
                _ => why("not_offered", "Answer the effect's choice first."),
            };
        }
        if !self.effects.pending.is_empty() && !matches!(self.step, Step::LifeTrigger { .. }) {
            return why("choose_order", "Choose which effect resolves first.");
        }
        match *a {
            Action::Button { kind, .. } => match (self.step, kind) {
                (
                    Step::Mulligan { .. },
                    ButtonKind::StartingHandKeep | ButtonKind::StartingHandMulligan,
                )
                | (Step::Blocker { .. }, ButtonKind::NoBlocker)
                | (Step::Counter { .. }, ButtonKind::ResolveAttack)
                | (Step::LifeTrigger { .. }, ButtonKind::NoTrigger) => {
                    why("not_offered", "That is not one of the choices.")
                }
                (Step::LifeTrigger { card, .. }, ButtonKind::Trigger) => {
                    if has_trigger(self, card) {
                        why("not_offered", "That is not one of the choices.")
                    } else {
                        why("no_trigger", "That card has no [Trigger] to activate.")
                    }
                }
                _ => wrong_phase(),
            },
            Action::Deploy(uid) => {
                if !matches!(self.step, Step::Main) {
                    return wrong_phase();
                }
                let Some(c) = self.find(uid) else {
                    return why("no_such_card", "There is no such card.");
                };
                if c.owner != actor {
                    return why("not_your_card", "That card is not yours.");
                }
                let def = self.db.def(c.card);
                if self.zone_of(uid) != ZoneKind::Hand {
                    return why("not_in_hand", format!("{} is not in your hand.", def.name));
                }
                if !matches!(def.kind, CardKind::Character | CardKind::Stage) {
                    return why(
                        "not_playable",
                        format!(
                            "{} is an Event: it is activated with its [Main] effect, not played.",
                            def.name
                        ),
                    );
                }
                if self.play_is_locked(uid) {
                    return why(
                        "cant_play_characters",
                        "An effect stops you playing Character cards this turn.",
                    );
                }
                let (cost, active) = (self.cost_of(uid), self.don(actor).active);
                if cost <= active {
                    return why(
                        "not_offered",
                        format!("{} is not one of the choices.", def.name),
                    );
                }
                why(
                    "not_enough_don",
                    format!(
                        "{} costs {cost} DON!!, and you have {active} active.",
                        def.name
                    ),
                )
            }
            Action::AttachDon(uid) => {
                if !matches!(self.step, Step::Main) {
                    return wrong_phase();
                }
                let Some(c) = self.find(uid) else {
                    return why("no_such_card", "There is no such card.");
                };
                if c.owner != actor {
                    return why("not_your_card", "That card is not yours.");
                }
                let name = &self.db.def(c.card).name;
                if !matches!(self.zone_of(uid), ZoneKind::Leader | ZoneKind::Characters) {
                    return why(
                        "bad_target",
                        format!("DON!! can only be given to a Leader or a Character, not {name}."),
                    );
                }
                why(
                    "not_enough_don",
                    format!("You have no active DON!! to give {name}."),
                )
            }
            Action::Attack(uid) => {
                if !matches!(self.step, Step::Main) {
                    return wrong_phase();
                }
                let Some(c) = self.find(uid) else {
                    return why("no_such_card", "There is no such card.");
                };
                if c.owner != actor {
                    return why("not_your_card", "That card is not yours.");
                }
                let name = &self.db.def(c.card).name;
                if !matches!(self.zone_of(uid), ZoneKind::Leader | ZoneKind::Characters) {
                    return why(
                        "bad_attacker",
                        format!("{name} is not a Leader or Character in play."),
                    );
                }
                if self.turn <= 2 {
                    return why(
                        "first_turn_no_battle",
                        "Neither player can battle on their first turn.",
                    );
                }
                if c.rested {
                    return why("rested", format!("{name} is rested."));
                }
                if c.sick && !has_rush(self, uid) && !has_rush_characters(self, uid) {
                    return why("summoning_sick", format!("{name} was played this turn."));
                }
                if self.cant_attack(uid) {
                    return why("cant_attack", format!("An effect stops {name} attacking."));
                }
                if self.cant_rest(uid) {
                    return why("cant_rest", format!("{name} can't be rested, so it can't attack."));
                }
                if self.attack_targets(uid).is_empty() {
                    return why("no_target", format!("{name} has nothing it can attack."));
                }
                why("not_offered", format!("{name} is not one of the choices."))
            }
            Action::EndTurn | Action::PickDon(_) => wrong_phase(),
            Action::Pick(uid) => match self.step {
                Step::DeploySwap { .. } => {
                    why("bad_target", "Pick one of your Characters to trash.")
                }
                Step::AttackTarget { .. } => self.explain_target(uid),
                Step::Blocker { .. } => self.explain_blocker(uid),
                Step::Counter { .. } => self.explain_counter(uid),
                _ => wrong_phase(),
            },
            Action::Activate { card, choice } => {
                if !matches!(self.step, Step::Main) {
                    return wrong_phase();
                }
                let Some(c) = self.find(card) else {
                    return why("no_such_card", "There is no such card.");
                };
                if c.owner != actor {
                    return why("not_your_card", "That card is not yours.");
                }
                let def = self.db.def(c.card);
                let in_play = [ZoneKind::Leader, ZoneKind::Characters, ZoneKind::Stage]
                    .into_iter()
                    .any(|z| self.in_zone(card, z));
                let event_in_hand =
                    def.kind == CardKind::Event && self.in_zone(card, ZoneKind::Hand);
                if !in_play && !event_in_hand {
                    return why(
                        "not_in_play",
                        format!("{}'s effect can't be activated from where it is.", def.name),
                    );
                }
                let text = match self.why_not_activatable(card, choice) {
                    "no_ability" => format!("{} has no such effect to activate.", def.name),
                    "once_per_turn" => {
                        format!(
                            "{}'s effect is [Once Per Turn] and was used this turn.",
                            def.name
                        )
                    }
                    "not_enough_don" => {
                        let needed = def
                            .actions
                            .get(usize::from(choice))
                            .map_or(0, |a| self.event_don_needed(card, a));
                        format!("{} needs {needed} active DON!! and you have {}.", def.name, self.don(c.owner).active)
                    }
                    "cant_rest" => {
                        format!("{} can't be rested, so its effect can't be paid.", def.name)
                    }
                    _ => format!("{}'s effect can't be activated now.", def.name),
                };
                Some(WhyNot {
                    rule: self.why_not_activatable(card, choice),
                    text,
                })
            }
        }
    }

    /// A Leader that another description of the step's cards names (ST32-001: "your <Slash> attribute Leader or 1 of
    /// your DON!! cards") but can't be taken now: rested where it must be active, or without the attribute.
    fn explain_override_leader(&self, e: &crate::effects::ActiveEffect, uid: Uid) -> Option<WhyNot> {
        if e.chance || self.find(uid).is_none() || !self.in_zone(uid, ZoneKind::Leader) || self.card(uid).owner != e.seat {
            return None;
        }
        let step = self.step_of(e);
        let o = step.target_overrides.iter().find(|o| o.leader && o.friendly_only)?;
        let def = self.db.def(self.card(uid).card);
        if o.active_only && self.card(uid).rested {
            return why("rested", format!("{} is rested, so it can't be chosen for this.", def.name));
        }
        if !o.only_strike_types.is_empty() && !def.attributes.iter().any(|a| o.only_strike_types.contains(a)) {
            let names = ["Strike", "Slash", "Ranged", "Special", "Wisdom", "None"];
            let wanted: Vec<String> = o.only_strike_types.iter().map(|&a| format!("<{}>", names.get(usize::from(a)).copied().unwrap_or("None"))).collect();
            return why("bad_target", format!("{} doesn't have the {} attribute.", def.name, wanted.join(" or ")));
        }
        None
    }

    fn explain_target(&self, uid: Uid) -> Option<WhyNot> {
        let Some(c) = self.find(uid) else {
            return why("no_such_card", "There is no such card.");
        };
        let name = &self.db.def(c.card).name;
        let zone = self.zone_of(uid);
        let any_character = self.attacker().is_some_and(|a| self.card(a).can_attack_active);
        if c.owner == self.decision.actor || !matches!(zone, ZoneKind::Leader | ZoneKind::Characters) {
            return why(
                "bad_target",
                if any_character {
                    "Attack the opposing Leader or one of their Characters."
                } else {
                    "Attack the opposing Leader or one of their rested Characters."
                },
            );
        }
        if zone == ZoneKind::Characters && !c.rested && !any_character {
            return why(
                "not_rested",
                format!("{name} is active: only a rested Character can be attacked."),
            );
        }
        if let Some(attacker) = self.attacker() {
            if zone == ZoneKind::Leader && self.card(attacker).sick && !has_rush(self, attacker) {
                return why(
                    "rush_character",
                    "Played this turn, it can attack only Characters ([Rush: Character]).",
                );
            }
            let only = self.only_attackable_names(c.owner);
            if !only.is_empty() && (zone == ZoneKind::Leader || !only.contains(&name.as_str())) {
                return why("only_attack_name", format!("Only {} can be attacked.", only.join(" or ")));
            }
        }
        why("not_offered", format!("{name} is not one of the choices."))
    }

    fn explain_blocker(&self, uid: Uid) -> Option<WhyNot> {
        let Some(c) = self.find(uid) else {
            return why("no_such_card", "There is no such card.");
        };
        if c.owner != self.decision.actor {
            return why("not_your_card", "That card is not yours.");
        }
        let name = &self.db.def(c.card).name;
        if self.zone_of(uid) != ZoneKind::Characters {
            return why("bad_blocker", format!("{name} is not a Character in play."));
        }
        if c.rested {
            return why("rested", format!("{name} is rested and can't block."));
        }
        if self.cant_rest(uid) {
            return why("cant_rest", format!("{name} can't be rested, so it can't block."));
        }
        if c.lose_blocker {
            return why("lose_blocker", format!("{name} can't activate [Blocker] this turn."));
        }
        if !has_blocker(self, uid) {
            return why("no_blocker", format!("{name} has no [Blocker]."));
        }
        if let Some(attacker) = self.attacker()
            && crate::keywords::unblockable(self, attacker)
        {
            return why("unblockable", "The attacker can't be blocked.");
        }
        why("not_offered", format!("{name} is not one of the choices."))
    }

    fn explain_counter(&self, uid: Uid) -> Option<WhyNot> {
        let Some(c) = self.find(uid) else {
            return why("no_such_card", "There is no such card.");
        };
        if c.owner != self.decision.actor {
            return why("not_your_card", "That card is not yours.");
        }
        let name = &self.db.def(c.card).name;
        if self.zone_of(uid) != ZoneKind::Hand {
            return why("not_in_hand", format!("{name} is not in your hand."));
        }
        if self.hand_counter(uid) == 0 && !self.counter_event_usable(uid) {
            return why(
                "no_counter",
                format!("{name} has no counter value or [Counter] to use."),
            );
        }
        why("not_offered", format!("{name} is not one of the choices."))
    }

    /// The cost to play `uid`: [`Game::cost`] as a DON!! count.
    pub(crate) fn cost_of(&self, uid: Uid) -> u8 {
        u8::try_from(self.cost(uid)).unwrap_or(0)
    }
}
