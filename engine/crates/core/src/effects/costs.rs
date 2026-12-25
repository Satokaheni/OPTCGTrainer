//! Costs a step pays by itself: resting DON!! (`DonTap`, sim `V3ActionDonToTap` 31766 and `TapDon`
//! 24881) and resting the effect's own card (`RestSelf`, `DoV3ActionStep` 1177). Whether the DON!!
//! can be paid is a step condition (`CanUseV3ActionStep` 3637, in `Game::can_use_step`). Also the
//! effect that rests the chosen cards (`Rest`, 1542).

use optcg_cards::v3;

use super::ActiveEffect;
use super::actions::first;
use super::steps::Flow;
use crate::actions::DonSpot;
use crate::events::Event;
use crate::ids::ZoneKind;
use crate::state::Game;

impl Game {
    /// CR 8-3-1-5: the resolving player rests that many of their active DON!!. No Rocks or Buggy
    /// effect is free (`bFree`) or lowers it, so it is the step's number.
    pub(super) fn rest_don_cost(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        let n = step.effect.don_tap;
        if n > 0 {
            self.rest_active_don(a.seat, n);
            ev.push(Event::DonRested { seat: a.seat, n });
        }
        None
    }

    pub(super) fn rest_self(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        let on_field = [ZoneKind::Leader, ZoneKind::Characters, ZoneKind::Stage]
            .into_iter()
            .any(|z| self.in_zone(a.source, z));
        if step.effect.rest_self && on_field {
            let was_active = !self.card(a.source).rested;
            self.card_mut(a.source).rested = true;
            ev.push(Event::Rested { uid: a.source });
            if was_active {
                self.queue_on_rest(a.source);
            }
        }
        None
    }

    /// Sim 1542: each chosen card, in the order chosen, is rested; a Character already rested is
    /// skipped, and a Leader or Stage that is rested already stays so with nothing to show for it.
    /// A DON!! chosen is rested from the cost area (`TapDon` 24881, `TapOpponentDon`).
    pub(super) fn rest_chosen(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if !step.effect.rest {
            return None;
        }
        for &uid in first(a) {
            if !self.on_board(uid) || self.card(uid).rested {
                continue;
            }
            // The sim reads `PreRest` of a Character first (`QueueUpPreRestAction` 1568, 1587), which
            // may stop the rest, and afterwards queues `YouRestedCharacter` for the one who rested
            // it and `OnRestByOpponent` for the card. Those are pieces of their own; no card that
            // has them is playable yet.
            self.card_mut(uid).rested = true;
            ev.push(Event::RestedByEffect { uid });
            self.queue_on_rest(uid);
        }
        for spot in Self::don_picks(a) {
            if let DonSpot::Active { seat, .. } = spot {
                self.rest_one_don(seat, ev);
            }
        }
        None
    }

    /// Sim 1614: each chosen card is set active, and each DON!! chosen of the resolving player's
    /// cost area (`UntapDon` 25947). A card that is active already stays so and still counts as
    /// chosen.
    pub(super) fn activate_chosen(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if !step.effect.activate {
            return None;
        }
        for &uid in first(a) {
            if self.on_board(uid) && self.card(uid).rested {
                self.card_mut(uid).rested = false;
                ev.push(Event::Activated { uid });
            }
        }
        for spot in Self::don_picks(a) {
            if let DonSpot::Rested { seat, .. } = spot {
                self.activate_one_don(seat, ev);
            }
        }
        None
    }
}
