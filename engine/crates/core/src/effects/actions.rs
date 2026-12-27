//! What the chosen cards of a step undergo (sim `DoV3ActionStep` 634): draws, zone moves, power
//! changes, "can't attack", [Unblockable], negation, and handing the effect to the other player.
//! Unless a setting says otherwise it applies to the cards of the step's first target slot
//! (`llTargetIDs[0]`).

use optcg_cards::v3;

use super::order;
use super::replace::Removal;
use super::steps::Flow;
use super::{ActiveEffect, Arrange, ArrangeKind};
use crate::events::Event;
use crate::ids::{Seat, Uid, ZoneKind};
use crate::knowledge::Knowledge;
use crate::phase::Step;
use crate::state::{CardState, Game, Place};

pub(super) fn first(a: &ActiveEffect) -> &[Uid] {
    a.picked.first().map_or(&[], Vec::as_slice)
}

impl Game {
    fn on_field_now(&self, uid: Uid) -> bool {
        self.in_zone(uid, ZoneKind::Leader) || self.in_zone(uid, ZoneKind::Characters)
    }

    /// Changes each first-slot card still on the field.
    pub(super) fn each_on_field(&mut self, a: &ActiveEffect, mut f: impl FnMut(&mut CardState)) {
        for &uid in first(a) {
            if self.on_field_now(uid) {
                f(self.card_mut(uid));
            }
        }
    }

    /// Sim 798 (`EndCombat`): nothing here. Its card ends a battle only by replacing that battle's damage,
    /// and the battle ends where the damage waited (`Step::DamageWaits`); outside a battle it is nothing.
    pub(super) fn end_combat(
        &mut self,
        _a: &ActiveEffect,
        _step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        None
    }

    pub(super) fn draw_cards(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        for _ in 0..step.effect.draw_cards {
            if let Some(uid) = self.draw(a.seat) {
                ev.push(Event::Drew { seat: a.seat, uid });
            }
        }
        None
    }

    /// Sim 944: that many cards go from the top of the resolving player's deck to the top of their
    /// Life, one by one, face down. The sim doesn't look for an empty deck (it would fail), so the
    /// engine stops there; the deck-out rule applies as usual. Nobody knows the card afterwards,
    /// its owner included (CR 3-10).
    pub(super) fn heal(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        for _ in 0..step.effect.heal {
            let Some(&top) = self.zone_uids(a.seat, ZoneKind::Deck).first() else {
                break;
            };
            self.card_mut(top).known = [Knowledge::NONE; 2];
            self.move_noted(top, ZoneKind::Life, Place::First, ev);
        }
        None
    }

    /// Sim 949, `TrashSelfLife` 15228: the top card of the resolving player's Life goes to the trash,
    /// face down no more and open to both seats. The sim writes its line first and moves a card only
    /// with Life left; with none, nothing leaves and nobody loses. No [Trigger] is offered (CR 10-1-5
    /// is about damage). After `ForceOpponent` the resolving player is the forced one.
    pub(super) fn trash_top_life(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if !step.effect.trash_top_life {
            return None;
        }
        let life = self.zone_uids(a.seat, ZoneKind::Life);
        let (top, slot) = (life.first().copied(), life.len().saturating_sub(1) as u8);
        ev.push(Event::LifeTrashed { by: a.source, seat: a.seat, uid: top, slot });
        if let Some(uid) = top {
            self.move_noted(uid, ZoneKind::Trash, Place::Last, ev);
        }
        None
    }

    /// Sim 894, `TrashOpponentLife` 15240: the resolving player's opponent trashes up to `TrashOppLife`
    /// cards from the top of their Life, the top one first, and only a card that is there: with no Life
    /// nothing happens, nobody loses and no [Trigger] is offered (CR 10-1-5 is about damage). The hooks
    /// the sim queues for it (`LifeSentToTrash`, `OppLosesLife`, `bOpponentLostLife`) are pieces of their
    /// own; no card that has one is playable yet.
    pub(super) fn trash_opp_life(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        let seat = a.seat.other();
        for _ in 0..step.effect.trash_opp_life {
            let life = self.zone_uids(seat, ZoneKind::Life);
            let (Some(&top), slot) = (life.first(), life.len().saturating_sub(1) as u8) else { break };
            ev.push(Event::LifeTrashed { by: a.source, seat, uid: Some(top), slot });
            self.move_noted(top, ZoneKind::Trash, Place::Last, ev);
        }
        None
    }

    /// Sim 1010, `FlipLifeUp_Internal` 12559: the top cards of the resolving player's Life are
    /// turned face up, the top one first, whether or not they are face down already. The sim
    /// doesn't look for fewer cards than that (it would fail); all nine cards that have it need as
    /// many face-down cards on top before they start, so the engine turns what is there. A face-up
    /// Life card is open to both seats (CR 3-10-2-1) and stays face up until it leaves the Life
    /// cards (`land` turns it down on any move).
    pub(super) fn flip_life_up(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        let n = usize::from(step.effect.flip_top_life_up);
        let top: Vec<Uid> = self.zone_uids(a.seat, ZoneKind::Life).iter().copied().take(n).collect();
        for (place, &uid) in top.iter().enumerate() {
            let c = self.card_mut(uid);
            c.face_up = true;
            c.known = [Knowledge::FULL; 2];
            ev.push(Event::LifeFlipped { by: a.source, uid, place: place as u8, of: top.len() as u8 });
        }
        None
    }

    /// Sim 1111, `DrawFromLife` 26990: the top card of the resolving player's Life goes to their
    /// hand, face up or down, with nothing to do when there is no Life (the loss at 27175 is
    /// unreachable behind the guard). The owner knows the card from then on; the other seat sees
    /// which end it came from, and the card too when it lay face up.
    pub(super) fn take_top_life(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if step.effect.take_top_life {
            self.take_life(a, true, ev);
        }
        None
    }

    /// Sim 1187, `DrawFromBottomLife` 26963: as [`Game::take_top_life`] for the bottom card. The
    /// sim's guard of the four cards that stop "add Life cards to your hand" is on the top take
    /// only (1115), so it is none here either.
    pub(super) fn take_bottom_life(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if step.effect.take_bottom_life {
            self.take_life(a, false, ev);
        }
        None
    }

    /// Sim 1130: 1 damage to the resolving player's opponent. The opponent's "would take damage"
    /// replacements are offered first, and the damage then waits for them ([`Game::offer_damage_save`]).
    pub(super) fn deal_damage(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if step.effect.deal_damage {
            let victim = a.seat.other();
            if !self.offer_damage_save(a, victim) {
                self.effect_damage(victim, a.seat, ev);
            }
        }
        None
    }

    /// The damage of an effect of `dealer`'s to `victim`'s Leader (sim `DealDamage` 1133-1150): with no Life, `dealer`
    /// wins at once; else the top Life card goes to the hand (`DrawFromLife`), and a [Trigger] on it is a question that
    /// waits among the effects ([`Game::queue_trigger_chance`]): the dealing effect ends first (Zach's ruling of
    /// 2026-12-26, "like the sim does"). An attack's [Banish] and [Double Attack] have no part in it (Q&A EB03-055).
    pub(crate) fn effect_damage(&mut self, victim: Seat, dealer: Seat, ev: &mut Vec<Event>) {
        ev.push(Event::Damaged { seat: victim });
        let Some(&top) = self.zone_uids(victim, ZoneKind::Life).first() else {
            let outcome = crate::rules::checks::Outcome { winner: Some(dealer), reason: crate::rules::checks::EndReason::LifeOut };
            self.finish(outcome, ev);
            return;
        };
        self.move_noted(top, ZoneKind::Hand, Place::Last, ev);
        if crate::keywords::has_trigger(self, top) {
            self.queue_trigger_chance(top);
        }
    }

    /// The owner of `card`, a Life card in the hand that effect damage put there, uses its [Trigger] (sim `TriggerEffect`
    /// with `bOutOfOrder`): the card is revealed and leaves the hand, and resolves in no area (CR 10-1-5-3), queued one
    /// below the current number as the sim queues it (`iActionChoicesStack--`), to be trashed once its effect is done.
    /// The sim leaves it in the hand until its [Trigger]'s first step, TrashSelf (30283-30300 don't move it; D010).
    pub(super) fn use_trigger_from_hand(&mut self, card: Uid, ev: &mut Vec<Event>) {
        self.show_hand_cards(&[card], ev);
        let before = self.pool_before_leave(card);
        self.lift(card);
        if let Some(before) = before {
            self.pool_after_leave_shown(card, before, ZoneKind::Trash);
        }
        self.effects.loose_triggers.push(card);
        self.queue_trigger(card);
    }

    fn take_life(&mut self, a: &ActiveEffect, top: bool, ev: &mut Vec<Event>) {
        let life = self.zone_uids(a.seat, ZoneKind::Life);
        let Some(&uid) = (if top { life.first() } else { life.last() }) else {
            return;
        };
        let slot = if top { life.len() - 1 } else { 0 };
        ev.push(Event::LifeTaken { by: a.source, uid, top, slot: slot as u8 });
        self.move_noted(uid, ZoneKind::Hand, Place::Last, ev);
    }

    /// Sim 2426: each chosen card goes on top of its owner's Life, in the order chosen, face up
    /// when the step says `ForcedFaceUp` (2434). See [`Game::send_to_life`].
    pub(super) fn send_to_top_life(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if step.effect.send_to_top_life {
            self.send_to_life(a, step, true, ev);
        }
        None
    }

    /// Sim 2547: as [`Game::send_to_top_life`] for the bottom of the Life cards. Of the areas the top
    /// version knows, only the hand and the field are read here: a card from the trash or the deck
    /// or a look list stays where it is.
    pub(super) fn send_to_bottom_life(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if step.effect.send_to_bottom_life {
            self.send_to_life(a, step, false, ev);
        }
        None
    }

    /// Sims 2426 and 2547. A card of the resolving player's hand goes to their own Life; from the
    /// trash, the top version takes theirs too (12492). A Character of either player's goes to the
    /// Life of its owner (12448), after the replacements that cover it (`QueueUpPreSendToTopLifeAction`,
    /// `QueueUpPreSendToBottomLifeAction`), unless it "can't be removed from the field by your
    /// opponent's effects": that one stays where it is, though it could be chosen, since the choosing
    /// step has no effect (check 1.5). A card of any other area stays where it is.
    ///
    /// Both seats see which card goes face up, and a Character laid face down went from an open area
    /// to a known place, so both go on knowing it, name and place (check 3, question 4). A face-down
    /// card that leaves a hand is known to no one but its owner (CR 3-10-2), unless the step revealed
    /// it just before (OP10-119 Law): then it stays known to both, by name and place, and costs the
    /// hand only its own name.
    fn send_to_life(&mut self, a: &ActiveEffect, step: &v3::Step, top: bool, ev: &mut Vec<Event>) {
        let revealed = step.effect.reveal_card
            || step.targets.first().is_some_and(|t| t.auto_copy_previous_targets)
                && self.action_of(a.source, a.action).steps[..a.step].iter().any(|s| s.effect.reveal_card);
        let face_up = step.effect.forced_face_up;
        let removal = if top { Removal::ToLife } else { Removal::ToBottomLife };
        for &uid in first(a) {
            let mine = self.card(uid).owner == a.seat;
            if self.in_zone(uid, ZoneKind::Characters) {
                if !self.removal_refused(a, uid) && !self.offer_life_replacements(a, uid, removal, face_up, !face_up) {
                    self.add_to_life(uid, face_up, !face_up, top, ev);
                }
            } else if mine && (self.in_zone(uid, ZoneKind::Hand) || top && self.in_zone(uid, ZoneKind::Trash)) {
                self.add_to_life(uid, face_up, revealed, top, ev);
            } else if mine && top && self.in_zone(uid, ZoneKind::Deck) {
                // Sim 2468, `MoveDeckCardToLife`: a card of the look list (OP16-119). It leaves the list, and
                // whoever looked at it keeps knowing it (check 1.8).
                self.active_mut().shown.retain(|&s| s != uid);
                self.add_to_life(uid, face_up, false, top, ev);
            }
        }
    }

    /// `uid` goes to the top or the bottom of its owner's Life, `face_up` or down. `shown`: both seats
    /// know it and go on knowing it.
    pub(super) fn add_to_life(&mut self, uid: Uid, face_up: bool, shown: bool, top: bool, ev: &mut Vec<Event>) {
        let at = if top { Place::First } else { Place::Last };
        self.move_noted_up(uid, ZoneKind::Life, at, shown, face_up, ev);
    }

    /// Sim 875: up to the setting's number of cards go from the top of the deck to the trash, one
    /// by one. The trash is an open area, so both players know them from then on. A deck with fewer
    /// gives what it has; the player whose deck is empty loses at the next check (sim 32433).
    pub(super) fn mill_deck(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        for _ in 0..step.effect.mill_deck {
            let Some(&top) = self.zone_uids(a.seat, ZoneKind::Deck).first() else {
                break;
            };
            self.move_noted(top, ZoneKind::Trash, Place::Last, ev);
        }
        None
    }

    /// Whether step `i` trashes more cards from the top of `seat`'s deck than it has, as the price
    /// of an effect that follows (CR 8-3-1-3: a price that can't be paid in full can't be paid;
    /// D025). See [`order::mill_price`].
    pub(crate) fn mill_price_short(&self, action: &v3::Action, i: usize, seat: Seat) -> bool {
        order::mill_price(action, i) > self.zone_uids(seat, ZoneKind::Deck).len()
    }

    /// Whether step `i` trashes more cards from the hand of `seat` than it has, as the second part
    /// of a price of "DON!! -N" (D025). See [`order::hand_price`]. The card of the effect itself
    /// doesn't count while it is still in the hand (an Event used from it).
    pub(crate) fn hand_price_short(&self, action: &v3::Action, i: usize, seat: Seat, source: Uid) -> bool {
        let price = order::hand_price(action, i);
        let hand = self.zone_uids(seat, ZoneKind::Hand);
        price > hand.len() - usize::from(hand.contains(&source))
    }

    /// [`Game::mill_price_short`] for step `i` as it starts: the price it is, or the price the
    /// step after it is when `i` only asks "use this?" or offers the choice. A step that can't pay
    /// ends the effect, whether or not it is required.
    pub(crate) fn price_short_at(&self, action: &v3::Action, i: usize, seat: Seat, source: Uid) -> bool {
        let Some(step) = action.steps.get(i) else {
            return false;
        };
        let only_asks = step.details.confirm_action && step.effect == v3::Effect::default()
            || !step.effect.choices.is_empty();
        self.mill_price_short(action, i, seat)
            || only_asks && self.mill_price_short(action, i + 1, seat)
            || self.hand_price_short(action, i + 1, seat, source)
            || self.flip_price_short(action, i, seat)
            || only_asks && self.flip_price_short(action, i + 1, seat)
    }

    /// Whether step `i` turns more of `seat`'s Life cards face up than lie face down on top. The
    /// flip is the price of all nine cards that have it (Q&A P-106, OP08-058: with the top card up
    /// the effect isn't offered; CR 8-1-3-4-5, 8-3-1-3), and the sim reads the count only when the
    /// ability is queued (2944). A second replacement queued with the first, or a second end of turn
    /// effect, is looked at again when it starts.
    pub(crate) fn flip_price_short(&self, action: &v3::Action, i: usize, seat: Seat) -> bool {
        action
            .steps
            .get(i)
            .is_some_and(|s| s.effect.flip_top_life_up > 0 && self.top_facedown_life(seat) < usize::from(s.effect.flip_top_life_up))
    }

    /// Sim 1155. A [Trigger] card resolves in no area (CR 10-1-5-3) and is trashed once its
    /// effect ends, so there is nothing to do for it here.
    pub(super) fn trash_self(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        let trashable = [ZoneKind::Characters, ZoneKind::Stage, ZoneKind::Hand]
            .into_iter()
            .any(|z| self.in_zone(a.source, z));
        if step.effect.trash_self && trashable {
            self.move_noted(a.source, ZoneKind::Trash, Place::Last, ev);
        }
        None
    }

    pub(super) fn stop_attacks(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if step.effect.cant_attack {
            self.each_on_field(a, |c| c.cant_attack = true);
        }
        None
    }

    /// Sim 1529: the card being attacked becomes each chosen Leader or Character, the last one
    /// winning, with no other check (one that is the target already, an active one, any card).
    /// Nothing else starts again: no new Block Step, no new [On Your Opponent's Attack], and the
    /// attack's own effects keep what they were queued for (as the sim: `go_Defender` is all that
    /// is set). In the Counter Step the power given to the card before is a gift to that card
    /// "during this battle" (CR 7-1-3-1-1) and stays with it, where the sim lets the total move to
    /// the new card (D009's reading; the entry for it is the lead's to settle).
    pub(super) fn become_defender(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if !step.effect.become_defender_character {
            return None;
        }
        for &target in first(a) {
            if !self.on_field_now(target) {
                continue;
            }
            match self.step {
                Step::BeforeBlocker { attacker, .. } => self.step = Step::BeforeBlocker { attacker, target },
                Step::Blocker { attacker, .. } => self.step = Step::Blocker { attacker, target },
                Step::Counter { attacker, defender } => {
                    let given = std::mem::take(&mut self.counter_amount);
                    self.card_mut(defender).power_this_battle += given;
                    self.step = Step::Counter { attacker, defender: target };
                }
                _ => continue,
            }
            ev.push(Event::DefenderChanged { by: a.source, target });
        }
        None
    }

    /// Sim 1697, `SetCantRest` 12841: each chosen Character can't be rested until the end of its
    /// owner's turn, so one marked in its owner's opponent's turn stays so through its owner's next
    /// turn, and one marked in its owner's own turn ends with it (D036).
    pub(super) fn stop_rests(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if step.effect.cant_rest {
            self.each_on_field(a, |c| c.cant_rest = true);
        }
        None
    }

    pub(super) fn buff_power(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        let n = step.effect.buff_power;
        if n != 0 {
            self.each_on_field(a, |c| c.power_this_turn += n);
        }
        None
    }

    /// Sim 1602: the chosen cards of the hand are shown to the other player, one after the other
    /// in the order they were chosen, and the sim's log names each one, whether or not it was
    /// shown before. What the other seat knows afterwards is [`Game::show_hand_cards`]'s rule
    /// (CR 11-2-2: the cards go face down again, but what was seen stays seen). Nothing moves.
    pub(super) fn reveal_cards(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if step.effect.reveal_card {
            let shown = first(a).to_vec();
            self.show_hand_cards(&shown, ev);
        }
        None
    }

    /// Sim 1800, `BuffCardToOppEnd` 10024: power until the end of the next turn that isn't the
    /// card's owner's. Given in such a turn, it ends with that turn (D036).
    pub(super) fn buff_power_to_opp_end(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        let n = step.effect.buff_power_to_opp_end;
        if n != 0 {
            self.each_on_field(a, |c| c.power_to_opp_end += n);
        }
        None
    }

    /// Sim 1655, `BuffCardToOwnersEnd` 10035: power until the end of the card's own owner's turn, the
    /// opponent's card or one's own the same. Given in the owner's own turn it ends with that turn; given
    /// in the other player's it lasts through the owner's next one.
    pub(super) fn buff_power_to_owners_end(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        let n = step.effect.buff_power_to_owners_end;
        if n != 0 {
            self.each_on_field(a, |c| c.power_to_owners_end += n);
        }
        None
    }

    pub(super) fn buff_combat_power(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        let n = step.effect.buff_combat_power;
        if n != 0 {
            self.each_on_field(a, |c| c.power_this_battle += n);
        }
        None
    }

    /// Sim 1832: each first-slot card still on the field gets this much for each pick of the step before,
    /// cards and DON!! alike, until the battle ends. No pick, no power.
    pub(super) fn buff_combat_x_per_prev_targets(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        let count = a.prev.len() + a.prev_dons;
        let n = step.effect.buff_combat_x_per_prev_targets * count as i32;
        if n != 0 {
            self.each_on_field(a, |c| c.power_this_battle += n);
        }
        None
    }

    pub(super) fn gain_unblockable(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if step.effect.gain_unblockable {
            let battle = step.effect.by_text_this_battle;
            self.each_on_field(a, |c| {
                if battle {
                    c.unblockable_battle = true;
                } else {
                    c.unblockable = true;
                }
            });
        }
        None
    }

    pub(super) fn silence(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if step.effect.silence {
            self.each_on_field(a, |c| c.silenced = true);
        }
        None
    }

    pub(super) fn trash_card(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if !step.effect.trash_card {
            return None;
        }
        for &uid in first(a) {
            // Sim 2086: from a hand, only the resolving player's own cards.
            if self.in_zone(uid, ZoneKind::Hand) && self.card(uid).owner == a.seat {
                self.move_noted(uid, ZoneKind::Trash, Place::Last, ev);
                self.history[a.seat.index()].hand_trashed = true;
                // Sim 2094: not for a step the other player was handed (`bOpponentReaction`).
                if !a.forced {
                    self.queue_hand_trash_effects(a.source);
                }
            } else if self.in_zone(uid, ZoneKind::Characters) {
                if self.removal_refused(a, uid) {
                    continue;
                }
                if !self.offer_replacements(a, uid, Removal::Trash) {
                    self.move_noted(uid, ZoneKind::Trash, Place::Last, ev);
                }
            } else if self.in_zone(uid, ZoneKind::Stage) {
                self.move_noted(uid, ZoneKind::Trash, Place::Last, ev);
            }
        }
        None
    }

    pub(super) fn send_to_hand(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if !step.effect.send_to_hand {
            return None;
        }
        for &uid in first(a) {
            self.active_mut().shown.retain(|&s| s != uid);
            if self.zone_of_opt(uid).is_none() {
                // The [Trigger] card of this effect, which resolves in no area (CR 10-1-5-3), is
                // added to its owner's hand (ST09-009: "add this card to your hand"). Both players
                // saw it when it was revealed.
                self.land(uid, ZoneKind::Hand, Place::Last);
                self.card_mut(uid).known = [Knowledge::FULL; 2];
                ev.push(Event::Moved { uid, from: ZoneKind::Life, to: ZoneKind::Hand, visible_to: [true, true] });
                continue;
            }
            if self.in_zone(uid, ZoneKind::Deck) {
                // The sim names the card in its log (`Log.DrawFromTopDeck` 2238), so both see it.
                self.show_cards(&[uid], ev);
            }
            if self.in_zone(uid, ZoneKind::Characters)
                && (self.removal_refused(a, uid)
                    || self.offer_replacements(a, uid, Removal::Bounce))
            {
                continue;
            }
            // Sim 2305: from a trash, only the resolving player's own cards.
            let own_trash = self.in_zone(uid, ZoneKind::Trash) && self.card(uid).owner == a.seat;
            if own_trash
                || [ZoneKind::Deck, ZoneKind::Characters, ZoneKind::Stage]
                    .into_iter()
                    .any(|z| self.in_zone(uid, z))
            {
                self.move_noted(uid, ZoneKind::Hand, Place::Last, ev);
            }
        }
        None
    }

    /// Sim 2466: the cards go to the bottom of their owners' decks in the order they were chosen.
    /// CR 3-1-7 and the OP06-058 Q&A: when two or more of the other player's cards go together,
    /// that player orders them, so they are asked (D003). Either way the player who didn't order
    /// them knows which cards they are but not their order (CR 3-1-8).
    pub(super) fn send_to_deck_bottom(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if !step.effect.send_to_deck_bottom {
            return None;
        }
        let mut groups: [Vec<Uid>; 2] = Default::default();
        for &uid in first(a) {
            if [
                ZoneKind::Characters,
                ZoneKind::Stage,
                ZoneKind::Hand,
                ZoneKind::Trash,
                ZoneKind::Deck,
            ]
            .into_iter()
            .any(|z| self.in_zone(uid, z))
            {
                self.active_mut().shown.retain(|&s| s != uid);
                if self.in_zone(uid, ZoneKind::Characters)
                    && (self.removal_refused(a, uid)
                        || self.offer_replacements(a, uid, Removal::DeckBottom))
                {
                    continue;
                }
                self.move_noted(uid, ZoneKind::Deck, Place::Last, ev);
                groups[self.card(uid).owner.index()].push(uid);
            }
        }
        for owner in Seat::BOTH {
            let group = std::mem::take(&mut groups[owner.index()]);
            if group.len() >= 2 && owner != a.seat {
                self.active_mut().arrange = Some(Arrange {
                    left: group,
                    placed: Vec::new(),
                    kind: ArrangeKind::InPlace,
                    resume: Flow::Enter(a.step + 1),
                });
            } else {
                self.hide_order(&group);
            }
        }
        None
    }

    /// Sim 2688, `MoveHandCardToDeckTop` 22898: each chosen card of the resolving player's own hand
    /// goes on top of their deck, in the order chosen, so the last one chosen ends on top. A card of
    /// any other area stays where it is (OP06-057's last step names the look list and does
    /// nothing). The owner knows the card and where it lies, the other seat only that a hand card
    /// went to the top. A card the effect has revealed (ST22-001: the target copies a step after a
    /// `RevealCard`) stays known to both, and costs the hand one known copy of its own name only.
    pub(super) fn send_to_deck_top(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if !step.effect.send_to_deck_top {
            return None;
        }
        let revealed = step.targets.first().is_some_and(|t| t.auto_copy_previous_targets)
            && self.action_of(a.source, a.action).steps[..a.step].iter().any(|s| s.effect.reveal_card);
        for &uid in first(a) {
            if self.in_zone(uid, ZoneKind::Hand) && self.card(uid).owner == a.seat {
                self.move_noted_with(uid, ZoneKind::Deck, Place::First, revealed, ev);
            }
        }
        None
    }

    /// CR 3-1-8: of two or more cards placed together in their owner's secret area, the other
    /// player knows at most which cards they are, not their order.
    pub(super) fn hide_order(&mut self, group: &[Uid]) {
        if group.len() < 2 {
            return;
        }
        for &uid in group {
            let other = self.card(uid).owner.other();
            let k = &mut self.card_mut(uid).known[other.index()];
            if k.identity {
                k.position = false;
            }
        }
    }

    /// Sim `ForceOpponentV3Action` 2609: the effect goes on at the next step for the other player,
    /// with nothing chosen and only the first of the previous step's cards remembered. The
    /// effect is cleared first (`ClearActiveAction` 25164), which empties the look list.
    pub(super) fn force_opponent(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if !step.effect.force_opponent {
            return None;
        }
        let owner = self.card(a.source).owner;
        let e = self.active_mut();
        e.forced = e.seat == owner;
        e.seat = e.seat.other();
        e.prev.truncate(1);
        // Only the first of the step before's picks is remembered: a DON!! when no card was.
        e.prev_dons = e.prev_dons.min(1 - e.prev.len());
        e.prev_names.clear();
        e.picked.clear();
        e.dons.clear();
        e.shown.clear();
        Some(Flow::EnterForced(a.step + 1))
    }

    /// Sim 2748: in its owner's turn only, the card's action of that number waits for the end of the turn
    /// (`QueueUpThenAtEndOfTurnActions`), once for each time the step runs. Outside its owner's turn the
    /// step does nothing, so "at the end of this turn" printed on a card an effect plays in the opponent's
    /// turn would be lost; no built card can.
    pub(super) fn queue_up_end_of_turn_action(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        let action = step.effect.queue_up_end_of_turn_action;
        if action > 0 && self.card(a.source).owner == self.turn_player {
            self.effects.end_of_turn.push(super::EndOfTurn { seat: a.seat, source: a.source, action });
        }
        None
    }
}
