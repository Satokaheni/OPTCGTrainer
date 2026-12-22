//! Keyword effects a card has (CR 10-1), read from its typed V3 actions.

use crate::ids::Uid;
use crate::state::Game;

/// CR 10-1-4: whether `uid` has [Blocker]: one an effect gave it until the end of the opponent's
/// turn, which a negation doesn't take away, or a passive [Blocker] in force (sim `CardHasBlocker`
/// 12618, `CardHasV3PassiveBlocker` 12603). A card whose effects are negated has no passive
/// keyword effects.
pub fn has_blocker(g: &Game, uid: Uid) -> bool {
    g.card(uid).blocker_to_opp_end || g.card(uid).blocker_to_opp_end_later || g.passives(uid).any(|(_, e)| e.blocker)
}

/// CR 10-1-2: whether `uid` has [Double Attack]: one an effect gave it, or a passive [Double
/// Attack] in force (sim `CardHasDoubleAttack` 27260). A negation takes the passive away, not the gift.
pub fn has_double_attack(g: &Game, uid: Uid) -> bool {
    g.card(uid).double_attack || g.passives(uid).any(|(_, e)| e.double_attack)
}

/// CR 10-1-3: whether `uid` has [Banish]: one an effect gave it, which a negation doesn't take away,
/// or a passive [Banish] in force (sim `CardHasBanish` 27299). It is read once, at the damage of a
/// hit Leader, after counters and power changes (`CardDestroyedInBattle` 27325).
pub fn has_banish(g: &Game, uid: Uid) -> bool {
    g.card(uid).banish || g.passives(uid).any(|(_, e)| e.banish)
}

/// CR 10-1-1: whether `uid` has [Rush], which lets it attack at once, the Leader included: a passive
/// whose first step has `Rush`, in force (sim `CardHasV3PassiveRush` 13591).
pub fn has_rush(g: &Game, uid: Uid) -> bool {
    g.passives(uid).any(|(_, e)| e.rush)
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
