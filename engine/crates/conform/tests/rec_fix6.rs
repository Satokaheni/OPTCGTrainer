//! The 1,200 games recorded on 2026-12-21 (waves 5 and 6 and the rest) whose replay stopped at a difference nothing explained.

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

/// The replay has no failure and ends where `left` says, or nowhere.
fn replays(name: &str, left: Option<(u32, &str)>) -> GameReport {
    let game = fixture(name);
    let r = run(&game);
    assert!(r.failure.is_none(), "{name}: {:?}", r.failure.map(|f| (f.decision, f.cause, f.detail)));
    assert_eq!(r.left_rules, left.map(|(d, id)| (d, id.to_owned())), "{name}");
    if left.is_none() {
        assert_eq!(r.matched as usize, game.moves.len(), "{name}: every decision matches");
    }
    r
}


/// Run 1 game 3, decision 2: Carrot (OP08-021) has no {Minks} Character and the player presses her
/// ability. The sim's `last_noop` says the pick changed something (its own selection stays up), though no
/// table does (D050).
#[test]
fn a_press_of_carrot_with_no_minks_character_is_skipped() {
    let r = replays("rec6-carrot-3.json.gz", None);
    assert!(r.excused.get("D050").copied().unwrap_or(0) >= 1, "{:?}", r.excused);
}

/// Run 4 game 9, decision 12: the hit Life card is in the hand at the [Trigger] question and a Character on
/// the field has a Life count in a [When Attacking] condition (D008).
#[test]
fn a_life_count_in_an_ability_that_is_no_passive_does_not_stop_the_trigger_question() {
    let r = replays("rec6-life-fuza-9.json.gz", None);
    assert!(r.excused.get("D008").copied().unwrap_or(0) >= 1, "{:?}", r.excused);
}

/// Run 1 games 21 and 37, decision 2: EB04-001 is a Leader in each game, whose first player is the second seat;
/// the power the first table was matched to must not last into the first turn.
#[test]
fn a_power_matched_to_the_first_table_does_not_last_into_the_first_turn() {
    replays("rec6-bonney-21.json.gz", None);
    replays("rec6-bonney-37.json.gz", None);
}

/// Run 3 game 129, decision 11: the first damage of a [Double Attack] asks its [Trigger] in the sim's state
/// `Life_DoubleTriggering`.
#[test]
fn the_first_hit_of_a_double_attack_asks_its_trigger_in_its_own_state() {
    replays("rec6-double-129.json.gz", None);
}

/// Run 3 game 6, decision 10: Foxy's [When Attacking] asks "use this?" with 1 DON!! on the field for "DON!! -3".
#[test]
fn an_effect_whose_don_price_the_field_cannot_pay_is_skipped() {
    let game = fixture("rec6-foxy-6.json.gz");
    let r = run(&game);
    assert!(r.failure.is_none(), "{:?}", r.failure.map(|f| (f.decision, f.cause, f.detail)));
    assert_eq!(r.left_rules, None);
    assert_eq!(r.excused.get("D071").copied().unwrap_or(0), 1, "{:?}", r.excused);
    assert_eq!(r.matched as usize, game.moves.len() - 1, "the question is skipped, every other decision matches");
}

/// Run 2 game 261, decision 65: Fukaboshi's replacement is asked with no [Shirahoshi] or [Fish-Man Island] to rest.
#[test]
fn a_replacement_with_nothing_to_rest_is_skipped() {
    let game = fixture("rec6-fukaboshi-261.json.gz");
    let r = run(&game);
    assert!(r.failure.is_none(), "{:?}", r.failure.map(|f| (f.decision, f.cause, f.detail)));
    assert_eq!(r.left_rules, None);
    assert!(r.excused.get("D016").copied().unwrap_or(0) >= 1, "{:?}", r.excused);
    assert_eq!(r.matched as usize, game.moves.len() - 1, "the prompt is skipped, every other decision matches");

}

/// The press of Carrot's ability is skipped only where nothing else changed: another option, a new line,
/// or another table at the next decision, and the engine's refusal stays what the replay reports.
#[test]
fn a_press_of_carrot_that_changed_something_is_not_skipped() {
    let refused = |mutate: &dyn Fn(&mut RecordedGame), what: &str| {
        let mut game = fixture("rec6-carrot-3.json.gz");
        mutate(&mut game);
        let r = run(&game);
        let f = r.failure.unwrap_or_else(|| panic!("{what}: the replay went on"));
        assert_eq!(f.decision, 2, "{what}");
        assert!(f.cause.starts_with("options: the engine refuses the recorded pick"), "{what}: {}", f.cause);
    };
    refused(&|g| g.moves[3].actions.push(serde_json::json!({"kind": "end_turn"})), "another option next");
    refused(&|g| g.moves[3].log.push("[You] something happened".to_owned()), "a new line");
    refused(&|g| g.moves[3].state["players"][1]["don_active"] = serde_json::json!(9), "another table");
}

/// Run 1 game 90 (decision 2) and run 3 game 15 (decision 2): EB04-060's data has cost 0 and rests the 2 DON!!
/// in its first step, so the sim lists the Event in the hand with 1 active DON!! (D070). The first game
/// plays something else; in the second the player presses it and the sim runs the Event without paying.
#[test]
fn an_event_listed_with_too_few_don_is_excused_and_pressing_it_ends_the_replay() {
    let r = replays("rec6-hawk-90.json.gz", None);
    assert!(r.excused.get("D070").copied().unwrap_or(0) >= 1, "{:?}", r.excused);
    replays("rec6-hawk-pressed-15.json.gz", Some((2, "D070")));
}

/// Run 4 game 150, decision 99: a Counter Event K.O.'s the attacker (Perona OP14-111) and the sim has the battle
/// over at once, while it asks her [On K.O.] (D033).
#[test]
fn an_on_ko_of_the_attacker_that_a_counter_event_removed_is_asked_after_the_battle_in_the_sim() {
    let r = replays("rec6-perona-150.json.gz", None);
    assert!(r.excused.get("D033").copied().unwrap_or(0) >= 1, "{:?}", r.excused);
}

/// Run 1 game 127, decision 12: Foxy's question comes first, and the engine is already at the other player's
/// [On Your Opponent's Attack] effect (OP16-080's redirect), which it asks next (D071).
#[test]
fn the_effect_the_engine_asks_next_is_the_other_players() {
    let game = fixture("rec6-foxy-before-teach-127.json.gz");
    let r = run(&game);
    assert!(r.failure.is_none(), "{:?}", r.failure.map(|f| (f.decision, f.cause, f.detail)));
    assert_eq!(r.excused.get("D071").copied().unwrap_or(0), 1, "{:?}", r.excused);
}

/// Trial 1 (old-format cards), game 0, decision 49: a card in the trash has `sick: true` in the sim and
/// false in the engine, at the table before the span of OP05-041. D015 excuses that mark, in every
/// compare, the span's included.
#[test]
fn the_table_before_an_old_effect_leaves_out_the_sick_mark_of_cards_off_the_field() {
    for n in 0..3 {
        let game = fixture(&format!("trial1-{n}.json.gz"));
        let r = run(&game);
        let sick = r.failure.as_ref().is_some_and(|f| f.cause.contains(".sick"));
        assert!(!sick, "trial1-{n}: {:?}", r.failure.map(|f| (f.decision, f.cause)));
    }
}

/// Trial 1, game 0, decision 64: OP01-055 (You Can Be My Samurai!!!, "You may rest 2 of your Characters:
/// Draw 2 cards") is in the hand and the player has one Character. The sim lists no ability (27743:
/// `SelfTapCharacters` needs that many untapped Characters), the engine lists the Event, as it does for
/// the other Events whose price it can't count first (D062).
#[test]
fn an_old_event_with_a_price_of_characters_it_cannot_rest_is_listed_by_the_engine_only() {
    let game = fixture("trial1-0.json.gz");
    let r = run(&game);
    assert!(r.excused.get("D062").copied().unwrap_or(0) >= 1, "{:?} {:?}", r.excused, r.failure.map(|f| (f.decision, f.cause)));
}

/// Trial 2 (old-format cards in 20 recorded games): the games that stopped at a difference nothing explained.
fn trial2(n: u32) -> GameReport {
    let game = fixture(&format!("trial2-{n}.json.gz"));
    run(&game)
}

fn stopped_at(r: &GameReport) -> Option<(u32, String)> {
    r.failure.as_ref().map(|f| (f.decision, f.cause.clone()))
}

/// Games 3, 8 and 10, decisions 74, 216 and 147: the engine lists OP05-028 (Doflamingo, "You may trash this
/// Character: K.O. up to 1 of your opponent's rested Characters with a cost of 2 or less") and the sim
/// doesn't, because no opponent Character has a cost of 2 or less (27663 with `ActionCanChooseNoTarget`
/// false). The cost, trashing herself, can be paid and "up to 1" may take nobody (D062).
#[test]
fn an_old_ko_with_no_character_in_reach_is_listed_by_the_engine_only() {
    for n in [3, 8, 10] {
        let r = trial2(n);
        assert!(r.excused.get("D062").copied().unwrap_or(0) >= 1, "trial2-{n}: {:?} {:?}", r.excused, stopped_at(&r));
        assert!(stopped_at(&r).is_none_or(|(_, c)| !c.contains("OP05-028")), "trial2-{n}: {:?}", stopped_at(&r));
    }
}

/// Games 1, 6 and 16, decisions 32, 3 and 6: the recording lists a newer Leader's ability (OP08-001, OP06-021).
#[test]
fn a_newer_leaders_ability_in_a_deck_of_old_cards_is_listed() {
    for n in [1, 6, 16] {
        let r = trial2(n);
        assert!(stopped_at(&r).is_none_or(|(_, c)| !c.contains("only the recording has use the ability")), "trial2-{n}: {:?}", stopped_at(&r));
    }
}


fn trial3(n: u32) -> GameReport {
    run(&fixture(&format!("trial3-{n}.json.gz")))
}

/// Trial 3, game 15, decision 172: OP05-033 (Baby 5) with a full field. The player presses "PlayWithNoEffect" twice
/// at the question of which Character to trash, then picks one. The sim's table has 2 more rested DON!! than the
/// engine's, one ① for each press: the game leaves the rules there (D072) and doesn't fail.
#[test]
fn a_press_of_play_with_no_effect_that_paid_again_stops_the_game() {
    let r = trial3(15);
    assert!(r.failure.is_none(), "{:?}", stopped_at(&r));
    assert_eq!(r.left_rules.as_ref().map(|l| l.1.as_str()), Some("D072"), "{:?}", r.left_rules);
}

/// The same game with the recorded table after the span changed so that the extra DON!! is 1, not 2 (one active
/// back), and with no extra DON!! at the span's end but the later tables as recorded: neither shows a price paid
/// again for each press, so D072 doesn't excuse them and the compares fail.
#[test]
fn a_press_of_play_with_no_effect_without_the_dons_paid_again_fails() {
    for back in [1, 2] {
        let mut game = fixture("trial3-15.json.gz");
        let side = &mut game.moves[176].state["players"][1];
        let (a, r) = (side["don_active"].as_i64().unwrap(), side["don_rested"].as_i64().unwrap());
        side["don_active"] = (a + back).into();
        side["don_rested"] = (r - back).into();
        let r = run(&game);
        assert_eq!(r.left_rules, None, "back {back}: {:?}", r.left_rules);
        assert!(r.failure.is_some(), "back {back}: the tables still differ");
    }
}

/// Trial 3, games 38, 65, 97, 125 and 167: OP03-097 as a [Trigger] draws before it asks which Character to K.O.,
/// and the player cancels there. The sim keeps the draw (it ends only the steps that are left, 25402), so the span
/// is no free Cancel that puts the engine back before the [Trigger]: the deck is one card short in the sim.
#[test]
fn a_cancel_after_an_old_trigger_drew_keeps_the_draw() {
    for n in [38, 65, 97, 125, 167] {
        let r = trial3(n);
        assert!(stopped_at(&r).is_none_or(|(_, c)| !c.contains("players.deck")), "trial3-{n}: {:?}", stopped_at(&r));
    }
}

/// Trial 3: the engine listed an old [Activate: Main] or [Trigger] whose price is a card from the hand when the
/// hand was empty (OP05-021 in games 23 and 152; OP05-105 and OP05-041 likewise) and the sim didn't (27640), and
/// the six games where "only the recording has" the ability of a newer card (OP12-091, ST19-005, OP14-005,
/// ST37-007, OP08-001, ST23-005) went on from that listing: the gap filler had played the engine's extra move.
#[test]
fn an_old_price_of_hand_cards_is_not_offered_with_too_few_in_the_hand() {
    for n in [23, 152, 48, 57, 73, 87, 104, 146] {
        assert_eq!(stopped_at(&trial3(n)), None, "trial3-{n}");
    }
}
