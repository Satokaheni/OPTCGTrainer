//! Cards that follow their printed text, replayed against real recordings of the sim (D068, D069).
//! Each game is cut a few decisions after the one the entry is about (`fixtures/bytext-*`). The near
//! misses are the same games with one thing changed in the recording, which the replay must refuse.

use std::collections::BTreeSet;
use std::path::Path;

use flate2::Compression;
use flate2::write::GzEncoder;
use optcg_cards::testing::set_db;
use optcg_conform::differences::{EngineEffect, MatchCtx, Site};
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
    let out = std::env::temp_dir().join(format!("bytext-{name}-{}-{:?}.json.gz", std::process::id(), std::thread::current().id()));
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
// Round 2: more cards by their text (D068, D069, D073, D074, D075) and the Event used for nothing (D025)

/// The nine "Your Leader gains ...", OP10-028, OP07-006 and OP07-055: the sim lists a button that declines (or
/// ends the effect early), the words don't have it, and the player pressed it: the game leaves the rules there.
/// Game, decision: OP18-057 2427 at 55, OP10-028 2155 at 16, OP07-006 2164 at 204, OP07-055 3359 at 98.
#[test]
fn a_way_out_the_sim_lists_and_the_player_took_ends_the_replay() {
    for (name, at) in [("gains-2427", 55), ("momonosuke-2155", 16), ("sterry-2164", 204), ("snake-3359", 98)] {
        let report = run(&fixture(name));
        no_failure(&report);
        assert_eq!(report.left_rules, Some((at, "D068".to_owned())), "{name}");
    }
}

/// The same game with an option the sim never had, listed beside the extra button: the twin on the sim's cards
/// no longer gives the recorded decision, and nothing excuses it.
#[test]
fn the_same_way_out_with_another_difference_is_still_a_failure() {
    let game = doctored("gains-2427", |g| {
        g["moves"][55]["actions"].as_array_mut().unwrap().push(json!({"kind": "click", "card": 99999}));
    });
    assert_eq!(failure_at(&run(&game)).0, 55);
}

/// OP07-042 Moria: the sim asks for the replacement under a Leader that isn't {The Seven Warlords of the Sea}
/// (game 864, decision 129). The words don't ask it, and the game leaves the rules there.
#[test]
fn a_replacement_the_sim_asks_for_and_the_words_do_not_ends_the_replay() {
    let report = run(&fixture("moria-864"));
    no_failure(&report);
    assert_eq!(report.left_rules, Some((129, "D069".to_owned())));
}

/// EB05-040 with no active DON!! to return, game 2431, decision 7: an Event is used for nothing, the engine pays
/// it and ends it, and the sim asks the player (Cancel). The question and the Cancel are skipped.
#[test]
fn an_event_used_for_nothing_that_the_sim_asks_about_is_skipped() {
    let report = run(&fixture("pistol-2431"));
    no_failure(&report);
    assert_eq!(report.left_rules, None);
    assert!(report.excused.get("D025").copied().unwrap_or(0) >= 1, "{:?}", report.excused);
}

/// The same as the option path, for the look list the sim shows (kurei-252, decision 228): ST38-010's spelling is
/// the one the sim's "other than" misses, so the sim lists it; EB01-061's is the one it names, so the sim would
/// leave it out too. The engine's look is without the card in each case.
#[test]
fn a_look_list_card_of_the_sims_own_spelling_is_not_excused() {
    let game = fixture("kurei-252");
    let db = set_db("1.46b");
    let effect = EngineEffect { card: -380, card_id: "OP14-091".to_owned(), action: 0, step: 1, targets: Vec::new() };
    let excused = |id: &str| {
        let mut rec = optcg_simfmt::normalize(&game.moves[228].state, game.version);
        rec = serde_json::from_str(&rec.to_string().replace("\"ST38-010\"", &format!("\"{id}\""))).expect("json");
        let mut eng = rec.clone();
        eng["shown"] = json!([]);
        let ctx = MatchCtx {
            db: &db,
            rec: &game,
            index: 228,
            recorded_table: &rec,
            engine_table: &eng,
            engine_options: &[],
            engine_effect: Some(&effect),
            resolving_trigger: None,
            outcome: None,
            ordering: None,
            battle_boosts: &[],
            trigger_trash: &[],
            sim_line: false,
            sim_action: None,
            names_line: false,
            game: None,
            site: Site::Table,
        };
        diffs().excuse(&ctx) == Some("D073")
    };
    assert!(excused("ST38-010"), "the other spelling is the sim's miss");
    assert!(!excused("EB01-061"), "the sim's own spelling names it, so the sim leaves it out too");
    assert!(!excused("OP15-029"), "a card of another name");
}

/// D025's skip of a question about an Event that is used for nothing reads the ability the recorded effect is in: a
/// [Counter] question in the Counter Step, a [Main] one in the Main Phase. A [Trigger] question of OP07-076, whose
/// [Counter] has a price the table can't pay, is another question and is not skipped. Game 2431, decision 7, with
/// the Event swapped for OP07-076 (one DON!! to return, none on the field).
#[test]
fn a_trigger_question_is_not_skipped_for_the_price_of_a_counter() {
    let game = fixture("pistol-2431");
    let db = set_db("1.46b");
    let skipped = |card: &str, phase: &str| {
        let mut table = optcg_simfmt::normalize(&game.moves[7].state, game.version);
        let text = table.to_string().replace("\"EB05-040\"", &format!("\"{card}\""));
        table = serde_json::from_str(&text).expect("json");
        table["phase"] = json!(phase);
        for player in table["players"].as_array_mut().expect("players") {
            player["don_active"] = json!(0);
            player["don_rested"] = json!(0);
            player["leader"]["don"] = json!(0);
            for card in player["characters"].as_array_mut().into_iter().flatten() {
                card["don"] = json!(0);
            }
        }
        let ctx = MatchCtx {
            db: &db,
            rec: &game,
            index: 7,
            recorded_table: &table,
            engine_table: &table,
            engine_options: &[],
            engine_effect: None,
            resolving_trigger: None,
            outcome: None,
            ordering: None,
            battle_boosts: &[],
            trigger_trash: &[],
            sim_line: false,
            sim_action: None,
            names_line: false,
            game: None,
            site: Site::RecordedOnly,
        };
        diffs().excuse(&ctx) == Some("D025")
    };
    assert!(skipped("EB05-040", "PlayerTurn_Action"), "the recorded case");
    assert!(skipped("OP07-076", "Attack_WaitOnCounters"), "its own [Counter] question");
    assert!(!skipped("OP07-076", "Life_ActivateTrigger"), "a [Trigger] question is no [Counter] question");
}

/// OP08-053 asks for a Leader whose type includes "Whitebeard Pirates" in the [Main] itself, so the sim's offer check
/// refuses it under another Leader and the engine lists it (D076). Under a Whitebeard Leader the sim lists it too.
#[test]
fn an_event_listed_by_the_engine_only_for_the_wrong_leader_is_excused() {
    let game = fixture("pistol-2431");
    let db = set_db("1.46b");
    let whitebeard = (0..db.len() as u16)
        .map(|i| db.def(optcg_cards::CardIdx(i)))
        .find(|d| d.kind == optcg_cards::CardKind::Leader && d.categories.iter().any(|c| [54, 60, 38].contains(c)))
        .expect("a Whitebeard Leader")
        .id
        .clone();
    let action = json!({"kind": "ability", "choice": 0, "card": 250});
    let excused = |leader: &str, active: u64| {
        let mut table = optcg_simfmt::normalize(&game.moves[7].state, game.version);
        table["players"][0]["don_active"] = json!(active);
        let hand = table["players"][0]["hand"].as_array_mut().expect("hand");
        let card = hand.iter_mut().find(|c| c["uid"] == 250).expect("the card");
        card["id"] = json!("OP08-053");
        table["players"][0]["leader"]["id"] = json!(leader);
        let ctx = MatchCtx {
            db: &db,
            rec: &game,
            index: 7,
            recorded_table: &table,
            engine_table: &table,
            engine_options: &[],
            engine_effect: None,
            resolving_trigger: None,
            outcome: None,
            ordering: None,
            battle_boosts: &[],
            trigger_trash: &[],
            sim_line: false,
            sim_action: None,
            names_line: false,
            game: None,
            site: Site::EngineExtra { action: &action },
        };
        diffs().excuse(&ctx) == Some("D076")
    };
    assert!(excused("OP16-060", 1), "no Whitebeard type: the sim doesn't list it");
    assert!(!excused("OP16-060", 0), "no active DON!! for its cost: the engine's listing is its own slip");
    assert!(!excused(&whitebeard, 1), "a Whitebeard Leader: the sim lists it, nothing is excused");
}

/// OP10-039 in the hand under a Leader without the {ODYSSEY} type is listed by the sim and the engine alike, and
/// an Event is used whatever its conditions say (OP01-089's answer). The sim leaves it unpaid in the hand where
/// the engine pays and trashes it, so the game leaves the rules at the decision after the press (D076).
#[test]
fn an_event_the_sim_leaves_unpaid_for_the_wrong_leader_ends_the_replay() {
    let report = run(&fixture("tiger-2447"));
    no_failure(&report);
    assert_eq!(report.left_rules, Some((164, "D076".to_owned())));
}

/// The same press with a Leader that has the type is no case: the sim pays the Event too. The fixture with the
/// Event's Leader given the type is not a game the recording holds, so the entry's own matcher is asked:
/// a table where the Event has left the hand is no case.
#[test]
fn a_press_that_paid_the_event_is_not_d076() {
    let game = fixture("tiger-2447");
    let report = run(&game);
    let (at, _) = report.left_rules.expect("the game leaves the rules");
    let at = at as usize;
    let mut table = optcg_simfmt::normalize(&game.moves[at].state, game.version);
    let press = &game.moves[at - 1];
    let card = press.actions[press.chosen]["card"].as_i64().expect("the pressed card");
    let (seat, _, _) = (0..2).find_map(|s| table["players"][s]["hand"].as_array().and_then(|h| h.iter().find(|c| c["uid"] == card)).map(|c| (s, 0, c.clone()))).expect("the Event is in the hand");
    let hand = table["players"][seat]["hand"].as_array_mut().unwrap();
    let c = hand.remove(hand.iter().position(|c| c["uid"] == card).unwrap());
    table["players"][seat]["trash"].as_array_mut().unwrap().push(c);
    let db = set_db("1.46b");
    let ctx = MatchCtx {
        db: &db,
        rec: &game,
        index: at,
        recorded_table: &table,
        engine_table: &table,
        engine_options: &[],
        engine_effect: None,
        resolving_trigger: None,
        outcome: None,
        ordering: None,
        battle_boosts: &[],
        trigger_trash: &[],
        sim_line: false,
        sim_action: None,
        names_line: false,
        game: None,
        site: Site::WholeDecision,
    };
    assert_ne!(diffs().excuse(&ctx), Some("D076"), "the Event was paid and is in the trash");
}

/// OP10-081 Usopp: "trash 2 cards from the top of your deck", the data's 1 (game 42 of the third run, decision 36).
/// The engine's deck is a card short of the recording's: the game leaves the rules there.
#[test]
fn a_card_the_words_trash_and_the_data_does_not_ends_the_replay() {
    let report = run(&fixture("usopp-42"));
    no_failure(&report);
    assert_eq!(report.left_rules, Some((36, "D074".to_owned())));
}

/// OP14-091 Mr.2.Bon.Kurei(Bentham) and ST38-010: one printed name the sim spells two ways. The sim's look
/// lists the other card, which the words leave out ("other than [Mr.2.Bon.Kurei(Bentham)]").
#[test]
fn a_card_of_the_same_printed_name_in_the_sims_look_is_excused() {
    let report = run(&fixture("kurei-252"));
    no_failure(&report);
    assert!(report.excused.get("D073").copied().unwrap_or(0) >= 1, "{:?}", report.excused);
}

/// D073 excuses the sim's look only where the sim's spelling really misses the card: ST38-010 ("Mr. 2 Bon Kurei
/// (Bentham)") is not the spelling of OP14-091's "other than" in the sim's data ("Mr. 2 Bon Clay (Bentham)"), and
/// EB01-061 is. The same decision with EB01-061 in the look is not excused: the sim would have left it out too.
#[test]
fn a_card_the_sims_own_spelling_names_is_not_excused() {
    let game = fixture("kurei-252");
    let last = 228;
    let db = set_db("1.46b");
    let effect = EngineEffect { card: -380, card_id: "OP14-091".to_owned(), action: 0, step: 1, targets: Vec::new() };
    let action = json!({"kind": "click", "card": -350});
    let excused = |id: &str| {
        let mut table = optcg_simfmt::normalize(&game.moves[last].state, game.version);
        let text = table.to_string().replace("\"ST38-010\"", &format!("\"{id}\""));
        table = serde_json::from_str(&text).expect("json");
        let ctx = MatchCtx {
            db: &db,
            rec: &game,
            index: last,
            recorded_table: &table,
            engine_table: &table,
            engine_options: &[],
            engine_effect: Some(&effect),
            resolving_trigger: None,
            outcome: None,
            ordering: None,
            battle_boosts: &[],
            trigger_trash: &[],
            sim_line: false,
            sim_action: None,
            names_line: false,
            game: None,
            site: Site::RecordedExtra { action: &action },
        };
        let who = diffs().excuse(&ctx);
        who == Some("D073")
    };
    assert!(excused("ST38-010"), "the other spelling is the sim's miss");
    assert!(!excused("EB01-061"), "the sim's own spelling names it, so the sim leaves it out too");
}

/// OP10-069 Fighting Fish returned the DON!! given to it and the sim goes on to the K.O.: the answer says no K.O.
/// (game 2132, decision 130).
#[test]
fn a_ko_the_sim_makes_after_the_don_it_needed_went_back_ends_the_replay() {
    let report = run(&fixture("fish-2132"));
    no_failure(&report);
    assert_eq!(report.left_rules, Some((130, "D075".to_owned())));
    let game = doctored("fish-2132", |g| {
        let t = &mut g["moves"][130]["state"];
        let uid = t["effect"]["card"].clone();
        for seat in 0..2 {
            for c in t["players"][seat]["characters"].as_array_mut().unwrap() {
                if c["uid"] == uid {
                    c["don"] = json!(1);
                }
            }
        }
    });
    assert_eq!(failure_at(&run(&game)).0, 130, "with the DON!! still on the card the engine's K.O. is the sim's");
}

// ---------------------------------------------------------------------------------------------
// The entries and the file

/// The cards of D068, D069 and D074 are the cards of `by-text.jsonl`, each in one of them.
#[test]
fn the_cards_of_the_entries_are_the_cards_of_the_file() {
    let diffs = diffs();
    let of = |id: &str| -> BTreeSet<String> { diffs.entry(id).expect(id).cards.iter().cloned().collect() };
    let (a, b, c) = (of("D068"), of("D069"), of("D074"));
    assert!(a.is_disjoint(&b) && a.is_disjoint(&c) && b.is_disjoint(&c));
    let file: BTreeSet<String> = optcg_cards::by_text::lines().ids().map(str::to_owned).collect();
    assert_eq!(a.union(&b).chain(&c).cloned().collect::<BTreeSet<_>>(), file);
    assert_eq!(diffs.entry("D068").unwrap().kind, "offered_not_allowed");
    assert_eq!(diffs.entry("D069").unwrap().kind, "left_rules");
    assert_eq!(diffs.entry("D074").unwrap().kind, "card_fix");
    assert_eq!(diffs.entry("D073").unwrap().kind, "rule_fix");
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
