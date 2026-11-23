//! While a put-back of the cards looked at is arranging, the table says how many are placed and
//! whether the group goes on top, as the bridge writes it (`bridge/StateWriter.cs`). Otherwise
//! neither key is there.

use optcg_cards::testing::real_db;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Action, ButtonKind, Game, Seat, Uid, ZoneKind};
use optcg_simfmt::export_state;
use serde_json::json;

const FILLER: &str = "OP02-060";

fn act(g: &mut Game, a: Action) {
    g.apply(&a)
        .unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
}

fn deck(g: &Game) -> Vec<Uid> {
    g.zone(Seat::P0, ZoneKind::Deck)
        .into_iter()
        .map(|(u, _)| u)
        .collect()
}

fn ids(t: &serde_json::Value) -> Vec<String> {
    t["shown"]
        .as_array()
        .expect("shown")
        .iter()
        .map(|c| c["uid"].to_string())
        .collect()
}

#[test]
fn an_arranging_put_back_writes_placed_and_to_top() {
    let mut g = Scenario::new(real_db(), ["OP09-042", "OP17-039"])
        .turn(3, Seat::P0)
        .deck(Seat::P0, &[FILLER; 8])
        .deck(Seat::P1, &[FILLER; 8])
        .hand(Seat::P0, &["OP09-056"])
        .deck(
            Seat::P0,
            &[
                FILLER, "OP02-053", "OP16-056", "EB05-021", FILLER, FILLER, FILLER,
            ],
        )
        .don(Seat::P0, 10, 0, 0)
        .build();
    let look = deck(&g);
    let t = export_state(&g);
    assert!(
        t.get("placed").is_none() && t.get("to_top").is_none(),
        "no put-back yet"
    );

    let mr3 = uid(&g, Seat::P0, ZoneKind::Hand, "OP09-056");
    act(&mut g, Action::Deploy(mr3));
    act(&mut g, Action::Pick(look[3]));
    let t = export_state(&g);
    assert_eq!((&t["placed"], &t["to_top"]), (&json!(0), &json!(false)));

    act(&mut g, Action::Pick(look[1]));
    let t = export_state(&g);
    assert_eq!((&t["placed"], &t["to_top"]), (&json!(1), &json!(false)));
    let want = [look[1], look[0], look[2]].map(|u| u.to_string());
    assert_eq!(ids(&t), want, "the placed card first");
    let bottom_first: Vec<_> = t["players"][0]["deck"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["uid"].to_string())
        .collect();
    let mut top_first = bottom_first.clone();
    top_first.reverse();
    assert_eq!(
        top_first,
        deck(&g).iter().map(|u| u.to_string()).collect::<Vec<_>>()
    );
    assert_eq!(
        deck(&g),
        look[..3]
            .iter()
            .chain(&look[4..])
            .copied()
            .collect::<Vec<_>>(),
        "the deck waits"
    );

    act(
        &mut g,
        Action::Button {
            kind: ButtonKind::FinalizeTopDeck,
            choice: -1,
        },
    );
    let t = export_state(&g);
    assert!(
        t.get("placed").is_none() && t.get("to_top").is_none(),
        "arranged"
    );
}

#[test]
fn a_top_put_back_writes_to_top() {
    let mut g = Scenario::new(real_db(), ["OP09-042", "OP17-039"])
        .turn(3, Seat::P0)
        .deck(Seat::P0, &[FILLER; 8])
        .deck(Seat::P1, &[FILLER; 8])
        .hand(Seat::P0, &["OP17-050"])
        .don(Seat::P0, 10, 0, 0)
        .build();
    let streusen = uid(&g, Seat::P0, ZoneKind::Hand, "OP17-050");
    act(&mut g, Action::Deploy(streusen));
    act(
        &mut g,
        Action::Button {
            kind: ButtonKind::V3Choice,
            choice: 1,
        },
    );
    let t = export_state(&g);
    assert_eq!((&t["placed"], &t["to_top"]), (&json!(0), &json!(true)));
}
