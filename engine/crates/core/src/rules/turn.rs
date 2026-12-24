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
        // No effect has run yet, so power "for this turn" is only what a table imported at the opening was
        // matched to (`match_shown_power`): it was read before any turn and is not the first turn's.
        for c in &mut self.cards {
            c.power_this_turn = 0;
        }
        self.begin_turn(first, ev);
    }

    /// Refresh, Draw and DON!! Phases (CR 6-2 to 6-4), then the Main Phase waits for `seat`.
    pub(super) fn begin_turn(&mut self, seat: Seat, ev: &mut Vec<Event>) {
        self.turn += 1;
        self.turn_player = seat;
        // CR 10-2-13: [Once Per Turn] counts per turn, for both players' cards (sim
        // `PlayerTurn_Untap` 30193 refreshes both), and so does the turn's history. The same
        // refresh (`RefreshCardOncePerTurns` 7230) ends a base power an effect set and the
        // [Banish], [Double Attack] and "can also attack active Characters" an effect gave, which only matter in
        // their owner's turn.
        for c in &mut self.cards {
            c.used = 0;
            c.end_queued = 0;
            c.base_power_change = 0;
            c.banish = false;
            c.double_attack = false;
            c.can_attack_active = false;
            c.lose_blocker = false;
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
            // CR 6-2-3: a frozen card stays as it is, and the mark ends (sim 8369, 8393).
            if std::mem::take(&mut c.frozen) {
                // stays as it is
            } else {
                c.rested = false;
            }
            // CR 3-7-4 only bars attacking, which needs the owner's own turn, so this matches the
            // sim's lifetime: sick through the opponent's turn, cleared at the owner's refresh.
            c.sick = false;
            c.first_turn = false;
        }
        if returned > 0 {
            ev.push(Event::DonReturned { seat, n: returned });
        }
        // A held rested DON!! stays rested, and every hold ends (sim 8404).
        let held = std::mem::take(&mut self.held[seat.index()]);
        let don = &mut self.don[seat.index()];
        don.active += don.rested - held.rested + returned;
        don.rested = held.rested;
        ev.push(Event::Refreshed { seat });
    }

    /// The End Phase (CR 6-6), then the other player's turn. The turn player's [End of Your Turn]
    /// effects wait first, and the turn ends when nothing waits any more (`finish_end_turn`, from
    /// `settle`, which first looks again for effects that the ones resolved made possible).
    /// Effects that last "during this turn" end (CR 6-6-1-3). What lasts to the end of its
    /// card's owner's turn ends only at the end of a turn of that owner, as the sim clears it then
    /// (`CheckEndOfTurnActions` 23608, 23636, 23669): a "can't attack", a negation, and the mark on
    /// a Leader that stops its owner's [On Play] effects. A [Blocker] given until the end of the
    /// opponent's turn ends at the end of any turn that isn't its owner's
    /// (`CheckOpponentEndOfTurnActions` 23525), and so does power given to the same moment
    /// (`cardPowerToOppTurnEnd` 24672), cost and "cannot be rested" likewise. A gift made in
    /// a turn that isn't its owner's ends with that very turn, as the official answers on ST21-015 and
    /// OP01-085 say (D036).
    pub(super) fn end_turn(&mut self, _ev: &mut Vec<Event>) {
        self.step = Step::EndingTurn;
        self.queue_end_of_turn();
    }

    pub(crate) fn finish_end_turn(&mut self, ev: &mut Vec<Event>) {
        let seat = self.turn_player;
        for c in &mut self.cards {
            let owners_turn = c.owner == seat;
            c.power_this_turn = 0;
            c.silenced &= c.silenced_to_end && !owners_turn;
            c.silenced_to_end &= !owners_turn;
            c.unblockable = false;
            c.cant_attack &= !owners_turn;
            c.cant_rest &= !owners_turn;
            c.cost_change = 0;
            if !owners_turn {
                c.blocker_to_opp_end = false;
                c.cost_to_opp_end = 0;
                c.power_to_opp_end = 0;
            }
            c.no_on_play &= !owners_turn;
            if owners_turn {
                c.power_to_owners_end = 0;
            }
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
        self.move_noted_with(uid, to, at, false, ev);
    }

    /// [`Game::move_noted`] for a card both seats know and go on knowing (see
    /// [`Game::move_card_with`]).
    pub(crate) fn move_noted_with(&mut self, uid: Uid, to: ZoneKind, at: Place, shown: bool, ev: &mut Vec<Event>) {
        self.move_noted_up(uid, to, at, shown, false, ev);
    }

    /// [`Game::move_noted_with`] for a card that goes into the Life cards `face_up` (see
    /// [`Game::move_card_up`]). The event is made after the move, so it says what both seats know.
    pub(crate) fn move_noted_up(
        &mut self,
        uid: Uid,
        to: ZoneKind,
        at: Place,
        shown: bool,
        face_up: bool,
        ev: &mut Vec<Event>,
    ) {
        let (owner, given) = (self.card(uid).owner, self.card(uid).don);
        let before = self.card(uid).known;
        let from = self.move_card_up(uid, to, at, shown, face_up);
        if given > 0 {
            ev.push(Event::DonReturned {
                seat: owner,
                n: given,
            });
        }
        let known = self.card(uid).known;
        // A seat that knew a deck card's name but not its place can't tell that this one moved,
        // unless it moves into an open area.
        let named = |s: usize| {
            let by_name_only = from == ZoneKind::Deck
                && before[s].identity
                && !before[s].position
                && !to.is_open();
            known[s].identity && !by_name_only
        };
        ev.push(Event::Moved {
            uid,
            from,
            to,
            visible_to: [named(0), named(1)],
        });
    }
}
