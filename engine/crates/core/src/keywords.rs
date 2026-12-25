//! Keyword effects a card has (CR 10-1), read from its typed V3 actions.

use crate::ids::Uid;
use crate::state::Game;

/// CR 10-1-4: whether `uid` has [Blocker]: one an effect gave it until the end of the opponent's
/// turn, which a negation doesn't take away, or a passive [Blocker] in force (sim `CardHasBlocker`
/// 12618, `CardHasV3PassiveBlocker` 12603). A card whose effects are negated has no passive
/// keyword effects. A card that lost [Blocker] (`LoseBlocker`) has none, read first (13682): a
/// later gift or a later power changes nothing (the official answers on OP09-014 and OP16-063).
pub fn has_blocker(g: &Game, uid: Uid) -> bool {
    !g.card(uid).lose_blocker && (g.card(uid).blocker_to_opp_end || g.passives(uid).any(|(_, e)| e.blocker))
}

/// Whether `uid` can't be blocked at the Block Step: one an effect gave the rest of the turn or of the
/// battle, or a passive [Unblockable] in force. It is read at the Block Step, as CR 10-1-7-1 and 8-1-3-3-4
/// say (a permanent effect applies while it is valid, as the official answers on OP06-072 and OP06-002
/// read the sister cases), so a power or DON!! the attack lost on the way takes it away. The sim reads
/// the passive once, at the attack's declaration (10568, entry D077); ST01-012 follows the same live
/// reading and loses it only if its DON!! leave in between, which its words (a [When Attacking]
/// effect for "this battle") would not.
pub fn unblockable(g: &Game, uid: Uid) -> bool {
    let c = g.card(uid);
    c.unblockable || c.unblockable_battle || g.passives(uid).any(|(_, e)| e.unblockable)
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
