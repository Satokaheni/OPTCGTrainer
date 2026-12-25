//! K.O.ing Characters by an effect (sim `DoV3ActionStep` 2144 `KOCard` and 2183 `KOIfCostXOrLess`).
//! The K.O. is queued here (`Game::queue_ko`) and carried out when the step is done, so a Character
//! the step K.O.s is in its owner's trash for the steps after it (CR 10-2-1-2, 2-8-3). A K.O. in
//! battle is not an effect's and isn't here.

use optcg_cards::v3;

use super::ActiveEffect;
use super::actions::first;
use super::steps::Flow;
use crate::events::Event;
use crate::ids::ZoneKind;
use crate::state::{Game, Place};

impl Game {
    /// Sim 2144: every chosen Character, of every target slot, that an effect may K.O. Burgess's
    /// "can't be K.O.'d" (`CardIsImmuneToNoncombat` 13328) and a Kuzan's "can't be removed by your
    /// opponent's effects" (`CardCantBeRemovedFromFieldViaOpponentEffects` 13265) skip the card, as
    /// they kept it from being chosen. The sim also K.O.s an opponent's Stage chosen here; no typed
    /// target can choose one.
    pub(super) fn ko_card(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if !step.effect.ko_card {
            return None;
        }
        for &uid in a.picked.iter().flatten() {
            // Sim 2266: a Stage, either player's, goes straight to the trash: nothing is asked of
            // it, nothing replaces it and no [On K.O.] or "was K.O.'d" effect follows.
            if self.in_zone(uid, ZoneKind::Stage) {
                self.move_noted(uid, ZoneKind::Trash, Place::Last, _ev);
            } else if self.in_zone(uid, ZoneKind::Characters)
                && !self.removal_refused(a, uid)
                && !self.immune_to_noncombat_ko(uid, self.card(a.source).owner)
            {
                self.queue_ko(a, uid);
            }
        }
        None
    }

    /// Sim 2183: each Character of the first slot whose current cost is the setting or less, read
    /// now, so a negation an earlier step made counts. The refusals are read without the exception
    /// for a step handed to the other player.
    pub(super) fn ko_if_cost_x_or_less(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        let most = i16::from(step.effect.ko_if_cost_x_or_less);
        if most == 0 {
            return None;
        }
        let remover = self.card(a.source).owner;
        for &uid in first(a) {
            if i16::from(self.cost(uid)) <= most
                && !self.immune_to_noncombat_ko(uid, remover)
                && !self.immune_to_removal_by(remover, uid)
                && self.in_zone(uid, ZoneKind::Characters)
            {
                self.queue_ko(a, uid);
            }
        }
        None
    }
}
