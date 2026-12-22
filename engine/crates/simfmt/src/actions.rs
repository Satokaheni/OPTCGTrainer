//! Actions as the bridge writes them (`GameAction.ToJson`).

use std::fmt;

use optcg_core::{Action, ButtonKind, DonSpot, Game, Seat, Uid, ZoneKind};
use serde_json::{Value, json};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TranslateError {
    /// A sim button the engine has no name for.
    UnknownButton(String),
    UnknownKind(String),
    Missing {
        kind: String,
        field: &'static str,
    },
    OutOfRange {
        field: &'static str,
        value: i64,
    },
    /// A click on a DON!! card in a recording that has no `don_cards` (a recording made before the
    /// bridge wrote them), or on a number the table doesn't list.
    DonWithoutTable(i64),
}

/// A click number from 10000 to 10099 is a DON!! card (`MakeMyDon`: `±(10000 + i)`), never a card
/// (cards are `±10·k` and Leaders `±1`) nor an effect-order handle (1,000,000 and up).
pub fn is_don_number(n: i64) -> bool {
    (10000..=10099).contains(&n.abs())
}

impl fmt::Display for TranslateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TranslateError::UnknownButton(b) => write!(f, "the engine has no button named {b}"),
            TranslateError::UnknownKind(k) => write!(f, "unknown action kind {k:?}"),
            TranslateError::Missing { kind, field } => write!(f, "a {kind} action has no {field}"),
            TranslateError::OutOfRange { field, value } => {
                write!(f, "{field} {value} is out of range")
            }
            TranslateError::DonWithoutTable(n) => write!(
                f,
                "the pick names DON!! card {n}, which the recording's table doesn't list (no don_cards)"
            ),
        }
    }
}

impl std::error::Error for TranslateError {}

/// The bridge's JSON for `a`: `kind` and, by kind, `button`, `choice`, `card` or `target`.
/// An effect-order pick carries its `1_000_000 + i` handle as its card, as in the table.
pub fn to_sim_action(g: &Game, a: &Action) -> Value {
    to_sim_action_with(g, a, None)
}

/// The kind of a DON!! pick in words, as the engine's own JSON writes it.
fn spot_json(spot: DonSpot) -> Value {
    match spot {
        DonSpot::Active { seat, held } => {
            json!({"kind": "click_don", "place": "active", "seat": seat.index(), "held": held})
        }
        DonSpot::Rested { seat, held } => {
            json!({"kind": "click_don", "place": "rested", "seat": seat.index(), "held": held})
        }
        DonSpot::Given(card) => json!({"kind": "click_don", "place": "given", "card": card}),
    }
}

fn entry_spot(seat_index: usize, d: &Value) -> Option<DonSpot> {
    let seat = if seat_index == 0 { Seat::P0 } else { Seat::P1 };
    let held = d["held"].as_bool().unwrap_or(false);
    Some(match d["on"].as_i64() {
        Some(on) => DonSpot::Given(Uid::try_from(on).ok()?),
        None if d["rested"].as_bool()? => DonSpot::Rested { seat, held },
        None => DonSpot::Active { seat, held },
    })
}

/// The spot of DON!! card `number` in a recorded table's `don_cards` (per seat, the cost area in
/// the sim's order, then those given: `{uid, rested, held, on}`).
pub fn don_spot_of(don_cards: &Value, number: i64) -> Option<DonSpot> {
    for (i, list) in don_cards.as_array()?.iter().enumerate() {
        for d in list.as_array()? {
            if d["uid"].as_i64() == Some(number) {
                return entry_spot(i, d);
            }
        }
    }
    None
}

/// The first DON!! card of a recorded table that is of the kind `spot`: the click that names it.
pub fn don_number_of(don_cards: &Value, spot: DonSpot) -> Option<i64> {
    for (i, list) in don_cards.as_array()?.iter().enumerate() {
        for d in list.as_array()? {
            if entry_spot(i, d) == Some(spot) {
                return d["uid"].as_i64();
            }
        }
    }
    None
}

/// `actions` with each click on a DON!! card named by the first DON!! card of its kind in
/// `don_cards`, and the clicks that then repeat dropped: the recording lists every DON!! card, the
/// engine one pick for each kind of them, so both are compared by kind.
pub fn canonical_don_clicks(actions: &[Value], don_cards: Option<&Value>) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::with_capacity(actions.len());
    for a in actions {
        let canonical = a["card"]
            .as_i64()
            .filter(|&n| a["kind"] == "click" && is_don_number(n))
            .and_then(|n| {
                let first = don_number_of(don_cards?, don_spot_of(don_cards?, n)?)?;
                Some(json!({"kind": "click", "card": first}))
            });
        let item = canonical.unwrap_or_else(|| a.clone());
        if !out.contains(&item) {
            out.push(item);
        }
    }
    out
}

/// [`to_sim_action`], naming a DON!! pick by the first DON!! card of its kind in `don_cards`, the
/// recorded table's list. Without a table, a DON!! pick is written in words (`click_don`).
pub fn to_sim_action_with(_g: &Game, a: &Action, don_cards: Option<&Value>) -> Value {
    match *a {
        Action::PickDon(spot) => match don_cards.and_then(|t| don_number_of(t, spot)) {
            Some(number) => json!({"kind": "click", "card": number}),
            None => spot_json(spot),
        },
        Action::Button { kind, choice } => {
            json!({"kind": "button", "button": kind.sim_name(), "choice": choice})
        }
        Action::Deploy(card) => json!({"kind": "deploy", "card": card}),
        Action::Activate { card, choice } => {
            json!({"kind": "ability", "choice": choice, "card": card})
        }
        Action::Attack(card) => json!({"kind": "attack", "card": card}),
        Action::AttachDon(target) => json!({"kind": "attach", "target": target}),
        Action::EndTurn => json!({"kind": "end_turn"}),
        Action::Pick(card) => json!({"kind": "click", "card": card}),
    }
}

pub fn from_sim_action(g: &Game, v: &Value) -> Result<Action, TranslateError> {
    from_sim_action_with(g, v, None)
}

/// [`from_sim_action`], reading a click on a DON!! card through the recorded table's `don_cards`.
pub fn from_sim_action_with(
    _g: &Game,
    v: &Value,
    don_cards: Option<&Value>,
) -> Result<Action, TranslateError> {
    let kind = v["kind"].as_str().unwrap_or_default();
    let int = |field: &'static str| -> Result<i64, TranslateError> {
        v[field].as_i64().ok_or_else(|| TranslateError::Missing {
            kind: kind.to_owned(),
            field,
        })
    };
    let uid = |field: &'static str| -> Result<Uid, TranslateError> {
        let n = int(field)?;
        Uid::try_from(n).map_err(|_| TranslateError::OutOfRange { field, value: n })
    };
    Ok(match kind {
        "button" => {
            let name = v["button"]
                .as_str()
                .ok_or_else(|| TranslateError::Missing {
                    kind: kind.to_owned(),
                    field: "button",
                })?;
            let n = int("choice")?;
            Action::Button {
                kind: ButtonKind::from_sim_name(name)
                    .ok_or_else(|| TranslateError::UnknownButton(name.to_owned()))?,
                choice: i8::try_from(n).map_err(|_| TranslateError::OutOfRange {
                    field: "choice",
                    value: n,
                })?,
            }
        }
        "deploy" => Action::Deploy(uid("card")?),
        "ability" => {
            let n = int("choice")?;
            Action::Activate {
                card: uid("card")?,
                choice: u8::try_from(n).map_err(|_| TranslateError::OutOfRange {
                    field: "choice",
                    value: n,
                })?,
            }
        }
        "attack" => Action::Attack(uid("card")?),
        "attach" => Action::AttachDon(uid("target")?),
        "end_turn" => Action::EndTurn,
        "click" => {
            let n = int("card")?;
            if is_don_number(n) {
                let spot = don_cards
                    .and_then(|t| don_spot_of(t, n))
                    .ok_or(TranslateError::DonWithoutTable(n))?;
                Action::PickDon(spot)
            } else {
                Action::Pick(uid("card")?)
            }
        }
        "click_don" => {
            let seat = match v["seat"].as_u64() {
                Some(1) => Seat::P1,
                _ => Seat::P0,
            };
            let held = v["held"].as_bool().unwrap_or(false);
            Action::PickDon(match v["place"].as_str() {
                Some("active") => DonSpot::Active { seat, held },
                Some("rested") => DonSpot::Rested { seat, held },
                Some("given") => DonSpot::Given(uid("card")?),
                _ => {
                    return Err(TranslateError::Missing {
                        kind: kind.to_owned(),
                        field: "place",
                    });
                }
            })
        }
        other => return Err(TranslateError::UnknownKind(other.to_owned())),
    })
}

/// `options` in the order the bridge lists a main phase: card by card (hand, Leader, Characters,
/// Stage), each card's Deploy, then Attack, then its abilities by number; then one DON!! attach
/// per Leader and Character; then End Turn. Every other decision keeps the engine's order, which
/// already lists its buttons before its cards the way the bridge does.
pub fn order_like_sim(g: &Game, options: &[Action]) -> Vec<Action> {
    let seat = g.decision().actor;
    let uids = |zones: &[ZoneKind]| -> Vec<Uid> {
        zones
            .iter()
            .flat_map(|&z| g.zone(seat, z))
            .map(|(uid, _)| uid)
            .collect()
    };
    let cards = uids(&[
        ZoneKind::Hand,
        ZoneKind::Leader,
        ZoneKind::Characters,
        ZoneKind::Stage,
    ]);
    let field = uids(&[ZoneKind::Leader, ZoneKind::Characters]);
    let place = |list: &[Uid], uid: Uid| list.iter().position(|&u| u == uid).unwrap_or(usize::MAX);
    let mut out = options.to_vec();
    out.sort_by_key(|a| match *a {
        Action::Deploy(c) => (0, place(&cards, c), 0, 0),
        Action::Attack(c) => (0, place(&cards, c), 1, 0),
        Action::Activate { card, choice } => (0, place(&cards, card), 2, choice),
        Action::AttachDon(t) => (1, place(&field, t), 0, 0),
        Action::EndTurn => (2, 0, 0, 0),
        Action::Button { .. } | Action::Pick(_) | Action::PickDon(_) => (3, 0, 0, 0),
    });
    out
}
