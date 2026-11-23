//! What happened earlier in the turn that rules and effects read. The sim keeps these as flags on
//! each Leader and clears them as each turn starts (`RefreshCardOncePerTurns` 7230).

/// One player's flags for the turn in progress.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct TurnFlags {
    /// The player can't play Character cards (the sim's `bCantPlayAnyCharactersToField`).
    pub cant_play_characters: bool,
    /// An effect trashed a card from the player's hand (sim `SetHandTrashedThisTurnForPlayer`
    /// 17426). A counter or the hand limit doesn't count.
    pub hand_trashed: bool,
}
