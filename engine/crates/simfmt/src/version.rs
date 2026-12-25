//! Recordings from before the bridge learned a field lack it. A record's version says which
//! fields to ignore on both sides before a recorded table is compared with the engine's.

use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordVersion {
    /// No `power_on_owners_turn`: attached DON!! were left out of field power. No `effect.targets`.
    V1,
    /// Has `power_on_owners_turn`, but hand cards have no `counter`.
    V2,
    /// Has both.
    V3,
}

/// The version a table's fields say. A table with no hand card says nothing about `counter`, so it
/// reads as V3, and normalising such a table is the same for V2 and V3.
pub fn state_version(state: &Value) -> RecordVersion {
    if state.get("power_on_owners_turn").is_none() {
        return RecordVersion::V1;
    }
    let mut hand = hand_cards(state).peekable();
    if hand.peek().is_some() && hand.any(|c| c.get("counter").is_none()) {
        RecordVersion::V2
    } else {
        RecordVersion::V3
    }
}

/// The version of a whole game, from its first table that shows it: one with no
/// `power_on_owners_turn`, or with a hand card.
pub fn record_version<'a>(states: impl IntoIterator<Item = &'a Value>) -> RecordVersion {
    states
        .into_iter()
        .find(|s| s.get("power_on_owners_turn").is_none() || hand_cards(s).next().is_some())
        .map_or(RecordVersion::V3, state_version)
}

fn hand_cards(state: &Value) -> impl Iterator<Item = &Value> {
    state["players"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|p| p["hand"].as_array().into_iter().flatten())
}

/// `state` with the differences of an old record taken out, so it compares with a table the
/// current engine exports. A V1 table gets the DON!! power the sim then left out (the same
/// correction as `imitation.py::correct_old_power`, which skips a table that has the field),
/// loses its effect targets, and every V1 or V2 hand card loses its `counter`.
pub fn normalize(state: &Value, v: RecordVersion) -> Value {
    let mut s = state.clone();
    // The DON!! cards are compared on their own (`don_cards_difference`), and the effect's targets
    // name no DON!! card: the engine's picks are kinds.
    if let Some(table) = s.as_object_mut() {
        table.remove("don_cards");
    }
    if let Some(targets) = s.get_mut("effect").and_then(|e| e.get_mut("targets")).and_then(Value::as_array_mut) {
        targets.retain(|t| !t.as_i64().is_some_and(crate::actions::is_don_number));
    }
    if v == RecordVersion::V1 {
        correct_old_power(&mut s);
        if let Some(effect) = s.get_mut("effect").and_then(Value::as_object_mut) {
            effect.remove("targets");
        }
    }
    if v != RecordVersion::V3 {
        for p in s["players"].as_array_mut().into_iter().flatten() {
            for c in p["hand"].as_array_mut().into_iter().flatten() {
                if let Some(c) = c.as_object_mut() {
                    c.remove("counter");
                }
            }
        }
    }
    s
}

/// DON!! count +1000 each for the turn player's cards only, and the sim before 2026-11-08 left
/// them out of every field card's power.
pub(crate) fn correct_old_power(s: &mut Value) {
    if s.get("power_on_owners_turn").and_then(Value::as_bool) == Some(true)
        || s.get("players").is_none()
    {
        return;
    }
    let turn_player = s["turn_player"].as_u64().unwrap_or(0) as usize;
    let p = &mut s["players"][turn_player];
    if !p["leader"].is_null() {
        add_don_power(&mut p["leader"]);
    }
    for c in p["characters"].as_array_mut().into_iter().flatten() {
        add_don_power(c);
    }
    s["power_on_owners_turn"] = true.into();
}

fn add_don_power(card: &mut Value) {
    let don = card["don"].as_i64().unwrap_or(0);
    card["power"] = (card["power"].as_i64().unwrap_or(0) + 1000 * don).into();
}
