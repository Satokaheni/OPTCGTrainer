//! Reviewer: game 955's situation in a `SimGame`, which plays the bridge's rules for both AI seats.
use optcg_cards::testing::set_db;
use optcg_core::testing::Scenario;
use optcg_core::Seat;
use optcg_simfmt::{SeatRules, SimGame};
use serde_json::Value;

const F: &str = "OP02-060";

fn step(s: &mut SimGame, want: impl Fn(&Value) -> bool) -> Value {
    let d = s.decision().expect("a decision");
    let a = d["actions"].as_array().unwrap();
    let i = a.iter().position(&want).unwrap_or_else(|| panic!("not offered: {a:?}"));
    println!("actor {} of {} plays {}", d["actor"], a.len(), a[i]);
    s.apply(i).expect("legal");
    a[i].clone()
}

#[test]
fn rv_a_cancelled_ability_comes_back_after_the_other_seat_acts() {
    let g = Scenario::new(set_db("1.46b"), ["ST38-001", "OP09-042"])
        .turn(3, Seat::P0)
        .deck(Seat::P0, &[F; 8]).deck(Seat::P1, &[F; 8])
        .life(Seat::P0, &[F; 2]).life(Seat::P1, &[F; 2])
        .don(Seat::P0, 10, 0, 0).don(Seat::P1, 10, 0, 0)
        .field(Seat::P0, &["OP14-093"]).field(Seat::P1, &[F, F, F])
        .hand(Seat::P0, &["OP09-058", F]).build();
    let mut s = SimGame::new(g, [SeatRules::new(true), SeatRules::new(true)]);
    let leader = |v: &Value| v["kind"] == "ability" && v["card"] == 1;
    step(&mut s, leader);
    step(&mut s, |v| v["button"] == "Cancel");
    step(&mut s, |v| v["kind"] != "deploy" && v["card"] == 10);
    let mut other = 0;
    for _ in 0..6 {
        let d = s.decision().unwrap();
        if d["state"]["effect"].is_null() { break; }
        other += usize::from(d["actor"] == 1);
        assert_eq!(d["actor"], 1, "only the other seat acts in the Event");
        step(&mut s, |_| true);
    }
    assert!(other > 0);
    let d = s.decision().unwrap();
    assert_eq!(d["actor"], 0);
    assert!(d["actions"].as_array().unwrap().iter().any(leader), "the bridge lists the Leader's ability again (game 955): {}", d["actions"]);
}
