//! When an action activates: its proc conditions (sim `CanUseV3Action` 2633) and the moments
//! that queue it (On Play, attacks, K.O., Counter, [Trigger], [Activate: Main]).

use std::sync::Arc;

use optcg_cards::{CardKind, v3};

use super::PendingEffect;
use crate::events::Event;
use crate::ids::{Seat, Uid, ZoneKind};
use crate::state::Game;

impl Game {
    /// The sim's `CanUseV3Action`, for the conditions typed so far: the shared conditions
    /// (`Game::conditions_hold`), [Once Per Turn], active DON!! and [FirstTurnOnly] (3089), and
    /// a price that can't be paid (D025): a card that rests itself and is rested, and DON!! to
    /// return, a hand or a deck too short, when the owner is the one who runs that step (what a
    /// forced opponent returns or trashes is no price of the owner). A `temp`
    /// action skips its card's [Once Per Turn] use (2645); a replacement effect may be needed again
    /// while it waits (2641). The sim asks this when an effect is offered or queued, and none of
    /// these conditions again when its steps start.
    ///
    /// An Event is no ability (CR 8-5-2): its [Main] and [Counter] may always be used, paid and
    /// trashed, and when its effect's price can't be paid nothing happens (the official answers to
    /// OP01-055, OP01-089 and OP18-117; D025). Its [Trigger] is an ability.
    pub(crate) fn can_use_action(&self, source: Uid, action: u8) -> bool {
        self.can_queue_auto(source, action) && !self.price_short(source, action)
    }

    /// Ruling 14 (CR 8-4-1, 8-3-1-3; Q&A OP06-086): an auto effect ([On Play], [When Attacking], [On K.O.], the
    /// Leaders' K.O. effects, [End of Your Turn] and the rest) is queued when it triggers whatever its price, and its
    /// price is judged when it comes to be activated ([`Game::price_short`] in `start_effect`). So does the sim: it
    /// reads the conditions here (`CanUseV3Action` 2760) and the price when the step starts (`CanUseV3ActionStep` 3903).
    pub(crate) fn can_queue_auto(&self, source: Uid, action: u8) -> bool {
        let act = self.action_of(source, action);
        let proc = &act.proc;
        let owner = self.card(source).owner;
        let used = !act.temp && self.card(source).used & (1 << action) != 0;
        let queued = !proc.is_replacement() && self.is_queued(source, action);
        let event_use = self.is_event_use(source, act);
        !(proc.once_per_turn && (used || queued)
            || proc.available_don > 0 && self.don(owner).active < proc.available_don
            || proc.first_turn_only && !self.card(source).first_turn)
            && (if event_use { self.turn_conditions_hold(source, act) } else { self.conditions_hold(source, act) })
    }

    /// The action's price can't be paid now (CR 8-3-1-3, D025): a card that rests itself and is rested, and DON!! to
    /// return, a hand or a deck too short, when the owner is the one who runs that step (what a forced opponent returns or
    /// trashes is no price of the owner); the trash's or the old hand's price. An Event's [Main] and [Counter] have none.
    pub(crate) fn price_short(&self, source: Uid, action: u8) -> bool {
        let act = self.action_of(source, action);
        let owner = self.card(source).owner;
        let event_use = self.is_event_use(source, act);
        let priced = !event_use && act.steps.iter().any(|s| s.effect.don_minus > 0 || s.effect.mill_deck > 0);
        let seats = if priced { super::order::step_seats(act) } else { Vec::new() };
        let own_price_short = |i: usize| {
            priced && seats[i][0] && (self.mill_price_short(act, i, owner)
                    || self.don_price_short(act, i, owner)
                    || self.hand_price_short(act, i, owner, source))
        };
        self.rest_self_price_short(source, act)
            || self.rest_price_refused(source, act)
            || !event_use && self.trash_price_short(source, action, act)
            || self.old_hand_price_short(source, act)
            || (0..act.steps.len()).any(own_price_short)
    }

    /// A card of the sim's older format whose price is cards from the hand ("You may trash 1 card from your
    /// hand:") can't be used with fewer cards than that in the hand: the price can't be paid (CR 8-3-1-3),
    /// and the sim's offer check lists nothing (27640). The hand it counts holds the Event played from it, and
    /// at a [Trigger] question the engine's hand lacks the card the sim still holds there, which asks one more
    /// (27643): the same count. The newer cards of the same shape are listed with a way out only (D025).
    ///
    /// An Event is no ability: it may always be used, paid and trashed, and then nothing happens (CR 8-5-2,
    /// 8-3-1-3; the official answers to OP01-055, OP01-089 and OP18-117). Its [Trigger] is an ability.
    pub(crate) fn old_hand_price_short(&self, source: Uid, act: &v3::Action) -> bool {
        if !self.db.def(self.card(source).card).legacy || self.is_event_use(source, act) {
            return false;
        }
        let hand = self.zone_uids(self.card(source).owner, ZoneKind::Hand).len();
        old_hand_price(act).is_some_and(|(_, n)| n > hand)
    }

    /// Whose turn the action asks for: the only condition an Event's [Main] or [Counter] still needs to be
    /// offered. The Leader's type, a name and the counts it asks for are looked at when its effect starts,
    /// and end it there with nothing done (OP01-089's answer: "You can activate the Event, but nothing will happen").
    fn turn_conditions_hold(&self, source: Uid, act: &v3::Action) -> bool {
        let owner = self.card(source).owner;
        !(act.proc.your_turn && owner != self.turn_player || act.proc.opponent_turn && owner == self.turn_player)
    }

    /// Whether `act` is an Event's [Main] or [Counter] (not its [Trigger]), which may be used for nothing. It reads
    /// the card kind only: an Event's [Main] that another card activates (EB03-031, OP12-041, not built) must pay
    /// its price (the official answer on OP12-041), so that card's code must not come through here.
    pub(crate) fn is_event_use(&self, source: Uid, act: &v3::Action) -> bool {
        self.db.def(self.card(source).card).kind == CardKind::Event && !act.proc.trigger
    }

    /// Whether step `i` is the old price of hand cards.
    pub(crate) fn stopped_at_old_hand_price(&self, source: Uid, act: &v3::Action, i: usize) -> bool {
        self.db.def(self.card(source).card).legacy && old_hand_price(act).is_some_and(|(at, _)| at == i)
    }

    /// The old price of hand cards, at its own step, with fewer cards in the hand than it takes: the Event
    /// was paid and trashed, and the rest can't be paid (the sim asks no one: the Event isn't listed by it).
    pub(crate) fn old_hand_price_unpaid_at(&self, a: &super::ActiveEffect) -> bool {
        let act = self.action_of(a.source, a.action);
        self.stopped_at_old_hand_price(a.source, act, a.step)
            && old_hand_price(act).is_some_and(|(_, n)| n > self.zone_uids(a.seat, ZoneKind::Hand).len())
    }

    /// An [Activate: Main] whose price rests its own card (OP07-058 Isle of Women: "You may trash 1
    /// card from your hand and rest this Stage") can't be paid by a card that is rested already
    /// (CR 8-3-1-3). The sim's data asks no active card there, so it offers the ability again.
    fn rest_self_price_short(&self, source: Uid, act: &v3::Action) -> bool {
        act.proc.activate_main
            && !act.proc.active
            && self.card(source).rested
            && act.steps.iter().any(|s| s.effect.rest_self)
    }

    /// D025 for a look into the trash that is the price (CR 8-3-1-3): an [Activate: Main] whose first
    /// step looks into the trash (its target, if any, says which cards) and whose next step that is
    /// required, with full targets and a way out, sends cards of the look to the bottom of the deck,
    /// takes as many as `TopDeckCountOrMore` or its first target's count, whichever is more. With fewer
    /// of the kind in the owner's trash the price can't be paid, so the ability isn't offered. The sim
    /// reads only the condition (often the trash holds one card of any kind), starts the ability and
    /// spends [Once Per Turn], and it ends at the step that needs the cards. A step with `NoCancel`
    /// (OP07-083 Moria) is another shape, and so are an [On Play], an [On K.O.] and a replacement,
    /// which end with nothing lost.
    fn trash_price_short(&self, source: Uid, action: u8, act: &v3::Action) -> bool {
        act.proc.activate_main && self.trash_price_unpaid(source, action, act, true)
    }

    /// Whether the trash can't pay the price of placing cards at the bottom of the deck: a step that
    /// starts the look into the trash (`first_only`: it must be the first step), then the next step that is
    /// required, with full targets and a way out, which sends cards of the look to the bottom. A
    /// replacement (Koby OP11-001: its first step is only "use this?") has the look later, and its
    /// price is judged at the same place (CR 8-1-3-4-5).
    pub(crate) fn trash_price_unpaid(&self, source: Uid, action: u8, act: &v3::Action, first_only: bool) -> bool {
        let Some(at) = act.steps.iter().position(|s| s.effect.start_top_deck_from_trash) else { return false };
        if first_only && at != 0 {
            return false;
        }
        let price = act.steps.iter().skip(at + 1).find(|s| {
            s.details.required && !s.details.no_cancel && !s.details.full_targets_required.is_empty() && s.effect.send_to_deck_bottom
        });
        let Some(price) = price else { return false };
        let asked = price.targets.first().map_or(0, |t| usize::from(t.target_count));
        let need = asked.max(usize::from(price.details.top_deck_count_or_more));
        let fresh = self.fresh_effect(source, action);
        let held = self
            .zone_uids(self.card(source).owner, ZoneKind::Trash)
            .iter()
            .filter(|&&uid| self.viable_fresh(&fresh, uid))
            .count();
        held < need
    }

    /// An ability whose price rests its own card, by a card that can't be rested, can't be paid
    /// (CR 8-3-1-3), at every timing and also as a replacement ("rest this Character instead").
    /// The sim hides only an [Activate: Main] with `Active` whose first step rests the card
    /// (`CanActivateAction`, CardLogicScript 411); where the step isn't required it skips the step
    /// (`CanUseV3ActionStep` 3779) and the effect goes on for free. Resting is the price where an
    /// acting step follows it and it was asked for or is the first step, or the ability is a
    /// replacement (`order::rest_self_is_price`); a step "Then, rest this Character" is an effect and
    /// is only skipped (`Game::can_use_step`).
    fn rest_price_refused(&self, source: Uid, act: &v3::Action) -> bool {
        self.cant_rest(source)
            && act.steps.iter().enumerate().any(|(i, s)| s.effect.rest_self && super::order::rest_self_is_price(act, i))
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
            chance: false,
        });
    }

    /// Sim `QueueUpV3Trigger` 11523 (from `DealDamage` 1147): the question whether to use the [Trigger] of `card`, a Life
    /// card effect damage just put in its owner's hand, waits among the effects at the current number and is asked of
    /// the owner when its turn comes (Zach's ruling of 2026-12-26). The sim queues one for every card the damage takes
    /// (1147 checks nothing), and offers "no" alone for a card with no [Trigger], which it presses by itself only with
    /// its SkipTrigger setting (`bAutoNoTrigger`, 32884, 5497). The engine asks nothing about such a card.
    pub(crate) fn queue_trigger_chance(&mut self, card: Uid) {
        let Some(i) = self.db.def(self.card(card).card).actions.iter().position(|a| a.proc.trigger) else {
            return;
        };
        let stack = self.effects.stack;
        self.effects.pending.push(PendingEffect {
            source: card,
            action: i as u8,
            seat: self.card(card).owner,
            stack,
            resume: None,
            chance: true,
        });
    }

    /// Queues each of `source`'s actions that `when` selects and whose conditions hold, for its
    /// owner, in card order.
    fn queue_matching(&mut self, source: Uid, when: impl Fn(&v3::Proc) -> bool) {
        let db = Arc::clone(&self.db);
        let owner = self.card(source).owner;
        for (i, a) in db.def(self.card(source).card).actions.iter().enumerate() {
            let i = i as u8;
            if when(&a.proc) && self.can_queue_auto(source, i) {
                self.queue_effect(source, i, owner);
            }
        }
    }

    /// Sim `CheckDonReturnedActions` 15264, once for each DON!! returned by a pick: the Leader, then
    /// the Characters from the left, of the player whose DON!! went back queue what waits for it
    /// (`bMyDon`, 15270: the sim reads both players' cards and passes only that player's). That is
    /// the player whose DON!! it was, also when the effect is the other player's and forces the
    /// return (17418 passes `Lps_Players[iPlayerID]`, and a forced step runs for the other player).
    /// No Stage is read.
    pub(crate) fn queue_don_returned(&mut self, owner: Seat) {
        for z in [ZoneKind::Leader, ZoneKind::Characters] {
            for uid in self.zone_uids(owner, z).to_vec() {
                self.queue_matching(uid, |p| p.my_don_is_returned);
            }
        }
    }

    /// Sim `CheckEndOfTurnChoices` 24716 for each card of `TryToFinalizeEndTurn` 24959: the turn
    /// player's Leader, then their Characters from the last to the first, then their Stage, queue
    /// the [End of Your Turn] effects whose conditions hold now, in an order the player then
    /// chooses among them. The sim looks again each time nothing waits any more, and an effect
    /// whose condition another one brought about starts then (CR 6-6-1-1-3). What was queued in
    /// this End Phase is not queued twice, so the look always ends, also for an effect without
    /// [Once Per Turn] in its data. Returns whether anything was queued.
    pub(crate) fn queue_end_of_turn(&mut self) -> bool {
        let db = Arc::clone(&self.db);
        let seat = self.turn_player;
        let queued = self.effects.pending.len();
        let leader = self.zone_uids(seat, ZoneKind::Leader)[0];
        let characters = self.zone_uids(seat, ZoneKind::Characters).to_vec().into_iter().rev();
        let stage = self.zone_uids(seat, ZoneKind::Stage).to_vec();
        for uid in std::iter::once(leader).chain(characters).chain(stage) {
            for (i, a) in db.def(self.card(uid).card).actions.iter().enumerate() {
                let bit = 1 << i;
                if a.proc.end_of_turn && self.card(uid).end_queued & bit == 0 && self.can_queue_auto(uid, i as u8) {
                    self.card_mut(uid).end_queued |= bit;
                    self.queue_effect(uid, i as u8, seat);
                }
            }
        }
        self.effects.pending.len() > queued
    }

    /// Sim `QueueUpThenAtEndOfTurnActions` 24686: the actions the turn player's effects queued "at the end
    /// of this turn", in the order queued, each for its card's owner. They are all numbered alike, so the
    /// player orders two of them. Their conditions aren't read again (`QueueUpV3Action` 11593). Returns
    /// whether anything was queued.
    pub(crate) fn queue_then_at_end_of_turn(&mut self) -> bool {
        // An entry never outlives its turn: one of the other player's is dropped, as ruling 11 skips the queueing outside
        // its owner's turn (review M4; no built card makes one).
        let seat = self.turn_player;
        let now: Vec<_> = std::mem::take(&mut self.effects.end_of_turn).into_iter().filter(|e| e.seat == seat).collect();
        for e in &now {
            self.queue_effect(e.source, e.action, self.card(e.source).owner);
        }
        !now.is_empty()
    }

    /// Sim `QueueUpV3CardDeployActions` 17257, behind the `CanUseOnPlayAbilities` 32773 check that
    /// every way of playing a card makes (17062, 17272, 19050, 19161, 25203, 32801): nothing is
    /// queued while the owner's [On Play] effects are negated.
    pub(crate) fn queue_on_play(&mut self, uid: Uid) {
        if !self.on_plays_negated(self.card(uid).owner) {
            self.queue_matching(uid, |p| p.on_play);
        }
    }

    /// Sim `CheckForMyHandTrashEffects` 27484, from the `TrashCard` step 2094: `source`'s effect
    /// trashed a card from its owner's hand. When `source` is a Leader, the owner's Leader and
    /// Characters queue the actions that wait for that.
    pub(crate) fn queue_hand_trash_effects(&mut self, source: Uid) {
        if self.kind_of(source) != CardKind::Leader {
            return;
        }
        let owner = self.card(source).owner;
        for z in [ZoneKind::Leader, ZoneKind::Characters] {
            for uid in self.zone_uids(owner, z).to_vec() {
                self.queue_matching(uid, |p| p.hand_sent_to_trash_my_leader_effect);
            }
        }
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
        // Sim 10536: the attacker became rested, after its own [When Attacking] and before the attacked
        // player's effects, whether or not an effect did it. A cancelled attack never gets here.
        self.queue_on_rest(attacker);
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

    /// Sim `QueueUpYouRestedCharacterActions` 17217: a Character of the card's owner has just become
    /// rested, so its own [On Rest] effects wait, those whose conditions hold now. [Your Turn] is
    /// among them, so the opponent's effect that rests it in the opponent's turn starts nothing. The
    /// sim calls it for a Character only (1306), for a rest by an effect (1568, 1592) and for the
    /// attack (10536), never for a Blocker's rest, a card played rested, DON!!, a Leader, a Stage or
    /// the Refresh Phase.
    pub(crate) fn queue_on_rest(&mut self, uid: Uid) {
        if self.kind_of(uid) == CardKind::Character {
            self.queue_matching(uid, |p| p.on_rest);
        }
    }

    /// Sim `QueueUpOnKOActions` 27474: the [On K.O.] effects of `uid`, which is still on the field.
    /// `by_effect` is the owner of the effect that K.O.'d it, and `None` for a battle; an `OnKOEffectOnly`
    /// effect is queued only when that is the other player (27485).
    pub(crate) fn queue_on_ko(&mut self, uid: Uid, by_effect: Option<Seat>) {
        let by_other = by_effect.is_some_and(|remover| remover != self.card(uid).owner);
        self.queue_matching(uid, |p| p.on_ko || p.on_ko_effect_only && by_other);
    }

    /// Sim `QueueUpCharacterKOdEffects` 28567 for the effects typed so far: `uid`, a Character being K.O.'d
    /// and still on the field with its DON!!, is looked at by each player's Leader, the first player's
    /// first. An ability that waits for "your Character ... is K.O.'d" is queued when it can be used and its
    /// first step's first target accepts the card, read for the Leader's owner and not for where the card
    /// lies (sim `TempCheckCardIsViableTargetV3` 17437). The engine reads it here on every path of a K.O.,
    /// where the sim reads it after the discard when the card's own replacement was declined (check 1.9).
    pub(crate) fn queue_ko_watchers(&mut self, uid: Uid) {
        for seat in Seat::BOTH {
            let leader = self.zone_uids(seat, ZoneKind::Leader)[0];
            let n = self.db.def(self.card(leader).card).actions.len() as u8;
            for i in 0..n {
                if self.action_of(leader, i).proc.your_character_matching_target_k_od
                    && self.can_queue_auto(leader, i)
                    && self.viable_fresh(&self.fresh_effect(leader, i), uid)
                {
                    self.queue_effect(leader, i, seat);
                }
            }
        }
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
    pub(crate) fn reveal_from_hand(&mut self, uid: Uid, ev: &mut Vec<Event>) {
        self.show_hand_cards(&[uid], ev);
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
                    && self.event_don_covered(uid, a)
                {
                    out.push((uid, i));
                }
            }
        }
        out
    }

    /// Whether the active DON!! cover what the Event `card` needs for `a` (always true for a card that is no Event).
    pub(crate) fn event_don_covered(&self, card: Uid, a: &v3::Action) -> bool {
        self.db.def(self.card(card).card).kind != CardKind::Event
            || self.don(self.card(card).owner).active >= self.event_don_needed(card, a)
    }

    /// The active DON!! an Event needs: its cost, or the DON!! its first step rests when that is more.
    /// The data's first step is how an Event pays its cost (Ragnarok: cost 5, rests 5), so the two
    /// aren't added; EB04-060's data says cost 0 and rests 2, where the printed card says 2. The DON!!
    /// its effect returns are no part of it: an Event whose price can't be paid is used for nothing.
    pub(crate) fn event_don_needed(&self, card: Uid, a: &v3::Action) -> u8 {
        self.cost_of(card).max(a.steps.first().map_or(0, |s| s.effect.don_tap))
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
        if def.kind == CardKind::Event && self.don(c.owner).active < self.event_don_needed(card, a) {
            return "not_enough_don";
        }
        if self.rest_price_refused(card, a) {
            return "cant_rest";
        }
        "conditions_unmet"
    }
}

/// The step of an older card's action that trashes N cards from the hand as its price, and N. Only what the
/// card pays by itself (trashing itself, DON!!, resting itself) may come before it.
fn old_hand_price(act: &v3::Action) -> Option<(usize, usize)> {
    for (i, s) in act.steps.iter().enumerate() {
        let target = s.targets.first().filter(|t| t.hand_card && t.friendly_only);
        if let Some(t) = target.filter(|_| s.details.required && !s.details.full_targets_required.is_empty() && s.effect.trash_card) {
            return Some((i, usize::from(t.target_count.max(1))));
        }
        if !(s.targets.is_empty() && (s.effect.trash_self || s.effect.don_tap > 0 || s.effect.rest_self)) {
            return None;
        }
    }
    None
}
