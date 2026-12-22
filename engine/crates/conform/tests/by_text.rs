//! Cards that follow their printed text, replayed against real recordings of the sim (D068, D069).
//! Each game is cut a few decisions after the one the entry is about (`fixtures/bytext-*`). The near
//! misses are the same games with one thing changed in the recording, which the replay must refuse.

use std::collections::BTreeSet;
use std::path::Path;

use flate2::Compression;
use flate2::write::GzEncoder;
use optcg_cards::testing::set_db;
use optcg_conform::load::{RecordedGame, load_games};
use optcg_conform::replay::{GameReport, ReplayOptions, replay};
use serde_json::{Value, json};
use std::io::Write;

mod common;
use common::*;

fn fixture(name: &str) -> RecordedGame {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(format!("bytext-{name}.json.gz"));
    let loaded = load_games(&[path]);
    assert!(loaded.unreadable.is_empty(), "{:?}", loaded.unreadable);
    loaded.games.into_iter().next().expect("one game")
}

/// The fixture with `edit` applied to its JSON, written to a file of its own and read back.
fn doctored(name: &str, edit: impl Fn(&mut Value)) -> RecordedGame {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(format!("bytext-{name}.json.gz"));
    let mut text = String::new();
    std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(std::fs::File::open(&path).expect("fixture")), &mut text).expect("gzip");
    let mut game: Value = serde_json::from_str(&text).expect("json");
    edit(&mut game);
    let out = std::env::temp_dir().join(format!("bytext-{name}-{}.json.gz", std::process::id()));
    let mut gz = GzEncoder::new(std::fs::File::create(&out).expect("temp file"), Compression::fast());
    gz.write_all(game.to_string().as_bytes()).expect("write");
    gz.finish().expect("finish");
    let loaded = load_games(std::slice::from_ref(&out));
    let _ = std::fs::remove_file(&out);
    assert!(loaded.unreadable.is_empty(), "{:?}", loaded.unreadable);
    loaded.games.into_iter().next().expect("one game")
}

fn run(game: &RecordedGame) -> GameReport {
    let opts = ReplayOptions { allow_unsupported: true, search_nodes: 400, ..ReplayOptions::default() };
    replay(set_db("1.46b"), game, &diffs(), &opts)
}

fn no_failure(report: &GameReport) {
    assert!(report.failure.is_none(), "{:?}", report.failure.as_ref().map(|f| (f.decision, f.cause.clone(), f.detail.clone())));
}

fn failure_at(report: &GameReport) -> (u32, String) {
    let f = report.failure.as_ref().expect("the replay fails");
    (f.decision, f.cause.clone())
}

// ---------------------------------------------------------------------------------------------
// D068: the sim offers more

/// Game 1431, decision 107: Shiryu's [On Play] offers three of the player's own Characters and the
/// opponent's three. The words say the opponent's; the replay goes on, and the player picked an opponent's.
/// The whole game is the fixture, and it leaves the rules at 164 by D025.
#[test]
fn an_own_character_the_sim_offers_beside_the_opponents_is_excused() {
    let report = run(&fixture("shiryu-1431"));
    no_failure(&report);
    assert_eq!(report.left_rules, Some((164, "D025".to_owned())), "the game leaves the rules later, by another entry");
    assert!(report.excused.get("D068").copied().unwrap_or(0) >= 1, "{:?}", report.excused);
    assert!(report.matched > 107, "{} decisions matched", report.matched);
}

/// Game 826, decision 70, and game 3024, decision 115: the player picked one of their own Characters,
/// which the words don't allow. The game leaves the rules there.
#[test]
fn an_extra_card_the_player_took_ends_the_replay() {
    for (name, at) in [("shiryu-taken-826", 70), ("tamago-taken-3024", 115)] {
        let report = run(&fixture(name));
        no_failure(&report);
        assert_eq!(report.left_rules, Some((at, "D068".to_owned())), "{name}");
    }
}

/// An opponent's Character the recording offers and our engine doesn't is no extra: only an own one is.
#[test]
fn an_opponents_character_missing_from_our_options_is_still_a_failure() {
    let game = doctored("shiryu-1431", |g| {
        let m = &mut g["moves"][107];
        let chosen = m["actions"][m["chosen"].as_u64().unwrap() as usize].clone();
        m["actions"].as_array_mut().unwrap().retain(|a| *a != json!({"kind": "click", "card": -280}));
        m["chosen"] = json!(m["actions"].as_array().unwrap().iter().position(|a| *a == chosen).unwrap());
    });
    let report = run(&game);
    assert_eq!(failure_at(&report).0, 107, "{:?}", report.failure.as_ref().map(|f| f.cause.clone()));
}

/// The sim's own name for the button stays: a recording whose button is named for the opponent's
/// Characters is not the recording of this card, and the engine's `SelectTargets` is what matches.
#[test]
fn the_select_button_keeps_the_sims_name() {
    let game = doctored("shiryu-1431", |g| {
        g["moves"][107]["actions"][0] = json!({"kind": "button", "button": "SelectEnemyCharacters", "choice": 0});
    });
    let report = run(&game);
    assert_eq!(failure_at(&report).0, 107, "the renamed button is a difference nothing excuses");
}

// ---------------------------------------------------------------------------------------------
// D069: the sim does more

/// The sim's own line gives the recorded decision, the Leader lacks the name or the type, and the
/// table is the recorded one but for the open question or the power: the game leaves the rules there.
#[test]
fn an_effect_the_sim_runs_and_the_words_forbid_ends_the_replay() {
    for (name, at) in [("milky-1111", 254), ("insolent-1007", 59), ("wbk-1198", 151), ("lim-2801", 115)] {
        let report = run(&fixture(name));
        no_failure(&report);
        assert_eq!(report.left_rules, Some((at, "D069".to_owned())), "{name}");
    }
}

/// Lim's Leader at +2000 and not +1000: the engine, which gives it nothing, differs from the recording
/// by more than the +1000 the words forbid.
#[test]
fn a_leader_with_more_power_than_lim_gives_is_still_a_failure() {
    let game = doctored("lim-2801", |g| {
        let leader = &mut g["moves"][115]["state"]["players"][1]["leader"];
        let power = leader["power"].as_i64().unwrap();
        leader["power"] = json!(power + 1000);
    });
    let report = run(&game);
    assert_eq!(report.left_rules, None);
    assert_eq!(failure_at(&report).0, 115);
}

/// Milky not rested in the recorded table: the engine rests her, so the tables part by more than
/// what the skipped step would have done.
#[test]
fn a_milky_the_recording_has_not_rested_is_still_a_failure() {
    let game = doctored("milky-1111", |g| {
        let state = &mut g["moves"][254]["state"];
        for seat in 0..2 {
            for c in state["players"][seat]["characters"].as_array_mut().unwrap() {
                if c["id"] == "OP08-032" {
                    c["rested"] = json!(false);
                }
            }
        }
    });
    let report = run(&game);
    assert_eq!(report.left_rules, None, "{:?}", report.left_rules);
    assert_eq!(failure_at(&report).0, 254);
}

/// The sim's line must give the recorded decision: with another card in the recorded hand, it doesn't,
/// and the failure stays a failure.
#[test]
fn a_recording_the_sims_own_line_does_not_give_is_a_failure() {
    let game = doctored("insolent-1007", |g| {
        g["moves"][59]["state"]["turn"] = json!(99);
    });
    let report = run(&game);
    assert_eq!(report.left_rules, None);
    assert_eq!(failure_at(&report).0, 59);
}

/// The extra is excused for the card of the file at its step only: the same offer in the effect of another
/// card is a failure at that decision.
#[test]
fn the_same_extra_asked_by_another_card_is_a_failure() {
    let game = doctored("shiryu-1431", |g| {
        g["moves"][107]["state"]["effect"]["card"] = json!(500);
    });
    let report = run(&game);
    assert_eq!(report.left_rules, None);
    assert_eq!(failure_at(&report).0, 107);
}

/// Under a Leader that has the name the words ask, nothing is skipped, so nothing is excused.
#[test]
fn under_the_right_leader_the_step_is_not_skipped_and_nothing_is_excused() {
    let game = doctored("insolent-1007", |g| {
        g["moves"][59]["state"]["players"][0]["leader"]["id"] = json!("OP14-041");
    });
    let report = run(&game);
    assert_eq!(report.left_rules, None);
    assert_eq!(failure_at(&report).0, 59);
}

/// The uses of the move before a stop count for nothing: no table after it was compared.
#[test]
fn the_card_of_the_last_move_before_a_stop_earns_no_use() {
    let report = run(&fixture("insolent-1007"));
    assert_eq!(report.left_rules, Some((59, "D069".to_owned())));
    let used = report.uses.get("EB03-029");
    assert!(used.is_none_or(|u| !u.steps.contains(&(0, 2))), "{used:?}");
}

// ---------------------------------------------------------------------------------------------
// D053: the name of a Character at negative power

/// Game 3043: at decision 38 seat 1 has a Rock at -1000 and another at 3000, so "if you have a [Rock]"
/// holds under either reading. The rule change makes no difference there and the game replays clean
/// to its last decision.
#[test]
fn a_name_kept_by_another_character_leaves_the_game_clean() {
    let game = fixture("rock-3043");
    let report = run(&game);
    no_failure(&report);
    assert_eq!(report.left_rules, None);
    assert!(!report.excused.contains_key("D053"), "{:?}", report.excused);
    let skipped: usize = report.excused.get("D032").copied().unwrap_or(0) as usize;
    assert_eq!(report.matched as usize + skipped, game.moves.len(), "every decision of the game");
}

/// The same game with the opponent's Leader at +5000 in the recording from decision 36 on is a failure
/// at 36, not a stop: a difference of another kind is not the name rule.
#[test]
fn another_difference_is_not_filed_as_d053() {
    let game = doctored("rock-3043", |g| {
        let leader = &mut g["moves"][36]["state"]["players"][0]["leader"];
        let power = leader["power"].as_i64().unwrap();
        leader["power"] = json!(power + 5000);
    });
    let report = run(&game);
    assert_eq!(report.left_rules, None);
    assert_eq!(failure_at(&report).0, 36);
}

/// What makes the sim's reading and ours part: a named Character below 0, nobody else of that name at 0
/// or more, and a card of the same player that asks for the name and lacks it.
#[test]
fn the_name_rule_applies_only_to_a_lone_character_below_zero() {
    let db = set_db("1.46b");
    let card = |id: &str, uid: i64, power: i64| json!({"id": id, "uid": uid, "power": power});
    let table = |rock: Value, extra: Vec<Value>, asker_seat: usize| {
        let mut players = [json!({"characters": [], "hand": [], "leader": null}), json!({"characters": [], "hand": [], "leader": null})];
        players[0]["characters"] = json!([rock]);
        players[0]["characters"].as_array_mut().unwrap().extend(extra);
        players[asker_seat]["hand"] = json!([card("OP10-008", 9, 0)]);
        json!({"players": players})
    };
    let lone = table(card("OP10-017", 1, -1000), vec![], 0);
    assert!(optcg_conform::by_text::reads_a_name(&db, &lone, false), "the lone Rock at -1000");
    let kept = table(card("OP10-017", 1, -1000), vec![card("OP10-017", 2, 3000)], 0);
    assert!(!optcg_conform::by_text::reads_a_name(&db, &kept, false), "another Rock at 3000");
    let alive = table(card("OP10-017", 1, 0), vec![], 0);
    assert!(!optcg_conform::by_text::reads_a_name(&db, &alive, false), "at 0 the sim counts it too");
    let theirs = table(card("OP10-017", 1, -1000), vec![], 1);
    assert!(!optcg_conform::by_text::reads_a_name(&db, &theirs, false), "the asker is the other player's");
    assert!(optcg_conform::by_text::reads_a_name(&db, &kept, true), "where it could arise");
}

/// The right difference made by another card is no D069: the effect the sim asks must be the card's own,
/// at or after the stopped step, and a power must come from a card that was played.
#[test]
fn a_difference_made_by_another_card_is_not_the_stopped_cards() {
    use optcg_conform::by_text::comes_from_its_own_step as own;
    let effect = json!({"card": 7, "step": 2, "targets": []});
    assert!(own(&effect, Some(7), "trash", 2, true, 0), "its own effect, at the stopped step");
    assert!(own(&effect, Some(7), "characters", 1, true, 0), "a later step of it");
    assert!(!own(&effect, Some(8), "hand", 1, true, 0), "another card's effect is asked");
    assert!(!own(&effect, Some(7), "trash", 3, true, 0), "an earlier step than the one asked");
    assert!(!own(&Value::Null, Some(7), "trash", 1, true, 0), "no effect is asked at all");
    assert!(own(&Value::Null, Some(7), "characters", 1, false, 1000), "a power given by a card in play");
    assert!(!own(&Value::Null, Some(7), "hand", 1, false, 1000), "a power given by a card still in the hand");
}

// ---------------------------------------------------------------------------------------------
// The entries and the file

/// The cards of D068 and D069 are the cards of `by-text.jsonl`, each in one of them.
#[test]
fn the_cards_of_the_entries_are_the_cards_of_the_file() {
    let diffs = diffs();
    let of = |id: &str| -> BTreeSet<String> { diffs.entry(id).expect(id).cards.iter().cloned().collect() };
    let (a, b) = (of("D068"), of("D069"));
    assert!(a.is_disjoint(&b));
    let file: BTreeSet<String> = optcg_cards::by_text::lines().ids().map(str::to_owned).collect();
    assert_eq!(a.union(&b).cloned().collect::<BTreeSet<_>>(), file);
    assert_eq!(diffs.entry("D068").unwrap().kind, "offered_not_allowed");
    assert_eq!(diffs.entry("D069").unwrap().kind, "left_rules");
    assert!(diffs.stops_game("D069") && diffs.stops_game("D053") && !diffs.stops_game("D068"));
    assert_eq!(diffs.entry("D053").unwrap().kind, "rule_fix");
}

/// EB05-006's bottom take can never be seen acting, so no step on that way is reached: not the take,
/// not the choice after it. The top way is, down to the two buffs.
#[test]
fn the_bottom_take_of_eb05_006_is_never_reached() {
    let db = set_db("1.46b");
    let def = db.def(db.idx("EB05-006").unwrap());
    let reached = optcg_core::effects::order::step_seats(&def.actions[0]);
    let reached: Vec<usize> = (0..reached.len()).filter(|&i| reached[i] != [false, false]).collect();
    assert_eq!(reached, [0, 3, 4, 5, 6]);
}
