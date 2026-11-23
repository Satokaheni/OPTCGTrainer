//! What the recordings lack: moves a recorded game's player made that no recorded decision lists.
//! Zach's DON!! attaches by dragging are the common one. They are found in the log, and, failing
//! that, by searching.

use std::collections::{BTreeMap, HashSet, VecDeque};

use optcg_core::{Action, Game, Uid, ZoneKind};
use optcg_simfmt::{RecordVersion, normalize};
use serde_json::Value;

const DON_COST_AREA: &str = "5";
const DON_ATTACHED: &str = "9";
/// A Leader's slot as the parent of attached DON!! in the log (`EncodeDonEquippedSlot`).
const LEADER_PARENT: usize = 99;

/// The DON!! the sim gave to a card that the engine's own lines don't account for. Each of the sim's
/// DON!! records "from the cost area to attached" names the card by its slot: the Leader, or the
/// Character in that place. `engine_lines` are what the engine wrote for the moves it made itself
/// since the last decision, so a recorded attach the engine already made is not a gap.
pub fn from_log(g: &Game, log: &[String], engine_lines: &[String]) -> Vec<Action> {
    let recorded = attach_records(log);
    let mut have: BTreeMap<(usize, usize), i64> = BTreeMap::new();
    for key in attach_records(engine_lines) {
        *have.entry(key).or_default() += 1;
    }
    let mut out = Vec::new();
    for key in recorded {
        let n = have.entry(key).or_default();
        if *n > 0 {
            *n -= 1;
            continue;
        }
        let (seat, parent) = key;
        let target: Option<Uid> = if parent == LEADER_PARENT {
            g.zone(optcg_core::Seat::BOTH[seat], ZoneKind::Leader)
                .first()
                .map(|&(u, _)| u)
        } else {
            g.zone(optcg_core::Seat::BOTH[seat], ZoneKind::Characters)
                .get(parent)
                .map(|&(u, _)| u)
        };
        if let Some(uid) = target {
            out.push(Action::AttachDon(uid));
        }
    }
    out
}

/// The `(seat, parent slot)` of each record of a DON!! going from the cost area to a card.
fn attach_records(lines: &[String]) -> Vec<(usize, usize)> {
    lines
        .iter()
        .filter(|l| l.starts_with("RZ1|"))
        .filter_map(|l| {
            let f: Vec<&str> = l.split('|').collect();
            let numbered = f
                .get(1)
                .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()));
            if f.len() < 13
                || !numbered
                || f[3] != "Don"
                || f[4] != DON_COST_AREA
                || f[6] != DON_ATTACHED
            {
                return None;
            }
            let owner: usize = f[2].parse().ok()?;
            let slot: usize = f[7].parse().ok()?;
            (owner == 1 || owner == 2).then_some((owner - 1, slot / 100))
        })
        .collect()
}

fn fingerprint(table: &Value) -> u64 {
    table
        .to_string()
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        })
}

/// The shortest run of legal moves from `g` to a table that is `target`, comparing the tables as
/// `normalize` leaves them, and, with `off_field_sick_left_out` (D015), without the sick mark of
/// cards off the field. Breadth first, at most `max_depth` moves and `max_nodes` positions.
pub fn search(
    g: &Game,
    target: &Value,
    version: RecordVersion,
    max_depth: usize,
    max_nodes: usize,
    off_field_sick_left_out: bool,
) -> Option<Vec<Action>> {
    let want = normalize(target, version);
    let key = |g: &Game| crate::replay::engine_table(g, target, version);
    let mut seen = HashSet::from([fingerprint(&key(g))]);
    let mut queue: VecDeque<(Game, Vec<Action>)> = VecDeque::from([(g.clone(), Vec::new())]);
    let mut nodes = 0;
    while let Some((game, path)) = queue.pop_front() {
        if path.len() >= max_depth || game.outcome().is_some() {
            continue;
        }
        for a in game.decision().options.clone() {
            if nodes >= max_nodes {
                return None;
            }
            nodes += 1;
            let mut next = game.clone();
            if next.apply(&a).is_err() {
                continue;
            }
            let table = key(&next);
            let mut found = path.clone();
            found.push(a);
            let reached = if off_field_sick_left_out {
                crate::differences::with_recorded_off_field_sick(&want, &table) == want
            } else {
                table == want
            };
            if reached {
                return Some(found);
            }
            if seen.insert(fingerprint(&table)) {
                queue.push_back((next, found));
            }
        }
    }
    None
}
