//! Battles (CR 7): attack declaration, target, Block Step, Counter Step and the Damage Step. The
//! Life taken by a hit Leader is in `life.rs`.

use optcg_cards::{CardKind, v3};

use crate::actions::{Action, ButtonKind, Decision};
use crate::events::Event;
use crate::ids::{Seat, Uid, ZoneKind};
use crate::keywords::{has_blocker, has_rush, has_rush_characters, unblockable};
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
    /// Current power: base power (the printed power, unless an effect set it), plus 1000 for each
    /// DON!! given to the card, but only during its owner's turn (CR 6-5-5-2), plus what effects
    /// gave it this turn, this battle and until the end of the opponent's next turn, plus its
    /// passives. Off the field it is the printed power
    /// (sim `CardPower` 25548). The defender's counters are not in it (see `counter_amount`).
    pub fn power(&self, uid: Uid) -> i32 {
        let c = self.card(uid);
        if !self.on_field(uid) {
            return self.db.def(c.card).power;
        }
        let given = if c.owner == self.turn_player {
            1000 * i32::from(c.don)
        } else {
            0
        };
        // The setting is asked for before the condition, as the sim does (`CardV3PassivePowerChanges`
        // 13542): a passive whose condition reads this card's power must not be read to find it.
        let passive: i32 = self
            .passives_with(uid, |e| e.passive_power_change != 0 || e.passive_1k_per_x_trash != 0)
            .map(|(_, e)| e.passive_power_change + self.trash_power(c.owner, e))
            .sum();
        self.base_power(uid)
            + given
            + c.power_this_turn
            + c.power_this_battle
            + c.power_to_opp_end
            + c.power_to_owners_end
            + passive
            + self.field_power(uid)
    }

    /// Sim `CardV3PassiveFieldBuffs` 13497, read in `CardPower` 26695 for a card on the field: each
    /// passive action with `FieldPowerBuff` that is in force and whose target accepts the card
    /// adds its number, every such action of a source counting. The sources are the card owner's
    /// Leader and Characters and the Stage of either player, in either turn: the turn enters only
    /// through the passive's own `YourTurn` or `OpponentTurn`. (The sim also reads the other
    /// player's Leader when the card isn't attacking; no Leader that buffs another player's cards
    /// is typed, as "friendly only" refuses them.) The setting is asked for before the condition,
    /// and no target of the wave reads the power it changes.
    /// Whether the passive `action` of `source`, a `FieldPowerBuff`, adds its power to at least one
    /// card now: for a Leader or a Character the owner's Leader and Characters, for a Stage the
    /// cards of both players, that its first target accepts. A replay counts such a passive used
    /// only then (`FieldPowerBuff` in force with nothing to buff has done nothing).
    pub fn field_buff_applies(&self, source: Uid, action: u8) -> bool {
        let owner = self.card(source).owner;
        let stage = self.in_zone(source, ZoneKind::Stage);
        let fresh = self.fresh_effect(source, action);
        Seat::BOTH.into_iter().filter(|&seat| stage || seat == owner).any(|seat| {
            [ZoneKind::Leader, ZoneKind::Characters]
                .into_iter()
                .any(|z| self.zone_uids(seat, z).iter().any(|&uid| self.viable_fresh(&fresh, uid)))
        })
    }

    fn field_power(&self, uid: Uid) -> i32 {
        let owner = self.card(uid).owner;
        let own = [ZoneKind::Leader, ZoneKind::Characters].into_iter().flat_map(|z| self.zone_uids(owner, z).iter().copied());
        let stages = Seat::BOTH.into_iter().flat_map(|s| self.zone_uids(s, ZoneKind::Stage).iter().copied());
        own.chain(stages)
            .map(|source| {
                self.passives_with(source, |e| e.field_power_buff != 0)
                    .filter(|&(action, _)| self.viable_fresh(&self.fresh_effect(source, action), uid))
                    .map(|(_, e)| e.field_power_buff)
                    .sum::<i32>()
            })
            .sum()
    }

    /// Sim `CardV3PassivePowerChanges` 12493: +1000 for every `passive_1k_per_x_trash` cards in the
    /// owner's trash.
    fn trash_power(&self, owner: Seat, e: &v3::Effect) -> i32 {
        match i32::from(e.passive_1k_per_x_trash) {
            0 => 0,
            per => 1000 * (self.zone_uids(owner, ZoneKind::Trash).len() as i32 / per),
        }
    }

    /// Current cost, never below 0 (sim `GetCardCost` 28800): the printed cost, plus what effects
    /// added until the end of the turn (`iCostChange`), plus the first passive change that applies
    /// where the card is (`GetCardV3CostChanges` 28739). A change to "this Character" applies only
    /// in the Character area (CR 2-2-4-1), and a hand cost change only in hand, as the sim gates
    /// them (`V3PassiveInEffect` 3467-3474).
    pub fn cost(&self, uid: Uid) -> i8 {
        let printed = self.db.def(self.card(uid).card).cost;
        let in_hand = self.in_zone(uid, ZoneKind::Hand);
        let character = self.in_zone(uid, ZoneKind::Characters);
        // The place is asked before the condition (`GetCardV3CostChanges` 28739): a hand cost that
        // reads a power must not be read for a card on the field, where the power reads its cost.
        let change = self
            .passives_with(uid, move |e| {
                in_hand && e.hand_cost_change != 0 || character && e.passive_cost_change != 0
            })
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
        let field = if character { self.ally_field_cost(uid) } else { 0 };
        let c = self.card(uid);
        let total = i16::from(printed)
            + i16::from(change)
            + field
            + i16::from(c.cost_change)
            + i16::from(c.cost_to_opp_end);
        total.clamp(0, i16::from(i8::MAX)) as i8
    }

    /// Sim `GetCardV3AllyFieldCostChanges` 29940, added in `GetCardCost` 29973 for a card in the
    /// owner's Character area: each of the owner's Leader, Stage and Characters adds the number of
    /// the first passive action of its own that has the setting, is in force and whose target (none
    /// listed: any card) accepts the card, so a source counts once whatever its other actions say,
    /// and two sources add up. The sim reads it in either player's turn: the turn enters only
    /// through the passive's own `YourTurn` or `OpponentTurn`. The setting is asked for before the
    /// condition, and the target is tested without a cost, so no condition can read this cost
    /// again.
    fn ally_field_cost(&self, uid: Uid) -> i16 {
        let owner = self.card(uid).owner;
        [ZoneKind::Leader, ZoneKind::Stage, ZoneKind::Characters]
            .into_iter()
            .flat_map(|z| self.zone_uids(owner, z).iter().copied())
            .map(|source| {
                self.passives_with(source, |e| e.ally_field_cost_change != 0)
                    .find(|&(action, _)| self.viable_fresh(&self.fresh_effect(source, action), uid))
                    .map_or(0, |(_, e)| i16::from(e.ally_field_cost_change))
            })
            .sum()
    }

    /// Base power, which "base power or more" conditions read: the printed power plus the change an
    /// effect made to it (sim `GetCardOriginalPower` 28694, `CalculateBasePowerChanges` 25499).
    pub(crate) fn base_power(&self, uid: Uid) -> i32 {
        let c = self.card(uid);
        self.db.def(c.card).power + c.base_power_change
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
            | Step::DamageWaits { attacker, .. }
            | Step::LifeTrigger { attacker, .. }
            | Step::TriggerResolving { attacker, .. }
            | Step::KoResolving { attacker, .. } => Some(attacker),
            _ => None,
        }
    }

    /// The card being attacked, or the Blocker that took its place. `None` while the attacker
    /// still has to choose a target.
    pub fn defender(&self) -> Option<Uid> {
        match self.step {
            Step::Blocker { target, .. } | Step::BeforeBlocker { target, .. } => Some(target),
            Step::Counter { defender, .. }
            | Step::DamageWaits { defender, .. }
            | Step::LifeTrigger { defender, .. }
            | Step::TriggerResolving { defender, .. }
            | Step::KoResolving { defender, .. } => Some(defender),
            _ => None,
        }
    }

    /// A Character was K.O.'d in battle and its [On K.O.] effects still resolve: the battle is over
    /// (no power boosts, no counters), though [`Game::attacker`] and [`Game::defender`] still name
    /// its cards, as the sim's table does.
    pub fn battle_over(&self) -> bool {
        matches!(self.step, Step::KoResolving { .. })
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
        // unless it has [Rush] or [Rush: Character] (CR 10-1-1-1, 10-1-6-1).
        let sick = c.sick && !has_rush(self, attacker) && !has_rush_characters(self, attacker);
        if !on_field || self.turn <= 2 || c.rested || sick || self.cant_attack(attacker) || self.cant_rest(attacker) {
            return Vec::new();
        }
        self.legal_targets(attacker)
    }

    /// What `attacker` may attack, the Leader first: the opposing Leader and rested Characters
    /// (CR 7-1-1-2), but no Leader on the turn it was played unless it has [Rush] (a card with
    /// only [Rush: Character] may not, CR 10-1-6-1), and only a rested [Captain John] while one says so (sim `AttackTargetIsInvalidDueToField`
    /// 9366).
    fn legal_targets(&self, attacker: Uid) -> Vec<Uid> {
        let c = self.card(attacker);
        let only = self.only_attackable_names(c.owner.other());
        let leader_barred = c.sick && !has_rush(self, attacker);
        self.reachable_targets(attacker)
            .into_iter()
            .filter(|&t| {
                let leader = self.kind_of(t) == CardKind::Leader;
                !(leader && leader_barred) && (only.is_empty() || !leader && only.contains(&self.name(t)))
            })
            .collect()
    }

    /// CR 7-1-1-2: the opposing Leader and the opposing Characters that are rested, and the active ones
    /// too for an attacker that "can also attack active Characters" (sim `CardCanAttackActive` 10352).
    pub(crate) fn reachable_targets(&self, attacker: Uid) -> Vec<Uid> {
        let opp = self.card(attacker).owner.other();
        let any = self.card(attacker).can_attack_active;
        let reachable = self
            .zone_uids(opp, ZoneKind::Characters)
            .iter()
            .copied()
            .filter(|&uid| any || self.card(uid).rested);
        self.zone_uids(opp, ZoneKind::Leader)
            .iter()
            .copied()
            .chain(reachable)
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

    /// Sim `bCantRest`: an effect stopped the card being rested until the end of its owner's turn.
    /// It can't attack or block (`CardCantAttack` 9366, `CardCanBlock` 13298), can't be chosen as
    /// the target of an effect that rests or as a card to rest for a price (`CheckCardIsViableTargetV3`
    /// 4551), and its own abilities that rest it can't be paid (`CanUseV3ActionStep` 3779).
    pub fn cant_rest(&self, uid: Uid) -> bool {
        self.find(uid).is_some_and(|c| c.cant_rest)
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
        if unblockable(self, attacker) {
            return d;
        }
        // CR 10-1-4-1: "one of your other cards", so not the card being attacked.
        for &uid in self.zone_uids(defending, ZoneKind::Characters) {
            if uid != target && !self.card(uid).rested && !self.cant_rest(uid) && has_blocker(self, uid) {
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
                .any(|(i, a)| a.proc.counter && self.can_use_action(uid, i as u8) && self.event_don_covered(uid, a))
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

    /// A passive [Unblockable] is used when it kept a Blocker from being offered: an active Character of the
    /// defending player with a [Blocker] that works. An attack that no Blocker could have met used nothing, and one an
    /// effect made unblockable is counted by that effect.
    fn note_unblockable_use(&mut self, attacker: Uid, target: Uid) {
        let c = self.card(attacker);
        if c.unblockable || c.unblockable_battle {
            return;
        }
        let used: Vec<u8> = self.passives(attacker).filter(|(_, e)| e.unblockable).map(|(i, _)| i).collect();
        let defending = self.card(target).owner;
        let kept = self
            .zone_uids(defending, ZoneKind::Characters)
            .iter()
            .any(|&uid| uid != target && !self.card(uid).rested && !self.cant_rest(uid) && has_blocker(self, uid));
        if kept {
            for action in used {
                self.note_acted(attacker, action, 0);
            }
        }
    }

    pub(super) fn decline_block(&mut self, attacker: Uid, target: Uid) {
        self.note_unblockable_use(attacker, target);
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

    /// CR 7-1-4: the attacker wins on greater or equal power. An attack on a Leader that wins first asks its
    /// owner's "would take damage" replacements (sim `ResolveAttack` 28969, `QueueUpPreDamageAction` 28950),
    /// before the powers are compared for the record.
    pub(super) fn resolve_attack(&mut self, attacker: Uid, defender: Uid, ev: &mut Vec<Event>) {
        let wins = self.power(attacker) >= self.power(defender) + self.counter_amount;
        if wins && self.zone_of(defender) == ZoneKind::Leader && self.offer_battle_damage(attacker, defender) {
            self.step = Step::DamageWaits { attacker, defender };
            return;
        }
        self.resolve_attack_now(attacker, defender, ev);
    }

    /// The Damage Step with no replacement to ask (sim `ResolveAttack_Internal`).
    pub(crate) fn resolve_attack_now(&mut self, attacker: Uid, defender: Uid, ev: &mut Vec<Event>) {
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
            if self.offer_battle_replacements(attacker, defender) {
                // The battle is over while the replacement is asked (sim 28935, 9552); a K.O. that
                // goes on afterwards is resolved with no attacker and no defender.
                self.end_battle(ev);
                return;
            }
            // Sim `QueueUpOnKOActions` 26312 runs while the card is still on the field, so a
            // negated card's [On K.O.] doesn't activate. With nothing waiting after it the sim ends the
            // battle there (27474, `ResolveAction`), before the Leaders' effects for the K.O. are queued
            // (27421), so only the card's own [On K.O.] keeps the battle's cards named.
            self.queue_on_ko(defender, None);
            let on_ko_waits = !self.effects.pending.is_empty();
            self.queue_ko_watchers(defender);
            self.trash_from_field(defender, ev);
            ev.push(Event::KOd { uid: defender });
            self.end_battle(ev);
            if on_ko_waits {
                self.step = Step::KoResolving { attacker, defender };
            }
        }
    }

    /// CR 7-1-5. Effects that last "during this battle" end (CR 7-1-5-3, 7-1-5-4).
    pub(crate) fn end_battle(&mut self, ev: &mut Vec<Event>) {
        for c in &mut self.cards {
            c.power_this_battle = 0;
            c.unblockable_battle = false;
        }
        self.step = Step::Main;
        ev.push(Event::BattleEnded);
    }
}
