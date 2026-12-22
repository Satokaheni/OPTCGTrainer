//! The shape of a recorded decision inside an old effect, as `bridge/OldFormat.cs` and the bridge's
//! driver write it. One place for every test of the replay of old cards, so that the tests and the
//! recorder can't drift apart: `the_log_line_is_the_one_oldformat_cs_writes` reads the recorder's
//! source.
//!
//! What the bridge writes, from the sim's own state:
//! - `state.effect.card` names the card whose effect asks, with `step` 0, and the table is the sim's:
//!   nothing of the price is paid (an Event or a [Trigger] card is still in the hand, DON!! unrested,
//!   an ability's card active), `shown` holds cards;
//! - `actions` lists the buttons by the sim's names and every offered card as a click, a DON!! as a
//!   click on `10000 + i` (seat 0) or `-(10000 + i)` (seat 1);
//! - `forced` is set when only one option is listed;
//! - `log` ends with one `[optcg old]` line;
//! - after a free Cancel of an ability the bridge doesn't list that ability until something else
//!   happens (`GameDriver.TrackCancelledAbility`).
#![allow(dead_code)]

use optcg_conform::load::RecordedMove;
use optcg_core::{Action, Game, Seat, Uid};
use optcg_simfmt::to_sim_action;
use serde_json::{Value, json};

use super::move_of;

/// The line `OldFormat.Note` writes, with the cards offered as the bridge numbers them.
pub fn log_line(id: &str, action: u32, cards: &[i64], buttons: &[&str]) -> String {
    let cards_text: Vec<String> = cards.iter().map(i64::to_string).collect();
    format!("[optcg old] {id} action {action}: {} cards offered ({}); buttons {}", cards.len(), cards_text.join(" "), buttons.join(","))
}

/// The same line as C# writes it, which `OldFormat.cs` must contain.
pub const LOG_LINE_IN_CS: &str = r#"[optcg old] {id} action {aca.iChoiceAction}: {cards.Count} cards offered ({string.Join(" ", cards)}); buttons {string.Join(",", buttons)}"#;

/// The click number of a seat's `i`-th DON!! card (`MakeMyDon`).
pub fn don_number(seat: Seat, i: i64) -> i64 {
    if seat == Seat::P0 { 10_000 + i } else { -(10_000 + i) }
}

pub fn button(name: &str) -> Value {
    json!({"kind": "button", "button": name, "choice": -1})
}

pub fn click(card: i64) -> Value {
    json!({"kind": "click", "card": card})
}

/// The engine's own decision, with its pick, as a recorded move.
pub fn engine_move(g: &Game, a: &Action) -> RecordedMove {
    let mut m = move_of(g, 0, &[], 0);
    let want = to_sim_action(g, a);
    m.chosen = m.actions.iter().position(|x| *x == want).unwrap_or_else(|| panic!("{want} is not in {:?}", m.actions));
    m
}

/// A question of the sim inside the old effect `action` of the card `source` (`id`): `pre` is the
/// sim's table there (the engine's table before the move that started the effect), `options` what
/// the bridge lists, `chosen` the index of the pick.
pub fn ask(pre: &Value, seat: Seat, source: Uid, id: &str, action: u32, options: Vec<Value>, chosen: usize) -> RecordedMove {
    let mut state = pre.clone();
    state["effect"] = json!({"card": source, "step": 0, "targets": []});
    let cards: Vec<i64> = options.iter().filter(|a| a["kind"] == "click").filter_map(|a| a["card"].as_i64()).collect();
    let buttons: Vec<String> = options.iter().filter(|a| a["kind"] == "button").filter_map(|a| a["button"].as_str().map(str::to_owned)).collect();
    let names: Vec<&str> = buttons.iter().map(String::as_str).collect();
    RecordedMove {
        by: "synthetic".into(),
        step: 0,
        actor: seat,
        state,
        log: vec![log_line(id, action, &cards, &names)],
        forced: options.len() == 1,
        actions: options,
        chosen,
        last_noop: None,
    }
}

/// A main-phase decision from which the bridge has taken a cancelled ability.
pub fn without_ability(mut m: RecordedMove, g: &Game, ability: &Action) -> RecordedMove {
    let gone = to_sim_action(g, ability);
    let keep = m.actions[m.chosen].clone();
    m.actions.retain(|x| *x != gone);
    m.chosen = m.actions.iter().position(|x| *x == keep).expect("the pick is not the ability");
    m
}

/// The table inside the effect of a [Trigger] card: the sim has it in the hand, in no other place.
pub fn trigger_in_hand(mut state: Value, seat: Seat, uid: Uid, id: &str) -> Value {
    for zone in ["trash", "life"] {
        if let Some(a) = state["players"][seat.index()][zone].as_array_mut() {
            a.retain(|c| c["uid"] != uid);
        }
    }
    if let Some(h) = state["players"][seat.index()]["hand"].as_array_mut()
        && !h.iter().any(|c| c["uid"] == uid)
    {
        h.push(json!({"uid": uid, "id": id}));
    }
    state
}
