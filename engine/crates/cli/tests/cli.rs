use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use optcg_cards::repo_path;

use optcg_cards::testing::real_db;
use optcg_core::bot::{RandomBot, play_out};
use optcg_core::save::SavedGame;
use optcg_simfmt::export_state;

fn optcg(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_optcg"))
        .args(args)
        .output()
        .expect("optcg runs")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("optcg-cli-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("scratch dir");
    dir
}

fn path_str(p: &Path) -> &str {
    p.to_str().expect("utf-8 path")
}

#[test]
fn cli_coverage_luffy_lists_missing() {
    let deck = repo_path("decks/luffy_rg.txt");
    let out = optcg(&["coverage", "--deck", path_str(&deck)]);
    let stdout = text(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "a refused deck fails: {stdout}{}", text(&out.stderr));
    assert!(stdout.lines().any(|l| l.starts_with("Refused: the engine can't play this deck")), "{stdout}");
    assert!(stdout.contains("missing"), "{stdout}");
    assert!(
        stdout.contains("proc.") || stdout.contains("effect."),
        "{stdout}"
    );
    assert!(stdout.contains("not text-checked"), "{stdout}");
}

#[test]
fn cli_coverage_says_playable_for_rocks() {
    let deck = repo_path("decks/rocks.txt");
    let out = optcg(&["coverage", "--deck", path_str(&deck)]);
    let stdout = text(&out.stdout);
    assert!(out.status.success(), "{stdout}");
    assert!(stdout.contains("playable"), "{stdout}");
    assert!(!stdout.contains("missing") && !stdout.contains("Refused"), "{stdout}");
}

#[test]
fn cli_bots_plays_and_saves_games_that_replay() {
    let dir = scratch("bots");
    let out = optcg(&[
        "bots",
        "--games",
        "12",
        "--seed",
        "1",
        "--decks",
        "rocks,buggy_user",
        "--save-dir",
        path_str(&dir),
    ]);
    let stdout = text(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", text(&out.stderr));
    assert!(stdout.contains("games/s"), "{stdout}");
    let files: Vec<_> = fs::read_dir(&dir).expect("save dir").flatten().collect();
    assert_eq!(files.len(), 12);
    let file = files[0].path();
    let replayed = optcg(&["replay", "--file", path_str(&file)]);
    let said = text(&replayed.stdout);
    assert!(
        replayed.status.success(),
        "{said}{}",
        text(&replayed.stderr)
    );
    assert!(said.contains("wins") || said.contains("draw"), "{said}");
}

#[test]
fn cli_bots_exits_1_when_a_game_hangs() {
    let out = optcg(&[
        "bots",
        "--games",
        "3",
        "--seed",
        "1",
        "--decks",
        "rocks,buggy_user",
        "--cap",
        "5",
    ]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out.stdout));
    assert!(text(&out.stdout).contains("hang"), "{}", text(&out.stdout));
}

#[test]
fn cli_bots_refuses_an_unsupported_deck() {
    let out = optcg(&["bots", "--games", "1", "--decks", "rocks,luffy_rg"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out.stderr).contains("not text-checked") || text(&out.stderr).contains("proc."));
}

#[test]
fn cli_replay_refuses_a_saved_game_from_other_card_data() {
    let dir = scratch("version");
    optcg(&[
        "bots",
        "--games",
        "1",
        "--seed",
        "3",
        "--decks",
        "rocks,buggy_user",
        "--save-dir",
        path_str(&dir),
    ]);
    let file = fs::read_dir(&dir).unwrap().flatten().next().unwrap().path();
    let mut json: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    json["cards_version"] = "0000000000000000".into();
    fs::write(&file, json.to_string()).unwrap();
    let out = optcg(&["replay", "--file", path_str(&file)]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        text(&out.stderr).contains("card data"),
        "{}",
        text(&out.stderr)
    );
}

#[test]
fn cli_replay_refuses_a_saved_game_from_another_engine() {
    let dir = scratch("engine-version");
    optcg(&[
        "bots",
        "--games",
        "1",
        "--seed",
        "3",
        "--decks",
        "rocks,buggy_user",
        "--save-dir",
        path_str(&dir),
    ]);
    let file = fs::read_dir(&dir).unwrap().flatten().next().unwrap().path();
    let mut json: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    json["engine_version"] = "0.0.0-other".into();
    fs::write(&file, json.to_string()).unwrap();
    let out = optcg(&["replay", "--file", path_str(&file)]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        text(&out.stderr).contains("engine"),
        "{}",
        text(&out.stderr)
    );
}

#[test]
fn saved_game_replays_to_the_same_exported_state() {
    let db = real_db();
    let deck = |f: &str| fs::read_to_string(repo_path(f)).unwrap();
    for seed in [11, 12, 13] {
        let mut saved = SavedGame::new(
            &db,
            [deck("decks/rocks.txt"), deck("decks/buggy_user.txt")],
            optcg_core::Seat::P0,
            seed,
        );
        let mut live = saved.replay(db.clone()).unwrap();
        assert!(play_out(
            &mut live,
            &mut RandomBot::pair(seed),
            1500,
            &mut saved.choices
        ));
        let again = saved.replay(db.clone()).unwrap();
        assert_eq!(export_state(&live), export_state(&again), "seed {seed}");
    }
}

#[test]
fn cli_bench_writes_a_report_with_the_three_numbers() {
    let dir = scratch("bench");
    let out = optcg(&[
        "bench",
        "--seconds",
        "2",
        "--runs",
        "1",
        "--out",
        path_str(&dir),
        "--note",
        "test run",
    ]);
    let stdout = text(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", text(&out.stderr));
    let report = fs::read_dir(&dir)
        .expect("report dir")
        .flatten()
        .find(|e| e.file_name().to_string_lossy().starts_with("bench-"))
        .expect("a bench-*.md report");
    let body = fs::read_to_string(report.path()).unwrap();
    for needle in ["steps/s", "full_copy/s", "seat_copy/s", "load", "test run"] {
        assert!(body.contains(needle), "report lacks {needle:?}:\n{body}");
    }
}

// optcg playtest

use optcg_play::cases::{Expect, PlaytestCase};
use optcg_play::decks::DeckFile;
use optcg_play::session::{First, GameSetup, Session, Waiting};

const FLAGGED_MOVE: usize = 3;
const NOTE: &str = "this attack option looks wrong";

fn deck_file(name: &str) -> DeckFile {
    DeckFile {
        name: name.to_owned(),
        text: fs::read_to_string(repo_path(&format!("decks/{name}.txt"))).unwrap(),
    }
}

fn pick(s: &mut Session) {
    let index = usize::from(s.options().len() > 1);
    s.choose(s.serial(), index).unwrap();
}

/// A session where I go first, played `moves` moves on: my pick is option 1 when there is one,
/// so that I don't just end the turn.
fn played(moves: u64) -> Session {
    let setup = GameSetup {
        mine: deck_file("rocks"),
        bots: deck_file("buggy_user"),
        me: optcg_core::Seat::P0,
        first: First::Me,
        seed: 11,
    };
    let mut s = Session::start(real_db(), &setup, 1_700_000_000).unwrap();
    while s.serial() < moves {
        match s.waiting() {
            Waiting::Me => pick(&mut s),
            Waiting::Bot => assert!(s.bot_move()),
            Waiting::Over(_) => panic!("the game ended early"),
        }
    }
    s
}

/// The labels the game offers after `at` moves.
fn labels_at(s: &Session, at: usize) -> Vec<String> {
    let mut saved = s.playtest().saved.clone();
    saved.choices.truncate(at);
    saved.replay(real_db()).unwrap().decision().labels.clone()
}

#[test]
fn cli_playtest_prints_the_flagged_move() {
    let dir = scratch("playtest");
    let mut s = played(FLAGGED_MOVE as u64);
    let up_to_move: Vec<String> = s.log().iter().map(|l| l.text.clone()).collect();
    assert_eq!(s.flag(NOTE), 1);
    while s.serial() < 6 {
        match s.waiting() {
            Waiting::Me => pick(&mut s),
            _ => assert!(s.bot_move()),
        }
    }
    let file = s.save(&dir).unwrap();

    let out = optcg(&["playtest", "--file", path_str(&file)]);
    let stdout = text(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", text(&out.stderr));
    assert!(stdout.contains("Flag 1"), "{stdout}");
    assert!(stdout.contains(NOTE), "{stdout}");
    assert!(stdout.contains("rocks") && stdout.contains("buggy_user"), "{stdout}");
    let labels = labels_at(&s, FLAGGED_MOVE);
    assert!(labels.len() > 1, "move 3 has a choice: {labels:?}");
    for (i, label) in labels.iter().enumerate() {
        assert!(stdout.contains(&format!("{i}. {label}")), "{label:?} missing:\n{stdout}");
    }
    assert!(stdout.contains("everything (debug)"), "{stdout}");
    let (_, log_section) = stdout.split_once("Log, last ").expect("a log section");
    let shown: Vec<&str> = log_section.lines().skip(1).map(str::trim).collect();
    let keep = up_to_move.len().min(30);
    let tail = &up_to_move[up_to_move.len() - keep..];
    assert!(
        log_section.starts_with(&format!("{keep} of {} lines up to move 3", up_to_move.len())),
        "{log_section}"
    );
    assert_eq!(shown, tail, "exactly the last 30 lines up to the move");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn cli_playtest_shows_the_move_asked_for_and_refuses_one_past_the_end() {
    let dir = scratch("playtest-at");
    let s = played(5);
    let file = s.save(&dir).unwrap();

    let out = optcg(&["playtest", "--file", path_str(&file), "--at", "0"]);
    let stdout = text(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", text(&out.stderr));
    assert!(stdout.contains("Keep this hand"), "{stdout}");
    assert!(!stdout.contains("Flag 1"), "no flags in this file:\n{stdout}");

    let out = optcg(&["playtest", "--file", path_str(&file), "--at", "1"]);
    let stdout = text(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", text(&out.stderr));
    assert!(stdout.contains("the bot decides"), "{stdout}");
    for (i, label) in labels_at(&s, 1).iter().enumerate() {
        assert!(stdout.contains(&format!("{i}. {label}")), "the bot's labels are shown:\n{stdout}");
    }

    let out = optcg(&["playtest", "--file", path_str(&file)]);
    let stdout = text(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", text(&out.stderr));
    for (i, label) in labels_at(&s, 5).iter().enumerate() {
        assert!(stdout.contains(&format!("{i}. {label}")), "the last move is shown:\n{stdout}");
    }

    let out = optcg(&["playtest", "--file", path_str(&file), "--at", "6"]);
    assert_eq!(out.status.code(), Some(2), "{}", text(&out.stdout));
    assert!(text(&out.stderr).contains('6'), "{}", text(&out.stderr));
    fs::remove_dir_all(&dir).unwrap();
}

fn write_case(dir: &Path, name: &str, s: &Session, at: usize, expect: Vec<Expect>) {
    let case = PlaytestCase {
        about: format!("case {name}"),
        playtest: s.playtest().clone(),
        at,
        expect,
    };
    fs::write(dir.join(name), serde_json::to_string_pretty(&case).unwrap()).unwrap();
}

#[test]
fn cli_check_cases_passes_and_fails_by_exit_code() {
    let dir = scratch("check-cases");
    let s = played(2);
    let label = labels_at(&s, 2)[0].clone();
    fs::write(dir.join("README.md"), "# not a case").unwrap();
    write_case(&dir, "good.json", &s, 2, vec![Expect::Offered(label.clone())]);

    let out = optcg(&["playtest", "--check-cases", path_str(&dir)]);
    let stdout = text(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", text(&out.stderr));
    assert!(stdout.contains("good.json"), "{stdout}");
    assert!(stdout.lines().any(|l| l == "1 case, 0 failed"), "{stdout}");

    write_case(&dir, "bad.json", &s, 2, vec![Expect::NotOffered(label.clone())]);
    fs::write(dir.join("broken.json"), "{ nope").unwrap();
    let out = optcg(&["playtest", "--check-cases", path_str(&dir)]);
    let stdout = text(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{stdout}{}", text(&out.stderr));
    assert!(stdout.contains("bad.json") && stdout.contains(&label), "{stdout}");
    assert!(stdout.contains("broken.json"), "an unreadable case fails too:\n{stdout}");
    assert!(stdout.contains("good.json"), "the good case still runs:\n{stdout}");
    assert!(stdout.lines().any(|l| l == "3 cases, 2 failed"), "{stdout}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn cli_check_cases_defaults_to_the_saved_cases_folder() {
    let saved = fs::read_dir(repo_path("engine/playtests/cases"))
        .unwrap()
        .filter(|e| e.as_ref().unwrap().path().extension().is_some_and(|x| x == "json"))
        .count();
    let out = optcg(&["playtest", "--check-cases"]);
    let stdout = text(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", text(&out.stderr));
    let cases = if saved == 1 { "case" } else { "cases" };
    let want = format!("{saved} {cases}, 0 failed");
    assert!(stdout.lines().any(|l| l == want), "{stdout}");
}

#[test]
fn cli_playtest_wants_a_file_or_check_cases_but_not_both() {
    let out = optcg(&["playtest"]);
    assert_eq!(out.status.code(), Some(2));
    let stderr = text(&out.stderr);
    assert!(stderr.contains("--file") && stderr.contains("--check-cases"), "{stderr}");
    assert!(!stderr.contains("unrecognized subcommand"), "{stderr}");

    let out = optcg(&["playtest", "--file", "x.json", "--check-cases"]);
    assert_eq!(out.status.code(), Some(2));
    let stderr = text(&out.stderr);
    assert!(stderr.contains("cannot be used with"), "{stderr}");
    assert!(!stderr.contains("unrecognized subcommand"), "{stderr}");
}

#[test]
fn cli_playtest_at_needs_a_file() {
    let out = optcg(&["playtest", "--check-cases", "--at", "3"]);
    assert_eq!(out.status.code(), Some(2), "{}", text(&out.stdout));
    let stderr = text(&out.stderr);
    assert!(stderr.contains("--at") && stderr.contains("cannot be used with"), "{stderr}");
    assert!(!stderr.contains("unrecognized subcommand"), "{stderr}");
}
