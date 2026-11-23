//! Damage to a Leader and the Life cards it takes (CR 7-1-4-1-1, 10-1-5).

use crate::actions::{Action, ButtonKind, Decision};
use crate::events::Event;
use crate::ids::{Uid, ZoneKind};
use crate::keywords::has_trigger;
use crate::knowledge::Knowledge;
use crate::phase::{Phase, Step};
use crate::rules::checks::{EndReason, Outcome};
use crate::state::{Game, Place};

const NO_TRIGGER: Action = Action::Button {
    kind: ButtonKind::NoTrigger,
    choice: -1,
};
const TRIGGER: Action = Action::Button {
    kind: ButtonKind::Trigger,
    choice: -1,
};

impl Game {
    /// `victim`'s Leader takes 1 damage. With no Life left the attacking player wins as the damage
    /// is determined (CR 7-1-4-1-1-1). Otherwise the top Life card goes to hand (CR 7-1-4-1-1-2)
    /// unless it has a [Trigger], and then its owner chooses first.
    pub(super) fn damage_leader(&mut self, attacker: Uid, defender: Uid, ev: &mut Vec<Event>) {
        let victim = self.card(defender).owner;
        ev.push(Event::Damaged { seat: victim });
        let Some(&top) = self.zone_uids(victim, ZoneKind::Life).first() else {
            let outcome = Outcome {
                winner: Some(victim.other()),
                reason: EndReason::LifeOut,
            };
            self.finish(outcome, ev);
            return;
        };
        if has_trigger(self, top) {
            // The owner looks at the card to decide; the opponent doesn't.
            self.card_mut(top).known[victim.index()] = Knowledge::FULL;
            self.step = Step::LifeTrigger {
                attacker,
                defender,
                card: top,
            };
        } else {
            self.move_noted(top, ZoneKind::Hand, Place::Last, ev);
            self.end_battle(ev);
        }
    }

    pub(super) fn trigger_decision(&self, card: Uid) -> Decision {
        let name = &self.db.def(self.card(card).card).name;
        let mut d = Decision::new(self.card(card).owner, Phase::LifeTrigger);
        d.offer(NO_TRIGGER, format!("Add {name} to your hand"));
        if has_trigger(self, card) {
            d.offer(TRIGGER, format!("Activate the [Trigger] of {name}"));
        }
        d
    }

    /// CR 10-1-5-1, 10-1-5-2: reveal the card and activate its [Trigger] instead of adding it to
    /// hand, or add it to hand without revealing it. CR 10-1-5-3: the [Trigger] resolves with the
    /// card in no area, and the card is trashed after it (when the effects settle).
    pub(super) fn answer_trigger(&mut self, card: Uid, activate: bool, ev: &mut Vec<Event>) {
        let Step::LifeTrigger {
            attacker, defender, ..
        } = self.step
        else {
            unreachable!("a Trigger is answered at its prompt");
        };
        if activate {
            self.card_mut(card).known = [Knowledge::FULL; 2];
            ev.push(Event::Revealed { uid: card });
            self.lift(card);
            self.queue_trigger(card);
            self.step = Step::TriggerResolving {
                attacker,
                defender,
                card,
            };
        } else {
            self.move_noted(card, ZoneKind::Hand, Place::Last, ev);
            self.end_battle(ev);
        }
    }
}
