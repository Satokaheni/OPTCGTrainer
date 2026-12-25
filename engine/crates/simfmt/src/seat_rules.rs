//! What the bridge hides from a seat or plays for it, which the recordings therefore lack.

use optcg_core::{Action, ButtonKind, Game, Seat};

/// One seat's side of the bridge. An AI seat is the bridge's own player; the other seat is a
/// person whose every listed decision was recorded.
#[derive(Clone, Debug, Default)]
pub struct SeatRules {
    pub ai: bool,
    /// Whether the bridge lists this seat's put-back order: one click per unplaced card while 2 or
    /// more are left (D003). It does for an AI seat since 2026-11-14, and never for a person.
    pub put_back_picks: bool,
    /// The ability this seat activated last, if nothing else has happened since.
    just_activated: Option<Action>,
    /// Abilities activated and cancelled at once, which the bridge doesn't offer again until
    /// something else happens (`GameDriver.TrackCancelledAbility`).
    cancelled: Vec<Action>,
}

impl SeatRules {
    pub fn new(ai: bool) -> SeatRules {
        SeatRules {
            ai,
            put_back_picks: ai,
            ..SeatRules::default()
        }
    }

    /// The options the bridge lists for this seat. At a put-back prompt it lists the Finalize
    /// button and, only when `put_back_picks` is set, the picks that order the cards. Without them
    /// the cards keep the order the sim laid them out in (D003). For an AI seat it also leaves out
    /// an ability just cancelled.
    pub fn filter(&self, _g: &Game, options: &[Action]) -> Vec<Action> {
        let ordering = options.iter().any(|a| {
            matches!(
                a,
                Action::Button {
                    kind: ButtonKind::FinalizeTopDeck,
                    ..
                }
            )
        });
        options
            .iter()
            .copied()
            .filter(|a| {
                !(ordering && !self.put_back_picks && matches!(a, Action::Pick(_)))
                    && !(self.ai && self.cancelled.contains(a))
            })
            .collect()
    }

    /// Tells the rules this seat just played `a`. `cancelled` says the action was undone at once,
    /// which a Cancel button also says on its own.
    pub fn observe(&mut self, a: &Action, cancelled: bool) {
        let is_cancel = matches!(
            a,
            Action::Button {
                kind: ButtonKind::Cancel,
                ..
            }
        );
        if matches!(a, Action::Activate { .. }) {
            self.just_activated = Some(*a);
            if cancelled {
                self.cancel_last();
            }
        } else if is_cancel || cancelled {
            self.cancel_last();
        } else {
            self.just_activated = None;
            self.cancelled.clear();
        }
    }

    fn cancel_last(&mut self) {
        if let Some(a) = self.just_activated.take() {
            self.cancelled.push(a);
        }
    }

    /// The decision the bridge answers without asking anyone, for `options` as `filter` left them.
    /// With nobody able to block the sim clicks "no block" itself for either seat (`bAutoNoBlock`).
    /// For an AI seat a single option is played unsent, which only recordings made without
    /// `-optcgSendForced` lack.
    pub fn auto(&self, options: &[Action]) -> Option<Action> {
        match options {
            [
                only @ Action::Button {
                    kind: ButtonKind::NoBlocker,
                    ..
                },
            ] => Some(*only),
            [only] if self.ai => Some(*only),
            _ => None,
        }
    }
}

/// Tells both seats' rules that `actor` played `a`. The bridge keeps one record of the cancelled
/// abilities for the seats it plays (`GameDriver.TrackCancelledAbility`, run by `Perform` for every
/// move of either), so a move of one AI seat also ends what the other's record holds. A person's
/// moves don't go through it.
pub fn observe_move(rules: &mut [SeatRules; 2], actor: Seat, a: &Action, cancelled: bool) {
    rules[actor.index()].observe(a, cancelled);
    if rules[actor.index()].ai && rules[actor.other().index()].ai {
        rules[actor.other().index()].observe(a, cancelled);
    }
}

