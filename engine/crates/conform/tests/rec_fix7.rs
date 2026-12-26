//! The 2,400 games recorded on 2026-12-24 (wave 7 and the cards that were close) whose replay stopped at a difference nothing explained.

use optcg_cards::testing::set_db;

use std::path::Path;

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

fn run(game: &RecordedGame) -> GameReport {
    let opts = ReplayOptions { allow_unsupported: true, search_nodes: 400, ..ReplayOptions::default() };
    replay(set_db("1.46b"), game, &diffs(), &opts)
}

/// The replay has no failure, reaches every decision and ends where `left` says, or nowhere.
fn replays(name: &str, left: Option<(u32, &str)>) -> GameReport {
    let game = fixture(name);
    let r = run(&game);
    assert!(r.failure.is_none(), "{name}: {:?}", r.failure.map(|f| (f.decision, f.cause, f.detail)));
    assert_eq!(r.left_rules, left.map(|(d, id)| (d, id.to_owned())), "{name}");
    if left.is_none() {
        assert_eq!(r.decisions as usize, game.moves.len(), "{name}: every decision is reached");
    }
    r
}

fn used(r: &GameReport, id: &str) -> usize {
    r.excused.get(id).copied().unwrap_or(0) as usize
}

/// OP09-068 Tony Tony.Chopper: the sim's "Select" button of its DON!! return stays on the screen of
/// the turn's last phases and the next turn's first four, whoever's they are (D032). Run 2 game 5 at
/// decision 95, run 2 game 202 at 129 (the end of the turn), run 4 game 211 at 94, run 4 game 115 at
/// 177 and run 6 game 7 at 31.
#[test]
fn the_select_button_of_a_don_return_left_up_after_chopper_is_a_dead_button() {
    for name in [
        "rec7-chopper-2-5.json.gz",
        "rec7-chopper-2-202.json.gz",
        "rec7-chopper-4-211.json.gz",
        "rec7-chopper-4-115.json.gz",
        "rec7-chopper-6-7.json.gz",
    ] {
        let r = replays(name, None);
        assert!(used(&r, "D032") >= 1, "{name}: {:?}", r.excused);
    }
}

/// OP16-033 Morley (run 2 game 29 at 190, run 3 game 69 at 122 with nothing to rest, run 4 game 262 at 244) and
/// OP15-035 Laboon (run 8 game 78 at 155): "rest 2 of your cards instead" is asked with fewer than 2 to rest, and
/// Cancel ends it (D016).
#[test]
fn a_replacement_that_rests_two_cards_is_skipped_when_the_owner_has_fewer() {
    for name in ["rec7-morley-2-29.json.gz", "rec7-morley-3-69.json.gz", "rec7-morley-4-262.json.gz", "rec7-laboon-8-78.json.gz"] {
        let r = replays(name, None);
        assert!(used(&r, "D016") >= 1, "{name}: {:?}", r.excused);
    }
}

/// OP08-119 Kaido and Linlin's "K.O. all other Characters" takes the attacked card: the sim ends the battle at
/// once, and the [On K.O.] of Katakuri (ST34-001) is asked in the main phase (run 6 game 75 at 123, run 7 game 51
/// at 144). The engine keeps the attack until the effects are done (D033), and drops the waiting "a DON!! was
/// returned" effect of the Katakuri it K.O.'d before it asks which effect goes first (run 6 game 75).
#[test]
fn the_battle_is_over_when_an_effect_takes_the_attacked_card_and_a_ko_effect_waits() {
    for name in ["rec7-kaido-6-75.json.gz", "rec7-kaido-7-51.json.gz"] {
        let r = replays(name, None);
        assert!(used(&r, "D033") >= 1, "{name}: {:?}", r.excused);
    }
}

/// Run 3 game 94 at 182: after the replacement of the other player ended, the rest of Kaido's effect and two
/// Katakuri [On K.O.] wait, and the sim has the turn player click one (the others can't go first, D011). Run 2 game
/// 118 at 144: the [Trigger] of the other player K.O.'s a Laboon whose lone replacement the sim has clicked.
#[test]
fn the_sim_asks_a_click_when_the_other_player_acts_and_a_replacement_is_always_valid() {
    let r = replays("rec7-kaido-3-94.json.gz", None);
    assert!(used(&r, "D011") >= 1, "{:?}", r.excused);
    replays("rec7-laboon-2-118.json.gz", None);
}

/// Run 8 game 238 at 152: Marco (P-071) declines his own replacement while OP08-119 K.O.s every Character. The sim
/// K.O.'s him in the Cancel, before it resolves the K.O. queue, so he is first in the trash.
#[test]
fn a_card_whose_own_replacement_is_declined_lands_in_the_trash_before_the_ko_queue() {
    replays("rec7-marco-8-238.json.gz", None);
}

/// Run 3 game 32 (75), run 4 game 64 (220) and run 7 game 159 (76): a second DON!! given to the same card isn't
/// offered by the sim after the first was returned (D078).
#[test]
fn a_second_don_given_to_the_same_card_can_be_returned_though_the_sim_does_not_list_it() {
    for name in ["rec7-attdon-3-32.json.gz", "rec7-attdon-4-64.json.gz", "rec7-attdon-7-159.json.gz"] {
        let r = replays(name, None);
        assert!(used(&r, "D078") >= 1, "{name}: {:?}", r.excused);
    }
}

/// Run 2 game 266 at 190 and run 2 game 273 at 174: the replacement of the attacked card was declined, and the sim
/// goes on to the Counter Step (D079).
#[test]
fn the_counter_step_after_a_declined_replacement_is_skipped() {
    for name in ["rec7-declined-2-266.json.gz", "rec7-declined-2-273.json.gz"] {
        let r = replays(name, None);
        assert_eq!(used(&r, "D079"), 1, "{name}: {:?}", r.excused);
    }
}

/// Run 5 game 23 at 52: two OP15-052 Leo, the first one's replacement sends the second to the deck bottom, and
/// the sim still asks the second one, answered with a card (D020: the second replacement of one removal).
#[test]
fn a_second_replacement_of_a_card_that_left_the_field_is_the_one_of_d020() {
    replays("rec7-leo-5-23.json.gz", Some((52, "D020")));
}

/// Run 2 game 163 at 72: ST11-001 Uta's "add up to 1 {FILM} card" has no card to take, and the sim
/// goes on to its next step while the engine asks to press Done (D074).
#[test]
fn a_select_with_nothing_to_choose_is_answered_where_the_sim_takes_every_match_itself() {
    let r = replays("rec7-uta-2-163.json.gz", None);
    assert!(used(&r, "D074") >= 1, "{:?}", r.excused);
}

/// Run 8 game 281 at 138: OP09-072 Franky's [On Play] asks "use this?" with no card left in the hand (D071).
#[test]
fn the_question_of_an_effect_whose_hand_price_cannot_be_paid_is_skipped() {
    let r = replays("rec7-franky-8-281.json.gz", None);
    assert_eq!(used(&r, "D071"), 1, "{:?}", r.excused);
}

/// Run 4 game 136 at 274: OP05-082 Shirahoshi's [Activate: Main] is listed while OP16-032 Boa Hancock's mark says
/// it can't be rested (D044).
#[test]
fn an_ability_that_rests_its_card_is_listed_while_the_card_cannot_be_rested() {
    let r = replays("rec7-shirahoshi-4-136.json.gz", None);
    assert!(used(&r, "D044") >= 1, "{:?}", r.excused);
}

/// Run 8 game 93 at 60: ST29-008 Nami turns the top Life card face up, and the sim asks which of two Namis goes
/// first with the top card already face up. The table lists the Life cards bottom first (D039).
///
/// Since rec-fix 8 the game no longer gets there: at 59 the sim's ST38-013 Mr.5 (Gem) K.O.s the Nami (its data lacks "and
/// your opponent has 2 or more Characters with a base cost of 4 or more"; the opponent has none), which the print forbids,
/// so the game stops at 59 as left the rules (D069). The Nami case of D039 is held by the unit test
/// `d039_wave7_also_skips_the_order_question_of_laboon_with_too_few_active_cards_and_nami_with_the_top_card_up`
/// (`crates/conform/tests/differences.rs`).
#[test]
fn nami_with_the_top_life_card_face_up_is_not_in_the_order_question() {
    replays("rec7-nami-8-93.json.gz", Some((59, "D069")));
}

/// Run 2 game 270 at 253: after the defender's effect the sim shows the attacker the Block Step's button for a frame
/// and the waiting effect is dropped (D080).
#[test]
fn the_block_step_window_of_a_dropped_effect_is_skipped() {
    let r = replays("rec7-window-2-270.json.gz", None);
    assert_eq!(used(&r, "D080"), 1, "{:?}", r.excused);
}

/// Run 3 game 94 at 189: Zoro is played by an [On K.O.] in the middle of a battle, and the sim asks "use this?" with
/// no DON!! on the field (D071, a Character an effect just played).
#[test]
fn the_on_play_of_a_character_an_effect_played_in_a_battle_is_skipped() {
    let r = replays("rec7-kaido-3-94.json.gz", None);
    assert!(used(&r, "D071") >= 1, "{:?}", r.excused);
}

/// Run 6 game 113 at 65, run 7 game 246 at 74 and run 7 game 274 at 46: OP12-043 Kuzan's cost change is recorded
/// right after the draw, and a Character that moves left when another leaves writes no record; the reveal tracker's
/// window of three records then ends where the sim's does.
#[test]
fn the_records_of_the_log_fall_where_the_sims_do_around_a_draw_and_a_slot_shift() {
    replays("rec7-ace-6-113.json.gz", None);
    // The game goes on to the attacker that trashed itself (D026), which stops it at the next decision.
    replays("rec7-ace-7-246.json.gz", Some((75, "D026")));
    replays("rec7-ace-7-274.json.gz", None);
}

/// Run 3 game 126 at 194 (D081): OP08-119 Kaido and Linlin K.O.s Mr. 0 and Mr. 8 while Mr. 8's replacement can't be paid
/// (empty hand). The engine plays as with no replacement (CR 8-1-3-4-5) and K.O.s them when the step is done. The sim
/// asks five clicks and one prompt, and carries the K.O.s out at the Cancel, before Kaido's next steps (the DON!! back
/// rested), so from decision 200 on the tables agree with no excuse: D083 is not used.
#[test]
fn the_run_the_sim_asks_for_an_unpayable_replacement_is_skipped_and_nothing_else_is_excused() {
    let r = replays("rec7-kaido-3-126.json.gz", None);
    assert_eq!(used(&r, "D081"), 1, "the run is skipped once: {:?}", r.excused);
    assert_eq!(used(&r, "D083"), 0, "the sim's K.O.s are where the engine's are: {:?}", r.excused);
}

/// The decision that closes D081's run (200, Kaido at step 2) is compared as any other: one more card in a trash, or a
/// K.O.'d card's DON!! not back, fails there. A K.O.'d card still on the recorded field there is no D081 run at all.
#[test]
fn the_decision_after_d081s_run_is_compared_as_any_other() {
    let at = 200;
    let mut game = fixture("rec7-kaido-3-126.json.gz");
    let mut extra = game.moves[at].state["players"][0]["trash"][0].clone();
    extra["uid"] = serde_json::json!(-555);
    game.moves[at].state["players"][0]["trash"].as_array_mut().unwrap().push(extra);
    let f = run(&game).failure.expect("one card too many");
    assert_eq!(f.decision as usize, at, "{} {}", f.cause, f.detail);
    let mut game = fixture("rec7-kaido-3-126.json.gz");
    let rested = game.moves[at].state["players"][0]["don_rested"].as_u64().unwrap();
    game.moves[at].state["players"][0]["don_rested"] = serde_json::json!(rested - 1);
    let f = run(&game).failure.expect("a DON!! not back");
    assert_eq!(f.decision as usize, at, "{} {}", f.cause, f.detail);
    let mut game = fixture("rec7-kaido-3-126.json.gz");
    let trash = game.moves[at].state["players"][0]["trash"].as_array_mut().unwrap();
    let k = trash.iter().position(|c| c["uid"] == serde_json::json!(370)).expect("Mr. 0 is in the trash at 200");
    let mr0 = trash.remove(k);
    game.moves[at].state["players"][0]["characters"].as_array_mut().unwrap().push(mr0);
    let f = run(&game).failure.expect("not carried out");
    assert_eq!(f.decision, 194, "{} {}", f.cause, f.detail);
}

/// D083's one adoption of the trash order holds only for the same cards: one card too many, or one too few, in the
/// recording's trash at the first decision after Kaido's effect leaves the failure where it is.
#[test]
fn the_trash_order_is_adopted_only_for_the_same_cards() {
    let at = 202;
    let mut game = fixture("rec7-kaido-3-126.json.gz");
    let mut extra = game.moves[at].state["players"][0]["trash"][0].clone();
    extra["uid"] = serde_json::json!(-555);
    game.moves[at].state["players"][0]["trash"].as_array_mut().unwrap().push(extra);
    let f = run(&game).failure.expect("one card too many");
    assert_eq!(f.decision as usize, at, "{} {}", f.cause, f.detail);
    let mut game = fixture("rec7-kaido-3-126.json.gz");
    game.moves[at].state["players"][0]["trash"].as_array_mut().unwrap().pop();
    let f = run(&game).failure.expect("one card too few");
    assert_eq!(f.decision as usize, at, "{} {}", f.cause, f.detail);
}

/// The recording's order is taken only for the places of the cards Kaido's effect K.O.'d (Mr. 0, 370, and Mr. 8, 170):
/// with those two swapped in the recording's trash from the first decision after the effect on, the engine takes that
/// order once (D083) and the game follows.
#[test]
fn the_trash_takes_the_recordings_order_of_the_cards_the_effect_kod_once_after_the_effect() {
    let mut game = fixture("rec7-kaido-3-126.json.gz");
    for m in &mut game.moves[202..] {
        let trash = m.state["players"][0]["trash"].as_array_mut().unwrap();
        let at = |u: i64| trash.iter().position(|c| c["uid"] == serde_json::json!(u)).unwrap();
        let (p, q) = (at(370), at(170));
        trash.swap(p, q);
    }
    let r = run(&game);
    assert!(r.failure.is_none(), "{:?}", r.failure.map(|f| (f.decision, f.cause, f.detail)));
    assert_eq!((used(&r, "D081"), used(&r, "D083")), (1, 1), "the run, and the one adoption: {:?}", r.excused);
}

/// Two cards of that trash that the effect never K.O.'d (500 OP14-066 and 220 OP15-066, trashed long before) swapped in
/// the recording are no D083's: the engine keeps its order and the table fails.
#[test]
fn the_trash_order_of_cards_the_effect_did_not_ko_is_not_adopted() {
    let mut game = fixture("rec7-kaido-3-126.json.gz");
    for m in &mut game.moves[202..] {
        m.state["players"][0]["trash"].as_array_mut().unwrap().swap(0, 1);
    }
    let f = run(&game).failure.expect("not adopted");
    assert_eq!(f.decision, 202, "{} {}", f.cause, f.detail);
}
