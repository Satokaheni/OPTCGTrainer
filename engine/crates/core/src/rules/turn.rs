use crate::actions::{Action, ButtonKind, Decision};
use crate::events::Event;
use crate::ids::{Seat, Uid, ZoneKind};
use crate::phase::{Phase, Step};
use crate::setup::OPENING_HAND;
use crate::state::{Game, Place};

const KEEP: Action = Action::Button {
    kind: ButtonKind::StartingHandKeep,
    choice: -1,
};
const REDRAW: Action = Action::Button {
    kind: ButtonKind::StartingHandMulligan,
    choice: -1,
};

impl Game {
    pub(super) fn mulligan_decision(&self, seat: Seat) -> Decision {
        let mut d = Decision::new(seat, Phase::Mulligan);
        d.offer(KEEP, "Keep this hand");
        d.offer(REDRAW, format!("Redraw {OPENING_HAND} cards (once)"));
        d
    }

    /// CR 5-2-1-6-1: a redraw returns the whole hand to the deck, reshuffles, and draws again. The
    /// first player answers first. When the second player has answered, Life is placed (CR 5-2-1-7)
    /// and the first player's turn begins (CR 5-2-1-8).
    pub(super) fn answer_mulligan(&mut self, seat: Seat, redraw: bool, ev: &mut Vec<Event>) {
        if redraw {
            for uid in self.zone_uids(seat, ZoneKind::Hand).to_vec() {
                self.move_card(uid, ZoneKind::Deck, Place::Last);
            }
            self.shuffle_zone(seat, ZoneKind::Deck);
            self.draw_noted(seat, OPENING_HAND, ev);
        }
        ev.push(Event::Mulligan {
            seat,
            redrew: redraw,
        });
        let first = self.turn_player;
        if seat == first {
            self.step = Step::Mulligan {
                seat: first.other(),
            };
            return;
        }
        for owner in Seat::BOTH {
            let leader = self.zone_uids(owner, ZoneKind::Leader)[0];
            for _ in 0..self.db.def(self.card(leader).card).life {
                let Some(&top) = self.zone_uids(owner, ZoneKind::Deck).first() else {
                    break;
                };
                self.move_noted(top, ZoneKind::Life, Place::First, ev);
            }
        }
        self.begin_turn(first, ev);
    }

    /// Refresh, Draw and DON!! Phases (CR 6-2 to 6-4), then the Main Phase waits for `seat`.
    pub(super) fn begin_turn(&mut self, seat: Seat, ev: &mut Vec<Event>) {
        self.turn += 1;
        self.turn_player = seat;
        // CR 10-2-13: [Once Per Turn] counts per turn, for both players' cards (sim
        // `PlayerTurn_Untap` 30193 refreshes both), and so does the turn's history.
        for c in &mut self.cards {
            c.used = 0;
        }
        self.history = Default::default();
        ev.push(Event::TurnStarted {
            seat,
            turn: self.turn,
        });
        self.refresh(seat, ev);
        // The player going first doesn't draw on their first turn (CR 6-3-1).
        if self.turn > 1 {
            self.draw_noted(seat, 1, ev);
        }
        if self.check_rules(ev) {
            return;
        }
        let n = if self.turn == 1 { 1 } else { 2 };
        let don = &mut self.don[seat.index()];
        // With fewer than 2 left, place what there is (CR 6-4-2, 6-4-3).
        let n = n.min(don.deck);
        if n > 0 {
            don.deck -= n;
            don.active += n;
            ev.push(Event::DonAdded { seat, n });
        }
        self.step = Step::Main;
    }

    /// CR 6-2-3, 6-2-4: DON!! given to cards return to the cost area rested, then everything rested
    /// in the Leader, Character, Stage and cost areas becomes active.
    fn refresh(&mut self, seat: Seat, ev: &mut Vec<Event>) {
        let mut returned = 0;
        let mut on_field = Vec::new();
        for z in [ZoneKind::Leader, ZoneKind::Characters, ZoneKind::Stage] {
            on_field.extend_from_slice(self.zone_uids(seat, z));
        }
        for uid in on_field {
            let c = self.card_mut(uid);
            returned += std::mem::take(&mut c.don);
            c.rested = false;
            // CR 3-7-4 only bars attacking, which needs the owner's own turn, so this matches the
            // sim's lifetime: sick through the opponent's turn, cleared at the owner's refresh.
            c.sick = false;
        }
        if returned > 0 {
            ev.push(Event::DonReturned { seat, n: returned });
        }
        let don = &mut self.don[seat.index()];
        don.active += don.rested + returned;
        don.rested = 0;
        ev.push(Event::Refreshed { seat });
    }

    /// The End Phase (CR 6-6), then the other player's turn. No [End of Your Turn] effects exist
    /// yet. Effects that last "during this turn" end (CR 6-6-1-3), and a "can't attack" ends at the
    /// end of its card's owner's turn, as the sim clears it then (`CheckEndOfTurnActions` 23608).
    pub(super) fn end_turn(&mut self, ev: &mut Vec<Event>) {
        let seat = self.turn_player;
        for c in &mut self.cards {
            c.power_this_turn = 0;
            c.silenced = false;
            c.unblockable = false;
            c.cant_attack &= c.owner != seat;
        }
        self.begin_turn(seat.other(), ev);
    }

    fn draw_noted(&mut self, seat: Seat, n: usize, ev: &mut Vec<Event>) {
        for _ in 0..n {
            if let Some(uid) = self.draw(seat) {
                ev.push(Event::Drew { seat, uid });
            }
        }
    }

    /// Moves a card and records who saw which card move.
    pub(crate) fn move_noted(&mut self, uid: Uid, to: ZoneKind, at: Place, ev: &mut Vec<Event>) {
        let (owner, given) = (self.card(uid).owner, self.card(uid).don);
        let from = self.move_card(uid, to, at);
        if given > 0 {
            ev.push(Event::DonReturned {
                seat: owner,
                n: given,
            });
        }
        let known = self.card(uid).known;
        ev.push(Event::Moved {
            uid,
            from,
            to,
            visible_to: [known[0].identity, known[1].identity],
        });
    }
}
