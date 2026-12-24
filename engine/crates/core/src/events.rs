use crate::actions::DonSpot;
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
    /// `by`'s effect added `uid`, the top or the bottom card of its owner's Life cards, to their
    /// hand (sim `Log.TakeTopLife` 1124, `Log.TakeBottomLife`). It comes just before the
    /// [`Event::Moved`] of the same card. `slot` is the place the card lay at, counted from the
    /// bottom as the sim numbers Life slots (`DrawFromLife` 26990, `DrawFromBottomLife` 26963).
    LifeTaken {
        by: Uid,
        uid: Uid,
        top: bool,
        slot: u8,
    },
    /// `by`'s effect trashes the top card of `seat`'s Life cards (sim `Log.TrashTopLife` 949), which is
    /// `uid`, at `slot` counted from the bottom as the sim numbers Life slots; with no Life card the line
    /// is written and nothing leaves. The [`Event::Moved`] of the card follows.
    LifeTrashed {
        by: Uid,
        seat: Seat,
        uid: Option<Uid>,
        slot: u8,
    },
    /// `by`'s effect turned `uid` face up, the `place`-th of the `of` cards it turned, the top card
    /// first (sim `Log.FlipLifeUp` 1010, `FlipLifeUp_Internal` 12559). Both seats know the card.
    LifeFlipped {
        by: Uid,
        uid: Uid,
        place: u8,
        of: u8,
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
    /// `n` DON!! went from the DON!! deck to the front of the cost area, rested (sim
    /// `DrawRestedDon_Internal` 23516).
    RestedDonAdded {
        seat: Seat,
        n: u8,
    },
    /// A rested DON!! from the cost area of `target`'s owner was given to `target` by `by`, the
    /// player whose effect it was (sim `AttachRestedDon_Internal` 10680).
    RestedDonAttached {
        target: Uid,
        by: Seat,
    },
    /// An effect rested `uid` (sim `Rest` 1542). A card rested to attack, block or pay is
    /// [`Event::Rested`].
    RestedByEffect {
        uid: Uid,
    },
    /// An effect set `uid` active (sim `Activate` 1614).
    Activated {
        uid: Uid,
    },
    /// An effect set `n` of `seat`'s rested DON!! active (sim `UntapDon` 25947).
    DonActivated {
        seat: Seat,
        n: u8,
    },
    /// One DON!! of this kind went back to the DON!! deck, from a pick (sim 17968).
    DonToDeck {
        spot: DonSpot,
    },
    /// `uid` stays as it is in its owner's next Refresh Phase (sim `Freeze` 2144).
    Frozen {
        uid: Uid,
    },
    /// One of `seat`'s rested DON!! stays rested in their next Refresh Phase.
    DonFrozen {
        seat: Seat,
    },
    /// `uid` may attack as if it had not just been played (sim `GainRush` 2047).
    GainedRush {
        uid: Uid,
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
    /// An effect of `by` made `target` the card being attacked (sim 1529, `Log.ChangeDefender`).
    DefenderChanged {
        by: Uid,
        target: Uid,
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
    /// The effect of `uid` stopped at its price of cards from the hand, which can't be paid: an Event of
    /// the sim's older format is used all the same (CR 8-5-2), and nothing happens.
    PriceUnpaid {
        uid: Uid,
    },
    /// An Event was used and its effect's condition isn't met (the Leader's type, a name, a count): it is paid and
    /// trashed, and nothing happens (CR 8-5-2; the official answers to OP01-089 and OP02-023).
    ConditionUnmet {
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

/// "your" for `viewer`'s own cards, "their" for the other seat's.
fn whose(viewer: Seat, seat: Seat) -> &'static str {
    if viewer == seat { "your" } else { "their" }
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
        Phase::EndingTurn => "the end of the turn",
        Phase::GameOver => "nothing, the game is over",
    }
}

impl Event {
    /// A sentence for `viewer`. A card is named only when the event itself says the viewer knows
    /// it, never from what the table holds, so a hidden card can't leak through the wording.
    pub fn describe(&self, g: &Game, viewer: Seat) -> String {
        let name = |uid: Uid| g.db.def(g.card(uid).card).name.clone();
        let owner = |uid: Uid| g.card(uid).owner;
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
            Event::LifeTaken { uid, top, .. } => format!(
                "{} added the {} card of {} Life cards to {} hand.",
                who(viewer, owner(uid)),
                if top { "top" } else { "bottom" },
                whose(viewer, owner(uid)),
                whose(viewer, owner(uid)),
            ),
            // `seat` is the owner of the Life cards. When the effect is the other player's (TrashOppLife) the line says
            // whose effect it was, not that the Life's owner did it.
            Event::LifeTrashed { by, seat, uid: Some(_), .. } if owner(by) != seat => format!(
                "{}'s effect trashed the top card of {} Life cards.",
                name(by),
                if seat == viewer { "your" } else { "your opponent's" },
            ),
            Event::LifeTrashed { seat, uid: Some(_), .. } => format!(
                "{} trashed the top card of {} Life cards.",
                who(viewer, seat),
                whose(viewer, seat),
            ),
            Event::LifeTrashed { seat, uid: None, .. } => format!(
                "{} had no Life cards to trash.",
                who(viewer, seat),
            ),
            Event::LifeFlipped { uid, .. } => format!(
                "{} turned {}, one of {} Life cards, face up.",
                who(viewer, owner(uid)),
                name(uid),
                whose(viewer, owner(uid)),
            ),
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
            Event::RestedDonAdded { seat, n } => {
                format!("{} added {n} rested DON!! to the cost area.", who(viewer, seat))
            }
            Event::RestedDonAttached { target, by } => {
                if by == owner(target) {
                    format!("{} gave 1 rested DON!! to {}.", who(viewer, by), name(target))
                } else if viewer == by {
                    format!("You gave 1 of your opponent's rested DON!! to {}.", name(target))
                } else {
                    format!("Your opponent gave 1 of your rested DON!! to {}.", name(target))
                }
            }
            Event::RestedByEffect { uid } => format!("{} was rested.", name(uid)),
            Event::Activated { uid } => format!("{} was set active.", name(uid)),
            Event::DonActivated { seat, n } => {
                format!("{} set {n} DON!! active.", who(viewer, seat))
            }
            Event::DonToDeck { spot } => {
                let seat = match spot {
                    DonSpot::Active { seat, .. } | DonSpot::Rested { seat, .. } => seat,
                    DonSpot::Given(uid) => owner(uid),
                };
                format!("{} returned 1 DON!! to the DON!! deck.", who(viewer, seat))
            }
            Event::Frozen { uid } => {
                format!("{} will not become active in the next Refresh Phase.", name(uid))
            }
            Event::DonFrozen { seat } => format!(
                "One of {} rested DON!! will not become active in the next Refresh Phase.",
                if viewer == seat { "your" } else { "your opponent's" }
            ),
            Event::GainedRush { uid } => format!("{} can attack this turn.", name(uid)),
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
            Event::Mulligan { seat, redrew } => {
                let verb = if redrew { "redrew" } else { "kept" };
                let hand = if viewer == seat { "your" } else { "their" };
                format!("{} {verb} {hand} opening hand.", who(viewer, seat))
            }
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
            Event::DefenderChanged { by, target } => {
                format!("{}: the attack now targets {}.", name(by), name(target))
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
            // Both seats see whose effect is used, so the two lines always name it. What the viewer
            // knows of the card once the move is done may be less (it went back to a hand, and a like
            // card left), and saying "a card" then would tell which of the two left.
            Event::EffectStarted { uid, .. } => format!("{}'s effect began.", name(uid)),
            Event::EffectEnded { uid } => format!("{}'s effect ended.", name(uid)),
            Event::PriceUnpaid { uid } => format!("{}'s price can't be paid, so nothing happens.", name(uid)),
            Event::ConditionUnmet { uid } => format!("{}'s condition isn't met, so nothing happens.", name(uid)),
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
