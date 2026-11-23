use crate::events::Event;
use crate::ids::Seat;
use crate::ids::ZoneKind;
use crate::phase::Step;
use crate::state::Game;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EndReason {
    LifeOut,
    DeckOut,
    Concede,
}

/// How a game ended. `winner` is `None` when both players met a defeat condition at the same
/// rule check, since CR 9-2-1 makes all of them lose.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Outcome {
    pub winner: Option<Seat>,
    pub reason: EndReason,
}

impl Game {
    /// Defeat judgment (CR 9-2-1). A player with 0 cards in their deck has met a defeat condition
    /// (CR 1-2-1-1-2) and loses at the next rule processing (CR 1-2-2), which here runs after each
    /// player move and between the phases of a turn, never in the middle of a step: a draw that
    /// empties the deck finishes the step it belongs to first.
    ///
    /// Returns whether the game is over.
    pub(crate) fn check_rules(&mut self, ev: &mut Vec<Event>) -> bool {
        if matches!(self.step, Step::Over(_)) {
            return true;
        }
        let decked: Vec<Seat> = Seat::BOTH
            .into_iter()
            .filter(|&s| self.zone_uids(s, ZoneKind::Deck).is_empty())
            .collect();
        let winner = match decked[..] {
            [] => return false,
            [loser] => Some(loser.other()),
            _ => None,
        };
        self.finish(
            Outcome {
                winner,
                reason: EndReason::DeckOut,
            },
            ev,
        );
        true
    }

    /// CR 1-2-3: a player may concede at any point and loses at once. No card affects this
    /// (CR 1-2-4). Does nothing once the game is over.
    pub fn concede(&mut self, seat: Seat) -> Vec<Event> {
        let mut ev = Vec::new();
        if self.outcome().is_none() {
            self.finish(
                Outcome {
                    winner: Some(seat.other()),
                    reason: EndReason::Concede,
                },
                &mut ev,
            );
        }
        ev
    }

    pub(super) fn finish(&mut self, outcome: Outcome, ev: &mut Vec<Event>) {
        self.step = Step::Over(outcome);
        self.decision = self.decide();
        ev.push(Event::GameOver(outcome));
    }
}
