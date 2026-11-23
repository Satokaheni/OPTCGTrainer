//! Playing a card through an effect (`DeployCharacter`, sim `DoV3ActionStep` 1288), and the
//! "can't play Characters" lock that stops it (`PlayingCharactersToFieldIsDisabled` 8750).

use optcg_cards::{CardKind, v3};

use super::ActiveEffect;
use super::steps::Flow;
use crate::events::Event;
use crate::ids::{Uid, ZoneKind};
use crate::state::Game;

impl Game {
    /// Sim `PlayingCharactersToFieldIsDisabled`: a Character whose owner is locked out of playing
    /// Characters this turn.
    pub(crate) fn play_is_locked(&self, uid: Uid) -> bool {
        self.kind_of(uid) == CardKind::Character
            && self.history[self.card(uid).owner.index()].cant_play_characters
    }

    pub(super) fn deploy_character(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if step.effect.deploy_character {
            self.play_from_effect(a, ev);
        }
        None
    }

    /// A second chosen card is the Character trashed to make room, by the rules and with no effect
    /// of its own (CR 3-7-6-1-1), and it stops being a chosen card (sim 1297); then the first is
    /// played from wherever it is, unless its owner may not play Characters now. From a hand it
    /// is only ever the resolving player's own card (sim 1300).
    fn play_from_effect(&mut self, a: &ActiveEffect, ev: &mut Vec<Event>) {
        let picked = &a.picked[a.slot];
        let Some(&card) = picked.first() else {
            return;
        };
        if let Some(&victim) = picked.get(1) {
            self.trash_from_field(victim, ev);
            self.active_mut().picked[a.slot].retain(|&u| u != victim);
        }
        self.active_mut().shown.retain(|&s| s != card);
        let own_hand = self.in_zone(card, ZoneKind::Hand) && self.card(card).owner == a.seat;
        let playable =
            own_hand || self.in_zone(card, ZoneKind::Deck) || self.in_zone(card, ZoneKind::Trash);
        if playable && !self.play_is_locked(card) {
            self.play_card(card, ev);
        }
    }

    pub(super) fn lock_character_plays(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if step.effect.cant_play_any_characters_to_field {
            self.history[a.seat.index()].cant_play_characters = true;
        }
        None
    }
}
