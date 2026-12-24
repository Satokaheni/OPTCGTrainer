//! A fixture for the plumbing of `MatchCtx::sim_action` (from the wave 7 re-review of fix round 3). A game played
//! on the sim's own cards (`CardDb::as_the_sim`) is recorded decision by decision and replayed on our cards: OP06-013
//! Luffy's [Trigger] ("Activate this card's [On Play] effect") under its owner's OP09-081 Teach, who negates the owner's
//! [On Play] effects. The sim's [Trigger] looks at 3 cards and asks at its step 2; ours does nothing. Step 2 is also a
//! step of the untouched [On Play] (ability 0), so only the ability the replay's run on the sim's cards names (1) excuses it.
mod common;

use std::sync::Arc;

use common::*;
use optcg_cards::testing::set_db;
use optcg_conform::load::RecordedMove;
use optcg_conform::replay::{ReplayOptions, replay};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Action, ButtonKind, Game, Seat, ZoneKind};

const FILLER: &str = "OP02-060";

fn play_move(g: &mut Game, moves: &mut Vec<RecordedMove>, pick: Action) {
    let mut m = move_of(g, moves.len() as u32, &[], 0);
    m.chosen = g.decision().options.iter().position(|o| *o == pick).unwrap_or_else(|| panic!("{pick:?} in {:?}", g.decision().options));
    moves.push(m);
    g.apply(&pick).expect("legal");
}

fn button(kind: ButtonKind) -> Action {
    Action::Button { kind, choice: -1 }
}

#[test]
fn the_trigger_of_op06_013_under_teach_leaves_the_rules_by_its_own_ability() {
    let sim = Arc::new(set_db("1.46b").as_the_sim());
    let mut g = Scenario::new(sim, ["OP09-081", "OP17-039"])
        .turn(3, Seat::P1)
        .deck(Seat::P0, &["OP06-013", FILLER, "OP06-013", FILLER, FILLER, FILLER, FILLER, FILLER])
        .deck(Seat::P1, &[FILLER; 8])
        .life(Seat::P0, &["OP06-013", FILLER])
        .life(Seat::P1, &[FILLER, FILLER])
        .don(Seat::P0, 10, 0, 0)
        .don(Seat::P1, 10, 0, 0)
        .build();
    let (attacker, target) = (uid(&g, Seat::P1, ZoneKind::Leader, "OP17-039"), uid(&g, Seat::P0, ZoneKind::Leader, "OP09-081"));
    let mut moves = Vec::new();
    play_move(&mut g, &mut moves, Action::Attack(attacker));
    play_move(&mut g, &mut moves, Action::Pick(target));
    // Answer what comes (a Cancel-only question, no block, no counter) until the [Trigger] is offered.
    for _ in 0..8 {
        let o = g.decision().options.clone();
        if o.contains(&button(ButtonKind::Trigger)) {
            break;
        }
        let a = [ButtonKind::NoBlocker, ButtonKind::ResolveAttack, ButtonKind::Cancel].into_iter().map(button).find(|a| o.contains(a)).unwrap_or(o[0]);
        play_move(&mut g, &mut moves, a);
    }
    play_move(&mut g, &mut moves, button(ButtonKind::Trigger));
    let look = moves.len();
    println!("the sim's decision after the [Trigger]: effect {:?}, options {:?}", g.effect().map(|e| (e.action, e.step)), g.decision().options);
    // Answer up to 6 more decisions with their first option, then the last state.
    for _ in 0..6 {
        if g.outcome().is_some() {
            break;
        }
        let a = g.decision().options[0];
        play_move(&mut g, &mut moves, a);
    }
    let m = move_of(&g, moves.len() as u32, &[], 0);
    moves.push(m);
    let mut game = partial_game(Seat::P1, moves);
    // The decks name the by-print card, so the replay runs the same game on the sim's cards where a decision fails.
    game.deck_texts = Some(["1xOP09-081\n4xOP06-013\n46xOP02-060".to_owned(), "1xOP17-039\n50xOP02-060".to_owned()]);
    let opts = ReplayOptions { allow_unsupported: true, search_nodes: 400, ..ReplayOptions::default() };
    let r = replay(set_db("1.46b"), &game, &diffs(), &opts);
    println!("look at {look}: left_rules {:?}, failure {:?}, excused {:?}", r.left_rules, r.failure.as_ref().map(|f| (f.decision, f.cause.clone(), f.detail.clone())), r.excused);
    assert!(r.failure.is_none(), "{:?}", r.failure.map(|f| (f.decision, f.cause, f.detail)));
    assert_eq!(r.left_rules, Some((look as u32, "D069".to_owned())));
}
