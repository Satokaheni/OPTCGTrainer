//! `SimGame`: a game as the sim's bridge shows it to a look-ahead.

use optcg_cards::testing::real_db;
use optcg_core::import::deal_hidden;
use optcg_core::phase::Phase;
use optcg_core::testing::{Scenario, uid, vanilla_db};
use optcg_core::{Game, Seat, Uid, ZoneKind};
use optcg_simfmt::{SeatRules, SimGame, import_table};
use serde_json::Value;

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const MOVE_CAP: usize = 20_000;

fn fixture() -> Value {
    serde_json::from_str(include_str!("fixtures/main_phase_1_45a.json")).expect("fixture is JSON")
}

fn ai_rules() -> [SeatRules; 2] {
    [SeatRules::new(true), SeatRules::new(true)]
}

fn recorded_game(seed: u64) -> Game {
    let f = fixture();
    let first = if f["first"] == 0 { P0 } else { P1 };
    import_table(real_db(), &f["table"], first, seed).expect("the table imports")
}

fn recorded_sim(seed: u64) -> SimGame {
    SimGame::new(recorded_game(seed), ai_rules())
}

/// Plays `index` (or the last option when the list is shorter) until the game ends, returning
/// every decision dict on the way.
fn play_out(sim: &mut SimGame, index: usize) -> Vec<Value> {
    let mut seen = Vec::new();
    while let Some(d) = sim.decision() {
        let n = d["actions"].as_array().expect("actions").len();
        seen.push(d);
        sim.apply(index.min(n - 1)).expect("an option is legal");
        assert!(seen.len() < MOVE_CAP, "the game doesn't end");
    }
    seen
}

#[test]
fn it_can_be_sent_to_another_thread() {
    fn send<T: Send>() {}
    send::<SimGame>();
}

#[test]
fn actions_match_a_recorded_decision() {
    let f = fixture();
    let mut sim = recorded_sim(1);
    let d = sim.decision().expect("a decision");
    assert_eq!(d["actions"], f["actions"]);
    assert_eq!(d["actor"], f["table"]["actor"]);
    assert_eq!(d.as_object().expect("a dict").len(), 4);
}

#[test]
fn the_log_is_only_the_lines_since_the_last_call() {
    let mut sim = recorded_sim(1);
    sim.decision().expect("a decision");
    sim.apply(0).expect("legal");
    let first = sim.decision().expect("a decision");
    assert!(
        !first["log"].as_array().expect("log").is_empty(),
        "the move wrote lines"
    );
    let again = sim.decision().expect("a decision");
    assert_eq!(again["log"], serde_json::json!([]));
    assert_eq!(again["actions"], first["actions"]);
    assert_eq!(again["state"], first["state"]);
}

#[test]
fn a_fresh_seat_copy_has_no_log() {
    let mut sim = recorded_sim(1);
    sim.decision().expect("a decision");
    sim.apply(0).expect("legal");
    let mut copy = sim.seat_copy(P0, 5);
    let d = copy.decision().expect("a decision");
    assert_eq!(d["log"], serde_json::json!([]));
    assert!(
        !sim.decision().expect("a decision")["log"]
            .as_array()
            .expect("log")
            .is_empty(),
        "the original keeps its lines"
    );
}

#[test]
fn copy_is_exact() {
    let mut a = recorded_sim(3);
    let mut b = a.copy();
    for n in 0..200 {
        let (da, db) = (a.decision(), b.decision());
        assert_eq!(da, db, "decision {n}");
        let Some(d) = da else { break };
        let i = (n * 7) % d["actions"].as_array().expect("actions").len();
        a.apply(i).expect("legal");
        b.apply(i).expect("legal");
    }
}

#[test]
fn one_option_ai_decisions_are_played_by_themselves() {
    let mut sim = recorded_sim(1);
    let rules = ai_rules();
    let mut n = 0;
    while let Some(d) = sim.decision() {
        let g = sim.game();
        let options = rules[g.decision().actor.index()].filter(g, &g.decision().options);
        assert!(
            rules[g.decision().actor.index()].auto(&options).is_none(),
            "decision {n} is one the bridge answers itself: {:?}",
            d["actions"]
        );
        sim.apply(0).expect("legal");
        n += 1;
        assert!(n < MOVE_CAP);
    }
    assert!(n > 10);
}

#[test]
fn a_finished_game_has_no_decision_and_refuses_moves() {
    let mut sim = recorded_sim(1);
    assert!(sim.winner().is_none() && !sim.is_over());
    play_out(&mut sim, 0);
    assert!(sim.is_over());
    assert!(sim.decision().is_none());
    assert_eq!(
        sim.winner(),
        sim.game().outcome().and_then(|o| o.winner),
        "the winner is the outcome's"
    );
    let err = sim.apply(0).expect_err("a finished game takes no move");
    assert_eq!(err.why.rule, "sim.over");
}

#[test]
fn a_bad_index_is_illegal_and_changes_nothing() {
    let mut sim = recorded_sim(1);
    let d = sim.decision().expect("a decision");
    let n = d["actions"].as_array().expect("actions").len();
    assert_eq!(sim.apply(n).expect_err("out of range").why.rule, "sim.index");
    assert_eq!(sim.table(), d["state"]);
    sim.apply(n - 1).expect("the last option is fine");
    assert_eq!(
        sim.apply(0).expect_err("no decision is pending").why.rule,
        "sim.index"
    );
}

fn uids_in(g: &Game, seat: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone(seat, z).into_iter().map(|(u, _)| u).collect()
}

/// A copy of `g` with `seat`'s hand card `hand` and its deck or Life card `other` traded.
fn with_trade(g: &Game, seat: Seat, hand: Uid, other: Uid) -> Game {
    let swap = |z: ZoneKind| -> Vec<Uid> {
        uids_in(g, seat, z)
            .into_iter()
            .map(|u| match u {
                u if u == hand => other,
                u if u == other => hand,
                u => u,
            })
            .collect()
    };
    let mut b = g.full_copy();
    deal_hidden(
        &mut b,
        seat,
        &swap(ZoneKind::Hand),
        &swap(ZoneKind::Deck),
        &swap(ZoneKind::Life),
    )
    .expect("a trade is a permutation");
    b
}

/// The index of the listed action whose JSON has these fields.
fn index_of(d: &Value, kind: &str, key: &str, value: i64) -> usize {
    d["actions"]
        .as_array()
        .expect("actions")
        .iter()
        .position(|a| a["kind"] == kind && a[key] == value)
        .unwrap_or_else(|| panic!("no {kind} action on {value} in {:?}", d["actions"]))
}

/// What a look-ahead from `sim`'s seat copy for P0 sees: its first decision, then the next three
/// after playing the first option each time.
fn seat_copy_dicts(sim: &SimGame) -> Vec<Value> {
    let mut copy = sim.seat_copy(P0, 9);
    let mut seen = vec![copy.decision().expect("a decision")];
    for _ in 0..3 {
        copy.apply(0).expect("legal");
        match copy.decision() {
            Some(d) => seen.push(d),
            None => break,
        }
    }
    seen
}

/// P1 deploys a card that looks at the top 4 and puts back three, and has just picked the fourth.
/// `trade` swaps P1's hand card with the first card it looks at, before anything is played.
fn at_a_put_back(trade: bool) -> SimGame {
    let filler = "OP02-060";
    let mut g = Scenario::new(real_db(), ["OP09-042", "OP17-039"])
        .turn(4, P1)
        .deck(P0, &[filler; 8])
        .hand(P1, &["OP09-056", "OP16-056"])
        .deck(
            P1,
            &[
                filler, "OP02-053", "OP16-056", "EB05-021", filler, filler, "OP02-053", "EB05-021",
            ],
        )
        .don(P1, 10, 0, 0)
        .build();
    if trade {
        let held = uid(&g, P1, ZoneKind::Hand, "OP16-056");
        let top = uids_in(&g, P1, ZoneKind::Deck)[0];
        g = with_trade(&g, P1, held, top);
    }
    let mut sim = SimGame::new(g, ai_rules());
    let d = sim.decision().expect("a decision");
    let mr3 = uid(sim.game(), P1, ZoneKind::Hand, "OP09-056");
    sim.apply(index_of(&d, "deploy", "card", mr3.into())).expect("legal");
    let d = sim.decision().expect("a decision");
    let fourth = uids_in(sim.game(), P1, ZoneKind::Deck)[3];
    sim.apply(index_of(&d, "click", "card", fourth.into())).expect("legal");
    sim
}

/// P0 attacks P1's Leader and the hit Life card is a [Trigger]. P1 has two of them, and `trade`
/// swaps the one on top of Life with the one in hand, before anything is played.
fn at_a_trigger_prompt(trade: bool) -> SimGame {
    let mut g = Scenario::new(vanilla_db(), ["L1", "L2"])
        .turn(3, P0)
        .deck(P0, &["C1", "C1", "C1"])
        .deck(P1, &["C1", "C2", "C3", "C1", "C2"])
        .hand(P1, &["C4", "T1"])
        .life(P1, &["T1", "C1", "C2"])
        .field(P0, &["C2"])
        .build();
    if trade {
        let held = uid(&g, P1, ZoneKind::Hand, "T1");
        let top = uids_in(&g, P1, ZoneKind::Life)[0];
        g = with_trade(&g, P1, held, top);
    }
    let lead0 = uid(&g, P0, ZoneKind::Leader, "L1");
    let mut sim = SimGame::new(g, ai_rules());
    let d = sim.decision().expect("a decision");
    sim.apply(index_of(&d, "attack", "card", lead0.into())).expect("legal");
    // The bridge plays the lone target, the block and the damage step itself.
    let d = sim.decision().expect("a decision");
    assert_eq!(sim.game().phase(), Phase::LifeTrigger, "{:?}", d["actions"]);
    sim
}

#[test]
fn seat_copies_at_a_put_back_and_a_trigger_prompt_hide_the_real_cards() {
    let (a, b) = (at_a_put_back(false), at_a_put_back(true));
    assert_ne!(
        uids_in(a.game(), P1, ZoneKind::Deck)[0],
        uids_in(b.game(), P1, ZoneKind::Deck)[0],
        "the games differ in a card P1 is putting back"
    );
    assert_eq!(seat_copy_dicts(&a), seat_copy_dicts(&b), "at the put-back");

    let (a, b) = (at_a_trigger_prompt(false), at_a_trigger_prompt(true));
    assert_ne!(
        a.game().trigger_question(),
        b.game().trigger_question(),
        "the games differ in the card that was hit"
    );
    assert_eq!(seat_copy_dicts(&a), seat_copy_dicts(&b), "at the [Trigger] prompt");
}
