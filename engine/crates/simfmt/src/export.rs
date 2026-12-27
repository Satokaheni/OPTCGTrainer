//! A game as the sim's `StateWriter` writes it: the whole table, hidden cards included.

use optcg_core::effects::ORDER_BASE;
use optcg_core::import::card_db;
use optcg_core::{Game, Seat, Uid, ZoneKind};
use serde_json::{Value, json};

/// The sim counts rounds: both players' turns are turn 1, then both are turn 2. The engine counts
/// every player turn. Turn 0 is before the first turn, in both.
pub fn sim_turn(engine_turn: u32) -> u32 {
    engine_turn.div_ceil(2)
}

/// The seat the sim names as turn player: seat 0 until the first turn starts.
pub fn sim_turn_player(g: &Game) -> Seat {
    if g.turn() == 0 { Seat::P0 } else { g.turn_player() }
}

pub fn export_state(g: &Game) -> Value {
    let shown = g.shown();
    let effect = g.effect().map(|e| {
        if e.question {
            json!({ "card": null, "step": 0, "targets": [e.card] })
        } else {
            json!({
                "card": e.card,
                "step": e.step,
                "targets": e.targets,
            })
        }
    });
    let mut table = json!({
        "turn": sim_turn(g.turn()),
        "turn_player": sim_turn_player(g).index(),
        "actor": g.decision().actor.index(),
        "phase": g.sim_phase_name(),
        "counter_amount": g.view(Seat::P0).counter_amount,
        "power_on_owners_turn": true,
        "effect": effect,
        "attacker": g.attacker(),
        "defender": g.defender(),
        "shown": shown.iter().map(|&uid| card(g, uid, false, true)).collect::<Vec<_>>(),
        "action_choices": action_choices(g),
        "players": [player(g, Seat::P0, shown), player(g, Seat::P1, shown)],
    });
    // The bridge writes these only while the cards looked at are being put back.
    if let Some(put_back) = g.put_back_table() {
        table["placed"] = json!(put_back.placed);
        table["to_top"] = json!(put_back.to_top);
    }
    table
}

fn action_choices(g: &Game) -> Vec<Value> {
    g.action_choices()
        .into_iter()
        .enumerate()
        .map(|(i, source)| {
            let mut v = fresh_card(g, source);
            v["uid"] = json!(ORDER_BASE + i as Uid);
            v
        })
        .collect()
}

fn player(g: &Game, seat: Seat, shown: &[Uid]) -> Value {
    let uids =
        |z: ZoneKind| -> Vec<Uid> { g.zone(seat, z).into_iter().map(|(uid, _)| uid).collect() };
    let cards = |z: ZoneKind, on_field: bool| -> Vec<Value> {
        uids(z)
            .into_iter()
            .map(|uid| {
                let face_up = g.card(uid).face_up || shown.contains(&uid);
                card(g, uid, on_field, face_up)
            })
            .collect()
    };
    // The sim lists a deck and a Life pile from the bottom card up.
    let bottom_first = |z: ZoneKind| -> Vec<Value> {
        let mut v = cards(z, false);
        v.reverse();
        v
    };
    let hand: Vec<Value> = uids(ZoneKind::Hand)
        .into_iter()
        .map(|uid| {
            let mut v = card(g, uid, false, true);
            v["counter"] = json!(g.hand_counter(uid));
            v
        })
        .collect();
    let don = g.don(seat);
    json!({
        "leader": cards(ZoneKind::Leader, true).into_iter().next(),
        "characters": cards(ZoneKind::Characters, true),
        "stage": cards(ZoneKind::Stage, true),
        "hand": hand,
        "life": bottom_first(ZoneKind::Life),
        "trash": cards(ZoneKind::Trash, false),
        "deck": bottom_first(ZoneKind::Deck),
        "don_deck": don.deck,
        "don_active": don.active,
        "don_rested": don.rested,
    })
}

/// One card. The sim reads a field card's power and cost as they stand now and keeps the printed
/// ones for cards in any other area.
fn card(g: &Game, uid: Uid, on_field: bool, face_up: bool) -> Value {
    let c = g.card(uid);
    let def = card_db(g).def(c.card);
    let (power, cost) = if on_field {
        (g.power(uid), i32::from(g.cost(uid)))
    } else {
        (def.power, i32::from(def.cost))
    };
    json!({
        "uid": uid,
        "id": def.id,
        "power": power,
        "cost": cost,
        "rested": c.rested,
        "face_up": face_up,
        "don": c.don,
        "sick": c.sick,
        "silenced": c.silenced,
    })
}

/// A waiting effect's card as the sim lists it: a new copy of the card, printed power and cost,
/// active, with no DON!!, whatever state the card it stands for is in (`bridge/Engine.cs`).
fn fresh_card(g: &Game, uid: Uid) -> Value {
    let def = card_db(g).def(g.card(uid).card);
    json!({
        "uid": uid,
        "id": def.id,
        "power": def.power,
        "cost": i32::from(def.cost),
        "rested": false,
        "face_up": true,
        "don": 0,
        "sick": false,
        "silenced": false,
    })
}

/// The first difference between a recorded table's `don_cards` (per seat the cost area in the sim's
/// order, then the DON!! given to a card: `{uid, rested, held, on}`) and the game's DON!!: per seat
/// the active and rested ones, how many of each are held, and how many are given to each Leader or
/// Character. `None` when they agree.
///
/// A list that can't be read is a difference that names what is wrong: it isn't two lists, an entry
/// has no readable `uid`, `rested`, `held` or `on`, a number is there twice, or a number is none of the
/// seat's DON!! cards (a seat's ten are `10000` to `10009`, negative for seat 1).
pub fn don_cards_difference(g: &Game, don_cards: &Value) -> Option<String> {
    if let Some(unreadable) = unreadable_don_cards(don_cards) {
        return Some(unreadable);
    }
    let lists = don_cards.as_array()?;
    for seat in Seat::BOTH {
        let list = lists[seat.index()].as_array()?;
        let cost = || list.iter().filter(|d| d["on"].is_null());
        let count = |rested: bool, held: bool| {
            cost()
                .filter(|d| d["rested"].as_bool() == Some(rested) && (!held || d["held"].as_bool() == Some(true)))
                .count()
        };
        let (don, held) = (g.don(seat), g.held_don(seat));
        let want = [count(false, false), count(true, false), count(false, true), count(true, true)];
        let have = [
            usize::from(don.active),
            usize::from(don.rested),
            usize::from(held.active),
            usize::from(held.rested),
        ];
        if want != have {
            return Some(format!(
                "seat {}: the table has active, rested, held active, held rested {want:?}, the engine {have:?}",
                seat.index()
            ));
        }
        let mut given = std::collections::BTreeMap::<i64, usize>::new();
        for d in list.iter().filter(|d| !d["on"].is_null()) {
            *given.entry(d["on"].as_i64()?).or_default() += 1;
        }
        let holders: std::collections::BTreeMap<i64, usize> = [ZoneKind::Leader, ZoneKind::Characters]
            .into_iter()
            .flat_map(|z| g.zone(seat, z))
            .map(|(uid, _)| (i64::from(uid), usize::from(g.card(uid).don)))
            .filter(|&(_, n)| n > 0)
            .collect();
        if given != holders {
            return Some(format!(
                "seat {}: DON!! given to cards {given:?} in the table, {holders:?} in the engine",
                seat.index()
            ));
        }
    }
    None
}

/// What is wrong with a recorded `don_cards`, or `None` when every entry reads.
fn unreadable_don_cards(don_cards: &Value) -> Option<String> {
    let Some(lists) = don_cards.as_array().filter(|l| l.len() == 2) else {
        return Some(format!("don_cards is not a list of two lists, one per seat: {don_cards}"));
    };
    let mut seen = std::collections::BTreeSet::new();
    for (seat, list) in lists.iter().enumerate() {
        let Some(list) = list.as_array() else {
            return Some(format!("don_cards of seat {seat} is not a list: {list}"));
        };
        for entry in list {
            let Some(uid) = entry["uid"].as_i64() else {
                return Some(format!("seat {seat}: a DON!! entry has no readable number: {entry}"));
            };
            let (low, high) = if seat == 0 { (10000, 10009) } else { (-10009, -10000) };
            if !(low..=high).contains(&uid) {
                return Some(format!("seat {seat}: DON!! number {uid} is none of its DON!! cards ({low} to {high}): {entry}"));
            }
            if !seen.insert(uid) {
                return Some(format!("seat {seat}: DON!! number {uid} is there twice"));
            }
            for key in ["rested", "held"] {
                if !entry[key].is_boolean() {
                    return Some(format!("seat {seat}: DON!! {uid} has no readable `{key}`: {entry}"));
                }
            }
            if entry.get("on").is_none_or(|on| !(on.is_null() || on.is_i64())) {
                return Some(format!("seat {seat}: DON!! {uid} has no readable `on` (null, or the card it is given to): {entry}"));
            }
        }
    }
    None
}
