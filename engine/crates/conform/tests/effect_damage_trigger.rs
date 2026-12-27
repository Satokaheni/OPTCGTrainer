//! The two 1.46b recordings where effect damage met a [Trigger] card (rec11 run 1: game 63, decision 159, and game 119,
//! decision 191: EB03-055's damage takes EB05-055 and OP09-057, both used), and near cases made from them. Since Zach's
//! ruling of 2026-12-26 the engine asks as the sim does, so they match with no entry (D090, fix round 1, is retired); a
//! used card's place while its [Trigger] runs is D010's.
mod common;

use common::diffs;
use optcg_cards::CardSets;
use optcg_conform::load::{RecordedGame, load_games};
use optcg_conform::replay::{GameReport, ReplayOptions, replay};
use serde_json::json;

fn game(file: &str) -> RecordedGame {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../recordings-1.46b/self/rec11/out1").join(file);
    let loaded = load_games(&[path]);
    assert!(loaded.unreadable.is_empty(), "{:?}", loaded.unreadable);
    loaded.games.into_iter().next().expect("one game")
}

fn run(g: &RecordedGame) -> GameReport {
    let cards = CardSets::find(&optcg_cards::repo_path("")).named("1.46b").expect("the 1.46b set");
    replay(cards, g, &diffs(), &ReplayOptions::default())
}

fn failed_at(r: &GameReport) -> Option<u32> {
    r.failure.as_ref().map(|f| f.decision)
}

/// Both games play to the end with no entry for the question: the card is in the hand, the dealing effect is over, and
/// the sim's question is the engine's. The used card's [Trigger] runs with the card in no area against the sim's trash
/// (D010).
#[test]
fn the_two_recorded_games_play_through_with_no_entry() {
    for (file, question) in [("63.json.gz", 159), ("119.json.gz", 191)] {
        let g = game(file);
        assert_eq!(g.moves[question].state["effect"]["targets"].as_array().map(Vec::len), Some(1), "{file}: the sim's question");
        let r = run(&g);
        assert!(r.failure.is_none() && r.left_rules.is_none(), "{file}: {:?} {:?}", r.failure, r.left_rules);
        assert_eq!(r.decisions, r.total_decisions, "{file}");
        assert!(r.excused.contains_key("D010") && !r.excused.contains_key("D090"), "{file}: {:?}", r.excused);
    }
}

/// Near: the recording asks about another card than the one the engine asks about. Nothing excuses it.
#[test]
fn near_another_card() {
    let mut g = game("119.json.gz");
    g.moves[191].state["effect"]["targets"] = json!([-410]);
    assert_eq!(failed_at(&run(&g)), Some(191));
}

/// Near: a table fault at the question (the dealer's OP08-026 1000 stronger in the recording) fails there.
#[test]
fn near_a_table_fault_at_the_question() {
    let mut g = game("119.json.gz");
    let chars = g.moves[191].state["players"][0]["characters"].as_array_mut().expect("Characters");
    let c = chars.iter_mut().find(|c| c["id"] == "OP08-026").expect("OP08-026");
    c["power"] = json!(c["power"].as_i64().expect("power") + 1000);
    assert_eq!(failed_at(&run(&g)), Some(191));
}

/// Near: the sim asks one decision later, after something else. Nothing excuses it.
#[test]
fn near_the_question_comes_later() {
    let mut g = game("119.json.gz");
    let mut before = g.moves[191].clone();
    before.state["effect"] = json!({"card": 410, "step": 1, "targets": []});
    g.moves.insert(191, before);
    assert_eq!(failed_at(&run(&g)), Some(191));
}

/// Near: while the used card's [Trigger] runs, the recording has it in the hand, not the trash. D010 doesn't excuse it.
#[test]
fn near_the_used_card_not_in_the_trash() {
    let mut g = game("119.json.gz");
    let t = &mut g.moves[192].state["players"][1];
    let trash = t["trash"].as_array_mut().expect("the trash");
    let at = trash.iter().position(|c| c["uid"] == json!(-490)).expect("in the trash");
    let card = trash.remove(at);
    t["hand"].as_array_mut().expect("the hand").push(card);
    assert_eq!(failed_at(&run(&g)), Some(192));
}

/// Near (review of fix round 3): while the used card's [Trigger] runs (193), a P0 Character 1000 stronger in the
/// recording. D010 doesn't excuse it.
#[test]
fn near_a_power_fault_while_the_trigger_runs() {
    let mut g = game("119.json.gz");
    let chars = g.moves[193].state["players"][0]["characters"].as_array_mut().expect("Characters");
    let c = chars.first_mut().expect("a Character");
    c["power"] = json!(c["power"].as_i64().expect("power") + 1000);
    assert_eq!(failed_at(&run(&g)), Some(193));
}

/// Near: while it runs (192), the used card first in the recorded trash instead of last. D010 places it only where the
/// sim does.
#[test]
fn near_the_used_card_placed_first_in_the_trash() {
    let mut g = game("119.json.gz");
    let trash = g.moves[192].state["players"][1]["trash"].as_array_mut().expect("the trash");
    let at = trash.iter().position(|c| c["uid"] == json!(-490)).expect("in the trash");
    let card = trash.remove(at);
    trash.insert(0, card);
    assert_eq!(failed_at(&run(&g)), Some(192));
}

/// Near: while it runs (192), one more card in the recorded hand as well. Not excused.
#[test]
fn near_one_more_hand_card_while_the_trigger_runs() {
    let mut g = game("119.json.gz");
    let hand = g.moves[192].state["players"][1]["hand"].as_array_mut().expect("the hand");
    let mut extra = hand[0].clone();
    extra["uid"] = json!(-9990);
    hand.push(extra);
    assert_eq!(failed_at(&run(&g)), Some(192));
}
