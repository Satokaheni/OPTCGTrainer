//! Whether playing an Event now would do nothing, for the playing page's warning (the new-pages plan, task 9b).

use optcg_cards::CardKind;

use crate::actions::{Action, ButtonKind, Decision};
use crate::events::Event;
use crate::ids::{Seat, Uid, ZoneKind};
use crate::phase::Step;
use crate::state::Game;

/// Why an Event, played now, does nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventNothing {
    /// A condition of its effect isn't met, so it is paid, trashed and ends (`Event::ConditionUnmet`).
    Condition,
    /// Its price can't be paid (`Event::PriceUnpaid`).
    Price,
    /// It asks for a price of cards of the owner's, and the owner has none to give: the one thing offered is "Don't use it".
    NothingToPay,
}

/// An Event of the hand whose [Main] or [Counter] does nothing if it is played now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventWarning {
    pub card: Uid,
    /// Played as a [Counter], else as a [Main].
    pub counter: bool,
    pub why: EventNothing,
}

impl Game {
    /// Whether playing the Event that option `action` plays would do nothing now, and why. The Event is played on a
    /// copy of the game, through the engine's own `apply`, and read as a player reads it: the log says
    /// "nothing happens" (`Event::PriceUnpaid`, `Event::ConditionUnmet`), or the one thing the effect then asks is
    /// "Don't use it". So it never disagrees with playing the Event, and `self` isn't touched. It looks at the
    /// first answer only: a price that a later pick leaves unpaid isn't known before the pick.
    ///
    /// Only an Event of the hand is asked about: its [Main] (`Action::Activate`, in the Main Phase) or its [Counter]
    /// (`Action::Pick`, at the Counter Step). Every other option says `None`. The answer depends on what the owner
    /// can see (counts, the Leader, the hand), never on a hidden card.
    pub fn event_warning(&self, action: &Action) -> Option<EventWarning> {
        if !self.decision().options.contains(action) {
            return None;
        }
        let (card, counter) = match *action {
            Action::Activate { card, .. } if matches!(self.step, Step::Main) => (card, false),
            Action::Pick(card) if matches!(self.step, Step::Counter { .. }) && self.effects.active.is_none() && self.effects.pending.is_empty() => {
                (card, true)
            }
            _ => return None,
        };
        let held = self.card(card);
        let is_event = self.db.def(held.card).kind == CardKind::Event;
        if !is_event || held.owner != self.decision().actor || !self.in_zone(card, ZoneKind::Hand) {
            return None;
        }
        let mut copy = self.full_copy();
        let events = copy.apply(action).ok()?;
        let said = |events: &[Event], want: &Event| events.iter().any(|e| same_event(e, want, card));
        let condition = Event::ConditionUnmet { uid: card };
        let price = Event::PriceUnpaid { uid: card };
        let why = if said(&events, &condition) {
            EventNothing::Condition
        } else if said(&events, &price) {
            EventNothing::Price
        } else if copy.outcome().is_none() && only_dont_use_it(copy.decision(), held.owner) {
            EventNothing::NothingToPay
        } else {
            self.follow_the_price(&copy, held.owner, card)?
        };
        Some(EventWarning { card, counter, why })
    }
}

/// Whether `e` is `want`, for the same card.
fn same_event(e: &Event, want: &Event, card: Uid) -> bool {
    matches!((e, want), (Event::ConditionUnmet { uid }, Event::ConditionUnmet { .. }) | (Event::PriceUnpaid { uid }, Event::PriceUnpaid { .. }) if *uid == card)
}

impl Game {
    /// The Event asks its owner whether to pay a price it may refuse ("You may trash 1 card from your hand:"). Pays it
    /// on a copy as the owner sees the game, answering each question with its first way on, and says why the effect
    /// then does nothing, if it does: its Leader's condition fails or a later price can't be paid. The Event is never
    /// ended before that question: the owner may want the card in the trash.
    fn follow_the_price(&self, asked: &Game, owner: crate::ids::Seat, card: Uid) -> Option<EventNothing> {
        if asked.decision().actor != owner || asked.outcome().is_some() {
            return None;
        }
        let mut copy = asked.seat_copy(owner, 0x5EA7);
        for _ in 0..8 {
            let d = copy.decision();
            if d.actor != owner || copy.effect().is_none_or(|e| e.card != card) {
                return None;
            }
            let next = d.options.iter().copied().find(|o| !matches!(o, Action::Button { kind: ButtonKind::Cancel, .. }))?;
            let events = copy.apply(&next).ok()?;
            if events.iter().any(|e| same_event(e, &Event::ConditionUnmet { uid: card }, card)) {
                return Some(EventNothing::Condition);
            }
            if events.iter().any(|e| same_event(e, &Event::PriceUnpaid { uid: card }, card)) {
                return Some(EventNothing::Price);
            }
        }
        None
    }
}

/// The decision asks the owner one thing: not to use the effect.
fn only_dont_use_it(d: &Decision, owner: Seat) -> bool {
    d.actor == owner
        && !d.options.is_empty()
        && d.options.iter().all(|o| matches!(o, Action::Button { kind: ButtonKind::Cancel, .. }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line about another card is no line about the Event asked about (review M4).
    #[test]
    fn a_line_counts_only_for_its_own_card() {
        let (cond, price) = (Event::ConditionUnmet { uid: 5 }, Event::PriceUnpaid { uid: 5 });
        assert!(same_event(&cond, &Event::ConditionUnmet { uid: 0 }, 5));
        assert!(!same_event(&cond, &Event::ConditionUnmet { uid: 0 }, 6), "another card's line");
        assert!(!same_event(&price, &Event::PriceUnpaid { uid: 0 }, 6), "another card's line");
        assert!(!same_event(&cond, &Event::PriceUnpaid { uid: 0 }, 5), "another kind of line");
    }
}
