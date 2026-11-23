//! Battles (CR 7): attack declaration, target, Block Step, Counter Step and the Damage Step. The
//! Life taken by a hit Leader is in `life.rs`.

use optcg_cards::CardKind;

use crate::actions::{Action, ButtonKind, Decision};
use crate::events::Event;
use crate::ids::{Seat, Uid, ZoneKind};
use crate::keywords::{has_blocker, has_rush_characters};
use crate::phase::{Phase, Step};
use crate::state::{Game, Place};

const NO_BLOCKER: Action = Action::Button {
    kind: ButtonKind::NoBlocker,
    choice: -1,
};
const RESOLVE_ATTACK: Action = Action::Button {
    kind: ButtonKind::ResolveAttack,
    choice: -1,
};

impl Game {
    /// Current power: printed power, plus 1000 for each DON!! given to the card, but only during
    /// its owner's turn (CR 6-5-5-2), plus what effects gave it this turn and this battle, plus its
    /// passives. Off the field it is the printed power (sim `CardPower` 25548). The defender's
    /// counters are not in it (see `counter_amount`).
    pub fn power(&self, uid: Uid) -> i32 {
        let c = self.card(uid);
        let printed = self.db.def(c.card).power;
        if !self.on_field(uid) {
            return printed;
        }
        let given = if c.owner == self.turn_player {
            1000 * i32::from(c.don)
        } else {
            0
        };
        let passive: i32 = self
            .passives(uid)
            .map(|(_, e)| e.passive_power_change)
            .sum();
        printed + given + c.power_this_turn + c.power_this_battle + passive
    }

    /// Current cost, never below 0 (sim `GetCardCost` 28800): the printed cost plus the first
    /// passive change that applies where the card is (`GetCardV3CostChanges` 28739). A change to
    /// "this Character" applies only in the Character area (CR 2-2-4-1), and a hand cost change only
    /// in hand, as the sim gates them (`V3PassiveInEffect` 3467-3474).
    pub fn cost(&self, uid: Uid) -> i8 {
        let printed = self.db.def(self.card(uid).card).cost;
        let in_hand = self.in_zone(uid, ZoneKind::Hand);
        let character = self.in_zone(uid, ZoneKind::Characters);
        let change = self
            .passives(uid)
            .find_map(|(_, e)| {
                if in_hand && e.hand_cost_change != 0 {
                    Some(e.hand_cost_change)
                } else if character && e.passive_cost_change != 0 {
                    Some(e.passive_cost_change)
                } else {
                    None
                }
            })
            .unwrap_or(0);
        printed.saturating_add(change).max(0)
    }

    /// The power a Character adds to the defender when trashed from hand during the Counter Step
    /// (CR 7-1-3-1-1): a passive's Counter while off the field, else the printed one (sim
    /// `CardsCounterAmount` 10632). Only Characters have one.
    pub fn hand_counter(&self, uid: Uid) -> i32 {
        let def = self.db.def(self.card(uid).card);
        if def.kind != CardKind::Character {
            return 0;
        }
        let passive = (!self.in_zone(uid, ZoneKind::Characters))
            .then(|| {
                self.passives(uid)
                    .find(|(_, e)| e.hand_counter_change != 0)
                    .map(|(_, e)| e.hand_counter_change)
            })
            .flatten();
        passive.unwrap_or(def.counter)
    }

    /// The card attacking in the battle that is going on.
    pub fn attacker(&self) -> Option<Uid> {
        match self.step {
            Step::AttackTarget { attacker }
            | Step::Blocker { attacker, .. }
            | Step::BeforeBlocker { attacker, .. }
            | Step::Counter { attacker, .. }
            | Step::LifeTrigger { attacker, .. }
            | Step::TriggerResolving { attacker, .. } => Some(attacker),
            _ => None,
        }
    }

    /// The card being attacked, or the Blocker that took its place. `None` while the attacker
    /// still has to choose a target.
    pub fn defender(&self) -> Option<Uid> {
        match self.step {
            Step::Blocker { target, .. } | Step::BeforeBlocker { target, .. } => Some(target),
            Step::Counter { defender, .. }
            | Step::LifeTrigger { defender, .. }
            | Step::TriggerResolving { defender, .. } => Some(defender),
            _ => None,
        }
    }

    /// What `attacker` could attack if it declared an attack now. Empty when it can't attack at
    /// all or has nothing it may reach, and then Attack isn't offered (D002).
    pub fn attack_targets(&self, attacker: Uid) -> Vec<Uid> {
        let c = self.card(attacker);
        let on_field = matches!(
            self.zone_of(attacker),
            ZoneKind::Leader | ZoneKind::Characters
        );
        // CR 6-5-6-1 (no battle on a first turn), 7-1 (an active card), 3-7-4 (played this turn)
        // unless it has [Rush: Character] (CR 10-1-6-1).
        let sick = c.sick && !has_rush_characters(self, attacker);
        if !on_field || self.turn <= 2 || c.rested || sick || self.cant_attack(attacker) {
            return Vec::new();
        }
        self.legal_targets(attacker)
    }

    /// What `attacker` may attack, the Leader first: the opposing Leader and rested Characters
    /// (CR 7-1-1-2), but no Leader on the turn it was played (its [Rush: Character], CR 10-1-6-1),
    /// and only a rested [Captain John] while one says so (sim `AttackTargetIsInvalidDueToField`
    /// 9366).
    fn legal_targets(&self, attacker: Uid) -> Vec<Uid> {
        let c = self.card(attacker);
        let only = self.only_attackable_name(c.owner.other());
        self.reachable_targets(c.owner)
            .into_iter()
            .filter(|&t| {
                let leader = self.kind_of(t) == CardKind::Leader;
                !(leader && c.sick) && only.is_none_or(|name| !leader && self.name(t) == name)
            })
            .collect()
    }

    /// CR 7-1-1-2: the opposing Leader and the opposing Characters that are rested.
    fn reachable_targets(&self, attacking: Seat) -> Vec<Uid> {
        let opp = attacking.other();
        let rested = self
            .zone_uids(opp, ZoneKind::Characters)
            .iter()
            .copied()
            .filter(|&uid| self.card(uid).rested);
        self.zone_uids(opp, ZoneKind::Leader)
            .iter()
            .copied()
            .chain(rested)
            .collect()
    }

    /// Sim `CardCantAttack` 8352, for the effects typed so far: "can't attack" put on it, a
    /// Character's passive that stops it, or its own passive (`V3CardCantAttack` 8320). Being
    /// rested or just played is not this.
    pub fn cant_attack(&self, uid: Uid) -> bool {
        self.card(uid).cant_attack
            || self.field_prevents_attack(uid)
            || self.passives(uid).any(|(_, e)| e.passive_cant_attack)
    }

    fn name(&self, uid: Uid) -> &str {
        &self.db.def(self.card(uid).card).name
    }

    pub(super) fn target_decision(&self, attacker: Uid) -> Decision {
        let mut d = Decision::new(self.card(attacker).owner, Phase::AttackTarget);
        for uid in self.legal_targets(attacker) {
            d.offer(Action::Pick(uid), format!("Attack {}", self.name(uid)));
        }
        d
    }

    pub(super) fn blocker_decision(&self, attacker: Uid, target: Uid) -> Decision {
        let defending = self.card(target).owner;
        let mut d = Decision::new(defending, Phase::Blocker);
        d.offer(NO_BLOCKER, "Don't block");
        if self.card(attacker).unblockable {
            return d;
        }
        // CR 10-1-4-1: "one of your other cards", so not the card being attacked.
        for &uid in self.zone_uids(defending, ZoneKind::Characters) {
            if uid != target && !self.card(uid).rested && has_blocker(self, uid) {
                d.offer(Action::Pick(uid), format!("Block with {}", self.name(uid)));
            }
        }
        d
    }

    pub(super) fn counter_decision(&self, defender: Uid) -> Decision {
        let defending = self.card(defender).owner;
        let mut d = Decision::new(defending, Phase::Counter);
        d.offer(RESOLVE_ATTACK, "Resolve the attack");
        for &uid in self.zone_uids(defending, ZoneKind::Hand) {
            let value = self.hand_counter(uid);
            if value > 0 {
                d.offer(
                    Action::Pick(uid),
                    format!("Counter with {} (+{value})", self.name(uid)),
                );
            } else if self.counter_event_usable(uid) {
                d.offer(
                    Action::Pick(uid),
                    format!("Use {}'s [Counter]", self.name(uid)),
                );
            }
        }
        d
    }

    /// CR 7-1-3-1-2 and the bridge's `CanCounter`: an Event with a usable [Counter] action whose
    /// cost the active DON!! cover.
    pub(crate) fn counter_event_usable(&self, uid: Uid) -> bool {
        let def = self.db.def(self.card(uid).card);
        def.kind == CardKind::Event
            && self.don(self.card(uid).owner).active >= self.cost_of(uid)
            && def
                .actions
                .iter()
                .enumerate()
                .any(|(i, a)| a.proc.counter && self.can_use_action(uid, i as u8))
    }

    /// CR 7-1-1-1: resting the attacker declares the attack.
    pub(super) fn declare_attack(&mut self, attacker: Uid, ev: &mut Vec<Event>) {
        self.card_mut(attacker).rested = true;
        ev.push(Event::Rested { uid: attacker });
        self.step = Step::AttackTarget { attacker };
    }

    /// CR 7-1-1-2, 7-1-1-3: the target is chosen, then the attack's effects activate and resolve
    /// before the Block Step.
    pub(super) fn choose_target(&mut self, attacker: Uid, target: Uid, ev: &mut Vec<Event>) {
        ev.push(Event::Attacked { attacker, target });
        self.queue_attack_effects(attacker, target);
        self.step = Step::Blocker { attacker, target };
    }

    pub(super) fn decline_block(&mut self, attacker: Uid, target: Uid) {
        self.step = Step::Counter {
            attacker,
            defender: target,
        };
    }

    /// CR 10-1-4-1: resting the Blocker makes it the card being attacked.
    pub(super) fn block(&mut self, attacker: Uid, blocker: Uid, ev: &mut Vec<Event>) {
        self.card_mut(blocker).rested = true;
        ev.push(Event::Rested { uid: blocker });
        ev.push(Event::Blocked { blocker });
        self.step = Step::Counter {
            attacker,
            defender: blocker,
        };
    }

    /// CR 7-1-3-1-1: trash the Character from hand; its value is added to the defender's power for
    /// this battle. The trash is open, so both seats see the card. An Event's [Counter] effects
    /// resolve instead (CR 7-1-3-1-2).
    pub(super) fn use_counter(&mut self, uid: Uid, ev: &mut Vec<Event>) {
        let amount = self.hand_counter(uid);
        if amount == 0 {
            self.activate_counter_event(uid, ev);
            return;
        }
        self.move_noted(uid, ZoneKind::Trash, Place::Last, ev);
        self.counter_amount += amount;
        ev.push(Event::Countered { uid, amount });
    }

    /// CR 7-1-4: the attacker wins on greater or equal power.
    pub(super) fn resolve_attack(&mut self, attacker: Uid, defender: Uid, ev: &mut Vec<Event>) {
        let attacker_power = self.power(attacker);
        let defender_power = self.power(defender) + self.counter_amount;
        ev.push(Event::PowersCompared {
            attacker,
            defender,
            attacker_power,
            defender_power,
        });
        self.counter_amount = 0;
        if attacker_power < defender_power {
            self.end_battle(ev);
        } else if self.zone_of(defender) == ZoneKind::Leader {
            self.damage_leader(attacker, defender, ev);
        } else {
            // Sim `QueueUpOnKOActions` 26312 runs while the card is still on the field, so a
            // negated card's [On K.O.] doesn't activate.
            self.queue_on_ko(defender);
            self.trash_from_field(defender, ev);
            ev.push(Event::KOd { uid: defender });
            self.end_battle(ev);
        }
    }

    /// CR 7-1-5. Effects that last "during this battle" end (CR 7-1-5-3, 7-1-5-4).
    pub(crate) fn end_battle(&mut self, ev: &mut Vec<Event>) {
        for c in &mut self.cards {
            c.power_this_battle = 0;
        }
        self.step = Step::Main;
        ev.push(Event::BattleEnded);
    }
}
