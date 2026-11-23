use crate::ids::{Seat, Uid, ZoneKind};
use crate::phase::Phase;
use crate::rules::checks::{EndReason, Outcome};
use crate::state::Game;

/// What happened, as the whole table saw it. Events carry uids and are for the engine's own use;
/// show one to a player only through [`Event::describe`] or after the same filtering as a view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Drew {
        seat: Seat,
        uid: Uid,
    },
    /// `visible_to[seat]`: that seat knows which card moved.
    Moved {
        uid: Uid,
        from: ZoneKind,
        to: ZoneKind,
        visible_to: [bool; 2],
    },
    DonAdded {
        seat: Seat,
        n: u8,
    },
    DonAttached {
        target: Uid,
        n: u8,
    },
    DonRested {
        seat: Seat,
        n: u8,
    },
    /// DON!! given to a card went back to the cost area, rested (CR 6-2-3, 6-5-5-4).
    DonReturned {
        seat: Seat,
        n: u8,
    },
    /// The card was played from `from`: a hand, or a deck or trash by an effect.
    Played {
        uid: Uid,
        from: ZoneKind,
    },
    Revealed {
        uid: Uid,
    },
    Rested {
        uid: Uid,
    },
    Refreshed {
        seat: Seat,
    },
    Mulligan {
        seat: Seat,
        redrew: bool,
    },
    /// CR 7-1-1: `attacker` attacks `target`, both on the field.
    Attacked {
        attacker: Uid,
        target: Uid,
    },
    /// CR 7-1-2: `blocker` took the target's place.
    Blocked {
        blocker: Uid,
    },
    /// CR 7-1-3-1-1: the card was trashed from hand for `amount` power.
    Countered {
        uid: Uid,
        amount: i32,
    },
    /// CR 7-1-4-1: the powers as compared, the defender's with all counters.
    PowersCompared {
        attacker: Uid,
        defender: Uid,
        attacker_power: i32,
        defender_power: i32,
    },
    /// CR 10-2-1: a Character was trashed by losing a battle.
    KOd {
        uid: Uid,
    },
    /// CR 7-1-4-1-1: `seat`'s Leader took 1 damage.
    Damaged {
        seat: Seat,
    },
    /// CR 7-1-5.
    BattleEnded,
    TurnStarted {
        seat: Seat,
        turn: u32,
    },
    /// The effect of `uid`'s action `action` began to resolve.
    EffectStarted {
        uid: Uid,
        action: u8,
    },
    EffectEnded {
        uid: Uid,
    },
    PhaseChanged(Phase),
    GameOver(Outcome),
}

fn who(viewer: Seat, seat: Seat) -> &'static str {
    if viewer == seat {
        "You"
    } else {
        "Your opponent"
    }
}

fn zone_name(z: ZoneKind) -> &'static str {
    match z {
        ZoneKind::Deck => "deck",
        ZoneKind::Hand => "hand",
        ZoneKind::Characters => "Character area",
        ZoneKind::Leader => "Leader area",
        ZoneKind::Stage => "Stage area",
        ZoneKind::Life => "Life area",
        ZoneKind::Trash => "trash",
    }
}

fn phase_name(p: Phase) -> &'static str {
    match p {
        Phase::Mulligan => "the opening hand choice",
        Phase::Main => "the Main Phase",
        Phase::AttackTarget => "an attack target",
        Phase::BeforeBlocker => "the start of the Block Step",
        Phase::Blocker => "a Blocker choice",
        Phase::Counter => "a Counter choice",
        Phase::LifeTrigger => "a Trigger choice",
        Phase::DeploySwap => "a Character to trash",
        Phase::EndTurnEqualDon => "the end of the turn",
        Phase::GameOver => "nothing, the game is over",
    }
}

impl Event {
    /// A sentence for `viewer`. A card is named only when the event itself says the viewer knows
    /// it, never from what the table holds, so a hidden card can't leak through the wording.
    pub fn describe(&self, g: &Game, viewer: Seat) -> String {
        let name = |uid: Uid| g.db.def(g.card(uid).card).name.clone();
        let owner = |uid: Uid| g.card(uid).owner;
        let known_name = |uid: Uid| {
            if g.card(uid).known[viewer.index()].identity {
                name(uid)
            } else {
                "A card".to_owned()
            }
        };
        match *self {
            Event::Drew { seat, uid } if seat == viewer => format!("You drew {}.", name(uid)),
            Event::Drew { seat, .. } => format!("{} drew a card.", who(viewer, seat)),
            Event::Moved {
                uid,
                from,
                to,
                visible_to,
            } => {
                let card = if visible_to[viewer.index()] {
                    name(uid)
                } else {
                    "a card".to_owned()
                };
                format!(
                    "{} moved {card} from the {} to the {}.",
                    who(viewer, owner(uid)),
                    zone_name(from),
                    zone_name(to)
                )
            }
            Event::DonAdded { seat, n } => {
                format!("{} added {n} DON!! to the cost area.", who(viewer, seat))
            }
            Event::DonAttached { target, n } => {
                format!(
                    "{} gave {n} DON!! to {}.",
                    who(viewer, owner(target)),
                    name(target)
                )
            }
            Event::DonRested { seat, n } => format!("{} rested {n} DON!!.", who(viewer, seat)),
            Event::DonReturned { seat, n } => {
                format!(
                    "{n} DON!! given to {} cards went back to the cost area, rested.",
                    who(viewer, seat).to_lowercase()
                )
            }
            Event::Played { uid, .. } => {
                format!("{} played {}.", who(viewer, owner(uid)), name(uid))
            }
            Event::Revealed { uid } => {
                format!("{} revealed {}.", who(viewer, owner(uid)), name(uid))
            }
            Event::Rested { uid } => format!("{} rested {}.", who(viewer, owner(uid)), name(uid)),
            Event::Refreshed { seat } => {
                format!("{} set every rested card active.", who(viewer, seat))
            }
            Event::Mulligan { seat, redrew: true } => {
                format!("{} redrew their opening hand.", who(viewer, seat))
            }
            Event::Mulligan {
                seat,
                redrew: false,
            } => format!("{} kept their opening hand.", who(viewer, seat)),
            Event::Attacked { attacker, target } => format!(
                "{} attacked {} with {}.",
                who(viewer, owner(attacker)),
                name(target),
                name(attacker)
            ),
            Event::Blocked { blocker } => {
                format!(
                    "{} blocked with {}.",
                    who(viewer, owner(blocker)),
                    name(blocker)
                )
            }
            Event::Countered { uid, amount } => format!(
                "{} trashed {} for +{amount} power.",
                who(viewer, owner(uid)),
                name(uid)
            ),
            Event::PowersCompared {
                attacker,
                defender,
                attacker_power,
                defender_power,
            } => format!(
                "{} ({attacker_power}) against {} ({defender_power}).",
                name(attacker),
                name(defender)
            ),
            Event::KOd { uid } => format!("{} was K.O.'d.", name(uid)),
            Event::Damaged { seat } => {
                let leader = if seat == viewer {
                    "Your Leader"
                } else {
                    "The opposing Leader"
                };
                format!("{leader} took 1 damage.")
            }
            Event::BattleEnded => "The battle ended.".to_owned(),
            Event::TurnStarted { seat, turn } => {
                let whose = if seat == viewer {
                    "your turn"
                } else {
                    "your opponent's turn"
                };
                format!("Turn {turn} began: {whose}.")
            }
            Event::EffectStarted { uid, .. } => format!("{}'s effect began.", known_name(uid)),
            Event::EffectEnded { uid } => format!("{}'s effect ended.", known_name(uid)),
            Event::PhaseChanged(p) => format!("Waiting for {}.", phase_name(p)),
            Event::GameOver(Outcome { winner, reason }) => {
                let why = match reason {
                    EndReason::LifeOut => "a Leader took damage with no Life left",
                    EndReason::DeckOut => "a deck ran out of cards",
                    EndReason::Concede => "a player conceded",
                };
                match winner {
                    Some(w) if w == viewer => format!("You won: {why}."),
                    Some(_) => format!("You lost: {why}."),
                    None => format!("Both players lost at once: {why}."),
                }
            }
        }
    }
}
