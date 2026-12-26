//! The 2,400 games recorded on 2026-12-25 (rec8): the three whose replay stopped at a difference nothing explained, and the
//! near misses each repair must refuse. Fixtures are cut from the recordings (`rec8-*.json.gz`).

use optcg_cards::testing::set_db;
use serde_json::json;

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

/// The decision where the replay of an edited recording fails, if it does.
fn fails_at(game: &RecordedGame) -> Option<u32> {
    run(game).failure.map(|f| f.decision)
}

// ---------------------------------------------------------------------------------------------
// `r8o1-150` at 28: OP10-099 Kid's [End of Your Turn] after P-106's flip (D049)

/// P-106 Monkey.D.Luffy flipped the top Life card face up at decision 27 and Kid's "use this?" was still asked at 28
/// (`FacedownLife` is read once, when the ability is queued), answered with Cancel. At 166 the same, answered with Use:
/// the sim flipped a card that was up (nothing changed) and asked the target step (167), left with nothing. The engine
/// reads the price again and never asks.
#[test]
fn kids_question_after_another_flip_turned_the_top_card_up_is_skipped() {
    let r = replays("rec8-kid-1-150.json.gz", None);
    assert_eq!(used(&r, "D049"), 2, "{:?}", r.excused);
}

#[test]
fn d049_refuses_a_use_a_card_that_stayed_down_and_a_third_button() {
    let name = "rec8-kid-1-150.json.gz";
    // Use, and the sim's run changed the table (another card turned up): not nothing.
    let mut g = fixture(name);
    g.moves[28].chosen = 1;
    for m in &mut g.moves[29..] {
        m.state["players"][0]["life"][0]["face_up"] = json!(true);
    }
    assert!(fails_at(&g).is_some_and(|d| d <= 29), "the player pressed Use and the sim flipped another card");
    let mut g = fixture(name);
    for m in &mut g.moves[167..] {
        m.state["players"][0]["characters"][0]["rested"] = json!(true);
    }
    assert!(fails_at(&g).is_some_and(|d| d <= 167), "the second run changed a Character: not nothing");
    // The top card of seat 0 was never face down in the recording's last decisions: the question isn't the one after a flip.
    let mut g = fixture(name);
    for m in &mut g.moves[20..=28] {
        let life = m.state["players"][0]["life"].as_array_mut().expect("life");
        for c in life.iter_mut() {
            c["face_up"] = json!(true);
        }
    }
    assert!(fails_at(&g).is_some(), "no flip in this turn before the question");
    let mut g = fixture(name);
    g.moves[28].actions.push(json!({"kind": "button", "button": "SelectFriendlyTargets", "choice": 0}));
    assert!(fails_at(&g).is_some_and(|d| d <= 28), "a third button");
}

// ---------------------------------------------------------------------------------------------
// `r8o2-164` at 100 and 104: OP05-099 Amazon's [On Your Opponent's Attack] while she can't be rested (D044)

/// OP18-068 Senor Pink's [On Play] marked Amazon "can't be rested until next turn ends"; her "You may rest this
/// Character:" is asked in the Block Step all the same and the press changes nothing.
#[test]
fn amazons_question_while_she_cant_be_rested_is_skipped() {
    let r = replays("rec8-amazon-2-164.json.gz", None);
    assert!(used(&r, "D044") >= 2, "decisions 100 and 104: {:?}", r.excused);
}

#[test]
fn d044_prompt_refuses_a_card_never_marked_and_a_press_that_changed_something() {
    let name = "rec8-amazon-2-164.json.gz";
    let mut g = fixture(name);
    for m in &mut g.moves {
        m.log.retain(|l| !l.contains("can't be rested"));
    }
    assert!(fails_at(&g).is_some_and(|d| d <= 100), "no line of the mark in the recording");
    let mut g = fixture(name);
    g.moves[101].state["players"][0]["life"].as_array_mut().expect("life").pop();
    assert!(fails_at(&g).is_some_and(|d| d <= 101), "the press changed the table");
    let mut g = fixture(name);
    g.moves[100].actions.push(json!({"kind": "button", "button": "SelectFriendlyTargets", "choice": 0}));
    assert!(fails_at(&g).is_some_and(|d| d <= 100), "a third button");
    let mut g = fixture(name);
    let amazon = g.moves[100].state["players"][1]["characters"].as_array_mut().expect("characters");
    for c in amazon.iter_mut().filter(|c| c["id"] == "OP05-099") {
        c["rested"] = json!(true);
    }
    assert!(fails_at(&g).is_some(), "a rested Amazon can't pay in any case");
}

// ---------------------------------------------------------------------------------------------
// `r8o5-80` at 72: OP09-014 Limejuice and a [Blocker] OP10-099 Kid gave (D068)

/// Kid gave ST36-001 Cavendish [Blocker] until the end of the opponent's next turn (decision 67). Limejuice's "[Blocker]
/// Character that has 4000 power or less" is rightly offered it by the engine, which D068 had forbidden because the table
/// shows no passive [Blocker]. The sim also lists ST09-006 (no [Blocker]) and the player picks it: the game stops there.
#[test]
fn a_blocker_an_effect_gave_is_an_option_of_limejuice() {
    replays("rec8-limejuice-5-80.json.gz", Some((72, "D068")));
}

// ---------------------------------------------------------------------------------------------
// OP10-048 Sai (D069): the Character goes to its owner's hand, not to the bottom of the deck

/// Rec6 run 3 game 62 at 19 and old game 2578 at 170: Sai's [On Play] takes the opponent's Character at cost 1 or less. The
/// sim's data puts it at the bottom of the deck (`SendToDeckBottom`), the print says "to the owner's hand" and the engine
/// follows the print: the game stops there as left the rules.
#[test]
fn sais_bounce_to_the_hand_stops_the_game_where_the_sim_bins_the_card() {
    replays("rec8-sai-6-62.json.gz", Some((19, "D069")));
    replays("rec8-sai-old-2578.json.gz", Some((170, "D069")));
}

#[test]
fn d069_refuses_a_sai_target_that_went_elsewhere() {
    for (name, at) in [("rec8-sai-6-62.json.gz", 19usize), ("rec8-sai-old-2578.json.gz", 170usize)] {
        let mut g = fixture(name);
        // The card is not first in its owner's deck list: not the bottom.
        let x = g.moves[at - 1].actions[g.moves[at - 1].chosen]["card"].as_i64().expect("a click");
        let seat = usize::from(x < 0);
        let deck = g.moves[at].state["players"][seat]["deck"].as_array_mut().expect("deck");
        let first = deck.remove(0);
        deck.push(first);
        assert!(fails_at(&g).is_some_and(|d| d as usize <= at), "{name}: a card in another place of the deck");
        // The pick is another card.
        let mut g = fixture(name);
        let chosen = g.moves[at - 1].chosen;
        g.moves[at - 1].actions[chosen]["card"] = json!(x + 10);
        assert!(fails_at(&g).is_some_and(|d| d as usize <= at), "{name}: another pick");
    }
}

// ---------------------------------------------------------------------------------------------
// Fix round 4: the review's near misses (I1, M1, M2) and the ST38-013 stop on a recording (I2)

/// I1. At 167 (Kid's target step) the player clicks OP10-106 Killer, an active {Supernovas} Character, the only target listed.
/// In the sim it gains [Blocker] and the table doesn't change: D049 may skip only decisions that picked nothing.
#[test]
fn d049_refuses_a_real_pick_at_the_effects_later_step() {
    let mut g = fixture("rec8-kid-1-150.json.gz");
    assert_eq!(g.moves[167].actions[1], json!({"kind": "click", "card": 140}));
    g.moves[167].chosen = 1;
    assert!(fails_at(&g).is_some_and(|d| d <= 168), "a pick at the effect's later step is swallowed");
}

/// M1. The opponent's side changes across the skipped span (a Character gone from 168 on): caught at the span, not after it.
#[test]
fn d049_compares_the_opponents_side_across_the_span() {
    let mut g = fixture("rec8-kid-1-150.json.gz");
    for m in &mut g.moves[168..] {
        let chars = m.state["players"][1]["characters"].as_array_mut().expect("characters");
        if let Some(at) = chars.iter().position(|c| c["uid"] == json!(-170)) {
            let c = chars.remove(at);
            m.state["players"][1]["trash"].as_array_mut().expect("trash").push(c);
        }
    }
    assert!(fails_at(&g).is_some_and(|d| d <= 166), "the opponent's side changed across the span");
}

/// M2. The decision after the press is still Amazon's effect (a later step): the skip may not pass it unchecked.
#[test]
fn d044_refuses_a_next_decision_that_is_still_the_effect() {
    let mut g = fixture("rec8-amazon-2-164.json.gz");
    g.moves[101].state["effect"] = json!({"card": -490, "step": 2, "targets": []});
    assert!(fails_at(&g).is_some_and(|d| d <= 101), "a later decision of the same effect is skipped unchecked");
    for m in &mut g.moves[102..] {
        let life = m.state["players"][0]["life"].as_array_mut().expect("life");
        if let Some(c) = life.pop() {
            m.state["players"][0]["trash"].as_array_mut().expect("trash").push(c);
        }
    }
    assert!(fails_at(&g).is_some_and(|d| d <= 101), "and the effect's Life trashed after it");
}

/// I2. `r7o2-39` at 39 (the opponent has no Character) and `r7o3-42` at 29 (one of printed cost 4 or more): the sim
/// K.O.s a Character the print gives it no K.O. for, so the game stops there as left the rules (D069). The matcher's own
/// near misses (printed against current cost) are `d069_stops_at_mr_5s_k_o_by_the_printed_cost_of_the_opponents_characters`.
#[test]
fn st38_013_k_o_with_fewer_than_two_dear_characters_stops_the_game() {
    replays("rec8-st38-r7o2-39.json.gz", Some((39, "D069")));
    replays("rec8-st38-r7o3-42.json.gz", Some((29, "D069")));
}

// ---------------------------------------------------------------------------------------------
// Fix round 4, M4 (D086): ST38-013's K.O. question when nothing was picked

/// `r8o5-1` at 41: the opponent has no Character, the sim asks Mr.5's K.O. and the player presses Select with nothing
/// picked. The K.O. never happens: the question is skipped, and the game goes on to its end with the sim's tables the engine's.
#[test]
fn st38_013_k_o_question_with_nothing_picked_is_skipped() {
    let r = replays("rec8-st38-5-1.json.gz", None);
    assert_eq!(used(&r, "D086"), 1, "{:?}", r.excused);
}

#[test]
fn d086_refuses_a_pick_a_changed_table_and_another_card() {
    let name = "rec8-st38-5-1.json.gz";
    // A pick: the sim K.O.'d a Character the print forbids, as before (D069 stops the game there).
    let mut g = fixture(name);
    g.moves[41].actions.push(json!({"kind": "click", "card": -330}));
    g.moves[41].chosen = 1;
    let r = run(&g);
    assert_eq!(used(&r, "D086"), 0, "a pick is not skipped: {:?}", r.excused);
    // The table after the press differs from the engine's (a card of the hand is gone).
    let mut g = fixture(name);
    for m in &mut g.moves[42..] {
        m.state["players"][0]["hand"].as_array_mut().expect("hand").pop();
    }
    let r = run(&g);
    assert_eq!(used(&r, "D086"), 0, "a changed table is not skipped: {:?}", r.excused);
    assert!(r.failure.is_some() || r.left_rules.is_some(), "and the replay doesn't go on as if nothing happened");
    // Another card: the effect is the same step of another card.
    let mut g = fixture(name);
    for m in &mut g.moves[39..] {
        m.state = serde_json::from_str(&m.state.to_string().replace("\"ST38-013\"", "\"OP02-060\"")).expect("json");
    }
    assert_eq!(used(&run(&g), "D086"), 0, "another card");
}

/// Review 2, M2. `r8o5-1` at 41: the opponent has no Character in the engine's table, so the print gives no K.O. Here the
/// question's own table (and no other) shows two opponent's Characters of printed cost 6, so the print allows the K.O.: `d086`
/// compares nothing of that table, and only its print check (`forbidden_here`) refuses the skip.
#[test]
fn d086_refuses_a_question_whose_table_shows_two_dear_characters_the_print_allows_the_k_o_for() {
    let mut g = fixture("rec8-st38-5-1.json.gz");
    let mut dear = g.moves[41].state["players"][1]["characters"][2].clone();
    assert_eq!(dear["id"], json!("ST38-013"));
    dear["id"] = json!("OP18-016");
    let (mut a, mut b) = (dear.clone(), dear);
    a["uid"] = json!(990);
    b["uid"] = json!(980);
    g.moves[41].state["players"][0]["characters"] = json!([a, b]);
    let r = run(&g);
    assert_eq!(used(&r, "D086"), 0, "a K.O. the print allows is no D086: {:?}", r.excused);
    assert!(fails_at(&g).is_some_and(|d| d <= 41), "the replay doesn't go on past the question");
}

// ---------------------------------------------------------------------------------------------
// Review 2, M3: D049 at 166. The table after the span (168) is the opponent's PlayerTurn_Start: its hand, deck, DON!! and
// rested marks are still those of 166 (its Untap and draw come at 171 and 172), so they are compared there. At 28 the table
// after (29) is the opponent's main phase, past its Refresh, and they are left out (the real game replays whole).

fn opponent_changes(g: &mut RecordedGame, from: usize, to: usize, f: impl Fn(&mut serde_json::Value)) {
    for m in &mut g.moves[from..=to] {
        f(&mut m.state["players"][1]);
    }
}

/// The opponent's only hand card goes to the bottom of its deck from 168 on: caught at the span, not at 172.
#[test]
fn d049_compares_the_opponents_hand_and_deck_when_its_turn_has_not_begun() {
    let mut g = fixture("rec8-kid-1-150.json.gz");
    let card = g.moves[168].state["players"][1]["hand"][0].clone();
    let last = g.moves.len() - 1;
    opponent_changes(&mut g, 168, last, |p| {
        let hand = p["hand"].as_array_mut().expect("hand");
        if let Some(at) = hand.iter().position(|c| c["uid"] == card["uid"]) {
            let c = hand.remove(at);
            p["deck"].as_array_mut().expect("deck").insert(0, c);
        }
    });
    assert!(fails_at(&g).is_some_and(|d| d <= 168), "the opponent's hand and deck changed across the span");
}

/// A rested Character of the opponent's (OP02-020, uid -490) is set active at 168 to 170, before its Untap.
#[test]
fn d049_compares_the_opponents_rested_marks_when_its_turn_has_not_begun() {
    let mut g = fixture("rec8-kid-1-150.json.gz");
    opponent_changes(&mut g, 168, 170, |p| {
        for c in p["characters"].as_array_mut().expect("characters").iter_mut().filter(|c| c["uid"] == json!(-490)) {
            c["rested"] = json!(false);
        }
    });
    assert!(fails_at(&g).is_some_and(|d| d <= 168), "the opponent's rested Character was set active across the span");
}

/// A rested DON!! of the opponent's goes back to its DON!! deck at 168 to 170 (its DON!! Phase brings it back at 171).
#[test]
fn d049_compares_the_opponents_don_when_its_turn_has_not_begun() {
    let mut g = fixture("rec8-kid-1-150.json.gz");
    opponent_changes(&mut g, 168, 170, |p| {
        p["don_rested"] = json!(p["don_rested"].as_i64().expect("rested") - 1);
        p["don_deck"] = json!(p["don_deck"].as_i64().expect("deck") + 1);
    });
    opponent_changes(&mut g, 171, 171, |p| {
        p["don_active"] = json!(p["don_active"].as_i64().expect("active") - 1);
        p["don_deck"] = json!(p["don_deck"].as_i64().expect("deck") + 1);
    });
    assert!(fails_at(&g).is_some_and(|d| d <= 168), "the opponent's DON!! changed across the span");
}

// ---------------------------------------------------------------------------------------------
// Review 3, M2: D049 compares each part of the other seat unless the step that changes it lies between the span and the
// table after. Rested marks and DON!!: its Refresh (Untap) and DON!! phase. Hand and deck: its draw.

/// 168 relabelled as seat 0's own `EndingTurn` (no Refresh of seat 1 comes before it): seat 1's rested Character set active
/// at 168 to 170 is caught at the span.
#[test]
fn d049_compares_the_opponents_rested_marks_when_the_table_after_is_the_same_turn() {
    let mut g = fixture("rec8-kid-1-150.json.gz");
    g.moves[168].state["turn_player"] = json!(0);
    g.moves[168].state["phase"] = json!("EndingTurn");
    opponent_changes(&mut g, 168, 170, |p| {
        for c in p["characters"].as_array_mut().expect("characters").iter_mut().filter(|c| c["uid"] == json!(-490)) {
            c["rested"] = json!(false);
        }
    });
    assert!(fails_at(&g).is_some_and(|d| d <= 166), "the opponent's rested Character was set active across the span");
}

/// 168 relabelled as seat 1's `PlayerTurn_DrawCard` (past its Refresh, before its draw): its hand card going to the bottom
/// of its deck from 168 on is caught at the span.
#[test]
fn d049_compares_the_opponents_hand_and_deck_when_the_table_after_is_before_its_draw() {
    let mut g = fixture("rec8-kid-1-150.json.gz");
    g.moves[168].state["phase"] = json!("PlayerTurn_DrawCard");
    let card = g.moves[168].state["players"][1]["hand"][0].clone();
    let last = g.moves.len() - 1;
    opponent_changes(&mut g, 168, last, |p| {
        let hand = p["hand"].as_array_mut().expect("hand");
        if let Some(at) = hand.iter().position(|c| c["uid"] == card["uid"]) {
            let c = hand.remove(at);
            p["deck"].as_array_mut().expect("deck").insert(0, c);
        }
    });
    assert!(fails_at(&g).is_some_and(|d| d <= 166), "the opponent's hand and deck changed across the span");
}
