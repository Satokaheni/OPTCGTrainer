//! The look list (the sim's `lgo_TopDeck`): looking at or revealing the top of the deck
//! (`StartV3TopDeck` 28236), the matching trash cards (`StartV3TopDeckFromTrash` 28181), and putting
//! cards in order in a deck (`TopDeckToDeckBottom` / `TopDeckToDeckTop`, set up in
//! `SetupPendingActionTargets` 31871 and placed by `V3FinalizeTopDeck` 29427; D003).
//!
//! Who knows what (CR 11-3-1): the player looking knows each looked-at card and where it is; a
//! revealed card is known to both.

use optcg_cards::v3;

use super::order;
use super::steps::Flow;
use super::{ActiveEffect, Arrange, ArrangeKind};
use crate::actions::{Action, ButtonKind, Decision};
use crate::events::Event;
use crate::ids::{Uid, ZoneKind};
use crate::knowledge::Knowledge;
use crate::state::{Game, Place};

pub(super) const FINALIZE: Action = Action::Button {
    kind: ButtonKind::FinalizeTopDeck,
    choice: -1,
};

impl Game {
    /// `StartV3TopDeck` 29398 refills the look list. A step that also puts the look list back
    /// (OP10-039's last) only puts back: the cards it would look at next are shown to no one.
    pub(super) fn start_top_deck(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        let n = usize::from(step.effect.start_top_deck);
        if n == 0 || order::puts_back(&step.effect) {
            return None;
        }
        let deck = self.zone_uids(a.seat, ZoneKind::Deck);
        let top: Vec<Uid> = deck[..n.min(deck.len())].to_vec();
        if step.effect.reveal_top_deck_to_opponent {
            self.show_cards(&top, ev);
        } else {
            for &uid in &top {
                self.card_mut(uid).known[a.seat.index()] = Knowledge::FULL;
            }
            self.begin_look(a.seat, &top);
        }
        self.active_mut().shown = top;
        None
    }

    pub(super) fn start_top_deck_from_trash(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if step.effect.start_top_deck_from_trash {
            let shown = self
                .zone_uids(a.seat, ZoneKind::Trash)
                .iter()
                .copied()
                .filter(|&uid| self.viable_fresh(a, uid))
                .collect();
            self.active_mut().shown = shown;
        }
        None
    }

    /// Sim 819: the look list is emptied. Its cards stay where they are.
    pub(super) fn clean_up_top_deck(
        &mut self,
        _a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if step.effect.clean_up_top_deck {
            self.active_mut().shown.clear();
        }
        None
    }

    /// Sim 1107, `TrashAllRemainingTopDeck` 18161: each card still in the look list goes to the
    /// trash in the order it lies in the list, top of the deck first, so the last one looked at is
    /// on top of the trash. The trash is open, so both seats then know them (`land`). The list is
    /// empty afterwards.
    pub(super) fn trash_top_deck(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if !step.effect.trash_top_deck {
            return None;
        }
        for &uid in &a.shown {
            if self.in_zone(uid, ZoneKind::Deck) {
                self.move_noted(uid, ZoneKind::Trash, Place::Last, ev);
            }
        }
        self.active_mut().shown.clear();
        None
    }

    /// A step that puts the look list in order asks for it when nothing else is asked first.
    pub(super) fn arrange_look_list(&mut self) -> bool {
        let Some(a) = self.effects.active.as_ref() else {
            return false;
        };
        let e = &self.step_of(a).effect;
        let to_bottom = e.top_deck_to_deck_bottom;
        if !(to_bottom || e.top_deck_to_deck_top) || a.shown.is_empty() {
            return false;
        }
        let left = a.shown.clone();
        self.active_mut().arrange = Some(Arrange {
            left,
            placed: Vec::new(),
            kind: ArrangeKind::LookList { to_top: !to_bottom },
            resume: Flow::FullTargets,
        });
        true
    }

    /// `FinalizeTopDeck` keeps the rest as laid out; `Pick(uid)` places that card next. With one
    /// card left there is nothing to choose.
    pub(super) fn arrange_decision(&self, arrange: &Arrange, d: &mut Decision) {
        d.offer(FINALIZE, "Keep the rest in this order");
        if arrange.left.len() < 2 {
            return;
        }
        for &uid in &arrange.left {
            let name = &self.db.def(self.card(uid).card).name;
            let label = if arrange.to_bottom() {
                format!("Put {name} next at the bottom")
            } else {
                format!("Put {name} next")
            };
            d.offer(Action::Pick(uid), label);
        }
    }

    /// Places `uid` next. Returns whether every card is now placed. The look list's cards stay in
    /// the deck: the card only moves in `shown`, to just after the ones placed (D003).
    pub(super) fn place_next(&mut self, uid: Uid) -> bool {
        let arrange = self.active().arrange.clone().expect("an arrangement waits");
        if matches!(arrange.kind, ArrangeKind::LookList { .. }) {
            let e = self.active_mut();
            let arr = e.arrange.as_mut().expect("an arrangement waits");
            arr.left.retain(|&u| u != uid);
            arr.placed.push(uid);
            e.shown = arr.placed.iter().chain(&arr.left).copied().collect();
            return arr.left.len() < 2 && !self.wait_for_finalize;
        }
        let owner = self.card(uid).owner;
        let deck = &mut self.zones[owner.index()][ZoneKind::Deck.index()];
        let from = deck
            .iter()
            .position(|&u| u == uid)
            .expect("the card is in its deck");
        deck.remove(from);
        let above = deck
            .iter()
            .position(|u| arrange.left.contains(u))
            .expect("cards are left");
        deck.insert(above, uid);
        let e = self.active_mut();
        e.shown.retain(|&s| s != uid);
        let arr = e.arrange.as_mut().expect("an arrangement waits");
        arr.left.retain(|&u| u != uid);
        arr.placed.push(uid);
        arr.left.len() < 2
    }

    /// Lets the effect go on. A look list is placed whole here, the cards placed first and then the
    /// ones left as laid out; Characters already at the bottom stay where they are.
    pub(super) fn finish_arrange(&mut self, ev: &mut Vec<Event>) {
        let arrange = self
            .active_mut()
            .arrange
            .take()
            .expect("an arrangement waits");
        let group: Vec<Uid> = arrange
            .placed
            .iter()
            .chain(&arrange.left)
            .copied()
            .collect();
        if let ArrangeKind::LookList { to_top } = arrange.kind {
            self.place_group(&group, to_top, ev);
        }
        self.active_mut().shown.retain(|s| !group.contains(s));
        self.hide_order(&group);
        self.drive(arrange.resume, ev);
    }

    /// The look list goes back together, the cards placed first: one by one to the bottom, or in
    /// the top slots they already hold.
    fn place_group(&mut self, group: &[Uid], to_top: bool, ev: &mut Vec<Event>) {
        if !to_top {
            for &uid in group {
                self.move_noted(uid, ZoneKind::Deck, Place::Last, ev);
            }
            return;
        }
        let owner = self.card(group[0]).owner;
        let deck = &mut self.zones[owner.index()][ZoneKind::Deck.index()];
        let slots: Vec<usize> = (0..deck.len())
            .filter(|&i| group.contains(&deck[i]))
            .collect();
        debug_assert_eq!(slots.len(), group.len());
        for (&slot, &uid) in slots.iter().zip(group) {
            deck[slot] = uid;
        }
    }
}

#[cfg(test)]
mod tests {
    use optcg_cards::testing::set_db;

    use crate::actions::Action;
    use crate::ids::{Seat, Uid, ZoneKind};
    use crate::knowledge::Knowledge;
    use crate::state::Game;
    use crate::testing::{Scenario, uid};

    const P0: Seat = Seat::P0;
    const P1: Seat = Seat::P1;
    const FILLER: &str = "OP02-060";

    /// P1 plays a card that looks at (OP06-050, five cards) or reveals (ST12-010, one card) the top
    /// of its deck. P0 is waiting.
    fn looks(card: &str) -> (Game, Vec<Uid>) {
        let mut g = Scenario::new(set_db("1.46b"), ["OP17-039", "OP09-042"])
            .turn(3, P1)
            .deck(P0, &[FILLER; 8])
            .deck(P1, &[FILLER; 8])
            .life(P0, &[FILLER; 2])
            .life(P1, &[FILLER; 2])
            .don(P0, 10, 0, 0)
            .don(P1, 10, 0, 0)
            .hand(P1, &[card])
            .build();
        let c = uid(&g, P1, ZoneKind::Hand, card);
        g.apply(&Action::Deploy(c)).expect("plays the card");
        let shown = g.shown().to_vec();
        assert_eq!(g.looker(), Some(P1), "{card}");
        (g, shown)
    }

    fn know(g: &mut Game, uid: Uid, seat: Seat, k: Knowledge) {
        g.card_mut(uid).known[seat.index()] = k;
    }

    #[test]
    fn the_seat_looking_knows_every_card_and_the_other_seat_none() {
        let (g, shown) = looks("OP06-050");
        assert_eq!(shown.len(), 5);
        assert_eq!(g.shown_to(P1), shown);
        assert!(g.shown_to(P0).is_empty());
    }

    #[test]
    fn a_revealed_card_is_shown_to_both() {
        let (g, shown) = looks("ST12-010");
        assert_eq!(shown.len(), 1);
        assert_eq!(g.shown_to(P1), shown);
        assert_eq!(g.shown_to(P0), shown);
    }

    #[test]
    fn a_card_known_by_name_but_not_by_place_is_not_shown_to_the_other_seat() {
        let mut g = looks("OP06-050").0;
        let shown = g.shown().to_vec();
        know(&mut g, shown[1], P0, Knowledge { identity: true, position: false });
        assert!(g.shown_to(P0).is_empty(), "P0 would learn the card is among the top five");
        assert_eq!(g.shown_to(P1), shown);
    }

    #[test]
    fn a_card_known_by_name_and_place_is_shown_to_the_other_seat() {
        let mut g = looks("OP06-050").0;
        let shown = g.shown().to_vec();
        know(&mut g, shown[0], P0, Knowledge::FULL);
        know(&mut g, shown[3], P0, Knowledge { identity: false, position: true });
        assert_eq!(g.shown_to(P0), [shown[0]]);
    }

    #[test]
    fn nobody_looks_when_nothing_is_looked_at() {
        let g = Scenario::new(set_db("1.46b"), ["OP17-039", "OP09-042"])
            .deck(P0, &[FILLER; 8])
            .deck(P1, &[FILLER; 8])
            .build();
        assert_eq!(g.looker(), None);
        assert!(g.shown_to(P0).is_empty() && g.shown_to(P1).is_empty());
    }
}
