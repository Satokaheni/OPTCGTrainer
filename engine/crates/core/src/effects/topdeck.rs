//! The look list (the sim's `lgo_TopDeck`): looking at or revealing the top of the deck
//! (`StartV3TopDeck` 28236), the matching trash cards (`StartV3TopDeckFromTrash` 28181), and putting
//! cards in order in a deck (`TopDeckToDeckBottom` / `TopDeckToDeckTop`, set up in
//! `SetupPendingActionTargets` 31871 and placed by `V3FinalizeTopDeck` 29427; D003).
//!
//! Who knows what (CR 11-3-1): the player looking knows each looked-at card and where it is; a
//! revealed card is known to both.

use optcg_cards::v3;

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
    pub(super) fn start_top_deck(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        let n = usize::from(step.effect.start_top_deck);
        if n == 0 {
            return None;
        }
        let deck = self.zone_uids(a.seat, ZoneKind::Deck);
        let top: Vec<Uid> = deck[..n.min(deck.len())].to_vec();
        for &uid in &top {
            if step.effect.reveal_top_deck_to_opponent {
                self.card_mut(uid).known = [Knowledge::FULL; 2];
                ev.push(Event::Revealed { uid });
            } else {
                self.card_mut(uid).known[a.seat.index()] = Knowledge::FULL;
            }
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
