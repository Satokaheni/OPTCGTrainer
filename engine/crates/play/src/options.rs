//! The decision as one seat's buttons.

use optcg_core::effects::ORDER_BASE;
use optcg_core::{Action, Game, Seat, Uid};

/// One thing `me` can do now. `index` is the position in the engine's options, so the app sends
/// it back as the choice; two options with the same label stay apart by `card`. `short` is the
/// label for a button right under its card: it says "it" for the card.
#[derive(Clone, Debug, PartialEq)]
pub struct OptionView {
    pub index: usize,
    pub label: String,
    pub short: String,
    pub card: Option<Uid>,
    pub action: Action,
}

/// The card an action names: Deploy, Activate.card, Attack, AttachDon, and Pick below ORDER_BASE.
pub fn option_card(a: &Action) -> Option<Uid> {
    match *a {
        Action::Deploy(uid) | Action::Attack(uid) | Action::AttachDon(uid) => Some(uid),
        Action::Activate { card, .. } => Some(card),
        Action::Pick(uid) if uid < ORDER_BASE => Some(uid),
        Action::Pick(_) | Action::PickDon(_) | Action::Button { .. } | Action::EndTurn => None,
    }
}

/// The decision's options in engine order. Empty unless `me` decides and the game isn't over.
pub fn my_options(game: &Game, me: Seat) -> Vec<OptionView> {
    let decision = game.decision();
    if decision.actor != me || game.outcome().is_some() {
        return Vec::new();
    }
    decision
        .options
        .iter()
        .zip(&decision.labels)
        .enumerate()
        .map(|(index, (action, label))| {
            let words = crate::step::words(game, me, action, label);
            OptionView {
                index,
                label: words.label,
                short: words.short,
                card: option_card(action),
                action: *action,
            }
        })
        .collect()
}
