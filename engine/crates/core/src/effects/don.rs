//! DON!! an effect moves: `GainRestedDon` (sim `DoV3ActionStep` 1063, `DrawRestedDon_Internal`
//! 23516) and `AttachRestedDon` (1493, `AttachRestedDon_Internal` 10680).

use optcg_cards::v3;

use super::ActiveEffect;
use super::actions::first;
use super::steps::Flow;
use crate::events::Event;
use crate::state::Game;

impl Game {
    /// The effect's player takes up to the setting's number of DON!! from their DON!! deck, rested.
    /// A deck with fewer gives what it has, and an empty one gives nothing.
    pub(super) fn gain_rested_don(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        let don = &mut self.don[a.seat.index()];
        let took = step.effect.gain_rested_don.min(don.deck);
        if took > 0 {
            don.deck -= took;
            don.rested += took;
            ev.push(Event::RestedDonAdded { seat: a.seat, n: took });
        }
        None
    }

    /// Sim 1050: the effect's player takes up to the setting's number of DON!! from their DON!! deck,
    /// active, at the end of the cost area. An empty deck gives nothing.
    pub(super) fn gain_active_don(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        let don = &mut self.don[a.seat.index()];
        let took = step.effect.gain_active_don.min(don.deck);
        if took > 0 {
            don.deck -= took;
            don.active += took;
            ev.push(Event::DonAdded { seat: a.seat, n: took });
        }
        None
    }

    /// Each chosen card, in the order chosen, takes one rested DON!! from its owner's cost area,
    /// while its owner has one. The sim gives a chosen card that has left the field to the Leader
    /// (`FindIndexOfDeployCard` returns -1 for it, 9605); here it gets nothing.
    pub(super) fn attach_rested_don(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if !step.effect.attach_rested_don {
            return None;
        }
        for &uid in first(a) {
            let owner = self.card(uid).owner.index();
            if self.on_field(uid) && self.don[owner].rested > 0 {
                self.give_rested_don(self.card(uid).owner);
                self.card_mut(uid).don += 1;
                ev.push(Event::RestedDonAttached { target: uid, by: a.seat });
            }
        }
        None
    }
}
