//! Actions as the bridge writes them (`GameAction.ToJson`).

use std::fmt;

use optcg_core::{Action, ButtonKind, Game, Uid, ZoneKind};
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
        }
    }
}

impl std::error::Error for TranslateError {}

/// The bridge's JSON for `a`: `kind` and, by kind, `button`, `choice`, `card` or `target`.
/// An effect-order pick carries its `1_000_000 + i` handle as its card, as in the table.
pub fn to_sim_action(_g: &Game, a: &Action) -> Value {
    match *a {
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

pub fn from_sim_action(_g: &Game, v: &Value) -> Result<Action, TranslateError> {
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
        "click" => Action::Pick(uid("card")?),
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
        Action::Button { .. } | Action::Pick(_) => (3, 0, 0, 0),
    });
    out
}
