use crate::ids::{Seat, Uid};
use crate::phase::Phase;

/// A button the sim shows, by the sim's own name (`ButtonChoiceType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ButtonKind {
    StartingHandKeep,
    StartingHandMulligan,
    ResolveAttack,
    NoBlocker,
    SelectFriendlyTargets,
    SelectEnemyCharacters,
    SelectEnemyLeaders,
    SelectEnemyStage,
    SelectEnemyTargets,
    SelectTrashTargets,
    SelectTargets,
    /// The button that ends the picking of DON!! to return, "up to" as many as the player wants
    /// (sim `SelectOptionalReturnDon` 33010). The sim shows it on that step only.
    SelectOptionalReturnDon,
    Cancel,
    FinalizeTopDeck,
    V3Choice,
    Trigger,
    NoTrigger,
    UseV3OnPlay,
    /// The [Trigger] of a Life card that effect damage added to the hand, asked once the dealing effect
    /// has ended (sim `OfferTriggerOutOfOrder` 32863): use it, or keep the card.
    TriggerOutOfOrder,
    NoTriggerOutOfOrder,
}

impl ButtonKind {
    pub const ALL: [ButtonKind; 20] = [
        ButtonKind::StartingHandKeep,
        ButtonKind::StartingHandMulligan,
        ButtonKind::ResolveAttack,
        ButtonKind::NoBlocker,
        ButtonKind::SelectFriendlyTargets,
        ButtonKind::SelectEnemyCharacters,
        ButtonKind::SelectEnemyLeaders,
        ButtonKind::SelectEnemyStage,
        ButtonKind::SelectEnemyTargets,
        ButtonKind::SelectTrashTargets,
        ButtonKind::SelectTargets,
        ButtonKind::SelectOptionalReturnDon,
        ButtonKind::Cancel,
        ButtonKind::FinalizeTopDeck,
        ButtonKind::V3Choice,
        ButtonKind::Trigger,
        ButtonKind::NoTrigger,
        ButtonKind::UseV3OnPlay,
        ButtonKind::TriggerOutOfOrder,
        ButtonKind::NoTriggerOutOfOrder,
    ];

    pub fn sim_name(self) -> &'static str {
        match self {
            ButtonKind::StartingHandKeep => "StartingHand_Keep",
            ButtonKind::StartingHandMulligan => "StartingHand_Mulligan",
            ButtonKind::ResolveAttack => "ResolveAttack",
            ButtonKind::NoBlocker => "NoBlocker",
            ButtonKind::SelectFriendlyTargets => "SelectFriendlyTargets",
            ButtonKind::SelectEnemyCharacters => "SelectEnemyCharacters",
            ButtonKind::SelectEnemyLeaders => "SelectEnemyLeaders",
            ButtonKind::SelectEnemyStage => "SelectEnemyStage",
            ButtonKind::SelectEnemyTargets => "SelectEnemyTargets",
            ButtonKind::SelectTrashTargets => "SelectTrashTargets",
            ButtonKind::SelectTargets => "SelectTargets",
            ButtonKind::SelectOptionalReturnDon => "SelectOptionalReturnDon",
            ButtonKind::Cancel => "Cancel",
            ButtonKind::FinalizeTopDeck => "FinalizeTopDeck",
            ButtonKind::V3Choice => "V3Choice",
            ButtonKind::Trigger => "Trigger",
            ButtonKind::NoTrigger => "NoTrigger",
            ButtonKind::UseV3OnPlay => "UseV3OnPlay",
            ButtonKind::TriggerOutOfOrder => "TriggerOutOfOrder",
            ButtonKind::NoTriggerOutOfOrder => "NoTriggerOutOfOrder",
        }
    }

    pub fn from_sim_name(name: &str) -> Option<ButtonKind> {
        ButtonKind::ALL.into_iter().find(|k| k.sim_name() == name)
    }
}

/// Where a DON!! card that a pick names is. Two DON!! of one kind can't be told apart by any rule,
/// so a pick names the kind: the player's cost area with its rested and held state, or the card
/// that has it given.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DonSpot {
    /// An active DON!! of `seat`'s cost area, one the effect holds or not.
    Active { seat: Seat, held: bool },
    Rested { seat: Seat, held: bool },
    /// A DON!! given to this Leader or Character.
    Given(Uid),
}

/// One thing the deciding player can do. Which player is the decision's `actor`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    /// A sim button. `choice` is the sim's `iChoiceInt`, which is -1 for every button the sim adds
    /// with `AddChoice` (the mulligan, block, counter and Trigger buttons), and the option index
    /// for the buttons it adds with extras.
    Button {
        kind: ButtonKind,
        choice: i8,
    },
    /// Play a Character or Stage card from hand.
    Deploy(Uid),
    /// Start an [Activate: Main] effect, or an Event's [Main]: `choice` is the action's index in the
    /// card's V3 actions, as the sim's `CardAction` button carries it.
    Activate {
        card: Uid,
        choice: u8,
    },
    Attack(Uid),
    /// Give 1 active DON!! to a Leader or Character.
    AttachDon(Uid),
    EndTurn,
    /// Choose a card: an attack target, a Blocker, a Counter, a card for an effect, or, at
    /// `effects::ORDER_BASE + i`, which waiting effect resolves first.
    Pick(Uid),
    /// Choose one DON!! card for an effect, by where it is.
    PickDon(DonSpot),
}

/// A point where a player could choose, including when only one option exists. The labels are for
/// the actor, so they may name cards the actor can see.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub actor: Seat,
    pub phase: Phase,
    pub options: Vec<Action>,
    pub labels: Vec<String>,
}

impl Decision {
    pub(crate) fn new(actor: Seat, phase: Phase) -> Decision {
        Decision {
            actor,
            phase,
            options: Vec::new(),
            labels: Vec::new(),
        }
    }

    pub(crate) fn offer(&mut self, action: Action, label: impl Into<String>) {
        self.options.push(action);
        self.labels.push(label.into());
    }
}
