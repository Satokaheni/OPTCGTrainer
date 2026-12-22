//! Damage to a Leader and the Life cards it takes (CR 7-1-4-1-1, 10-1-5).

use crate::actions::{Action, ButtonKind, Decision};
use crate::events::Event;
use crate::ids::{Uid, ZoneKind};
use crate::keywords::{has_banish, has_double_attack, has_trigger};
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
    /// `defender`'s Leader takes the damage of `attacker`'s attack: 1, or 2 one after the other with
    /// [Double Attack] (CR 7-1-4-1-1-3). Each damage is a hit: with no Life left it wins the game
    /// for the attacking player (CR 7-1-4-1-1-1), otherwise the top Life card goes to hand
    /// (CR 7-1-4-1-1-2) unless it has a [Trigger], and then its owner chooses first. With [Banish]
    /// the card is trashed instead and its [Trigger] isn't offered (CR 10-1-3). A second damage that
    /// finds no Life left isn't dealt (CR 7-1-4-1-1-3 repeats 7-1-4-1-1-2, which needs 1 or more
    /// Life; sim `CardDestroyedInBattle` 26163).
    pub(super) fn damage_leader(&mut self, attacker: Uid, defender: Uid, ev: &mut Vec<Event>) {
        let hits = if has_double_attack(self, attacker) { 2 } else { 1 };
        self.hit_leader(attacker, defender, hits, hits == 2, ev);
    }

    /// `hits` more damages, the first of them now. A hit that waits on a [Trigger] leaves the rest
    /// to [`Game::next_hit`].
    fn hit_leader(&mut self, attacker: Uid, defender: Uid, mut hits: u8, double: bool, ev: &mut Vec<Event>) {
        let victim = self.card(defender).owner;
        let banish = has_banish(self, attacker);
        while hits > 0 {
            hits -= 1;
            ev.push(Event::Damaged { seat: victim });
            let Some(&top) = self.zone_uids(victim, ZoneKind::Life).first() else {
                let outcome = Outcome {
                    winner: Some(victim.other()),
                    reason: EndReason::LifeOut,
                };
                self.finish(outcome, ev);
                return;
            };
            if double && hits == 0 {
                // A passive [Double Attack] acts when its second damage is dealt: a replay counts it
                // used then, not while it is merely in force.
                let passive = self.passives(attacker).find(|(_, e)| e.double_attack).map(|(i, _)| i);
                if let Some(action) = passive {
                    self.note_acted(attacker, action, 0);
                }
            }
            if banish {
                self.move_noted(top, ZoneKind::Trash, Place::Last, ev);
                // A passive [Banish] acts when it trashes a Life card: a replay counts it used then,
                // not while it is merely in force.
                let passive = self.passives(attacker).find(|(_, e)| e.banish).map(|(i, _)| i);
                if let Some(action) = passive {
                    self.note_acted(attacker, action, 0);
                }
            } else if has_trigger(self, top) {
                // The owner looks at the card to decide; the opponent doesn't.
                self.card_mut(top).known[victim.index()] = Knowledge::FULL;
                self.step = Step::LifeTrigger {
                    attacker,
                    defender,
                    card: top,
                    again: hits > 0,
                };
                return;
            } else {
                self.move_noted(top, ZoneKind::Hand, Place::Last, ev);
            }
            if self.zone_uids(victim, ZoneKind::Life).is_empty() {
                break;
            }
        }
        self.end_battle(ev);
    }

    /// After the first damage of [Double Attack] was settled: the second one, if the Leader has
    /// Life left to take it (sim `TriggerEnd_DoubleAttack` 26887, reached only with Life left).
    pub(crate) fn next_hit(&mut self, attacker: Uid, defender: Uid, ev: &mut Vec<Event>) {
        if self
            .zone_uids(self.card(defender).owner, ZoneKind::Life)
            .is_empty()
        {
            self.end_battle(ev);
        } else {
            self.hit_leader(attacker, defender, 1, true, ev);
        }
    }

    pub(super) fn trigger_decision(&self, card: Uid) -> Decision {
        let name = &self.db.def(self.card(card).card).name;
        let mut d = Decision::new(self.card(card).owner, Phase::LifeTrigger);
        d.offer(NO_TRIGGER, format!("Add {name} to your hand"));
        // An old card whose price is cards from the hand isn't asked about when the hand has too few (27643).
        let askable = self.db.def(self.card(card).card).actions.iter().any(|a| a.proc.trigger && !self.old_hand_price_short(card, a));
        if has_trigger(self, card) && askable {
            d.offer(TRIGGER, format!("Activate the [Trigger] of {name}"));
        }
        d
    }

    /// CR 10-1-5-1, 10-1-5-2: reveal the card and activate its [Trigger] instead of adding it to
    /// hand, or add it to hand without revealing it. CR 10-1-5-3: the [Trigger] resolves with the
    /// card in no area, and the card is trashed when the effects settle, or before a second damage.
    pub(super) fn answer_trigger(&mut self, card: Uid, activate: bool, ev: &mut Vec<Event>) {
        let Step::LifeTrigger {
            attacker,
            defender,
            again,
            ..
        } = self.step
        else {
            unreachable!("a Trigger is answered at its prompt");
        };
        if activate {
            self.show_cards(&[card], ev);
            self.lift(card);
            self.queue_trigger(card);
            self.step = Step::TriggerResolving {
                attacker,
                defender,
                card,
                again,
            };
        } else {
            self.move_noted(card, ZoneKind::Hand, Place::Last, ev);
            if again {
                self.next_hit(attacker, defender, ev);
            } else {
                self.end_battle(ev);
            }
        }
    }
}
