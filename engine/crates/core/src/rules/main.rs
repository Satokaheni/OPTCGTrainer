use optcg_cards::CardKind;

use crate::actions::{Action, Decision};
use crate::events::Event;
use crate::ids::{Uid, ZoneKind};
use crate::phase::{Phase, Step};
use crate::state::{Game, Place};

const FIELD_CHARACTERS: usize = 5;

impl Game {
    pub(super) fn main_decision(&self) -> Decision {
        let seat = self.turn_player;
        let mut d = Decision::new(seat, Phase::Main);
        let active = self.don(seat).active;
        for &uid in self.zone_uids(seat, ZoneKind::Hand) {
            let def = self.db.def(self.card(uid).card);
            let cost = self.cost_of(uid);
            if matches!(def.kind, CardKind::Character | CardKind::Stage)
                && cost <= active
                && !self.play_is_locked(uid)
            {
                d.offer(
                    Action::Deploy(uid),
                    format!("Play {} (cost {cost})", def.name),
                );
            }
        }
        for (card, choice) in self.activatable() {
            let def = self.db.def(self.card(card).card);
            d.offer(
                Action::Activate { card, choice },
                format!("Use {}'s effect", def.name),
            );
        }
        for z in [ZoneKind::Leader, ZoneKind::Characters] {
            for &uid in self.zone_uids(seat, z) {
                if !self.attack_targets(uid).is_empty() {
                    d.offer(
                        Action::Attack(uid),
                        format!("Attack with {}", self.db.def(self.card(uid).card).name),
                    );
                }
            }
        }
        if active > 0 {
            for z in [ZoneKind::Leader, ZoneKind::Characters] {
                for &uid in self.zone_uids(seat, z) {
                    d.offer(
                        Action::AttachDon(uid),
                        format!("Give 1 DON!! to {}", self.db.def(self.card(uid).card).name),
                    );
                }
            }
        }
        d.offer(Action::EndTurn, "End turn");
        d
    }

    pub(super) fn swap_decision(&self) -> Decision {
        let mut d = Decision::new(self.turn_player, Phase::DeploySwap);
        for &uid in self.zone_uids(self.turn_player, ZoneKind::Characters) {
            d.offer(
                Action::Pick(uid),
                format!("Trash {}", self.db.def(self.card(uid).card).name),
            );
        }
        d
    }

    /// CR 6-5-3-1: pay the cost by resting DON!!, then play the card. The cost is paid before a
    /// 6th Character asks which one to trash, as the sim does.
    pub(super) fn deploy(&mut self, uid: Uid, ev: &mut Vec<Event>) {
        let seat = self.card(uid).owner;
        let cost = self.cost_of(uid);
        if cost > 0 {
            self.rest_active_don(seat, cost);
            ev.push(Event::DonRested { seat, n: cost });
        }
        if self.db.def(self.card(uid).card).kind != CardKind::Stage
            && self.zone_uids(seat, ZoneKind::Characters).len() >= FIELD_CHARACTERS
        {
            // CR 3-7-6-1: reveal the card to play and trash a Character first.
            self.show_hand_cards(&[uid], ev);
            self.step = Step::DeploySwap { card: uid };
        } else {
            self.play_card(uid, false, ev);
        }
    }

    /// Plays a paid-for card with room for it, from any area. CR 3-8-5-1: a Stage already there
    /// is trashed first; there is nothing to choose. A Character comes in rested when `rested`.
    pub(crate) fn play_card(&mut self, uid: Uid, rested: bool, ev: &mut Vec<Event>) {
        let seat = self.card(uid).owner;
        if self.db.def(self.card(uid).card).kind == CardKind::Stage {
            if let Some(&old) = self.zone_uids(seat, ZoneKind::Stage).first() {
                self.trash_from_field(old, ev);
            }
            self.enter_play(uid, ZoneKind::Stage, false, ev);
        } else {
            self.enter_play(uid, ZoneKind::Characters, rested, ev);
        }
    }

    /// CR 3-7-6-1-1: trashing the Character is rule processing, so it is not a K.O. and no effect
    /// applies to it.
    pub(super) fn finish_deploy_swap(&mut self, card: Uid, pick: Uid, ev: &mut Vec<Event>) {
        self.trash_from_field(pick, ev);
        self.enter_play(card, ZoneKind::Characters, false, ev);
        self.step = Step::Main;
    }

    /// CR 6-5-5-1: 1 active DON!! goes under a Leader or Character.
    pub(super) fn attach_don(&mut self, uid: Uid, ev: &mut Vec<Event>) {
        let seat = self.card(uid).owner;
        self.give_active_don(seat);
        self.card_mut(uid).don += 1;
        ev.push(Event::DonAttached { target: uid, n: 1 });
    }

    /// CR 3-7-4, 3-7-5: played cards enter active, unless an effect plays a Character rested (it is
    /// rested when its [On Play] conditions are read, as in the sim), and a Character can't attack
    /// that turn. Its [On Play] effects wait to resolve.
    fn enter_play(&mut self, uid: Uid, to: ZoneKind, rested: bool, ev: &mut Vec<Event>) {
        // A [Trigger] card is in no area while it resolves (CR 10-1-5-3) and comes from Life.
        let from = if self.zone_of_opt(uid).is_none() {
            self.land(uid, to, Place::Last);
            ZoneKind::Life
        } else {
            self.move_card(uid, to, Place::Last)
        };
        let played = self.card_mut(uid);
        played.sick = to == ZoneKind::Characters;
        played.first_turn = played.sick;
        played.rested = rested && to == ZoneKind::Characters;
        ev.push(Event::Played { uid, from });
        self.queue_on_play(uid);
    }

    /// Trashes a card from the field by the rules, so no effect applies (CR 3-7-6-1-1); its DON!!
    /// return on the move (CR 6-5-5-4).
    pub(crate) fn trash_from_field(&mut self, uid: Uid, ev: &mut Vec<Event>) {
        self.move_noted(uid, ZoneKind::Trash, Place::Last, ev);
    }
}
