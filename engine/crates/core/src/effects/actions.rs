//! What the chosen cards of a step undergo (sim `DoV3ActionStep` 634): draws, zone moves, power
//! changes, "can't attack", [Unblockable], negation, and handing the effect to the other player.
//! Unless a setting says otherwise it applies to the cards of the step's first target slot
//! (`llTargetIDs[0]`).

use optcg_cards::v3;

use super::replace::Removal;
use super::steps::Flow;
use super::{ActiveEffect, Arrange, ArrangeKind};
use crate::events::Event;
use crate::ids::{Seat, Uid, ZoneKind};
use crate::knowledge::Knowledge;
use crate::state::{CardState, Game, Place};

fn first(a: &ActiveEffect) -> &[Uid] {
    a.picked.first().map_or(&[], Vec::as_slice)
}

impl Game {
    fn on_field_now(&self, uid: Uid) -> bool {
        self.in_zone(uid, ZoneKind::Leader) || self.in_zone(uid, ZoneKind::Characters)
    }

    /// Changes each first-slot card still on the field.
    fn each_on_field(&mut self, a: &ActiveEffect, mut f: impl FnMut(&mut CardState)) {
        for &uid in first(a) {
            if self.on_field_now(uid) {
                f(self.card_mut(uid));
            }
        }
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

    pub(super) fn gain_unblockable(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if step.effect.gain_unblockable {
            self.each_on_field(a, |c| c.unblockable = true);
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
            } else if self.in_zone(uid, ZoneKind::Characters) {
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
            if self.in_zone(uid, ZoneKind::Deck) {
                // The sim names the card in its log (`Log.DrawFromTopDeck` 2238), so both see it.
                self.card_mut(uid).known = [Knowledge::FULL; 2];
                ev.push(Event::Revealed { uid });
            }
            if self.in_zone(uid, ZoneKind::Characters)
                && self.offer_replacements(a, uid, Removal::Bounce)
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
            ]
            .into_iter()
            .any(|z| self.in_zone(uid, z))
            {
                self.active_mut().shown.retain(|&s| s != uid);
                if self.in_zone(uid, ZoneKind::Characters)
                    && self.offer_replacements(a, uid, Removal::DeckBottom)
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
    /// with nothing chosen and only the first of the previous step's cards remembered.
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
        e.prev_names.clear();
        e.picked.clear();
        Some(Flow::Enter(a.step + 1))
    }
}
