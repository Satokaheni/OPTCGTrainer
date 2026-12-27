//! A table that comes from outside the engine (a sim recording), built into a [`Game`].
//!
//! The table's cards keep their uids and each uid keeps its card, so the game's canonical
//! uid-to-card map is the recorded one, whatever numbering the table uses.

use std::fmt;
use std::sync::Arc;

use optcg_cards::{CardDb, CardIdx, Deck};

use crate::ids::{Seat, Uid, ZoneKind};
use crate::knowledge::Knowledge;
use crate::phase::Step;
use crate::rng::Rng;
use crate::state::{DonCounts, Game, Placed, TableSetup};

/// DON!! cards each player owns (CR 5-1-2-2): the DON!! deck, the cost area and the ones given.
const DON_TOTAL: u8 = 10;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableCard {
    pub uid: Uid,
    pub card: CardIdx,
    pub owner: Seat,
    pub zone: ZoneKind,
    pub rested: bool,
    pub face_up: bool,
    /// DON!! given to this card.
    pub don: u8,
    pub sick: bool,
    pub silenced: bool,
}

/// What the table is waiting for. Only the steps a table alone can describe: a step in the
/// middle of an effect, or one that waits on a [Trigger], needs the effect's own state too. So does
/// an attack's damage waiting for a "would take damage" replacement (`Step::DamageWaits`): its table
/// is the Counter Step's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableStep {
    Mulligan { seat: Seat },
    Main,
    DeploySwap { card: Uid },
    AttackTarget { attacker: Uid },
    Blocker { attacker: Uid, target: Uid },
    Counter { attacker: Uid, defender: Uid },
}

#[derive(Clone, Debug)]
pub struct Table {
    /// Within one owner's zone, top or left first, as [`Game::zone`] lists it.
    pub cards: Vec<TableCard>,
    pub don: [DonCounts; 2],
    /// The engine's turn count: one per player turn, 0 before the first.
    pub turn: u32,
    pub turn_player: Seat,
    pub step: TableStep,
    pub counter_amount: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TableError {
    NoLeader(Seat),
    TwoLeaders(Seat),
    DuplicateUid(Uid),
    UnknownUid(Uid),
    DonTotal {
        seat: Seat,
        total: u32,
    },
    /// The hand, deck and Life given aren't the cards the seat has in them.
    NotAPermutation {
        seat: Seat,
    },
}

impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TableError::NoLeader(s) => write!(f, "{s:?} has no Leader"),
            TableError::TwoLeaders(s) => write!(f, "{s:?} has more than one Leader"),
            TableError::DuplicateUid(u) => write!(f, "uid {u} appears twice"),
            TableError::UnknownUid(u) => write!(f, "the step names uid {u}, which no card has"),
            TableError::DonTotal { seat, total } => {
                write!(f, "{seat:?} has {total} DON!! cards, expected {DON_TOTAL}")
            }
            TableError::NotAPermutation { seat } => {
                write!(
                    f,
                    "the hand, deck and Life aren't the cards {seat:?} holds in them"
                )
            }
        }
    }
}

impl std::error::Error for TableError {}

/// A game at this table. Knowledge follows each card's zone, as for any new table: the opponent
/// has seen nothing of a hand, so cards revealed earlier aren't known to it.
pub fn import_table(db: Arc<CardDb>, table: Table, seed: u64) -> Result<Game, TableError> {
    let Table {
        cards,
        don,
        turn,
        turn_player,
        step,
        counter_amount,
    } = table;
    let mut uids: Vec<Uid> = cards.iter().map(|c| c.uid).collect();
    uids.sort_unstable();
    if let Some(w) = uids.windows(2).find(|w| w[0] == w[1]) {
        return Err(TableError::DuplicateUid(w[0]));
    }
    let known = |uid: Uid| {
        uids.binary_search(&uid)
            .map(|_| ())
            .map_err(|_| TableError::UnknownUid(uid))
    };
    let step = match step {
        TableStep::Mulligan { seat } => Step::Mulligan { seat },
        TableStep::Main => Step::Main,
        TableStep::DeploySwap { card } => {
            known(card)?;
            Step::DeploySwap { card }
        }
        TableStep::AttackTarget { attacker } => {
            known(attacker)?;
            Step::AttackTarget { attacker }
        }
        TableStep::Blocker { attacker, target } => {
            known(attacker)?;
            known(target)?;
            Step::Blocker { attacker, target }
        }
        TableStep::Counter { attacker, defender } => {
            known(attacker)?;
            known(defender)?;
            Step::Counter { attacker, defender }
        }
    };

    let mut decks: Vec<Deck> = Vec::with_capacity(2);
    for seat in Seat::BOTH {
        let mut leaders = cards
            .iter()
            .filter(|c| c.owner == seat && c.zone == ZoneKind::Leader);
        let leader = leaders.next().ok_or(TableError::NoLeader(seat))?.card;
        if leaders.next().is_some() {
            return Err(TableError::TwoLeaders(seat));
        }
        decks.push(Deck {
            name: "imported".to_owned(),
            leader,
            cards: cards
                .iter()
                .filter(|c| c.owner == seat && c.zone != ZoneKind::Leader)
                .map(|c| c.card)
                .collect(),
        });
        let given: u32 = cards
            .iter()
            .filter(|c| c.owner == seat)
            .map(|c| u32::from(c.don))
            .sum();
        let d = don[seat.index()];
        let total = u32::from(d.deck) + u32::from(d.active) + u32::from(d.rested) + given;
        if total != u32::from(DON_TOTAL) {
            return Err(TableError::DonTotal { seat, total });
        }
    }
    let decks: [Deck; 2] = decks.try_into().expect("one deck per seat");

    let placed = cards
        .iter()
        .map(|c| Placed {
            uid: c.uid,
            card: c.card,
            owner: c.owner,
            zone: c.zone,
        })
        .collect();
    let mut g = Game::from_table(
        TableSetup {
            db,
            decks,
            don,
            rng: Rng::new(seed),
            turn,
            turn_player,
            step,
        },
        placed,
    );
    for c in &cards {
        let state = g.card_mut(c.uid);
        state.rested = c.rested;
        state.don = c.don;
        state.sick = c.sick;
        // The sim's table has `bSummonSick` only; the two differ just after a card that attacks
        // the turn it is played (`GainRush`), which no typed effect does yet.
        state.first_turn = c.sick;
        state.silenced = c.silenced;
        if c.zone == ZoneKind::Life && c.face_up {
            state.face_up = true;
            state.known = [Knowledge::FULL; 2];
        }
    }
    g.counter_amount = counter_amount;
    g.decision = g.decide();
    Ok(g)
}

/// Deals `seat`'s hidden cards the way a table that came from elsewhere has them: its hand, deck
/// and Life, each top or left first. Together they must be the cards the seat has in those three
/// areas now. For after a shuffle or a redraw: the engine's own shuffle uses its own random
/// numbers, so the cards it dealt aren't the ones the other side dealt. A card that changes area
/// is known as a card in its new area is: to its owner in a hand, to nobody in a deck or Life.
pub fn deal_hidden(
    g: &mut Game,
    seat: Seat,
    hand: &[Uid],
    deck: &[Uid],
    life: &[Uid],
) -> Result<(), TableError> {
    const HIDDEN: [ZoneKind; 3] = [ZoneKind::Hand, ZoneKind::Deck, ZoneKind::Life];
    let mut have: Vec<Uid> = HIDDEN
        .iter()
        .flat_map(|&z| g.zone_uids(seat, z))
        .copied()
        .collect();
    let mut want: Vec<Uid> = [hand, deck, life].concat();
    have.sort_unstable();
    want.sort_unstable();
    if have != want {
        return Err(TableError::NotAPermutation { seat });
    }
    for (zone, uids) in [
        (ZoneKind::Hand, hand),
        (ZoneKind::Deck, deck),
        (ZoneKind::Life, life),
    ] {
        for &uid in uids {
            if g.zone_uids(seat, zone).contains(&uid) {
                continue;
            }
            g.card_mut(uid).known = if zone == ZoneKind::Hand {
                let mut k = [Knowledge::NONE; 2];
                k[seat.index()] = Knowledge::FULL;
                k
            } else {
                [Knowledge::NONE; 2]
            };
        }
    }
    for (zone, uids) in [
        (ZoneKind::Hand, hand),
        (ZoneKind::Deck, deck),
        (ZoneKind::Life, life),
    ] {
        g.zones[seat.index()][zone.index()] = uids.to_vec();
    }
    g.decision = g.decide();
    Ok(())
}

/// The card data this game plays with.
pub fn card_db(g: &Game) -> &Arc<CardDb> {
    &g.db
}
