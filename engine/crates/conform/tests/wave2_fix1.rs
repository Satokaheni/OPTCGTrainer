//! What the tested list asks to see after the repair of wave 2 (I1, I2), and 3 of the 48 games the
//! sim recorded for wave 2's cards, replayed whole (C1, C2, C4 and the left-over button).
//! The games are the first decisions of `don/c14/10`, `28`, `38` and `7` (cut where the test needs
//! no more, with no result), 185 KB in all.

use std::path::Path;

use optcg_cards::{CardIdx, testing::set_db};
use optcg_conform::load::{RecordedGame, load_games};
use optcg_conform::replay::{GameReport, ReplayOptions, replay};
use optcg_conform::tested::steps_to_see;
use serde_json::json;

mod common;
use common::*;

fn asked(id: &str) -> Vec<(u8, u8)> {
    let db = set_db("1.46b");
    steps_to_see(db.def(db.idx(id).unwrap_or_else(|| panic!("no card {id}"))))
}

/// EB06-012's first step rests Characters that are rested already, so it can never act and is not
/// asked for. No supported card keeps a step that rests only rested cards or sets active only
/// active ones.
#[test]
fn a_step_that_rests_rested_cards_or_wakes_active_ones_is_not_asked_for() {
    assert_eq!(asked("EB06-012"), [(0, 1), (0, 2)]);
    let db = set_db("1.46b");
    let mut seen = 0;
    for i in 0..db.len() as u16 {
        let def = db.def(CardIdx(i));
        if !def.unsupported.is_empty() {
            continue;
        }
        for (a, s) in steps_to_see(def) {
            let step = &def.actions[usize::from(a)].steps[usize::from(s)];
            seen += 1;
            let all = |f: fn(&optcg_cards::v3::Target) -> bool| !step.targets.is_empty() && step.targets.iter().all(f);
            assert!(!(step.effect.rest && all(|t| t.rested_only) && !step.effect.activate), "{} {a}.{s} rests rested cards", def.id);
            assert!(!(step.effect.activate && all(|t| t.active_only) && !step.effect.rest), "{} {a}.{s} wakes active cards", def.id);
        }
    }
    assert!(seen > 1000, "{seen} steps looked at");
}

/// What a forced opponent returns is the effect: the five abilities that ask for nothing today ask
/// for the step that makes the opponent return DON!!, and OP15-059's choice asks for the DON!! the
/// opponent may return instead of taking -2000.
#[test]
fn the_don_a_forced_opponent_returns_is_asked_for() {
    assert_eq!(asked("OP02-085"), [(0, 2), (1, 1)]);
    assert_eq!(asked("OP14-065"), [(0, 1)]);
    assert_eq!(asked("OP16-074"), [(0, 1), (1, 1)]);
    assert!(asked("OP15-059").contains(&(0, 7)));
    assert!(asked("OP15-059").contains(&(0, 6)));
    // A price the owner pays is still no step to see.
    assert!(!asked("OP09-072").iter().any(|&(a, s)| a == 1 && s == 1), "its own DON!! -2 is a price");
}

/// No supported card has an ability with steps that asks to see nothing at all: such an ability
/// would be listed without ever being seen (`short_of` skips it).
#[test]
fn no_ability_with_steps_asks_for_nothing() {
    let db = set_db("1.46b");
    let mut none = Vec::new();
    for i in 0..db.len() as u16 {
        let def = db.def(CardIdx(i));
        if !def.unsupported.is_empty() {
            continue;
        }
        let seen = steps_to_see(def);
        for (k, a) in def.actions.iter().enumerate() {
            if !a.proc.passive && !a.proc.is_replacement() && !a.steps.is_empty() && !seen.iter().any(|s| usize::from(s.0) == k) {
                none.push(format!("{} {k}", def.id));
            }
        }
    }
    assert!(none.is_empty(), "{none:?}");
}

fn fixture(name: &str) -> RecordedGame {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name);
    let loaded = load_games(&[path]);
    assert!(loaded.unreadable.is_empty(), "{:?}", loaded.unreadable);
    loaded.games.into_iter().next().expect("one game")
}

/// The games that hold a card following its printed text (OP12-058 or OP08-032 under a Leader without the
/// words) test the sim's own behavior here, so they replay with the cards as the sim has them.
const ON_THE_SIMS_DATA: [&str; 2] = ["fix1-28.json.gz", "fix1-38.json.gz"];

fn run_on(game: &RecordedGame, sim: bool) -> GameReport {
    let opts = ReplayOptions { allow_unsupported: true, search_nodes: 400, ..ReplayOptions::default() };
    let db = if sim { std::sync::Arc::new(set_db("1.46b").as_the_sim()) } else { set_db("1.46b") };
    replay(db, game, &diffs(), &opts)
}

fn run(game: &RecordedGame) -> GameReport {
    run_on(game, ON_THE_SIMS_DATA.iter().any(|n| game.source.ends_with(n)))
}

/// Game 10 of the 48 (its first 100 decisions): OP15-059 Amazon asks the opponent with none of its owner's DON!! active
/// (C1), and a forced return starts the returner's cards and not the effect owner's (C2).
#[test]
fn a_game_with_amazon_and_forced_returns_replays_whole() {
    let game = fixture("fix1-10.json.gz");
    let report = run(&game);
    assert!(report.failure.is_none(), "{:?}", report.failure.map(|f| f.cause));
    assert_eq!(report.left_rules, None);
    assert_eq!(report.matched as usize, game.moves.len(), "every decision is compared and matches");
}

/// Game 38 of the 48 (its first 250 decisions): OP07-026 holds a rested DON!! from decision 222. It is set active at 232 (the
/// held one first, and it stays held), paid with at 234 (a held one is rested last, and keeps its
/// hold), and the owner's Refresh Phase ends the hold at 245 (C4).
#[test]
fn a_held_don_is_set_active_paid_with_and_released_in_a_recorded_game() {
    let game = fixture("fix1-38.json.gz");
    let held = |i: usize, seat: usize| -> Vec<(bool, bool)> {
        game.moves[i].state["don_cards"][seat]
            .as_array()
            .map(|l| l.iter().filter(|d| d["held"] == json!(true)).map(|d| (d["rested"] == json!(true), d["on"].is_null())).collect())
            .unwrap_or_default()
    };
    assert!(held(221, 1).is_empty() && held(222, 1) == [(true, true)], "held from 222, rested");
    assert!(held(231, 1) == [(true, true)] && held(232, 1) == [(false, true)], "set active at 232, still held");
    assert!(held(233, 1) == [(false, true)] && held(234, 1) == [(true, true)], "paid with at 234, still held, rested");
    assert!(held(244, 1) == [(true, true)] && held(245, 1).is_empty(), "released at 245, still rested");
    let report = run(&game);
    assert!(report.failure.is_none(), "{:?}", report.failure.map(|f| (f.decision, f.cause, f.detail)));
    assert_eq!(report.left_rules, None);
    let skipped = report.excused.get("D032").copied().unwrap_or(0) as usize;
    assert_eq!(report.matched as usize + skipped, game.moves.len(), "the replay passes decision 245 and every one after it");
}

/// Game 28 of the 48 (its first 90 decisions): a hold from decision 71 to 85, and the left-over buttons after an [End of
/// Your Turn] effect (D032): each is skipped and counted, and nothing else is.
#[test]
fn the_buttons_left_over_after_an_end_effect_are_skipped_and_counted() {
    let game = fixture("fix1-28.json.gz");
    let report = run(&game);
    assert!(report.failure.is_none() && report.left_rules.is_none(), "{:?}", report.failure.map(|f| (f.decision, f.cause)));
    let skipped = report.excused.get("D032").copied().unwrap_or(0) as usize;
    assert!(skipped >= 8, "{:?}", report.excused);
    assert_eq!(report.matched as usize + skipped, game.moves.len(), "the others all match");
    let dead = (0..game.moves.len()).filter(|&i| optcg_conform::differences::dead_button(&game, i)).count();
    assert_eq!(dead, skipped, "the skipped ones are the decisions that show only a button of an ended effect");
}

/// I5: a recording whose `don_cards` is missing at one decision, which has it elsewhere, is an
/// error that names the decision.
#[test]
fn a_recording_that_loses_its_don_cards_at_one_decision_fails_there() {
    let mut game = fixture("fix1-38.json.gz");
    let i = (100..game.moves.len())
        .find(|&i| game.moves[i].state["phase"] == "PlayerTurn_Action" && game.moves[i].state["effect"].is_null())
        .expect("a decision of the Main Phase");
    game.moves[i].state.as_object_mut().expect("a table").remove("don_cards");
    let report = run(&game);
    let f = report.failure.expect("a failure");
    assert_eq!(f.decision as usize, i);
    assert!(f.detail.contains(&format!("don_cards is missing at decision {i}")), "{}", f.detail);
}

/// I5: a number no DON!! card has, a number twice and an entry without `held` stop the replay at
/// the decision, naming what is wrong.
#[test]
fn a_recording_with_a_wrong_don_cards_fails_at_that_decision_naming_it() {
    for (what, mutate) in [
        ("10050", (|t: &mut serde_json::Value| t["don_cards"][0][0]["uid"] = json!(10050)) as fn(&mut serde_json::Value)),
        ("twice", |t| { let u = t["don_cards"][0][0]["uid"].clone(); t["don_cards"][0][1]["uid"] = u; }),
        ("held", |t| { t["don_cards"][0][0].as_object_mut().expect("an entry").remove("held"); }),
        ("two lists", |t| t["don_cards"] = json!([])),
    ] {
        let mut game = fixture("fix1-38.json.gz");
        let i = (0..game.moves.len()).find(|&i| game.moves[i].state["don_cards"][0].as_array().is_some_and(|l| l.len() > 1)).expect("a decision with two DON!!");
        mutate(&mut game.moves[i].state);
        let report = run(&game);
        let f = report.failure.unwrap_or_else(|| panic!("{what}: no failure"));
        assert_eq!(f.decision as usize, i, "{what}: the table is wrong at {i}");
        assert!(f.detail.contains(what), "{what}: {}", f.detail);
    }
}

/// Game 7 of the 48 (its first 150 decisions): at 83 the sim opens Sengoku's "return 8 active DON!!"
/// with too few DON!! and the player cancels it, with the table as it was (D025 skips the pick and
/// the Cancel, once the decision after next is known); at 147 the player picks a [Counter] Event
/// whose price can't be paid: an Event is used all the same and nothing happens (CR 8-5-2), so the
/// replay goes on there, where it used to stop.
#[test]
fn an_ability_the_sim_opens_and_cancels_is_skipped_and_an_event_used_for_nothing_goes_on() {
    let game = fixture("fix1-7.json.gz");
    let report = run(&game);
    assert!(report.failure.is_none(), "{:?}", report.failure.map(|f| (f.decision, f.cause)));
    assert_eq!(report.left_rules, None);
    assert!(report.excused.get("D025").copied().unwrap_or(0) >= 1, "{:?}", report.excused);
    assert_eq!(report.matched as usize, game.moves.len() - 2, "every decision matches, but the pick and the Cancel that D025 skips");
}

/// Round 2, game 27 of the 48 (its first 215 decisions): at 208 the sim has ended the battle that
/// Kid & Killer's [On Your Opponent's Attack] took its attacked card out of, while the other copy's
/// effect still waits (D033).
#[test]
fn a_battle_the_sim_ends_before_the_other_copys_effect_is_asked_is_excused_by_d033() {
    let game = fixture("fix2-27.json.gz");
    let report = run(&game);
    assert!(report.failure.is_none() && report.left_rules.is_none(), "{:?}", report.failure.map(|f| (f.decision, f.cause)));
    assert_eq!(report.excused.get("D033"), Some(&1), "{:?}", report.excused);
    let skipped = report.excused.get("D032").copied().unwrap_or(0) as usize;
    assert_eq!(report.matched as usize + skipped, game.moves.len());
}

/// Round 2, game 10 of the mixed sample (its first 125 decisions): Genbo (OP15-103) is a [Trigger]
/// card that plays itself, and K.O.'d later in battle it must go last in the trash, after the
/// cards trashed in between (decision 117).
#[test]
fn a_trigger_card_that_played_itself_and_is_ko_d_later_goes_last_in_the_trash() {
    let game = fixture("fix2-10.json.gz");
    let report = run(&game);
    assert!(report.failure.is_none(), "{:?}", report.failure.map(|f| (f.decision, f.cause, f.detail)));
    let skipped = report.excused.get("D032").copied().unwrap_or(0) as usize;
    assert_eq!(report.matched as usize + skipped, game.moves.len());
}

/// On the corrected data the same games leave the rules at Milky (D069), where the sim's data goes on.
#[test]
fn the_corrected_data_leaves_the_rules_where_the_sims_data_goes_on() {
    for name in ["fix1-28.json.gz", "fix1-38.json.gz"] {
        let report = run_on(&fixture(name), false);
        assert!(matches!(&report.left_rules, Some((_, id)) if id == "D069"), "{name}: {:?}", report.left_rules);
    }
}
