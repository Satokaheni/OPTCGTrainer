//! Keyword effects a card has (CR 10-1), read from its typed V3 actions.

use crate::ids::Uid;
use crate::state::Game;

/// CR 10-1-4: whether `uid` has [Blocker]: a passive [Blocker] in force (sim
/// `CardHasV3PassiveBlocker` 12603). A card whose effects are negated has no keyword effects.
pub fn has_blocker(g: &Game, uid: Uid) -> bool {
    g.passives(uid).any(|(_, e)| e.blocker)
}

/// CR 10-1-6: whether `uid` has [Rush: Character] (sim `CardHasV3PassiveRushCharacters` 12517).
pub fn has_rush_characters(g: &Game, uid: Uid) -> bool {
    g.passives(uid).any(|(_, e)| e.rush_characters)
}

/// CR 10-1-5: whether `uid` has a [Trigger] to activate when it is taken from Life.
pub fn has_trigger(g: &Game, uid: Uid) -> bool {
    g.db.def(g.card(uid).card)
        .actions
        .iter()
        .any(|a| a.proc.trigger)
}
