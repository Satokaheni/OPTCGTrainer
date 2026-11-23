mod common;

use common::*;
use optcg_simfmt::{RecordVersion, normalize, state_version};
use serde_json::Value;

fn fixture() -> Vec<Value> {
    let path = optcg_cards::repo_path("engine/crates/simfmt/tests/fixtures/v1_power.json");
    serde_json::from_slice(&std::fs::read(path).expect("the fixture")).expect("JSON")
}

#[test]
fn versions_detected() {
    for g in saved_games() {
        let want = match g.id {
            1000000..=1000005 => RecordVersion::V1,
            1000006..=1000011 => RecordVersion::V2,
            _ => RecordVersion::V3,
        };
        assert_eq!(g.version, want, "game {}", g.id);
        assert_eq!(
            state_version(g.state(0)),
            want,
            "game {}'s first table",
            g.id
        );
    }
}

/// `power_on_owners_turn`'s presence alone separates V1; hand cards' `counter` separates V2 from V3.
#[test]
fn state_version_reads_the_fields() {
    let v3 = saved_games().last().unwrap().state(0).clone();
    assert_eq!(state_version(&v3), RecordVersion::V3);
    let mut v2 = normalize(&v3, RecordVersion::V2);
    assert_eq!(state_version(&v2), RecordVersion::V2);
    v2.as_object_mut().unwrap().remove("power_on_owners_turn");
    assert_eq!(state_version(&v2), RecordVersion::V1);
}

/// Review Focus 4: the DON!! power the sim left out of old records is put back exactly as
/// `imitation.py::correct_old_power` does it (the fixture is its output).
#[test]
fn normalize_v1_power_matches_correct_old_power() {
    let cases = fixture();
    assert_eq!(cases.len(), 20);
    let mut with_don = 0;
    for c in &cases {
        let got = normalize(&c["input"], RecordVersion::V1);
        if let Some(d) = first_diff(&got, &c["expected"]) {
            panic!("game {} step {}: {d}", c["game"], c["step"]);
        }
        with_don +=
            usize::from(c["input"] != c["expected"] && power_changed(&c["input"], &c["expected"]));
    }
    assert!(with_don >= 16, "{with_don} fixtures change a power");
}

fn power_changed(a: &Value, b: &Value) -> bool {
    (0..2).any(|p| {
        let cards = |v: &Value| {
            let mut c: Vec<Value> = v["players"][p]["characters"].as_array().unwrap().clone();
            c.push(v["players"][p]["leader"].clone());
            c.iter().map(|x| x["power"].clone()).collect::<Vec<_>>()
        };
        cards(a) != cards(b)
    })
}

/// The correction never hides a real power difference: it adds 1000 per DON!! on the turn player's
/// own cards and sets the flag, and changes nothing else.
#[test]
fn v1_correction_changes_only_the_turn_players_power_and_the_flag() {
    for c in fixture() {
        let (input, got) = (&c["input"], normalize(&c["input"], RecordVersion::V1));
        let tp = input["turn_player"].as_u64().unwrap() as usize;
        let mut undone = got.clone();
        undone
            .as_object_mut()
            .unwrap()
            .remove("power_on_owners_turn");
        let player = &mut undone["players"][tp];
        let leader = player["leader"].take();
        let unpower = |card: &mut Value| {
            let p = card["power"].as_i64().unwrap() - 1000 * card["don"].as_i64().unwrap();
            card["power"] = p.into();
        };
        let mut leader = leader;
        if !leader.is_null() {
            unpower(&mut leader);
        }
        player["leader"] = leader;
        for card in player["characters"].as_array_mut().unwrap() {
            unpower(card);
        }
        assert_eq!(&undone, input, "game {} step {}", c["game"], c["step"]);
    }
}

#[test]
fn normalize_drops_what_old_records_lack() {
    let v3 = saved_games().last().unwrap().state(0).clone();
    assert_eq!(normalize(&v3, RecordVersion::V3), v3);
    let v2 = normalize(&v3, RecordVersion::V2);
    assert!(v2["players"][0]["hand"][0].get("counter").is_none());
    assert_eq!(v2["players"][0]["deck"], v3["players"][0]["deck"]);
    // An effect's targets go for V1 only.
    let mut table = v3;
    table["effect"] = serde_json::json!({"card": 1, "step": 0, "targets": [20]});
    assert!(
        normalize(&table, RecordVersion::V1)["effect"]
            .get("targets")
            .is_none()
    );
    assert!(
        normalize(&table, RecordVersion::V2)["effect"]
            .get("targets")
            .is_some()
    );
    // An exported table already counts DON!! in power, so V1 normalising leaves it alone.
    assert_eq!(
        normalize(&table, RecordVersion::V1)["players"],
        normalize(&table, RecordVersion::V2)["players"]
    );
}
