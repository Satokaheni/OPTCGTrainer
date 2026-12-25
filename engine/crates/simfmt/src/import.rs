//! A sim table as an engine game.

use std::fmt;
use std::sync::Arc;

use optcg_cards::CardDb;
use optcg_core::import::{
    Table, TableCard, TableError, TableStep, deal_hidden, import_table as build,
};
use optcg_core::state::DonCounts;
use optcg_core::{Event, Game, Phase, Seat, Uid, ZoneKind};
use serde_json::Value;

use crate::version::{RecordVersion, correct_old_power, state_version};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportError {
    /// A field the table should have is missing or the wrong kind. Names its path.
    Field(String),
    UnknownCard(String),
    /// A table the engine can't be built at: an effect is resolving or waiting, or it waits on a [Trigger]
    /// or a Deploy swap, which the table doesn't name the card for.
    Unsupported(String),
    Table(TableError),
    /// A resync the narrow rules refuse: the table is not what the redraw or the ordering allows.
    Resync(String),
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ImportError::Field(p) => write!(f, "the table has no usable {p}"),
            ImportError::UnknownCard(id) => {
                write!(f, "the table has card {id}, which the card data lacks")
            }
            ImportError::Unsupported(why) => write!(f, "can't import this table: {why}"),
            ImportError::Table(e) => write!(f, "{e}"),
            ImportError::Resync(why) => write!(f, "can't re-deal the hidden cards: {why}"),
        }
    }
}

impl std::error::Error for ImportError {}

impl From<TableError> for ImportError {
    fn from(e: TableError) -> ImportError {
        ImportError::Table(e)
    }
}

/// The first mulligan decision: the recorded uids, deck and Life order, hands and DON!!. `first`
/// is who goes first, which the table doesn't say before the first turn.
pub fn import_start(
    db: Arc<CardDb>,
    table: &Value,
    first: Seat,
    seed: u64,
) -> Result<Game, ImportError> {
    let at_start = table["phase"] == "Start_WaitOnMulliganChoice"
        && table["actor"] == first.index()
        && table["players"].as_array().is_some_and(|ps| {
            ps.iter()
                .all(|p| p["life"].as_array().is_some_and(Vec::is_empty))
        });
    if !at_start {
        return Err(ImportError::Unsupported(
            "import_start reads the first player's mulligan decision, before any Life is placed"
                .to_owned(),
        ));
    }
    import_table(db, table, first, seed)
}

/// A table in the middle of a game. Takes the tables with no effect resolving, at the main phase
/// or one step of a battle: the first mulligan, the main phase, the attack target, the block and
/// counter steps. What the table doesn't hold is left as a new game has it: no one has seen
/// the other's hand, and no once-per-turn effect has run.
pub fn import_table(
    db: Arc<CardDb>,
    table: &Value,
    first: Seat,
    seed: u64,
) -> Result<Game, ImportError> {
    // A table of the oldest recorder version lists the turn player's power without the attached
    // DON!!, and the power read below is what the card shows now.
    let corrected;
    let table = if state_version(table) == RecordVersion::V1 {
        let mut copy = table.clone();
        correct_old_power(&mut copy);
        corrected = copy;
        &corrected
    } else {
        table
    };
    let phase = table["phase"].as_str().ok_or_else(|| field("phase"))?;
    let players = table["players"]
        .as_array()
        .filter(|p| p.len() == 2)
        .ok_or_else(|| field("players"))?;
    let sim_turn = u32_of(&table["turn"], "turn")?;
    let sim_turn_player = seat_of(&table["turn_player"], "turn_player")?;
    let (turn, turn_player) = if sim_turn == 0 {
        (0, first)
    } else {
        (
            engine_turn(sim_turn, sim_turn_player, first),
            sim_turn_player,
        )
    };

    let mut cards = Vec::new();
    let mut don = [DonCounts {
        deck: 0,
        active: 0,
        rested: 0,
    }; 2];
    for (i, p) in players.iter().enumerate() {
        let owner = if i == 0 { Seat::P0 } else { Seat::P1 };
        let mut add = |path: &str, zone: ZoneKind, c: &Value| -> Result<(), ImportError> {
            cards.push(table_card(&db, path, owner, zone, c)?);
            Ok(())
        };
        if !p["leader"].is_null() {
            add(
                &format!("players[{i}].leader"),
                ZoneKind::Leader,
                &p["leader"],
            )?;
        }
        // The sim lists a deck and a Life pile bottom first, the engine top first.
        for (name, zone, bottom_first) in [
            ("characters", ZoneKind::Characters, false),
            ("stage", ZoneKind::Stage, false),
            ("hand", ZoneKind::Hand, false),
            ("life", ZoneKind::Life, true),
            ("trash", ZoneKind::Trash, false),
            ("deck", ZoneKind::Deck, true),
        ] {
            let list = p[name]
                .as_array()
                .ok_or_else(|| field(&format!("players[{i}].{name}")))?;
            let mut items: Vec<&Value> = list.iter().collect();
            if bottom_first {
                items.reverse();
            }
            for (n, c) in items.into_iter().enumerate() {
                add(&format!("players[{i}].{name}[{n}]"), zone, c)?;
            }
        }
        don[i] = DonCounts {
            deck: u8_of(&p["don_deck"], "don_deck")?,
            active: u8_of(&p["don_active"], "don_active")?,
            rested: u8_of(&p["don_rested"], "don_rested")?,
        };
    }

    if !table["effect"].is_null() {
        return Err(ImportError::Unsupported(
            "an effect is resolving".to_owned(),
        ));
    }
    // No effect is resolving, but the sim lists cards it shows or effects waiting to be chosen.
    if table["shown"].as_array().is_some_and(|s| !s.is_empty())
        || table["action_choices"]
            .as_array()
            .is_some_and(|s| !s.is_empty())
    {
        return Err(ImportError::Unsupported(
            "an effect is waiting (the table lists shown cards or effects to choose from)"
                .to_owned(),
        ));
    }
    let table_uid = |key: &'static str| uid_of(&table[key], key);
    let step = match phase {
        "Start_WaitOnMulliganChoice" => {
            let seat = seat_of(&table["actor"], "actor")?;
            if seat != first {
                return Err(ImportError::Unsupported(
                    "the second player's mulligan, when the first player's Life is already placed"
                        .to_owned(),
                ));
            }
            TableStep::Mulligan { seat }
        }
        "PlayerTurn_Action" => TableStep::Main,
        "Attack_SelectingTarget" => TableStep::AttackTarget {
            attacker: table_uid("attacker")?,
        },
        "Attack_WaitOnBlocker" => TableStep::Blocker {
            attacker: table_uid("attacker")?,
            target: table_uid("defender")?,
        },
        "Attack_WaitOnCounters" => TableStep::Counter {
            attacker: table_uid("attacker")?,
            defender: table_uid("defender")?,
        },
        other => return Err(ImportError::Unsupported(format!("the {other} step"))),
    };
    let counter_amount = i32::try_from(
        table["counter_amount"]
            .as_i64()
            .ok_or_else(|| field("counter_amount"))?,
    )
    .map_err(|_| field("counter_amount"))?;
    let mut g = build(
        db,
        Table {
            cards,
            don,
            turn,
            turn_player,
            step,
            counter_amount,
        },
        seed,
    )?;
    // What changed a card's cost or power this turn isn't in the table, only the number it shows.
    // Every cost of both seats is set before the first power is read: a passive reads the costs
    // of either side.
    for p in players {
        for c in p["characters"].as_array().into_iter().flatten() {
            let shown = c["cost"].as_i64().and_then(|n| i8::try_from(n).ok());
            if let (Ok(uid), Some(shown)) = (uid_of(&c["uid"], "uid"), shown) {
                g.match_shown_cost(uid, shown);
            }
        }
    }
    for p in players {
        for c in std::iter::once(&p["leader"]).chain(p["characters"].as_array().into_iter().flatten()) {
            let shown = c["power"].as_i64().and_then(|n| i32::try_from(n).ok());
            if let (Ok(uid), Some(shown)) = (uid_of(&c["uid"], "uid"), shown) {
                g.match_shown_power(uid, shown);
            }
        }
    }
    Ok(g)
}

/// After `seat` redrew its opening hand, deals that seat the cards the sim dealt it, as the very next
/// recorded table has them. The engine's own shuffle used its own random numbers, so its redraw dealt
/// other cards. `events` are what applying the redraw gave: without `Mulligan { seat, redrew: true }`
/// in them this refuses, and so it does unless the table has exactly the cards the engine has in
/// that seat's hand, deck and Life. The other seat's hand, deck and Life must already be what the
/// table says. The caller must pass the table of the next decision, with no move made in between.
///
/// The sim places Life as soon as a player's mulligan is answered, the engine after both are (D004).
/// So before the first turn a table's Life is read as the top of the deck, as it was placed from
/// there, and the engine places it itself.
pub fn resync_after_redraw(
    g: &mut Game,
    table: &Value,
    seat: Seat,
    events: &[Event],
) -> Result<(), ImportError> {
    if !events
        .iter()
        .any(|e| matches!(e, Event::Mulligan { seat: s, redrew: true } if *s == seat))
    {
        return Err(resync(format!("{seat:?} did not redraw")));
    }
    let opening = g.turn() <= 1
        && Seat::BOTH.iter().all(|&s| {
            [ZoneKind::Characters, ZoneKind::Stage, ZoneKind::Trash]
                .iter()
                .all(|&z| g.zone(s, z).is_empty())
        });
    if !opening {
        return Err(resync("a redraw is answered before any card is played".to_owned()));
    }
    let other = seat.other();
    let lists = hidden_lists(table, other)?;
    for (zone, want) in [
        (ZoneKind::Hand, &lists.hand),
        (ZoneKind::Deck, &lists.deck),
        (ZoneKind::Life, &lists.life),
    ] {
        if uids_of(g, other, zone) != *want {
            return Err(resync(format!(
                "{other:?}'s {zone:?} differs from the table, and {other:?} did not redraw"
            )));
        }
    }
    let mine = hidden_lists(table, seat)?;
    let at_start = g.phase() == Phase::Mulligan && g.zone(seat, ZoneKind::Life).is_empty();
    let (deck, life) = if at_start {
        // The first card placed lies at the bottom of Life and came off the top of the deck.
        let placed: Vec<Uid> = mine.life.iter().rev().copied().collect();
        ([placed, mine.deck.clone()].concat(), Vec::new())
    } else {
        (mine.deck.clone(), mine.life.clone())
    };
    deal_hidden(g, seat, &mine.hand, &deck, &life)?;
    Ok(())
}

/// For D003: the cards `placed` went to the bottom of `seat`'s deck, and the next recorded table has
/// them in another order than the engine laid out. Moves only those cards among the places they
/// hold. Every other deck position, and the hand and Life of both seats, must already be the table's.
pub fn resync_deck_order(
    g: &mut Game,
    table: &Value,
    seat: Seat,
    placed: &[Uid],
) -> Result<(), ImportError> {
    for s in Seat::BOTH {
        let lists = hidden_lists(table, s)?;
        for (zone, want) in [(ZoneKind::Hand, &lists.hand), (ZoneKind::Life, &lists.life)] {
            if uids_of(g, s, zone) != *want {
                return Err(resync(format!("{s:?}'s {zone:?} differs from the table")));
            }
        }
        if s != seat && uids_of(g, s, ZoneKind::Deck) != lists.deck {
            return Err(resync(format!("{s:?}'s deck differs from the table")));
        }
    }
    let want = hidden_lists(table, seat)?.deck;
    let have = uids_of(g, seat, ZoneKind::Deck);
    if have.len() != want.len() {
        return Err(resync("the deck has another number of cards".to_owned()));
    }
    let same_places = have
        .iter()
        .zip(&want)
        .all(|(h, w)| h == w || (placed.contains(h) && placed.contains(w)));
    let sorted = |v: &[Uid]| {
        let mut v = v.to_vec();
        v.sort_unstable();
        v
    };
    if !same_places || sorted(&have) != sorted(&want) {
        return Err(resync(
            "the deck differs from the table in more than the order of the placed cards".to_owned(),
        ));
    }
    let hand = uids_of(g, seat, ZoneKind::Hand);
    let life = uids_of(g, seat, ZoneKind::Life);
    deal_hidden(g, seat, &hand, &want, &life)?;
    Ok(())
}

fn resync(why: String) -> ImportError {
    ImportError::Resync(why)
}

fn uids_of(g: &Game, seat: Seat, zone: ZoneKind) -> Vec<Uid> {
    g.zone(seat, zone).into_iter().map(|(u, _)| u).collect()
}

/// A seat's hidden areas as the table lists them, each top or left first.
struct Hidden {
    hand: Vec<Uid>,
    deck: Vec<Uid>,
    life: Vec<Uid>,
}

fn hidden_lists(table: &Value, seat: Seat) -> Result<Hidden, ImportError> {
    let i = seat.index();
    let p = table["players"]
        .as_array()
        .filter(|p| p.len() == 2)
        .map(|p| &p[i])
        .ok_or_else(|| field("players"))?;
    let uids = |name: &str| -> Result<Vec<Uid>, ImportError> {
        p[name]
            .as_array()
            .ok_or_else(|| field(&format!("players[{i}].{name}")))?
            .iter()
            .map(|c| uid_of(&c["uid"], &format!("players[{i}].{name}.uid")))
            .collect()
    };
    // The sim lists a deck and a Life pile bottom first, the engine top first.
    let mut deck = uids("deck")?;
    deck.reverse();
    let mut life = uids("life")?;
    life.reverse();
    Ok(Hidden {
        hand: uids("hand")?,
        deck,
        life,
    })
}

/// The engine counts every player turn, the sim counts rounds. The first player's turn in a round
/// comes first.
pub fn engine_turn(sim_turn: u32, turn_player: Seat, first: Seat) -> u32 {
    if sim_turn == 0 {
        0
    } else {
        2 * sim_turn - u32::from(turn_player == first)
    }
}

fn table_card(
    db: &CardDb,
    path: &str,
    owner: Seat,
    zone: ZoneKind,
    c: &Value,
) -> Result<TableCard, ImportError> {
    let id = c["id"]
        .as_str()
        .ok_or_else(|| field(&format!("{path}.id")))?;
    let flag = |key: &str| {
        c[key]
            .as_bool()
            .ok_or_else(|| field(&format!("{path}.{key}")))
    };
    Ok(TableCard {
        uid: uid_of(&c["uid"], &format!("{path}.uid"))?,
        card: db
            .idx(id)
            .ok_or_else(|| ImportError::UnknownCard(id.to_owned()))?,
        owner,
        zone,
        rested: flag("rested")?,
        face_up: flag("face_up")?,
        don: u8_of(&c["don"], &format!("{path}.don"))?,
        sick: flag("sick")?,
        silenced: flag("silenced")?,
    })
}

fn field(path: &str) -> ImportError {
    ImportError::Field(path.to_owned())
}

fn uid_of(v: &Value, path: &str) -> Result<Uid, ImportError> {
    v.as_i64()
        .and_then(|n| Uid::try_from(n).ok())
        .ok_or_else(|| field(path))
}

fn u8_of(v: &Value, path: &str) -> Result<u8, ImportError> {
    v.as_u64()
        .and_then(|n| u8::try_from(n).ok())
        .ok_or_else(|| field(path))
}

fn u32_of(v: &Value, path: &str) -> Result<u32, ImportError> {
    v.as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| field(path))
}

fn seat_of(v: &Value, path: &str) -> Result<Seat, ImportError> {
    match v.as_u64() {
        Some(0) => Ok(Seat::P0),
        Some(1) => Ok(Seat::P1),
        _ => Err(field(path)),
    }
}
