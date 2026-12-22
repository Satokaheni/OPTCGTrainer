mod common;

use std::fs;

use common::*;
use optcg_conform::replay::{GameReport, Mismatch, MismatchKind};
use optcg_conform::report::Report;
use optcg_conform::run::{Config, run};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Action, Seat, ZoneKind};
use serde_json::{Value, json};

fn failing(game: i64, what: MismatchKind, cause: &str) -> GameReport {
    let mut r = GameReport::new(&format!("runs/x/{game}.json"), game, 40);
    r.decisions = 12;
    r.matched = 11;
    r.failure = Some(Mismatch {
        decision: 11,
        step: 13,
        what,
        cause: cause.to_owned(),
        detail: "the engine offers fewer options".to_owned(),
        expected: json!([{"kind": "deploy", "card": 30}, {"kind": "end_turn"}]),
        got: json!([{"kind": "end_turn"}]),
    });
    r
}

fn passing(game: i64) -> GameReport {
    let mut r = GameReport::new(&format!("runs/x/{game}.json"), game, 40);
    r.decisions = 40;
    r.matched = 40;
    r.excused.insert("D004".to_owned(), 1);
    r
}

fn report() -> Report {
    Report::new(
        "2026-11-14-1200",
        vec![
            passing(1),
            failing(2, MismatchKind::Options, "options: recorded-only deploy of OP17-044"),
            failing(3, MismatchKind::Options, "options: recorded-only deploy of OP17-044"),
            failing(4, MismatchKind::Table, "table: players.hand"),
        ],
        shared_diffs().entries().to_vec(),
    )
}

fn shared_diffs() -> optcg_conform::differences::Differences {
    diffs()
}

/// With every game explained, the summary must not say something is wrong.
#[test]
fn a_clean_run_says_no_game_stopped() {
    let md = Report::new("2026-11-14-1200", vec![passing(1), passing(2)], shared_diffs().entries().to_vec()).to_markdown();
    assert!(md.contains("- No game stopped at a difference nothing explains."), "{md}");
    assert!(!md.contains("is wrong"), "{md}");
}

#[test]
fn the_markdown_starts_with_a_plain_summary_then_the_games_then_the_failures() {
    let md = report().to_markdown();
    let at = |needle: &str| md.find(needle).unwrap_or_else(|| panic!("{needle:?} in:\n{md}"));
    assert!(md.starts_with("# "), "{md}");
    let (summary, games, groups, failures, counts) = (
        at("## Summary"),
        at("## Games"),
        at("## Why games failed"),
        at("## First difference in each failed game"),
        at("## Known differences used"),
    );
    assert!(summary < games && games < groups && groups < failures && failures < counts);
    assert!(md[summary..games].contains("4 games"), "{}", &md[summary..games]);
    assert!(md[summary..games].contains("3 of them"), "plain counts of what failed");
    // Causes grouped by count, the commonest first.
    let g = &md[groups..failures];
    assert!(g.find("recorded-only deploy of OP17-044").unwrap() < g.find("players.hand").unwrap(), "{g}");
    assert!(g.contains("2 games"), "{g}");
}

#[test]
fn a_failure_shows_the_recording_and_the_engine_side_by_side() {
    let md = report().to_markdown();
    let f = &md[md.find("## First difference in each failed game").unwrap()..];
    assert!(f.contains("| The recording | The engine |"), "{f}");
    assert!(f.contains("deploy"), "{f}");
    assert!(f.contains("Decision 11"), "{f}");
}

#[test]
fn every_entry_is_listed_with_its_count_and_readings_excuse_nothing() {
    let md = report().to_markdown();
    let c = &md[md.find("## Known differences used").unwrap()..];
    for id in ["D001", "D004", "D005", "D012"] {
        assert!(c.contains(id), "{id} in {c}");
    }
    let d004 = c.lines().find(|l| l.contains("D004")).unwrap();
    assert!(d004.contains("| 1 |"), "{d004}");
    let d005 = c.lines().find(|l| l.contains("D005")).unwrap();
    assert!(d005.contains("excuses nothing"), "{d005}");
}

#[test]
fn the_json_carries_every_game_and_total() {
    let v: Value = serde_json::from_str(&report().to_json()).expect("json");
    assert_eq!(v["stamp"], "2026-11-14-1200");
    assert_eq!(v["games"].as_array().unwrap().len(), 4);
    assert_eq!(v["totals"]["games"], 4);
    assert_eq!(v["totals"]["failed"], 3);
    assert_eq!(v["totals"]["excused"]["D004"], 1);
    assert_eq!(v["games"][1]["failure"]["what"], "Options");
    assert!(report().has_failures());
    assert!(!Report::new("s", vec![passing(1)], vec![]).has_failures());
}

#[test]
fn a_left_rules_game_is_excused_not_failed() {
    let mut r = passing(9);
    r.left_rules = Some((20, "D012".to_owned()));
    let rep = Report::new("s", vec![r], shared_diffs().entries().to_vec());
    assert!(!rep.has_failures());
    assert!(rep.to_markdown().contains("D012"));
}

fn write_game(dir: &std::path::Path, name: &str, game: &optcg_conform::load::RecordedGame) -> String {
    let path = dir.join(name);
    fs::write(&path, serde_json::to_string(&game.to_value()).unwrap()).unwrap();
    path.display().to_string()
}

fn good_game() -> optcg_conform::load::RecordedGame {
    let g = Scenario::new(db(), ["OP09-042", "OP17-039"])
        .deck(Seat::P0, &["OP17-045"; 3])
        .deck(Seat::P1, &["OP17-045"; 3])
        .don(Seat::P0, 3, 0, 7)
        .build();
    let leader = uid(&g, Seat::P0, ZoneKind::Leader, "OP09-042");
    let mut m = move_of(&g, 0, &[], 0);
    m.chosen = m.actions.iter().position(|a| a["kind"] == "attach" && a["target"] == leader).unwrap();
    let mut game = partial_game(Seat::P0, vec![m]);
    game.game = 5;
    let _ = Action::EndTurn;
    game
}

fn config(dir: &std::path::Path, games: Vec<String>) -> Config {
    Config {
        games,
        diffs: diffs_path(),
        out: dir.join("conform-test").display().to_string(),
        allow_unsupported: true,
        threads: 2,
        set: Some("1.44a".to_owned()),
        ..Config::default()
    }
}

#[test]
fn the_run_writes_both_files_and_exits_1_only_for_an_unexplained_failure() {
    let dir = temp_dir("run");
    let good = write_game(&dir, "good.json", &good_game());
    let code = run(&config(&dir, vec![good.clone()])).expect("runs");
    assert_eq!(code, 0);
    assert!(fs::read_to_string(dir.join("conform-test.md")).unwrap().starts_with("# "));
    let v: Value = serde_json::from_str(&fs::read_to_string(dir.join("conform-test.json")).unwrap()).unwrap();
    assert_eq!(v["totals"]["failed"], 0);

    let mut bad = good_game();
    bad.game = 6;
    bad.moves[0].actions.push(json!({"kind": "button", "button": "TopDeckToBottom", "choice": -1}));
    let bad = write_game(&dir, "bad.json", &bad);
    assert_eq!(run(&config(&dir, vec![good, bad])).expect("runs"), 1);
    let md = fs::read_to_string(dir.join("conform-test.md")).unwrap();
    assert!(md.contains("TopDeckToBottom"), "{md}");
}

#[test]
fn a_run_with_no_games_is_an_error_not_a_pass() {
    let dir = temp_dir("run-empty");
    assert!(run(&config(&dir, vec![dir.join("none-*.json").display().to_string()])).is_err());
}

#[test]
fn a_run_names_its_card_set_and_an_unknown_set_is_an_error() {
    let dir = temp_dir("run-set");
    let good = write_game(&dir, "good.json", &good_game());
    let named = Config { set: Some("1.44a".to_owned()), ..config(&dir, vec![good.clone()]) };
    assert_eq!(run(&named).expect("the set 1.44a is the current one"), 0);
    let unknown = Config { set: Some("9.9z".to_owned()), ..config(&dir, vec![good.clone()]) };
    let why = run(&unknown).expect_err("no such set");
    assert!(why.contains("9.9z"), "{why}");
    let old_folder = Config { set: None, data_dir: Some(optcg_cards::repo_path("data")), ..config(&dir, vec![good]) };
    assert_eq!(run(&old_folder).expect("--data-dir still reads the old pair of files"), 0);
}
