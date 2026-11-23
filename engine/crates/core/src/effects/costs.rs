//! Costs a step pays by itself: resting DON!! (`DonTap`, sim `V3ActionDonToTap` 31766 and `TapDon`
//! 24881) and resting the effect's own card (`RestSelf`, `DoV3ActionStep` 1177). Whether the DON!!
//! can be paid is a step condition (`CanUseV3ActionStep` 3637, in `Game::can_use_step`).

use optcg_cards::v3;

use super::ActiveEffect;
use super::steps::Flow;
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
            let don = &mut self.don[a.seat.index()];
            don.active -= n;
            don.rested += n;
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
            self.card_mut(a.source).rested = true;
            ev.push(Event::Rested { uid: a.source });
        }
        None
    }
}
