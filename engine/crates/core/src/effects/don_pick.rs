//! DON!! cards an effect picks, returns, rests, sets active or freezes. A pick names a kind of
//! DON!! (`DonSpot`), never a card: two of one kind are told apart by no rule. The sim's targets
//! are `AttachedDon` (4640) and `DonAreaCard` (4758) in `RemainingValidV3Targets`; a click on one
//! reaches `AttemptAddTargetV3` 17397, which for `DonMinus` returns it at once (17410).

use optcg_cards::v3;

use super::ActiveEffect;
use crate::actions::DonSpot;
use crate::events::Event;
use crate::ids::{Seat, Uid, ZoneKind};
use crate::state::Game;

impl Game {
    /// How many cards and DON!! the current slot has chosen.
    pub(crate) fn picked_n(a: &ActiveEffect) -> usize {
        a.picked[a.slot].len() + a.dons.get(a.slot).map_or(0, Vec::len)
    }

    /// Picks of `spot` made in the current slot that the table doesn't show yet. A `DonMinus` pick
    /// returns its DON!! at once, so nothing is pending there.
    fn pending(step: &v3::Step, a: &ActiveEffect, spot: DonSpot) -> u8 {
        if step.effect.don_minus > 0 || step.effect.optional_return_don {
            return 0;
        }
        a.dons.get(a.slot).map_or(0, |d| d.iter().filter(|&&s| s == spot).count() as u8)
    }

    /// The DON!! of the cost area the target may name, and those given to cards.
    fn don_target(t: &v3::Target) -> bool {
        (t.don_area_card || t.attached_don)
            && t.cost_or_more == 0
            && t.power_x_or_less == 0
            && t.only_names.is_empty()
            && t.only_categories.is_empty()
            && t.only_colors.is_empty()
            && t.only_types.is_empty()
            && t.only_strike_types.is_empty()
            && !t.power_zero
            && !t.by_text_power_is_zero
            && !t.has_blocker
    }

    /// Whose DON!! the step may name. A price in DON!! and "set active" are the resolving player's
    /// own: the sim lets the player click the other's too, which returns or sets nothing and counts
    /// (17968, 1619; D028).
    fn don_seats(step: &v3::Step, t: &v3::Target, me: Seat) -> Vec<Seat> {
        if step.effect.don_minus > 0 || step.effect.activate || t.friendly_only {
            vec![me]
        } else if t.enemy_only {
            vec![me.other()]
        } else {
            vec![me, me.other()]
        }
    }

    fn given_cards(&self, seat: Seat) -> Vec<Uid> {
        [ZoneKind::Leader, ZoneKind::Characters]
            .into_iter()
            .flat_map(|z| self.zone_uids(seat, z).iter().copied())
            .collect()
    }

    /// The kinds of DON!! the current slot may still pick, each while one of its kind is left.
    pub(crate) fn viable_dons(&self, step: &v3::Step, a: &ActiveEffect) -> Vec<DonSpot> {
        let Some(t) = step.targets.get(a.slot).filter(|t| Self::don_target(t)) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for seat in Self::don_seats(step, t, a.seat) {
            if t.attached_don && !t.rested_only {
                for uid in self.given_cards(seat) {
                    let spot = DonSpot::Given(uid);
                    if self.card(uid).don > Self::pending(step, a, spot) {
                        out.push(spot);
                    }
                }
            }
            if !t.don_area_card {
                continue;
            }
            let (d, h) = (self.don(seat), self.held_don(seat));
            let kinds = [
                (!t.rested_only, d.active, h.active, true),
                (!t.active_only, d.rested, h.rested, false),
            ];
            for (allowed, all, held, active) in kinds {
                if !allowed {
                    continue;
                }
                for is_held in [false, true] {
                    let spot = if active {
                        DonSpot::Active { seat, held: is_held }
                    } else {
                        DonSpot::Rested { seat, held: is_held }
                    };
                    let have = if is_held { held } else { all - held };
                    if have > Self::pending(step, a, spot) {
                        out.push(spot);
                    }
                }
            }
        }
        out
    }

    /// The DON!! on `seat`'s field a `DonMinus` step with this first target could return: the cost
    /// area's (by the target's rested or active flag) and those given.
    pub(crate) fn don_pool(&self, t: &v3::Target, seat: Seat) -> usize {
        let d = self.don(seat);
        let cost = match (t.don_area_card, t.active_only, t.rested_only) {
            (false, ..) => 0,
            (_, true, _) => d.active,
            (_, _, true) => d.rested,
            _ => d.active + d.rested,
        };
        let given: usize = if t.attached_don && !t.rested_only {
            self.given_cards(seat).iter().map(|&u| usize::from(self.card(u).don)).sum()
        } else {
            0
        };
        usize::from(cost) + given
    }

    /// Whether step `i` is a `DonMinus` price that `seat` has too few DON!! for. The sim asks this
    /// at the step (3903) and the bridge only for a required first step, and not by kind
    /// (EB05-040, OP16-060 with none active). A price that can't be paid in full can't be paid
    /// (CR 8-3-1-3, D028), so the ability isn't offered or queued.
    pub(crate) fn don_price_short(&self, action: &v3::Action, i: usize, seat: Seat) -> bool {
        let Some(step) = action.steps.get(i).filter(|s| s.effect.don_minus > 0) else {
            return false;
        };
        let pool = step.targets.first().map_or(0, |t| self.don_pool(t, seat));
        usize::from(step.effect.don_minus) > pool
    }

    /// Returns one DON!! of the kind to the DON!! deck, ending its hold (sim `ReturnSpecificDonCard`
    /// 17968). The seat it went back for is the one whose DON!! it was, not the effect's.
    pub(super) fn return_don(&mut self, spot: DonSpot, ev: &mut Vec<Event>) -> Seat {
        let seat = match spot {
            DonSpot::Active { seat, held } => {
                self.don[seat.index()].active -= 1;
                self.held[seat.index()].active -= u8::from(held);
                seat
            }
            DonSpot::Rested { seat, held } => {
                self.don[seat.index()].rested -= 1;
                self.held[seat.index()].rested -= u8::from(held);
                seat
            }
            DonSpot::Given(uid) => {
                self.card_mut(uid).don -= 1;
                self.card(uid).owner
            }
        };
        self.don[seat.index()].deck += 1;
        ev.push(Event::DonToDeck { spot });
        seat
    }

    /// Sim `TapDon_Internal` 25985: `n` active DON!! of the cost area are rested, a held one only
    /// after every other. A held DON!! that is rested keeps its hold (`bSkipNextActive` stays,
    /// 8407). The caller has checked that `n` are there.
    pub(crate) fn rest_active_don(&mut self, seat: Seat, n: u8) {
        let (d, h) = (&mut self.don[seat.index()], &mut self.held[seat.index()]);
        let n = n.min(d.active);
        d.active -= n;
        d.rested += n;
        let held_rested = h.active.saturating_sub(d.active);
        h.active -= held_rested;
        h.rested += held_rested;
    }

    /// One DON!! is rested for a pick, with the event.
    pub(super) fn rest_one_don(&mut self, seat: Seat, ev: &mut Vec<Event>) {
        if self.don[seat.index()].active == 0 {
            return;
        }
        self.rest_active_don(seat, 1);
        ev.push(Event::DonRested { seat, n: 1 });
    }

    /// One active DON!! of the cost area is given to a card (sim `AttachDonToCard` 9567, which
    /// resets it, 12225): a held one only after every other, and then its hold ends (D030).
    pub(crate) fn give_active_don(&mut self, seat: Seat) {
        let (d, h) = (&mut self.don[seat.index()], &mut self.held[seat.index()]);
        d.active -= 1;
        h.active = h.active.min(d.active);
    }

    /// One rested DON!! of the cost area is given to a card (sim `AttachRestedDon_Internal` 10680,
    /// `FindRestedDon` 10660): a held one only after every other, and then its hold ends.
    pub(crate) fn give_rested_don(&mut self, seat: Seat) {
        let (d, h) = (&mut self.don[seat.index()], &mut self.held[seat.index()]);
        d.rested -= 1;
        h.rested = h.rested.min(d.rested);
    }

    /// Sim 25947: a DON!! is set active, a held one first, which stays held.
    pub(super) fn activate_one_don(&mut self, seat: Seat, ev: &mut Vec<Event>) {
        let (d, h) = (&mut self.don[seat.index()], &mut self.held[seat.index()]);
        if d.rested == 0 {
            return;
        }
        d.rested -= 1;
        d.active += 1;
        if h.rested > 0 {
            h.rested -= 1;
            h.active += 1;
        }
        ev.push(Event::DonActivated { seat, n: 1 });
    }

    /// Sim 13888: a rested DON!! that is not held yet, else any rested one, is held.
    pub(super) fn freeze_one_don(&mut self, seat: Seat, ev: &mut Vec<Event>) {
        let (d, h) = (self.don[seat.index()], &mut self.held[seat.index()]);
        if h.rested < d.rested {
            h.rested += 1;
        }
        ev.push(Event::DonFrozen { seat });
    }

    /// The effect's DON!! picks of the first slot that have a place in the cost area.
    pub(super) fn don_picks(a: &ActiveEffect) -> Vec<DonSpot> {
        a.dons.first().cloned().unwrap_or_default()
    }

    /// Whether every seat's holds are on DON!! that are there: no more held active than active,
    /// and no more held rested than rested. Everything that moves DON!! about ends or moves the
    /// holds itself (`rest_active_don`, `give_active_don`, `return_don`, ...), so a game that fails
    /// this has a move that forgot one.
    pub fn held_within_counts(&self) -> bool {
        (0..2).all(|i| self.held[i].active <= self.don[i].active && self.held[i].rested <= self.don[i].rested)
    }
}
