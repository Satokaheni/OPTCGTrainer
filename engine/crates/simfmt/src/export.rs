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

pub fn export_state(g: &Game) -> Value {
    let shown = g.shown();
    let effect = g.effect().map(|e| {
        json!({
            "card": e.card,
            "step": e.step,
            "targets": e.targets,
        })
    });
    // The sim names its turn player only once the first turn starts.
    let turn_player = if g.turn() == 0 {
        0
    } else {
        g.turn_player().index()
    };
    let mut table = json!({
        "turn": sim_turn(g.turn()),
        "turn_player": turn_player,
        "actor": g.decision().actor.index(),
        "phase": g.phase().sim_name(),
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
