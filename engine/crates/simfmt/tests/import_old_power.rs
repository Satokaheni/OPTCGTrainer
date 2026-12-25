//! A table of the oldest recorder version (no `power_on_owners_turn`) lists the turn player's
//! field power without the attached DON!!. An imported game gives each card the power the sim then
//! meant, which is the one every later version lists; a table of a later version keeps its number.

mod common;

use common::*;
use optcg_core::{Seat, Uid};
use optcg_simfmt::{RecordVersion, import_table};
use serde_json::Value;

fn field_cards(t: &Value) -> Vec<(usize, Uid, i64, i64)> {
    let mut out = Vec::new();
    for (i, p) in t["players"].as_array().unwrap().iter().enumerate() {
        for c in std::iter::once(&p["leader"]).chain(p["characters"].as_array().unwrap()) {
            out.push((i, c["uid"].as_i64().unwrap() as Uid, c["power"].as_i64().unwrap(), c["don"].as_i64().unwrap_or(0)));
        }
    }
    out
}

/// Every importable table of every saved game of `version`: the imported power of each field card
/// is the table's, plus 1000 per attached DON!! for the turn player's cards when the table is V1.
fn check(version: RecordVersion) -> usize {
    let (mut cards, mut with_don) = (0, 0);
    for g in saved_games().iter().filter(|g| g.version == version) {
        for m in &g.moves {
            let s = &m["state"];
            let Ok(game) = import_table(db(), s, g.first, 1) else { continue };
            let turn_player = s["turn_player"].as_u64().unwrap() as usize;
            for (seat, uid, power, don) in field_cards(s) {
                let extra = if version == RecordVersion::V1 && seat == turn_player { 1000 * don } else { 0 };
                assert_eq!(i64::from(game.power(uid)), power + extra, "game {} {:?}: card {uid}", g.id, Seat::BOTH[seat]);
                cards += 1;
                with_don += usize::from(extra > 0);
            }
        }
    }
    if version == RecordVersion::V1 {
        assert!(with_don > 0, "no V1 table has a turn player's card with DON!! attached");
    }
    cards
}

#[test]
fn an_imported_v1_table_gets_the_power_with_the_attached_don() {
    assert!(check(RecordVersion::V1) > 100);
}

#[test]
fn an_imported_v2_or_v3_table_keeps_its_power() {
    assert!(check(RecordVersion::V2) > 100);
    assert!(check(RecordVersion::V3) > 100);
}
