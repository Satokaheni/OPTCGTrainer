use crate::ids::{Seat, Uid};
use crate::rules::checks::Outcome;

/// Where the game is waiting for a choice, named as the sim names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Phase {
    Mulligan,
    Main,
    AttackTarget,
    BeforeBlocker,
    Blocker,
    Counter,
    LifeTrigger,
    DeploySwap,
    /// Declared for the sim's name list only. The sim's "equal DON!!" end-of-turn state is not
    /// implemented in E1: no Rocks or Buggy card needs it.
    EndTurnEqualDon,
    GameOver,
}

impl Phase {
    pub const ALL: [Phase; 10] = [
        Phase::Mulligan,
        Phase::Main,
        Phase::AttackTarget,
        Phase::BeforeBlocker,
        Phase::Blocker,
        Phase::Counter,
        Phase::LifeTrigger,
        Phase::DeploySwap,
        Phase::EndTurnEqualDon,
        Phase::GameOver,
    ];

    pub fn sim_name(self) -> &'static str {
        match self {
            Phase::Mulligan => "Start_WaitOnMulliganChoice",
            Phase::Main => "PlayerTurn_Action",
            Phase::AttackTarget => "Attack_SelectingTarget",
            Phase::BeforeBlocker => "Attack_BeforeBlocker",
            Phase::Blocker => "Attack_WaitOnBlocker",
            Phase::Counter => "Attack_WaitOnCounters",
            Phase::LifeTrigger => "Life_ActivateTrigger",
            Phase::DeploySwap => "Action_SelectingDeploySwap",
            Phase::EndTurnEqualDon => "EndTurnEqualDon",
            Phase::GameOver => "GameOver",
        }
    }
}

/// What the game is waiting for, with the cards that wait names. Later tasks add effect steps
/// here; each carries the uids it points at, which `Game::relabel` maps through
/// [`Step::map_uids`], so a new variant doesn't compile until it says how.
///
/// A battle is `AttackTarget`, `Blocker`, `Counter`, then possibly `LifeTrigger` and
/// `TriggerResolving`. Effects resolve on top of whichever step the turn is in (see
/// `crate::effects`); the step says where the turn goes on once they are done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    /// `seat` may redraw their opening hand, once (CR 5-2-1-6). The first player is `turn_player`.
    Mulligan {
        seat: Seat,
    },
    Main,
    /// Playing a 6th Character: `card`, in the turn player's hand and already paid for, waits for
    /// one Character to be trashed to make room (CR 3-7-6-1).
    DeploySwap {
        card: Uid,
    },
    /// `attacker` is declared and rested (CR 7-1-1-1); the turn player picks what to attack.
    AttackTarget {
        attacker: Uid,
    },
    /// The player being attacked may block with a Blocker (CR 7-1-2). `target` is the attacked card.
    /// While the attack's effects resolve first (CR 7-1-1-3) this is the sim's
    /// `Attack_WaitOnBlocker` too: [When Attacking] effects, then the attacked player's first
    /// [On Your Opponent's Attack] effect.
    Blocker {
        attacker: Uid,
        target: Uid,
    },
    /// The sim's `Attack_BeforeBlocker`: an [On Your Opponent's Attack] effect of the attacked
    /// player has finished and more of theirs wait (`ResolveAction` 13858). It becomes `Blocker`
    /// when they are done.
    BeforeBlocker {
        attacker: Uid,
        target: Uid,
    },
    /// The player being attacked may counter (CR 7-1-3). `defender` is the card that now stands in
    /// the battle: the target, or the Blocker that took its place.
    Counter {
        attacker: Uid,
        defender: Uid,
    },
    /// `card`, the top of its owner's Life, was hit and has a [Trigger]: its owner chooses whether to
    /// activate it (CR 10-1-5). It stays in the Life area until they choose. The battle goes on
    /// until 7-1-5, so the attacker and the hit Leader stay named.
    LifeTrigger {
        attacker: Uid,
        defender: Uid,
        card: Uid,
    },
    /// The revealed `card`'s [Trigger] resolves with the card in no area; then it is trashed and
    /// the battle ends (CR 10-1-5-3).
    TriggerResolving {
        attacker: Uid,
        defender: Uid,
        card: Uid,
    },
    Over(Outcome),
}

impl Step {
    pub(crate) fn phase(self) -> Phase {
        match self {
            Step::Mulligan { .. } => Phase::Mulligan,
            Step::Main => Phase::Main,
            Step::DeploySwap { .. } => Phase::DeploySwap,
            Step::AttackTarget { .. } => Phase::AttackTarget,
            Step::Blocker { .. } => Phase::Blocker,
            Step::BeforeBlocker { .. } => Phase::BeforeBlocker,
            Step::Counter { .. } => Phase::Counter,
            Step::LifeTrigger { .. } | Step::TriggerResolving { .. } => Phase::LifeTrigger,
            Step::Over(_) => Phase::GameOver,
        }
    }

    /// The same step with every card it names renamed by `f`.
    pub(crate) fn map_uids(self, f: impl Fn(Uid) -> Uid) -> Step {
        match self {
            Step::Mulligan { seat } => Step::Mulligan { seat },
            Step::Main => Step::Main,
            Step::DeploySwap { card } => Step::DeploySwap { card: f(card) },
            Step::AttackTarget { attacker } => Step::AttackTarget {
                attacker: f(attacker),
            },
            Step::Blocker { attacker, target } => Step::Blocker {
                attacker: f(attacker),
                target: f(target),
            },
            Step::Counter { attacker, defender } => Step::Counter {
                attacker: f(attacker),
                defender: f(defender),
            },
            Step::BeforeBlocker { attacker, target } => Step::BeforeBlocker {
                attacker: f(attacker),
                target: f(target),
            },
            Step::LifeTrigger {
                attacker,
                defender,
                card,
            } => Step::LifeTrigger {
                attacker: f(attacker),
                defender: f(defender),
                card: f(card),
            },
            Step::TriggerResolving {
                attacker,
                defender,
                card,
            } => Step::TriggerResolving {
                attacker: f(attacker),
                defender: f(defender),
                card: f(card),
            },
            Step::Over(outcome) => Step::Over(outcome),
        }
    }
}
