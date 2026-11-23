//! When an action activates: its proc conditions (sim `CanUseV3Action` 2633) and the moments
//! that queue it (On Play, attacks, K.O., Counter, [Trigger], [Activate: Main]).

use std::sync::Arc;

use optcg_cards::{CardKind, v3};

use super::PendingEffect;
use crate::events::Event;
use crate::ids::{Seat, Uid, ZoneKind};
use crate::knowledge::Knowledge;
use crate::state::Game;

impl Game {
    /// The sim's `CanUseV3Action`, for the conditions typed so far: the shared conditions
    /// (`Game::conditions_hold`), [Once Per Turn] and active DON!!. A `temp` action skips its card's
    /// [Once Per Turn] use (2645); a replacement effect may be needed again while it waits (2641).
    pub(crate) fn can_use_action(&self, source: Uid, action: u8) -> bool {
        let act = self.action_of(source, action);
        let proc = &act.proc;
        let owner = self.card(source).owner;
        let used = !act.temp && self.card(source).used & (1 << action) != 0;
        let queued = !proc.is_replacement() && self.is_queued(source, action);
        !(proc.once_per_turn && (used || queued)
            || proc.available_don > 0 && self.don(owner).active < proc.available_don)
            && self.conditions_hold(source, act)
    }

    /// Sim `FieldPreventsAttacking` 8336: a Character of either player with a passive
    /// `FieldCantAttack` in force stops every card its first target matches from attacking.
    pub(crate) fn field_prevents_attack(&self, attacker: Uid) -> bool {
        Seat::BOTH.into_iter().any(|seat| {
            self.zone_uids(seat, ZoneKind::Characters)
                .iter()
                .any(|&uid| {
                    self.passives(uid).any(|(i, e)| {
                        e.field_cant_attack
                            && self.viable_fresh(&self.fresh_effect(uid, i), attacker)
                    })
                })
        })
    }

    /// Whether the effect waits to start. One that stepped aside has already started.
    pub(crate) fn is_queued(&self, source: Uid, action: u8) -> bool {
        self.effects
            .pending
            .iter()
            .any(|p| p.source == source && p.action == action && p.resume.is_none())
    }

    /// Adds an effect for `seat` to resolve, stamped with the current stack number.
    pub(crate) fn queue_effect(&mut self, source: Uid, action: u8, seat: Seat) {
        let stack = self.effects.stack;
        self.effects.pending.push(PendingEffect {
            source,
            action,
            seat,
            stack,
            resume: None,
        });
    }

    /// Queues each of `source`'s actions that `when` selects and whose conditions hold, for its
    /// owner, in card order.
    fn queue_matching(&mut self, source: Uid, when: impl Fn(&v3::Proc) -> bool) {
        let db = Arc::clone(&self.db);
        let owner = self.card(source).owner;
        for (i, a) in db.def(self.card(source).card).actions.iter().enumerate() {
            let i = i as u8;
            if when(&a.proc) && self.can_use_action(source, i) {
                self.queue_effect(source, i, owner);
            }
        }
    }

    /// Sim `QueueUpV3CardDeployActions` 17257.
    pub(crate) fn queue_on_play(&mut self, uid: Uid) {
        self.queue_matching(uid, |p| p.on_play);
    }

    /// Sim `QueueUpV3AttackActions` 9190 and `QueueUpBeforeBlockerActions` 9244: the attacker's
    /// [When Attacking], its owner's Characters' "when your Leader attacks", then the attacked
    /// player's [On Your Opponent's Attack] and "when your Leader is attacked" (CR 7-1-1-3).
    pub(crate) fn queue_attack_effects(&mut self, attacker: Uid, target: Uid) {
        self.queue_matching(attacker, |p| p.on_attack);
        let me = self.card(attacker).owner;
        if self.db.def(self.card(attacker).card).kind == CardKind::Leader {
            for uid in self.zone_uids(me, ZoneKind::Characters).to_vec() {
                self.queue_matching(uid, |p| p.my_leader_attacks);
            }
        }
        let leader_attacked = self.db.def(self.card(target).card).kind == CardKind::Leader;
        let opp = me.other();
        for z in [ZoneKind::Characters, ZoneKind::Stage, ZoneKind::Leader] {
            for uid in self.zone_uids(opp, z).to_vec() {
                self.queue_matching(uid, |p| {
                    p.on_opponent_attack || (p.my_leader_attacked && leader_attacked)
                });
            }
        }
    }

    pub(crate) fn queue_on_ko(&mut self, uid: Uid) {
        self.queue_matching(uid, |p| p.on_ko);
    }

    /// Sim `QueueUpV3CounterActions` 17246, from the Counter Step click (`HandleMouseClickCardWaitOnCounters`
    /// 10719).
    pub(crate) fn activate_counter_event(&mut self, uid: Uid, ev: &mut Vec<Event>) {
        self.reveal_from_hand(uid, ev);
        self.queue_matching(uid, |p| p.counter);
    }

    /// Sim `TriggerEffect` 29109: the card's first [Trigger] action, unconditionally, numbered
    /// before anything already waiting.
    pub(crate) fn queue_trigger(&mut self, card: Uid) {
        let def = self.db.def(self.card(card).card);
        let first = def.actions.iter().position(|a| a.proc.trigger);
        if let Some(i) = first {
            self.effects.stack -= 1;
            self.queue_effect(card, i as u8, self.card(card).owner);
        }
    }

    /// Sim `ActivateCardAction` 28923.
    pub(crate) fn activate_main(&mut self, card: Uid, action: u8, ev: &mut Vec<Event>) {
        self.reveal_from_hand(card, ev);
        self.queue_effect(card, action, self.card(card).owner);
    }

    /// CR 8-4-1-2: an effect of a card in hand is activated with the card revealed.
    fn reveal_from_hand(&mut self, uid: Uid, ev: &mut Vec<Event>) {
        if self.card(uid).known != [Knowledge::FULL; 2]
            && self
                .zone_uids(self.card(uid).owner, ZoneKind::Hand)
                .contains(&uid)
        {
            self.card_mut(uid).known = [Knowledge::FULL; 2];
            ev.push(Event::Revealed { uid });
        }
    }

    /// The [Activate: Main] / [Main] actions the turn player may start now, as `(card, action)`:
    /// the sim's `FindPossibleCardActions` 8379 and `EventFindPossibleActions` 8491 buttons, kept
    /// only when they do something (the bridge's `CanUseV3Action` and `FirstStepRuns` filter).
    pub(crate) fn activatable(&self) -> Vec<(Uid, u8)> {
        let seat = self.turn_player;
        let events = self
            .zone_uids(seat, ZoneKind::Hand)
            .iter()
            .copied()
            .filter(|&uid| {
                let def = self.db.def(self.card(uid).card);
                def.kind == CardKind::Event && self.don(seat).active >= self.cost_of(uid)
            });
        let on_field = [ZoneKind::Leader, ZoneKind::Characters, ZoneKind::Stage]
            .into_iter()
            .flat_map(|z| self.zone_uids(seat, z).iter().copied());
        let mut out = Vec::new();
        for uid in events.chain(on_field) {
            let c = self.card(uid);
            for (i, a) in self.db.def(c.card).actions.iter().enumerate() {
                let i = i as u8;
                let used = a.proc.once_per_turn && c.used & (1 << i) != 0;
                if a.proc.activate_main
                    && !used
                    && self.can_use_action(uid, i)
                    && self.first_step_runs(uid, i)
                {
                    out.push((uid, i));
                }
            }
        }
        out
    }

    /// Why `(card, action)` isn't in [`Game::activatable`], for "why not".
    pub(crate) fn why_not_activatable(&self, card: Uid, action: u8) -> &'static str {
        let c = self.card(card);
        let def = self.db.def(c.card);
        let Some(a) = def.actions.get(usize::from(action)) else {
            return "no_ability";
        };
        if !a.proc.activate_main {
            return "no_ability";
        }
        if a.proc.once_per_turn && c.used & (1 << action) != 0 {
            return "once_per_turn";
        }
        if def.kind == CardKind::Event && self.don(c.owner).active < self.cost_of(card) {
            return "not_enough_don";
        }
        "conditions_unmet"
    }
}
