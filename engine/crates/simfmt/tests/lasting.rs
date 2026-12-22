//! What the table shows of the changes that last: a card's power and cost as they are now, and
//! "silenced" for a card negated for the turn or to the end of its owner's turn (the sim's
//! `LiveCard.Silenced` 161 reads both).

use optcg_cards::testing::real_db;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Action, Game, Seat, ZoneKind};
use optcg_simfmt::{export_state, import_table};
use serde_json::Value;

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const TEACH: &str = "OP09-081";
const ROCKS: &str = "OP17-039";
const FILLER: &str = "OP02-060";
const VERGO: &str = "OP01-065";
const HINA: &str = "EB05-026";

fn scenario() -> Scenario {
    Scenario::new(real_db(), [TEACH, ROCKS])
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .don(P0, 10, 0, 0)
}

fn act(g: &mut Game, a: Action) {
    g.apply(&a)
        .unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
}

fn card<'a>(table: &'a Value, seat: usize, area: &str, i: usize) -> &'a Value {
    &table["players"][seat][area][i]
}

/// OP09-089 Stronger takes 2 off a cost for the turn: the table says 3 for a card printed at 5,
/// and 5 again once the turn is over.
#[test]
fn a_cost_change_shows_in_the_table_until_the_turn_ends() {
    let mut g = scenario()
        .field(P0, &["OP09-089"])
        .hand(P0, &[HINA])
        .field(P1, &[VERGO])
        .build();
    let (stronger, pay) = (
        uid(&g, P0, ZoneKind::Characters, "OP09-089"),
        uid(&g, P0, ZoneKind::Hand, HINA),
    );
    let vergo = uid(&g, P1, ZoneKind::Characters, VERGO);
    act(&mut g, Action::Activate { card: stronger, choice: 0 });
    act(&mut g, Action::Pick(pay));
    act(&mut g, Action::Pick(vergo));
    let table = export_state(&g);
    assert_eq!(card(&table, 1, "characters", 0)["cost"], 3);
    act(&mut g, Action::EndTurn);
    assert_eq!(card(&export_state(&g), 1, "characters", 0)["cost"], 5);
}

/// EB05-046 Yamato, with 10 cards in the trash after paying, sets the Leader's base power to 7000:
/// the table's power for that Leader is 7000.
#[test]
fn a_set_base_power_shows_in_the_table() {
    let mut g = scenario()
        .turn(4, P1)
        .field(P0, &["EB05-046"])
        .hand(P0, &[FILLER])
        .trash(P0, &[FILLER; 9])
        .field(P1, &[VERGO])
        .build();
    let vergo = uid(&g, P1, ZoneKind::Characters, VERGO);
    let leader = g.zone(P0, ZoneKind::Leader)[0].0;
    act(&mut g, Action::Attack(vergo));
    act(&mut g, Action::Pick(leader));
    let pay = uid(&g, P0, ZoneKind::Hand, FILLER);
    act(&mut g, Action::Pick(pay));
    assert_eq!(export_state(&g)["players"][0]["leader"]["power"], 7000);
}

/// OP09-093 negates a Character until the end of its owner's turn: the table says "silenced" on
/// both turns, and not after.
#[test]
fn a_negation_to_the_end_of_the_owners_turn_shows_as_silenced() {
    let mut g = scenario()
        .hand(P0, &["OP09-093"])
        .field(P1, &[VERGO])
        .build();
    let teach = uid(&g, P0, ZoneKind::Hand, "OP09-093");
    act(&mut g, Action::Deploy(teach));
    act(&mut g, Action::Activate { card: teach, choice: 1 });
    let (leader, vergo) = (
        g.zone(P1, ZoneKind::Leader)[0].0,
        uid(&g, P1, ZoneKind::Characters, VERGO),
    );
    act(&mut g, Action::Pick(leader));
    act(&mut g, Action::Pick(vergo));
    let silenced = |g: &Game| {
        let t = export_state(g);
        (
            t["players"][1]["leader"]["silenced"].clone(),
            card(&t, 1, "characters", 0)["silenced"].clone(),
        )
    };
    assert_eq!(silenced(&g), (true.into(), true.into()));
    act(&mut g, Action::EndTurn);
    assert_eq!(silenced(&g), (false.into(), true.into()), "P1's turn");
    act(&mut g, Action::EndTurn);
    assert_eq!(silenced(&g), (false.into(), false.into()));
}

/// A table imported in the middle of a turn keeps the cost it shows: after Stronger takes 2 off
/// Vergo's cost, the imported game gives 3, so every "cost 4 or less" check reads it. The power it shows
/// is read back too (`an_imported_table_keeps_the_power_it_shows`).
#[test]
fn an_imported_table_keeps_the_cost_it_shows() {
    let mut g = scenario()
        .field(P0, &["OP09-089"])
        .hand(P0, &[HINA])
        .field(P1, &[VERGO])
        .life(P0, &[FILLER])
        .life(P1, &[FILLER])
        .build();
    let (stronger, pay) = (
        uid(&g, P0, ZoneKind::Characters, "OP09-089"),
        uid(&g, P0, ZoneKind::Hand, HINA),
    );
    let vergo = uid(&g, P1, ZoneKind::Characters, VERGO);
    act(&mut g, Action::Activate { card: stronger, choice: 0 });
    act(&mut g, Action::Pick(pay));
    act(&mut g, Action::Pick(vergo));
    let table = export_state(&g);
    assert_eq!(card(&table, 1, "characters", 0)["cost"], 3);
    let back = import_table(real_db(), &table, P0, 1).expect("the table imports");
    assert_eq!(back.cost(vergo), 3);
    assert_eq!(export_state(&back)["players"][1]["characters"][0]["cost"], 3);
    // The change lasts as long as the turn does, as on the table it came from.
    let mut back = back;
    act(&mut back, Action::EndTurn);
    assert_eq!(back.cost(vergo), 5);
}

/// EB05-046 Yamato sets the Leader's base power to 7000 with 10 cards in the trash. The table shows
/// 7000, and the imported game compares 7000, not the printed 5000 (sim `CardPower`).
#[test]
fn an_imported_table_keeps_the_power_it_shows() {
    let mut g = Scenario::new(real_db(), [TEACH, ROCKS])
        .turn(4, P1)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .life(P0, &[FILLER])
        .life(P1, &[FILLER])
        .trash(P0, &[FILLER; 10])
        .field(P0, &["EB05-046"])
        .hand(P0, &[VERGO])
        .field(P1, &[VERGO])
        .build();
    let (vergo, leader, pay) = (
        uid(&g, P1, ZoneKind::Characters, VERGO),
        g.zone(P0, ZoneKind::Leader)[0].0,
        uid(&g, P0, ZoneKind::Hand, VERGO),
    );
    for a in [Action::Attack(vergo), Action::Pick(leader), Action::Pick(pay)] {
        act(&mut g, a);
    }
    let table = export_state(&g);
    assert_eq!(table["players"][0]["leader"]["power"], 7000, "the table shows the set base power");
    let back = import_table(real_db(), &table, P0, 1).expect("the table imports");
    assert_eq!(back.power(leader), 7000);
    assert_eq!(export_state(&back)["players"][0]["leader"]["power"], 7000);
}

/// P-084 Buggy stops Characters of cost 3 or 4 from attacking under a Buggy Leader. A table that
/// shows Vergo at cost 4 offers no attack with him: the options are worked out after the cost is set.
#[test]
fn an_imported_tables_options_follow_the_cost_it_shows() {
    let g = Scenario::new(real_db(), ["OP09-042", ROCKS])
        .turn(3, P0)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .life(P0, &[FILLER])
        .life(P1, &[FILLER])
        .field(P0, &["P-084", VERGO])
        .build();
    let vergo = uid(&g, P0, ZoneKind::Characters, VERGO);
    assert!(g.decision().options.contains(&Action::Attack(vergo)), "cost 5 may attack");
    let mut table = export_state(&g);
    for c in table["players"][0]["characters"].as_array_mut().unwrap() {
        if c["id"] == VERGO {
            c["cost"] = 4.into();
        }
    }
    let mut back = import_table(real_db(), &table, P0, 1).expect("the table imports");
    assert_eq!(back.cost(vergo), 4);
    assert!(!back.decision().options.contains(&Action::Attack(vergo)), "cost 4 may not");
    assert!(back.apply(&Action::Attack(vergo)).is_err());
}
