//! `SimGame::forced_win` against the training session's search over decision dicts.

use std::time::{Duration, Instant};

use optcg_core::testing::{Scenario, effect_decks, vanilla_db};
use optcg_core::{Game, Seat};
use optcg_simfmt::{Search, SeatRules, SimGame};
use serde_json::Value;

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;

fn ai_rules() -> [SeatRules; 2] {
    [SeatRules::new(true), SeatRules::new(true)]
}

/// splitmix64.
struct Stream(u64);

impl Stream {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// The reference search recurses with a `SimGame` in every frame.
fn on_big_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new()
        .stack_size(1 << 29)
        .spawn(f)
        .expect("a thread")
        .join()
        .unwrap_or_else(|e| std::panic::resume_unwind(e))
}

struct Reference {
    attacker: Seat,
    cap: u64,
    visited: u64,
    depth: usize,
    deepest: usize,
}

/// `forced_win` of `../python/optcg_ai/lookahead/lethal.py` (prune off, no cancel), line for line.
/// Returns the result, the nodes it counted and the deepest line it walked.
fn reference(game: &SimGame, attacker: Seat, cap: u64) -> (Option<bool>, u64, usize) {
    fn search(r: &mut Reference, g: &mut SimGame) -> Result<bool, ()> {
        r.visited += 1;
        if r.visited > r.cap {
            return Err(());
        }
        r.deepest = r.deepest.max(r.depth);
        let Some(d) = g.decision() else {
            return Ok(g.winner() == Some(r.attacker));
        };
        let actions = d["actions"].as_array().expect("actions");
        if d["state"]["turn_player"] != r.attacker.index() {
            return Ok(false);
        }
        r.depth += 1;
        let won = if d["actor"] == r.attacker.index() {
            let is_end = |a: &Value| a["kind"] == "end" || a["kind"] == "end_turn";
            let mut moves: Vec<usize> = (0..actions.len()).filter(|&i| !is_end(&actions[i])).collect();
            if moves.is_empty() {
                moves = (0..actions.len()).collect();
            }
            let mut won = false;
            for i in moves {
                let mut child = g.copy();
                child.apply(i).expect("legal");
                if search(r, &mut child)? {
                    won = true;
                    break;
                }
            }
            won
        } else {
            let mut won = true;
            for i in 0..actions.len() {
                let mut child = g.copy();
                child.apply(i).expect("legal");
                if !search(r, &mut child)? {
                    won = false;
                    break;
                }
            }
            won
        };
        r.depth -= 1;
        Ok(won)
    }
    let mut r = Reference {
        attacker,
        cap,
        visited: 0,
        depth: 0,
        deepest: 0,
    };
    let mut root = game.copy();
    let result = search(&mut r, &mut root).ok();
    (result, r.visited, r.deepest)
}

fn found_by_reference(sim: &SimGame, attacker: Seat, cap: u64) -> (Option<bool>, u64) {
    let (result, nodes, _) = reference(sim, attacker, cap);
    (result, nodes)
}

fn found(s: Search) -> (Option<bool>, u64) {
    (s.result, s.nodes)
}

/// Random play on the effect decks, a copy of the game at every `every`-th decision from turn
/// `from_turn` on, at most `count` of them.
fn random_positions(seed: u64, every: usize, from_turn: u32, count: usize) -> Vec<SimGame> {
    let db = vanilla_db();
    let decks = effect_decks(&db);
    let first = if seed.is_multiple_of(2) { P0 } else { P1 };
    let game = Game::new(db, decks, first, seed).expect("the decks are playable");
    let mut sim = SimGame::new(game, ai_rules());
    let mut stream = Stream(seed);
    let (mut out, mut step) = (Vec::new(), 0usize);
    while let Some(d) = sim.decision() {
        step += 1;
        if sim.game().turn() >= from_turn && step % every == 0 {
            out.push(sim.copy());
            if out.len() == count {
                break;
            }
        }
        let n = d["actions"].as_array().expect("actions").len();
        sim.apply((stream.next() % n as u64) as usize).expect("legal");
    }
    out
}

/// `seat` attacks the other Leader with a Character of power 10000 while the other has no Life
/// and a Counter card in hand that can't save it: every answer loses. Returns the game at the
/// defender's counter decision.
fn lethal_at_the_defenders_decision() -> SimGame {
    let g = Scenario::new(vanilla_db(), ["L1", "L2"])
        .turn(3, P0)
        .field(P0, &["C9"])
        .deck(P0, &["C1", "C1", "C1"])
        .hand(P1, &["K2"])
        .deck(P1, &["C1", "C1", "C1"])
        .life(P1, &[])
        .don(P0, 0, 0, 10)
        .don(P1, 0, 0, 10)
        .build();
    let mut sim = SimGame::new(g, ai_rules());
    for _ in 0..8 {
        let d = sim.decision().expect("a decision");
        if d["actor"] == 1 && d["actions"].as_array().expect("actions").len() > 1 {
            return sim;
        }
        let actions = d["actions"].as_array().expect("actions");
        let pick = actions
            .iter()
            .position(|a| a["kind"] == "attack" || a["kind"] == "click")
            .unwrap_or(0);
        sim.apply(pick).expect("legal");
    }
    panic!("the defender never got a choice");
}

/// Roots where the attacker decides and finds a win only after other moves, or searches wide
/// before it finds none. They tell apart a search that stops at its first win, and one that
/// tries the moves in the sim's order, from one that doesn't.
fn attacker_roots() -> Vec<SimGame> {
    let build = |field: &[&str], hand: &[&str], rest: bool, def: (&[&str], &[&str], &[&str])| {
        let mut s = Scenario::new(vanilla_db(), ["L1", "L2"])
            .turn(3, P0)
            .field(P0, field)
            .hand(P0, hand)
            .deck(P0, &["C1", "C1", "C1"])
            .field(P1, def.0)
            .hand(P1, def.1)
            .life(P1, def.2)
            .deck(P1, &["C1", "C1", "C1"])
            .don(P0, 0, 0, 10)
            .don(P1, 0, 0, 10);
        if rest {
            s = s.rest_leader(P0);
        }
        SimGame::new(s.build(), ai_rules())
    };
    vec![
        // The weak Character attacks first and fails; the strong one then wins.
        build(&["C1", "C9"], &[], true, (&[], &[], &[])),
        build(&["C9", "C9"], &["F2"], false, (&["B1"], &["K2", "F3"], &["F5"])),
    ]
}

fn positions() -> Vec<SimGame> {
    let mut all = Vec::new();
    for seed in 1..=3 {
        all.extend(random_positions(seed, 5, 3, 6));
    }
    all.push(lethal_at_the_defenders_decision());
    all.extend(attacker_roots());
    all
}

#[test]
fn the_search_matches_one_over_decision_dicts() {
    on_big_stack(compare_with_the_reference);
}

fn compare_with_the_reference() {
    let all = positions();
    let (mut some_true, mut some_false, mut none) = (false, false, false);
    let (mut defender_true, mut attacker_true) = (false, false);
    let mut deepest = 0;
    for (n, sim) in all.iter().enumerate() {
        let root = sim.copy().decision().expect("a decision");
        for attacker in [P0, P1] {
            for cap in [1, 50, 2_000] {
                let (result, nodes, depth) = reference(sim, attacker, cap);
                let got = sim.forced_win(attacker, cap, None).expect("legal");
                assert_eq!(found(got), (result, nodes), "position {n}, {attacker:?}, cap {cap}");
                deepest = deepest.max(depth);
                match result {
                    Some(true) => {
                        some_true = true;
                        let decides = root["state"]["turn_player"] == attacker.index();
                        defender_true |= decides && root["actor"] != attacker.index();
                        attacker_true |= decides && root["actor"] == attacker.index();
                    }
                    Some(false) => some_false = true,
                    None => none = true,
                }
            }
        }
    }
    eprintln!(
        "{} positions, deepest line {deepest}, size_of::<SimGame>() = {}",
        all.len(),
        std::mem::size_of::<SimGame>()
    );
    assert!(some_true && some_false && none, "every kind of result occurs");
    assert!(defender_true, "a win is found at a decision of the defender");
    assert!(attacker_true, "a win is found at a decision of the attacker");
}

fn only_the_attackers_end() -> SimGame {
    let g = Scenario::new(vanilla_db(), ["L1", "L2"])
        .turn(3, P0)
        .rest_leader(P0)
        .deck(P0, &["C1", "C1"])
        .deck(P1, &["C1", "C1", "C1"])
        .build();
    SimGame::new(g, ai_rules())
}

#[test]
fn a_deck_out_at_the_defenders_draw_is_a_win() {
    let g = Scenario::new(vanilla_db(), ["L1", "L2"])
        .turn(3, P0)
        .rest_leader(P0)
        .deck(P0, &["C1", "C1"])
        .deck(P1, &["C1"])
        .build();
    let sim = SimGame::new(g, ai_rules());
    let got = sim.forced_win(P0, 100, None).expect("legal");
    assert_eq!(got.result, Some(true));
    assert_eq!(found_by_reference(&sim, P0, 100), found(got));
    assert_eq!(sim.forced_win(P1, 100, None).expect("legal").result, Some(false));
}

#[test]
fn a_turn_that_can_only_end_is_not_a_win() {
    let sim = only_the_attackers_end();
    let got = sim.forced_win(P0, 100, None).expect("legal");
    assert_eq!(found(got), (Some(false), 1));
    assert_eq!(reference(&sim, P0, 100).0, Some(false));
}

#[test]
fn an_attack_the_defender_cannot_stop_is_a_win() {
    let sim = lethal_at_the_defenders_decision();
    let got = sim.forced_win(P0, 1_000, None).expect("legal");
    assert_eq!(found(got), found_by_reference(&sim, P0, 1_000));
    assert_eq!(got.result, Some(true));
    let g = Scenario::new(vanilla_db(), ["L1", "L2"])
        .turn(3, P0)
        .field(P0, &["C9"])
        .deck(P0, &["C1", "C1", "C1"])
        .deck(P1, &["C1", "C1", "C1"])
        .life(P1, &[])
        .don(P0, 0, 0, 10)
        .don(P1, 0, 0, 10)
        .build();
    let root = SimGame::new(g, ai_rules());
    let got = root.forced_win(P0, 1_000, None).expect("legal");
    assert_eq!(found(got), found_by_reference(&root, P0, 1_000));
    assert_eq!(got.result, Some(true));
    let blocked = Scenario::new(vanilla_db(), ["L1", "L2"])
        .turn(3, P0)
        .field(P0, &["C9"])
        .deck(P0, &["C1", "C1", "C1"])
        .deck(P1, &["C1", "C1", "C1"])
        .life(P1, &["C1", "C1"])
        .don(P0, 0, 0, 10)
        .don(P1, 0, 0, 10)
        .build();
    let blocked = SimGame::new(blocked, ai_rules());
    assert_eq!(blocked.forced_win(P0, 1_000, None).expect("legal").result, Some(false));
}

#[test]
fn the_search_leaves_the_game_unchanged() {
    let mut played = random_positions(2, 9, 4, 1).pop().expect("a position");
    played.decision().expect("a decision");
    played.apply(0).expect("legal");
    let mut searched = played.copy();
    let mut untouched = played.copy();
    for attacker in [P0, P1] {
        searched.forced_win(attacker, 300, None).expect("legal");
    }
    let (a, b) = (searched.decision(), untouched.decision());
    assert_eq!(a, b);
    assert!(
        !a.expect("a decision")["log"].as_array().expect("log").is_empty(),
        "the move wrote lines that the search left pending"
    );
    searched.apply(0).expect("legal");
    untouched.apply(0).expect("legal");
    assert_eq!(searched.decision(), untouched.decision());
}

#[test]
fn a_cap_or_a_passed_deadline_gives_none() {
    let sim = random_positions(1, 5, 3, 4).pop().expect("a position");
    let none = sim.forced_win(P0, 0, None).expect("legal");
    assert_eq!(found(none), (None, 1));
    let past = Instant::now()
        .checked_sub(Duration::from_secs(1))
        .expect("the clock has run for a second");
    let late = sim.forced_win(P0, 1_000_000, Some(past)).expect("legal");
    assert_eq!(late.result, None);
    assert_eq!(late.nodes, 1);
    let capped = sim.forced_win(P0, 7, None).expect("legal");
    assert_eq!(found(capped), (None, 8));
}
