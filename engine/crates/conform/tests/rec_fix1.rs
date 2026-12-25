//! The games of the 1,200 recorded on 2026-12-20 whose replay stopped at a difference nothing
//! explained, each cut a few decisions after it (`fixtures/rec1-*`): the replay now passes the
//! decision, or stops there for the entry that names it.

use std::path::Path;

use optcg_cards::testing::set_db;
use optcg_conform::load::{RecordedGame, load_games};
use optcg_conform::replay::{GameReport, ReplayOptions, replay};

mod common;
use common::*;

fn fixture(name: &str) -> RecordedGame {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name);
    let loaded = load_games(&[path]);
    assert!(loaded.unreadable.is_empty(), "{:?}", loaded.unreadable);
    loaded.games.into_iter().next().expect("one game")
}

/// The games that hold a card following its printed text (OP12-058 or OP08-032 under a Leader without the
/// words) test the sim's own behavior here, so they replay with the cards as the sim has them.
const ON_THE_SIMS_DATA: [&str; 1] = ["rec1-wbk-127.json.gz"];

fn run_on(game: &RecordedGame, sim: bool) -> GameReport {
    let opts = ReplayOptions { allow_unsupported: true, search_nodes: 400, ..ReplayOptions::default() };
    let db = if sim { std::sync::Arc::new(set_db("1.46b").as_the_sim()) } else { set_db("1.46b") };
    replay(db, game, &diffs(), &opts)
}

fn run(game: &RecordedGame) -> GameReport {
    run_on(game, ON_THE_SIMS_DATA.iter().any(|n| game.source.ends_with(n)))
}

/// The replay passes `decision` with no failure and no stop: the decisions up to it are matched or,
/// for a left-over button, skipped.
fn passes(name: &str, decision: usize) -> GameReport {
    let game = fixture(name);
    let report = run(&game);
    assert!(report.failure.is_none(), "{name}: {:?}", report.failure.map(|f| (f.decision, f.cause, f.detail)));
    assert_eq!(report.left_rules, None, "{name}");
    let skipped = report.excused.get("D032").copied().unwrap_or(0) as usize;
    assert!(report.matched as usize + skipped > decision, "{name}: {} decisions matched", report.matched);
    report
}

/// Game 6 of run 2, decision 22: Dragon's Breath's second target is the opponent's Stage, and the
/// sim's button for that is `SelectEnemyStage`.
#[test]
fn the_button_for_choosing_the_opponents_stage_is_the_sims() {
    passes("rec1-stage-6.json.gz", 22);
}

/// Game 10 of run 1, decision 146: the sim lists Cancel at Judge's hand step, and the player picks
/// a card (D038). Game 31 of run 4, decision 83: the player presses it, and the game leaves the rules.
#[test]
fn the_cancel_the_sim_lists_at_judges_hand_step_is_excused_and_pressing_it_ends_the_replay() {
    let report = passes("rec1-judge-10.json.gz", 146);
    assert!(report.excused.get("D038").copied().unwrap_or(0) >= 1, "{:?}", report.excused);
    let game = fixture("rec1-judge-cancel.json.gz");
    let report = run(&game);
    assert!(report.failure.is_none(), "{:?}", report.failure.map(|f| (f.decision, f.cause)));
    assert_eq!(report.left_rules, Some((83, "D038".to_owned())));
}

/// Game 33 of run 1, decision 127: Speed Jil's step 1 gives [Rush] to itself only when the top card
/// is a {Whitebeard Pirates} one, and with another card the recorded table has no target.
#[test]
fn a_step_that_does_not_run_leaves_no_target_in_the_table() {
    passes("rec1-jil-33.json.gz", 127);
}

/// Game 50 of run 3, decision 248: Marianne is K.O.'d by a [Counter] Event, and the sim shows the
/// attacker the Counter Step's ResolveAttack for one frame before it starts her [On K.O.] (D040).
#[test]
fn an_on_ko_effect_the_sim_asks_after_the_battle_ends_the_replay() {
    let game = fixture("rec1-ko-50.json.gz");
    let report = run(&game);
    assert!(report.failure.is_none(), "{:?}", report.failure.map(|f| (f.decision, f.cause)));
    assert_eq!(report.left_rules, Some((248, "D040".to_owned())));
}

/// Game 182 of run 3, decision 202: OP16-073's [End of Your Turn] leaves `SelectEnemyCharacters`
/// on the screen through the next turn's Start phases (D032).
#[test]
fn the_left_over_button_of_an_enemy_pick_is_skipped() {
    let report = passes("rec1-dead-182.json.gz", 202);
    assert!(report.excused.get("D032").copied().unwrap_or(0) >= 4, "{:?}", report.excused);
}

/// Games 66 and 70 of run 1 (decisions 117 and 103): a used [Trigger] card that adds itself to the
/// hand comes from the trash, where the sim's tracker sees it.
#[test]
fn a_trigger_card_added_to_the_hand_is_known_to_the_other_player() {
    passes("rec1-paci-66.json.gz", 117);
    passes("rec1-jinbe-70.json.gz", 103);
}

/// Game 127 of run 1, decision 127: OP12-058 reveals the top card, not itself.
#[test]
fn an_event_that_reveals_the_top_card_is_not_known_in_the_hand_by_it() {
    passes("rec1-wbk-127.json.gz", 127);
}

/// Game 137 of run 1, decision 138: the sim asks which of two Nico Robins goes first with no active
/// DON!! to pay, and the click starts nothing (D039).
#[test]
fn the_order_question_of_replacements_that_can_not_pay_is_skipped() {
    let report = passes("rec1-don-137.json.gz", 138);
    assert_eq!(report.excused.get("D039"), Some(&1), "{:?}", report.excused);
}

/// Game 94 of run 3, decision 55: Judge's [On Play] with one card in the hand, which the engine
/// never queues (D025) and the sim opens at its "DON!! -1" step (D041).
#[test]
fn an_on_play_the_sim_opens_with_the_hand_too_short_ends_the_replay() {
    let game = fixture("rec1-judge-hand-94.json.gz");
    let report = run(&game);
    assert!(report.failure.is_none(), "{:?}", report.failure.map(|f| (f.decision, f.cause)));
    assert_eq!(report.left_rules, Some((55, "D041".to_owned())));
}

/// Game 284 of run 4, decision 227: the attacker's OP14-088 is K.O.'d by ST10-015, the same window
/// is shown for one frame, and the attacker's Counter card there comes before the effect (D040).
#[test]
fn an_on_ko_effect_the_sim_asks_after_the_next_counter_card_ends_the_replay() {
    let game = fixture("rec1-ko-284.json.gz");
    let report = run(&game);
    assert!(report.failure.is_none(), "{:?}", report.failure.map(|f| (f.decision, f.cause)));
    assert_eq!(report.left_rules, Some((227, "D040".to_owned())));
}

/// On the corrected data the same game leaves the rules at OP12-058, which the sim reveals under a Leader
/// without the Whitebeard Pirates type (D069).
#[test]
fn the_corrected_data_leaves_the_rules_where_the_sims_data_goes_on() {
    let report = run_on(&fixture("rec1-wbk-127.json.gz"), false);
    assert_eq!(report.left_rules, Some((127, "D069".to_owned())));
}
