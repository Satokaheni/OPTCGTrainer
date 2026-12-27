//! Which waiting effect resolves next (sim `CheckPendingActions` 33450, `CreateActionChoices`
//! 32507, `InvalidV3ActionChoice` 21207, `ClearInvalidPending` 33271, `StartUsingV3Action` 31957),
//! and what the turn does once none is left.

use super::steps::Flow;
use super::{ActiveEffect, ORDER_BASE, Suspended};
use crate::actions::{Action, Decision};
use crate::events::Event;
use crate::ids::{Seat, Uid, ZoneKind};
use crate::phase::Step;
use crate::state::{Game, Place};

enum Next {
    Start(usize),
    Ask,
}

impl Game {
    /// Resolves effects until one asks something, the players must order them, or none is left;
    /// then lets the turn go on. Called after every move.
    pub(crate) fn run_effects(&mut self, ev: &mut Vec<Event>) {
        loop {
            // A [Trigger] question comes before effects that wait: the sim doesn't start one while
            // it offers a Trigger (`CheckPendingActions` 33452, `bOfferingTrigger`).
            if matches!(self.step, Step::Over(_) | Step::LifeTrigger { .. })
                || self.effects.active.is_some()
            {
                return;
            }
            self.drop_invalid_pending();
            self.carry_out_saves(ev);
            if self.effects.active.is_some() {
                return;
            }
            // The K.O.s just carried out may have taken the card of a waiting effect off the field: the sim clears
            // those effects (`ClearInvalidV3` 34562) in the frame before it picks the next one (`CheckPendingActions`).
            self.drop_invalid_pending();
            if let Step::TriggerResolving {
                attacker,
                defender,
                card,
                again: true,
            } = self.step
                && self.only_plain_effects_wait()
            {
                // CR 8-6-2, sim `ResolveAction` 13929 and `CheckPendingActions` 33525: the effects
                // the first [Trigger] started wait for the second damage, which comes now. The
                // [Trigger] card is trashed first, as the sim has it by then (its `TrashSelf` step);
                // when one damage is all there is, it stays until the effects settle (D010, D022).
                self.trash_resolved_trigger(card, ev);
                self.next_hit(attacker, defender, ev);
                continue;
            }
            self.trash_finished_loose_triggers(ev);
            if !self.effects.pending.is_empty() {
                match self.next_effect() {
                    Next::Start(i) => self.start_effect(i, ev),
                    Next::Ask => return,
                }
                continue;
            }
            if !self.settle(ev) {
                return;
            }
        }
    }

    /// Sim `ClearInvalidV3` 34562: a negated card's effects (except `temp` ones, 33289), and a
    /// Character's [On Play], attack reactions and Leader-attack effects once it has left the
    /// field, no longer resolve. Neither does one that needs its card active (`proc.Active`) once the
    /// card is rested. CR 8-1-3-1-3 adds its [When Attacking] effects, which the sim keeps (D012).
    /// A replacement effect goes once no waiting move is left for it to replace. An effect that
    /// stepped aside has started already and always goes on.
    fn drop_invalid_pending(&mut self) {
        let pending = std::mem::take(&mut self.effects.pending);
        self.effects.pending = pending
            .into_iter()
            .filter(|p| {
                if p.resume.is_some() {
                    return true;
                }
                // The question stays while its card is in the hand the damage put it in: a [Trigger] is used only
                // instead of adding the card to the hand (CR 10-1-5-1). The sim asks it wherever the card went
                // (`ClearInvalidPending` 34574 skips a chance): a question for Zach, not built.
                if p.chance {
                    return self.in_zone(p.source, ZoneKind::Hand);
                }
                let c = self.card(p.source);
                let act = self.action_of(p.source, p.action);
                let proc = &act.proc;
                // Made when the effect that queued it resolved: neither the card's negation nor where it
                // went stops it (Q&A OP06-006; the sim lifts a negation then, 24692; check 1.4).
                if proc.queued_end_of_turn {
                    return true;
                }
                let left = self.kind_of(p.source) == optcg_cards::CardKind::Character
                    && !self.in_zone(p.source, ZoneKind::Characters)
                    && (proc.on_play
                        || proc.on_attack
                        || proc.on_opponent_attack
                        || proc.my_leader_attacks
                        || proc.my_leader_attacked
                        || proc.my_don_is_returned
                        || proc.end_of_turn);
                let nothing_to_replace = proc.is_replacement()
                    && !self
                        .effects
                        .saves
                        .iter()
                        .any(|s| self.covers(p.source, p.action, s));
                let tapped = proc.active && c.rested;
                (!c.silenced || act.temp) && !left && !tapped && !nothing_to_replace
            })
            .collect();
    }

    /// Sim `AllPendingActionsAreNotTrigger` 33429: no waiting effect is a [Trigger] or a replacement
    /// effect.
    fn only_plain_effects_wait(&self) -> bool {
        self.effects.pending.iter().all(|p| {
            let proc = &self.action_of(p.source, p.action).proc;
            !proc.trigger && !proc.is_replacement()
        })
    }

    /// CR 10-1-5-3: the [Trigger] card that resolved in no area is trashed. A card that went to
    /// another area meanwhile stays there.
    pub(super) fn trash_resolved_trigger(&mut self, card: Uid, ev: &mut Vec<Event>) {
        self.trash_used_trigger(card, ZoneKind::Life, ev);
    }

    /// The used [Trigger] card, in no area while its effect ran, goes to the trash; `from` is where it was revealed (the
    /// Life cards at a hit, the hand after effect damage). A card that went to another area meanwhile stays there.
    fn trash_used_trigger(&mut self, card: Uid, from: ZoneKind, ev: &mut Vec<Event>) {
        if self.zone_of_opt(card).is_none() {
            self.land(card, ZoneKind::Trash, Place::Last);
            ev.push(Event::Moved {
                uid: card,
                from,
                to: ZoneKind::Trash,
                visible_to: [true, true],
            });
        }
    }

    /// CR 10-1-5-3: a [Trigger] used from the hand after effect damage is trashed once its own effect no longer waits
    /// (fix round 1: not before, when it stepped aside for a replacement).
    fn trash_finished_loose_triggers(&mut self, ev: &mut Vec<Event>) {
        // Its effect still waits, whether queued or stepped aside for a replacement.
        let waiting = |g: &Game, card: Uid| g.effects.pending.iter().any(|p| p.source == card);
        let (done, open): (Vec<Uid>, Vec<Uid>) =
            std::mem::take(&mut self.effects.loose_triggers).into_iter().partition(|&c| !waiting(self, c));
        self.effects.loose_triggers = open;
        for card in done {
            self.trash_used_trigger(card, ZoneKind::Hand, ev);
        }
    }

    /// Who orders the waiting effects: the turn player while any of theirs has the lowest stack
    /// number, else the other player (CR 8-6-1).
    fn chooser(&self) -> Seat {
        let lowest = self.lowest_stack();
        let tp = self.turn_player;
        if self
            .effects
            .pending
            .iter()
            .any(|p| p.seat == tp && p.stack == lowest)
        {
            tp
        } else {
            tp.other()
        }
    }

    fn lowest_stack(&self) -> u32 {
        self.effects
            .pending
            .iter()
            .map(|p| p.stack)
            .min()
            .unwrap_or(0)
    }

    /// The chooser's waiting effects, in queue order: index `i` is offered as
    /// `Pick(ORDER_BASE + i)`.
    pub(super) fn choice_list(&self) -> Vec<usize> {
        let seat = self.chooser();
        (0..self.effects.pending.len())
            .filter(|&i| self.effects.pending[i].seat == seat)
            .collect()
    }

    /// Sim `InvalidV3ActionChoice` 22299: not while another waiting effect has a lower stack number, and
    /// a [Trigger] first.
    fn may_start(&self, i: usize) -> bool {
        let p = &self.effects.pending[i];
        // A [Trigger] question of effect damage has no [Trigger]'s priority, and isn't held back by one: it goes by its
        // number alone (`InvalidTriggerChanceChoice` 22352; `InvalidV3ActionChoice` 22328 skips a chance).
        let trigger = |q: &super::PendingEffect| !q.chance && self.action_of(q.source, q.action).proc.trigger;
        if p.chance {
            return !self.effects.pending.iter().enumerate().any(|(j, q)| j != i && q.stack < p.stack);
        }
        // A replacement effect is valid whatever the [Trigger] effects that wait (`InvalidV3ActionChoice` 22303: run 2
        // game 118, a Trigger's effect asleep behind Laboon's replacement), but not before one with a lower number.
        let replacement = self.action_of(p.source, p.action).proc.is_replacement();
        !self
            .effects
            .pending
            .iter()
            .enumerate()
            .any(|(j, q)| j != i && (q.stack < p.stack || trigger(q) && !trigger(p) && !replacement))
    }

    fn next_effect(&self) -> Next {
        if self.effects.pending.len() == 1 {
            return Next::Start(0);
        }
        let valid: Vec<usize> = self
            .choice_list()
            .into_iter()
            .filter(|&i| self.may_start(i))
            .collect();
        // Sim `CreateActionChoices` 33808 starts only the turn player's lone choice by itself, and only while the
        // turn player is the one acting (33814); the other player always clicks theirs. The player who isn't taking the
        // turn acts while a [Trigger] resolves (the hit player's, 33881) and in the Block Step after one of their own
        // effects ended with more waiting (`ResolveAction` 14907, the state `Attack_BeforeBlocker`): a lone replacement
        // of the turn player's own Character waits for a click then (run 2 game 118 at 144), and so do the rest of an
        // effect and its Characters' [On K.O.] (run 3 game 94 at 182).
        let other_acts = matches!(self.step, Step::TriggerResolving { .. } | Step::BeforeBlocker { .. });
        // The count behind "lone" is `NumActionChoicesForCurrentPlayer` (33573): every waiting effect of the player at
        // the lowest number, startable or not (the [Trigger] rule of `may_start` doesn't enter it, 33818-33838).
        let lowest = self.lowest_stack();
        let at_lowest = self.choice_list().into_iter().filter(|&i| self.effects.pending[i].stack == lowest).count();
        match valid[..] {
            [i] if self.chooser() == self.turn_player && !other_acts && at_lowest == 1 => Next::Start(i),
            [_] => Next::Ask,
            [] => Next::Start(
                (0..self.effects.pending.len())
                    .find(|&i| self.effects.pending[i].stack == self.lowest_stack())
                    .expect("some effect has the lowest number"),
            ),
            _ => Next::Ask,
        }
    }

    pub(super) fn start_effect(&mut self, i: usize, ev: &mut Vec<Event>) {
        let p = self.effects.pending.remove(i);
        if p.chance {
            // Sim `StartUsingAction` 32901: the question becomes the active one (`OfferTriggerOutOfOrder` 32863).
            self.effects.active = Some(ActiveEffect {
                stack: p.stack,
                seat: p.seat,
                chance: true,
                ..self.fresh_effect(p.source, p.action)
            });
            self.effects.stack += 1;
            return;
        }
        if let Some(s) = p.resume {
            let Suspended { effect, next } = *s;
            self.effects.active = Some(ActiveEffect {
                stack: p.stack,
                ..effect
            });
            self.effects.stack += 1;
            self.drive(Flow::Enter(next), ev);
            return;
        }
        // Ruling 14: an auto effect's price is judged now, when it is activated. One that can't be paid does nothing and
        // asks nothing (the sim's step refuses it, `CanUseV3ActionStep` 3903; its "use this?" first is D071), and the
        // log says so in the words the price step used (`Event::PriceUnpaid`; review of fix round 2, N1). Its card is
        // public by then: on the field, or a [Trigger] card revealed when it was used. A replacement is offered only
        // while its price can be paid, and an [Activate: Main] declared only then.
        if self.price_short(p.source, p.action) {
            ev.push(Event::PriceUnpaid { uid: p.source });
            return;
        }
        let steps = self.action_of(p.source, p.action).steps.len();
        // A new use of the ability whose K.O.s `kod` holds starts a new record.
        self.effects.kod.retain(|(k, _)| (k.source, k.action) != (p.source, p.action));
        self.effects.active = Some(ActiveEffect {
            stack: p.stack,
            seat: p.seat,
            ..self.fresh_effect(p.source, p.action)
        });
        self.effects.stack += 1;
        ev.push(Event::EffectStarted {
            uid: p.source,
            action: p.action,
        });
        self.drive(
            if steps == 0 {
                Flow::Finish
            } else {
                Flow::Setup
            },
            ev,
        );
    }

    /// The cards of the effects the chooser may put first, as the sim's action-choice cards.
    pub fn action_choices(&self) -> Vec<Uid> {
        // The sim makes its action-choice cards only in `CreateActionChoices`, which
        // `CheckPendingActions` 33452 doesn't reach while it offers a [Trigger].
        if self.effects.active.is_some()
            || self.effects.pending.len() < 2
            || matches!(self.step, Step::LifeTrigger { .. })
        {
            return Vec::new();
        }
        self.choice_list()
            .into_iter()
            .map(|i| self.effects.pending[i].source)
            .collect()
    }

    pub(crate) fn order_decision(&self) -> Decision {
        let mut d = Decision::new(self.chooser(), self.phase());
        for (k, i) in self.choice_list().into_iter().enumerate() {
            if self.may_start(i) {
                let name = &self
                    .db
                    .def(self.card(self.effects.pending[i].source).card)
                    .name;
                d.offer(
                    Action::Pick(ORDER_BASE + k as Uid),
                    format!("Resolve {name}'s effect first"),
                );
            }
        }
        d
    }

    /// The card of the [Trigger] question of effect damage that the order pick `a` starts, if it starts one: the card
    /// waits in its owner's hand, so its order label names a card the other player may not know.
    pub fn ordered_question(&self, a: &Action) -> Option<Uid> {
        let &Action::Pick(handle) = a else { return None };
        let k = usize::try_from(handle.checked_sub(ORDER_BASE)?).ok()?;
        let p = &self.effects.pending[*self.choice_list().get(k)?];
        p.chance.then_some(p.source)
    }

    pub(crate) fn answer_order(&mut self, a: Action, ev: &mut Vec<Event>) {
        let Action::Pick(handle) = a else {
            unreachable!("the order prompt offers picks only: {a:?}");
        };
        let i = self.choice_list()[(handle - ORDER_BASE) as usize];
        self.start_effect(i, ev);
    }

    /// The turn goes on with no effect left. Returns whether anything changed.
    ///
    /// - The attacked player's effects are done: the Block Step.
    /// - CR 7-1-1-4, 7-1-2-3, 7-1-3-1-3: an attacking or attacked card that left the field ends
    ///   the battle.
    /// - A Character K.O.'d in battle: its [On K.O.] effects are done, so the sim's attacker and
    ///   defender are cleared (`ResolveAction` 14987).
    /// - CR 10-1-5-3: a resolved [Trigger] card is trashed, then the battle ends, or the second
    ///   damage of [Double Attack] follows.
    fn settle(&mut self, ev: &mut Vec<Event>) -> bool {
        match self.step {
            Step::BeforeBlocker { attacker, target } => {
                self.step = Step::Blocker { attacker, target };
                true
            }
            Step::Blocker {
                attacker,
                target: other,
            }
            | Step::Counter {
                attacker,
                defender: other,
            } if !self.on_field(attacker) || !self.on_field(other) => {
                self.counter_amount = 0;
                self.end_battle(ev);
                true
            }
            Step::KoResolving { .. } => {
                self.step = Step::Main;
                true
            }
            Step::DamageWaits { attacker, defender } => {
                if self.take_battle_damage() {
                    // CR 8-1-3-4-1: refused, so the attack's damage is dealt.
                    self.resolve_attack_now(attacker, defender, ev);
                } else {
                    // Replaced: the battle ends with no damage and no comparison (sim `ResolveNoAttack`).
                    self.counter_amount = 0;
                    self.end_battle(ev);
                }
                true
            }
            Step::EndingTurn => {
                // Nothing waits: look again (sim `TryToFinalizeEndTurn` 24959), then queue the "at the end
                // of this turn" list (`QueueUpThenAtEndOfTurnActions` 24686), and end the turn once both
                // are spent.
                if !self.queue_end_of_turn() && !self.queue_then_at_end_of_turn() {
                    self.finish_end_turn(ev);
                }
                true
            }
            Step::TriggerResolving {
                attacker,
                defender,
                card,
                again,
            } => {
                self.trash_resolved_trigger(card, ev);
                if again {
                    self.next_hit(attacker, defender, ev);
                } else {
                    self.end_battle(ev);
                }
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::events::Event;
    use crate::ids::{Seat, ZoneKind};
    use crate::testing::{Scenario, uid, vanilla_db};

    /// Sim `TriggerEffect` 29109: a [Trigger] is numbered one below the current stack, so it goes
    /// before an effect that has waited since an earlier effect started (`InvalidV3ActionChoice`
    /// would otherwise refuse both, and the older one would start). The two have the same number then, and the sim counts
    /// both (`NumActionChoicesForCurrentPlayer` 33573 counts every waiting effect at the lowest number, startable or
    /// not): with two it asks the click, and only the [Trigger] can be clicked first.
    #[test]
    fn trigger_goes_before_an_effect_waiting_from_earlier() {
        let mut g = Scenario::new(vanilla_db(), ["L1", "L2"])
            .deck(Seat::P0, &["C1", "C1", "C1"])
            .deck(Seat::P1, &["C1", "C1", "C1"])
            .field(Seat::P0, &["F1"])
            .hand(Seat::P0, &["F5"])
            .build();
        let (older, trigger) = (
            uid(&g, Seat::P0, ZoneKind::Characters, "F1"),
            uid(&g, Seat::P0, ZoneKind::Hand, "F5"),
        );
        g.queue_effect(older, 0, Seat::P0);
        g.effects.stack += 1;
        g.queue_trigger(trigger);
        let mut ev = Vec::new();
        g.run_effects(&mut ev);
        let started = |ev: &[Event]| -> Vec<_> {
            ev.iter()
                .filter_map(|e| match e {
                    Event::EffectStarted { uid, .. } => Some(*uid),
                    _ => None,
                })
                .collect()
        };
        assert_eq!(started(&ev), [] as [i32; 0], "two waiting effects at the lowest number: the click is asked");
        assert_eq!(g.action_choices().len(), 2, "both are listed, as the sim lists them");
        let offered = g.order_decision().options;
        assert_eq!(offered.len(), 1, "and only the [Trigger] may go first: {offered:?}");
        g.answer_order(offered[0], &mut ev);
        g.run_effects(&mut ev);
        assert_eq!(started(&ev), [trigger, older]);
    }
}
