//! What one seat may know, mirroring `python/optcg_ai/infofilter.py`: the board, both trashes,
//! hand sizes, face-up life, both decklists as counts, and opponent hand cards this seat has seen
//! enter the hand. Never another card's uid or identity.

use optcg_cards::CardIdx;

use crate::ids::{Seat, Uid, ZoneKind};
use crate::knowledge::{CardCounts, counts};
use crate::phase::{Phase, Step};
use crate::state::Game;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardView {
    pub uid: Uid,
    pub card: CardIdx,
    pub power: i32,
    pub cost: i8,
    pub rested: bool,
    pub don: u8,
    pub sick: bool,
    pub silenced: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SideView {
    pub leader: CardView,
    pub characters: Vec<CardView>,
    pub stage: Vec<CardView>,
    pub trash: Vec<CardIdx>,
    pub life_count: u8,
    pub life_face_up: Vec<CardIdx>,
    /// The place of each card of `life_face_up` among the Life cards, 0 for the top card: face-up
    /// cards lie wherever they were turned or added, with face-down cards over them.
    pub life_face_up_at: Vec<u8>,
    pub hand_count: u8,
    pub deck_count: u8,
    pub don_active: u8,
    pub don_rested: u8,
    /// How many of the active and of the rested DON!! an effect holds: they stay as they are in
    /// their owner's next Refresh Phase. DON!! are open to both players.
    pub don_held_active: u8,
    pub don_held_rested: u8,
    pub don_deck: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeatView {
    pub seat: Seat,
    pub phase: Phase,
    pub turn: u32,
    pub my_turn: bool,
    pub counter_amount: i32,
    pub me: SideView,
    pub opp: SideView,
    pub my_hand: Vec<CardView>,
    /// Opponent hand cards this seat knows, until they leave the hand.
    pub opp_known_hand: CardCounts,
    /// My cards I can't account for: my deck and face-down life, as counts.
    pub my_pool: CardCounts,
    /// The opponent's cards I can't account for: their deck, face-down life and unseen hand.
    pub opp_pool: CardCounts,
    /// The Life card a [Trigger] is about: at the prompt, to its owner only; while it resolves,
    /// revealed to both.
    pub trigger: Option<CardIdx>,
}

impl Game {
    pub fn view(&self, seat: Seat) -> SeatView {
        let opp = seat.other();
        let opp_known_hand = self
            .zone_uids(opp, ZoneKind::Hand)
            .iter()
            .map(|&uid| self.card(uid))
            .filter(|c| c.known[seat.index()].identity)
            .map(|c| c.card);
        SeatView {
            seat,
            phase: self.phase(),
            turn: self.turn,
            my_turn: self.turn_player == seat,
            counter_amount: self.counter_amount,
            me: self.side_view(seat),
            opp: self.side_view(opp),
            my_hand: self.card_views(seat, ZoneKind::Hand),
            opp_known_hand: counts(opp_known_hand),
            my_pool: counts(self.unaccounted(seat, seat)),
            opp_pool: counts(self.unaccounted(opp, seat)),
            trigger: match self.step {
                Step::LifeTrigger { card, .. } | Step::TriggerResolving { card, .. }
                    if self.card(card).known[seat.index()].identity =>
                {
                    Some(self.card(card).card)
                }
                // The question effect damage left, or its [Trigger] resolving.
                _ => self
                    .trigger_chance()
                    .or_else(|| self.resolving_trigger())
                    .filter(|&card| self.card(card).known[seat.index()].identity)
                    .map(|card| self.card(card).card),
            },
        }
    }

    fn side_view(&self, side: Seat) -> SideView {
        let len = |z| self.zone_uids(side, z).len() as u8;
        let ids = |uids: &[Uid]| uids.iter().map(|&uid| self.card(uid).card).collect();
        let life = self.zone_uids(side, ZoneKind::Life);
        let face_up: Vec<(usize, Uid)> =
            life.iter().copied().enumerate().filter(|&(_, uid)| self.card(uid).face_up).collect();
        let don = self.don(side);
        SideView {
            leader: self.card_view(self.zone_uids(side, ZoneKind::Leader)[0]),
            characters: self.card_views(side, ZoneKind::Characters),
            stage: self.card_views(side, ZoneKind::Stage),
            trash: ids(self.zone_uids(side, ZoneKind::Trash)),
            life_count: life.len() as u8,
            life_face_up: ids(&face_up.iter().map(|&(_, uid)| uid).collect::<Vec<_>>()),
            life_face_up_at: face_up.iter().map(|&(place, _)| place as u8).collect(),
            hand_count: len(ZoneKind::Hand),
            deck_count: len(ZoneKind::Deck),
            don_active: don.active,
            don_rested: don.rested,
            don_held_active: self.held_don(side).active,
            don_held_rested: self.held_don(side).rested,
            don_deck: don.deck,
        }
    }

    fn card_views(&self, side: Seat, z: ZoneKind) -> Vec<CardView> {
        self.zone_uids(side, z)
            .iter()
            .map(|&uid| self.card_view(uid))
            .collect()
    }

    fn card_view(&self, uid: Uid) -> CardView {
        let c = self.card(uid);
        CardView {
            uid,
            card: c.card,
            power: self.power(uid),
            cost: self.cost(uid),
            rested: c.rested,
            don: c.don,
            sick: c.sick,
            silenced: c.silenced,
        }
    }
}
