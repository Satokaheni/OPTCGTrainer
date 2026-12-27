use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use optcg_cards::repo_path;

use optcg_cards::testing::real_db;
use optcg_core::bot::{RandomBot, play_out};
use optcg_core::save::SavedGame;
use optcg_simfmt::export_state;

/// Runs `optcg` on the old set `1.44a`, which these tests were written for, unless the test brings its
/// own root or names a set. The current set is whichever newest set has a tested list.
fn optcg(args: &[&str]) -> Output {
    let own = args.iter().any(|a| matches!(*a, "--root" | "--set"));
    Command::new(env!("CARGO_BIN_EXE_optcg"))
        .args(if own { &[][..] } else { &["--set", "1.44a"][..] })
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

/// Luffy's list with EB01-014 Sanji (its `Passive1KPerXRestedDon` isn't built) for OP10-040: a deck with a card
/// that lacks a piece, now that wave 8a built every piece of Luffy's own cards.
fn luffy_with_a_missing_piece(dir: &Path) -> PathBuf {
    let text = fs::read_to_string(repo_path("decks/luffy_rg.txt")).expect("luffy_rg");
    assert!(text.contains("1xOP10-040"), "{text}");
    let path = dir.join("luffy_missing.txt");
    fs::write(&path, text.replace("1xOP10-040", "1xEB01-014")).expect("a scratch deck");
    path
}

#[test]
fn cli_coverage_luffy_lists_missing() {
    let plain = optcg(&["coverage", "--deck", path_str(&repo_path("decks/luffy_rg.txt"))]);
    assert!(!text(&plain.stdout).contains("missing"), "wave 8a: no card of Luffy's lacks a piece: {}", text(&plain.stdout));
    let dir = scratch("coverage-missing");
    let deck = luffy_with_a_missing_piece(&dir);
    let out = optcg(&["coverage", "--deck", path_str(&deck)]);
    let stdout = text(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "a refused deck fails: {stdout}{}", text(&out.stderr));
    assert!(stdout.lines().any(|l| l.starts_with("Refused: the engine can't play this deck")), "{stdout}");
    assert!(stdout.contains("missing"), "{stdout}");
    assert!(
        stdout.contains("proc.") || stdout.contains("effect."),
        "{stdout}"
    );
    assert!(stdout.contains("not tested against the sim yet"), "{stdout}");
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
    assert!(text(&out.stderr).contains("not tested against the sim yet") || text(&out.stderr).contains("proc."));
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

fn card_line(id: &str, extra: &str) -> String {
    format!("{id}\t{{\"cardDefinition\":{{\"cardType\":1{extra}}}}}\n")
}

/// A root with the sets `1.45b` and `1.46a` made of a few cards, and one deck in `decks/mine/`.
fn sets_root(name: &str) -> PathBuf {
    let root = scratch(name);
    let rules = r#"{"formats":[],"blocks":{},"any_number":[],"leader_refuses":{},"categories":{}}"#;
    let set = |set: &str, cards: String| {
        let dir = root.join("data").join(set);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("cards.jsonl"), cards).unwrap();
        fs::write(dir.join("rules.json"), rules).unwrap();
    };
    set(
        "1.45b",
        card_line("T-001", ",\"cardCost\":1,\"actionV3s\":[{\"proc\":{\"OnPlay\":true}}]")
            + &card_line("T-002", ",\"cardCost\":2")
            + &card_line("T-009", ",\"cardCost\":9"),
    );
    set(
        "1.46a",
        // T-001 gained fields at their default value, which is no change. T-002 costs 3 now.
        card_line(
            "T-001",
            ",\"cardCost\":1,\"actionV3s\":[{\"proc\":{\"OnPlay\":true,\"OncePerTurn\":false},\"temp\":false,\"newCount\":0,\"newList\":[]}]",
        )
            + &card_line("T-002", ",\"cardCost\":3")
            + &card_line("T-003", ",\"cardCost\":3")
            + &card_line("T-004", ",\"cardCost\":4,\"cardActions\":[{\"x\":1}]")
            + &card_line("T-009", ",\"cardCost\":9"),
    );
    fs::create_dir_all(root.join("decks/mine")).unwrap();
    fs::write(root.join("decks/mine/my_deck.txt"), "1xT-001\n4xT-004\n").unwrap();
    root
}

#[test]
fn cli_sets_compare_names_new_and_changed_cards_and_the_missing_pieces() {
    let root = sets_root("compare");
    let out = optcg(&["--root", path_str(&root), "sets", "compare", "1.45b", "1.46a"]);
    let stdout = text(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", text(&out.stderr));
    assert!(stdout.contains("New cards: 2"), "{stdout}");
    assert!(stdout.contains("Cards whose data changed: 1"), "{stdout}");
    let (new, changed) = stdout.split_once("Cards whose data changed").expect("both sections");
    assert!(new.contains("T-003") && new.contains("T-004") && !new.contains("T-001") && !new.contains("T-009"), "{stdout}");
    assert!(new.find("T-004").unwrap() < new.find("T-003").unwrap(), "the card in decks/mine/ comes first: {stdout}");
    assert!(new.contains("T-004") && new.contains("[mine]"), "{stdout}");
    assert!(changed.contains("T-002") && !changed.contains("T-001"), "default-valued fields are no change: {stdout}");
    assert!(stdout.contains("legacy.cardActions: 1 cards, 1 in your decks"), "{stdout}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn cli_sets_compare_with_no_names_takes_the_two_newest() {
    let root = sets_root("compare-default");
    let out = optcg(&["--root", path_str(&root), "sets", "compare"]);
    let stdout = text(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", text(&out.stderr));
    assert!(stdout.starts_with("Comparing 1.45b with 1.46a."), "{stdout}");
    let one = optcg(&["--root", path_str(&root), "sets", "compare", "1.45b"]);
    assert_eq!(one.status.code(), Some(2));
    let nope = optcg(&["--root", path_str(&root), "sets", "compare", "1.45b", "1.99z"]);
    assert_eq!(nope.status.code(), Some(2));
    assert!(text(&nope.stderr).contains("1.99z"), "{}", text(&nope.stderr));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn cli_sets_add_files_a_dump_once() {
    let root = scratch("add");
    let dump = root.join("dump");
    fs::create_dir_all(&dump).unwrap();
    fs::write(dump.join("cards.jsonl"), card_line("T-001", ",\"cardCost\":1")).unwrap();
    fs::write(dump.join("rules.json"), r#"{"formats":[]}"#).unwrap();
    let args = ["--root", path_str(&root), "sets", "add", "--version", "1.46a", "--from", path_str(&dump)];
    let first = text(&optcg(&args).stdout);
    assert!(first.contains("added the set 1.46a"), "{first}");
    assert!(root.join("data/1.46a/cards.jsonl").is_file() && root.join("data/1.46a/source.json").is_file());
    let second = text(&optcg(&args).stdout);
    assert!(second.contains("nothing added"), "{second}");
    let listed = text(&optcg(&["--root", path_str(&root), "sets"]).stdout);
    assert!(listed.contains("1.46a") && listed.contains("no tested list"), "{listed}");
    assert!(listed.lines().count() == 1, "{listed}");
    let bad = optcg(&["--root", path_str(&root), "sets", "add", "--version", "../x", "--from", path_str(&dump)]);
    assert_eq!(bad.status.code(), Some(2));
    assert_eq!(fs::read_dir(root.join("data")).unwrap().count(), 1, "nothing else was made");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn cli_sets_lists_the_real_sets_with_the_current_one_marked() {
    let out = optcg(&["sets"]);
    let stdout = text(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", text(&out.stderr));
    let old = stdout.lines().find(|l| l.starts_with("1.44a")).unwrap_or_else(|| panic!("{stdout}"));
    assert!(old.contains("tested cards"), "{old}");
    assert!(stdout.contains("(current)"), "{stdout}");
}

#[test]
fn cli_set_picks_the_card_set() {
    let deck = repo_path("decks/rocks.txt");
    let ok = optcg(&["--set", "1.44a", "coverage", "--deck", path_str(&deck)]);
    assert!(ok.status.success(), "{}{}", text(&ok.stdout), text(&ok.stderr));
    let nope = optcg(&["--set", "9.9z", "coverage", "--deck", path_str(&deck)]);
    assert_eq!(nope.status.code(), Some(2));
    assert!(text(&nope.stderr).contains("no card set \"9.9z\""), "{}", text(&nope.stderr));
}

// optcg pieces

fn blocked_card(id: &str, pieces: &[&str]) -> String {
    let flags: Vec<String> = pieces.iter().map(|p| format!("\"{p}\":1")).collect();
    card_line(id, &format!(",\"cardCost\":1,\"actionV3s\":[{{{},\"proc\":{{\"OnPlay\":true}}}}]", flags.join(",")))
}

/// A root whose set `1.45b` has cards lacking made-up pieces, and a format that bans a set and a block.
fn pieces_root(name: &str) -> PathBuf {
    let root = scratch(name);
    let rules = r#"{"formats":[{"formatName":"Western","bannedBlocks":[9],"bannedSets":["T2"],"bannedCards":["T1-006"],"bannedPair1":[],"bannedPair2":[]}],
        "blocks":{"T1":1,"T2":2,"T3":9},"any_number":[],"leader_refuses":{},"categories":{}}"#;
    let mut cards = blocked_card("T1-001", &["pieceA"]);
    for n in 2..=4 {
        cards += &blocked_card(&format!("T1-00{n}"), &["pieceB"]);
    }
    cards += &blocked_card("T1-005", &["pieceA", "pieceC"]);
    cards += &blocked_card("T1-006", &["pieceF"]);
    for n in 1..=4 {
        cards += &blocked_card(&format!("T2-00{n}"), &["pieceD"]);
    }
    for n in 1..=2 {
        cards += &blocked_card(&format!("T3-00{n}"), &["pieceE"]);
    }
    cards += &card_line("T1-007", ",\"cardCost\":1");
    let dir = root.join("data/1.45b");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("cards.jsonl"), cards).unwrap();
    fs::write(dir.join("rules.json"), rules).unwrap();
    root
}

fn piece_order(stdout: &str) -> Vec<String> {
    stdout
        .lines()
        .filter_map(|l| l.split_once(". ").and_then(|(n, rest)| n.trim().parse::<u32>().ok().map(|_| rest)))
        .filter_map(|rest| rest.split_once(':').map(|(piece, _)| piece.trim_start_matches("action.").to_owned()))
        .collect()
}

#[test]
fn cli_pieces_ranks_by_the_cards_each_frees() {
    let root = pieces_root("pieces");
    let out = optcg(&["--root", path_str(&root), "--set", "1.45b", "pieces"]);
    let stdout = text(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", text(&out.stderr));
    assert_eq!(piece_order(&stdout), ["pieceD", "pieceB", "pieceE", "pieceA", "pieceF", "pieceC"], "{stdout}");
    assert!(stdout.contains("12 blocked cards"), "{stdout}");
    assert!(stdout.contains("action.pieceD: frees 4 cards on its own, lacked by 4 cards"), "{stdout}");
    assert!(stdout.contains("action.pieceA: frees 1 cards on its own, lacked by 2 cards"), "{stdout}");
    let c = stdout.lines().find(|l| l.contains("pieceC")).expect("pieceC");
    assert!(c.contains("frees 0 cards") && c.contains("12 cards work"), "the last piece completes every card: {c}");
    let b = stdout.lines().find(|l| l.contains("pieceB")).expect("pieceB");
    assert!(b.contains("7 cards work"), "pieceD and pieceB free 4 + 3 cards: {b}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn cli_pieces_puts_the_pieces_of_my_decks_first() {
    let root = pieces_root("pieces-mine");
    fs::create_dir_all(root.join("decks/mine")).unwrap();
    fs::write(root.join("decks/mine/mine.txt"), "1xT1-005\n").unwrap();
    let out = optcg(&["--root", path_str(&root), "--set", "1.45b", "pieces"]);
    let stdout = text(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", text(&out.stderr));
    let order = piece_order(&stdout);
    assert_eq!(order[..2], ["pieceA", "pieceC"], "{stdout}");
    assert!(stdout.lines().find(|l| l.contains("pieceC")).unwrap().contains("1 in your decks"), "{stdout}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn cli_pieces_counts_only_cards_legal_in_the_format() {
    let root = pieces_root("pieces-format");
    for name in ["Standard", "standard", "Western"] {
        let out = optcg(&["--root", path_str(&root), "--set", "1.45b", "pieces", "--format", name]);
        let stdout = text(&out.stdout);
        assert!(out.status.success(), "{name}: {stdout}{}", text(&out.stderr));
        assert_eq!(piece_order(&stdout), ["pieceB", "pieceA", "pieceC"], "set T2, block 9 and a banned card are out: {stdout}");
        assert!(stdout.contains("5 blocked cards legal in"), "{stdout}");
    }
    let nope = optcg(&["--root", path_str(&root), "--set", "1.45b", "pieces", "--format", "Modern"]);
    assert_eq!(nope.status.code(), Some(2));
    assert!(text(&nope.stderr).contains("Western"), "{}", text(&nope.stderr));
    let _ = fs::remove_dir_all(&root);
}

// optcg playlist

fn playlist(args: &[&str], dir: &Path) -> (Output, serde_json::Value) {
    let out_file = dir.join("playlist.json");
    let mut all = vec!["playlist", "--set", "1.44a", "--out", path_str(&out_file)];
    all.extend_from_slice(args);
    let out = optcg(&all);
    let json = fs::read_to_string(&out_file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(serde_json::Value::Null);
    (out, json)
}

fn deck_texts(playlist: &serde_json::Value) -> Vec<String> {
    playlist["pairs"].as_array().expect("pairs").iter().flat_map(|p| p.as_array().unwrap().iter().map(|t| t.as_str().unwrap().to_owned())).collect()
}

const OLD_LIST: &str = "@engine/cards/tested-1.44a.txt";

#[test]
fn every_playlist_deck_is_50_legal_cards() {
    let dir = scratch("playlist-legal");
    let (out, list) = playlist(&["--cards", OLD_LIST, "--games", "40", "--seed", "3"], &dir);
    assert!(out.status.success(), "{}{}", text(&out.stdout), text(&out.stderr));
    assert_eq!(list["set"], "1.44a");
    let decks = deck_texts(&list);
    assert_eq!(decks.len(), 80);
    let db = real_db();
    for text in &decks {
        let deck = optcg_cards::parse_deck(text, &db).unwrap_or_else(|e| panic!("{e}\n{text}"));
        assert_eq!(deck.cards.len(), 50, "{text}");
        let leader = db.def(deck.leader);
        let mut copies = std::collections::BTreeMap::new();
        for &card in &deck.cards {
            *copies.entry(card).or_insert(0) += 1;
            let def = db.def(card);
            assert_ne!(def.kind, optcg_cards::CardKind::Leader, "{text}");
            assert!(def.colors.iter().any(|c| leader.colors.contains(c)), "{} is not a color of {}", def.id, leader.id);
            for action in &def.actions {
                let p = &action.proc;
                assert!(p.leader_name_required.is_empty() || p.leader_name_required.iter().any(|n| *n == leader.name || leader.extra_names.contains(n)), "{}", def.id);
                assert!(p.leader_category_required.is_empty() || p.leader_category_required.iter().any(|c| leader.categories.contains(c)), "{}", def.id);
            }
        }
        assert!(copies.values().all(|&n| n <= 4), "{text}");
        optcg_cards::check_pieces(&deck, &db).unwrap_or_else(|u| panic!("a deck of cards the engine can replay: {u}\n{text}"));
        for (&card, &n) in &copies {
            let def = db.def(card);
            let untested = !def.actions.is_empty() && !def.tested;
            assert!(!untested || n == 4, "a card that is not tested yet is there for an effect that takes it, with 4 copies: {} x{n}\n{text}", def.id);
        }
    }
}

#[test]
fn each_asked_card_is_in_enough_games() {
    let dir = scratch("playlist-enough");
    let (out, list) = playlist(&["--cards", OLD_LIST, "--games", "60", "--seed", "5"], &dir);
    assert!(out.status.success(), "{}{}", text(&out.stdout), text(&out.stderr));
    let pairs = list["pairs"].as_array().unwrap();
    assert_eq!(pairs.len(), 60);
    let listed = fs::read_to_string(repo_path("engine/cards/tested-1.44a.txt")).unwrap();
    for id in optcg_cards::tested_ids(&listed) {
        let games = pairs.iter().filter(|p| p.as_array().unwrap().iter().any(|t| t.as_str().unwrap().contains(&format!("x{id}\n")))).count();
        assert!(games >= 20, "{id} is in {games} of 60 games");
    }
}

#[test]
fn the_same_seed_gives_the_same_playlist() {
    let dir = scratch("playlist-seed");
    let a = playlist(&["--cards", OLD_LIST, "--games", "12", "--seed", "9"], &dir).1;
    let b = playlist(&["--cards", OLD_LIST, "--games", "12", "--seed", "9"], &dir).1;
    let c = playlist(&["--cards", OLD_LIST, "--games", "12", "--seed", "10"], &dir).1;
    assert_eq!(a, b);
    assert_ne!(a["pairs"], c["pairs"]);
}

#[test]
fn a_playlist_names_a_card_it_leaves_out_and_still_writes_the_rest() {
    let dir = scratch("playlist-left-out");
    let blocked = {
        let db = real_db();
        (0..db.len() as u16)
            .map(|i| db.def(optcg_cards::CardIdx(i)))
            .find(|d| !d.id.is_empty() && !d.unsupported.is_empty())
            .expect("a card with a missing piece")
            .id
            .clone()
    };
    let ids = format!("OP08-051,{blocked}");
    let (out, list) = playlist(&["--cards", &ids, "--games", "4"], &dir);
    assert!(out.status.success(), "{}{}", text(&out.stdout), text(&out.stderr));
    assert!(text(&out.stderr).contains(&format!("{blocked} is left out")), "{}", text(&out.stderr));
    assert!(deck_texts(&list).iter().all(|t| !t.contains(&blocked)));
    let (none, _) = playlist(&["--cards", "NOPE-001", "--games", "2"], &dir);
    assert_eq!(none.status.code(), Some(2));
    assert!(text(&none.stderr).contains("NOPE-001"), "{}", text(&none.stderr));
}

#[test]
fn a_playlist_of_two_decks_repeats_them_and_refuses_a_deck_the_engine_cannot_play() {
    let dir = scratch("playlist-decks");
    let (rocks, buggy) = (repo_path("decks/rocks.txt"), repo_path("decks/buggy_user.txt"));
    let (out, list) = playlist(&["--deck", path_str(&rocks), "--deck", path_str(&buggy), "--games", "3"], &dir);
    assert!(out.status.success(), "{}{}", text(&out.stdout), text(&out.stderr));
    let pairs = list["pairs"].as_array().unwrap();
    assert_eq!(pairs.len(), 3);
    assert_eq!(pairs[0][0].as_str().unwrap(), fs::read_to_string(&rocks).unwrap());
    let luffy = luffy_with_a_missing_piece(&dir);
    let (refused, _) = playlist(&["--deck", path_str(&rocks), "--deck", path_str(&luffy), "--games", "3"], &dir);
    assert_eq!(refused.status.code(), Some(2));
    assert!(text(&refused.stderr).contains("can't play"), "{}", text(&refused.stderr));
}

#[test]
fn a_playlist_for_buckin_brings_the_edward_weevil_cards_its_effect_takes() {
    let dir = scratch("playlist-buckin");
    let (out, list) = playlist(&["--cards", "OP08-051", "--games", "16", "--seed", "4"], &dir);
    assert!(out.status.success(), "{}{}", text(&out.stdout), text(&out.stderr));
    let db = real_db();
    let decks = deck_texts(&list);
    assert_eq!(decks.len(), 32);
    for text in &decks {
        let deck = optcg_cards::parse_deck(text, &db).unwrap_or_else(|e| panic!("{e}\n{text}"));
        assert!(deck.cards.iter().any(|&c| db.def(c).id == "OP08-051"), "{text}");
        let weevils = deck.cards.iter().filter(|&&c| db.def(c).name == "Edward Weevil").count();
        assert!(weevils >= 8, "Buckin gives power to an [Edward Weevil], so the deck holds some: {weevils} in\n{text}");
    }
}

/// Leaders of set `1.45b` as the made-up root sees them: only the old list's cards are tested.
fn leaders_of(db: &optcg_cards::CardDb) -> Vec<&optcg_cards::CardDef> {
    (0..db.len() as u16)
        .map(|i| db.def(optcg_cards::CardIdx(i)))
        .filter(|d| d.kind == optcg_cards::CardKind::Leader && !d.id.is_empty() && d.unsupported.is_empty())
        .collect()
}

#[test]
fn a_playlist_takes_a_leader_with_every_piece_even_when_it_is_not_tested_yet() {
    let root = newer_root("playlist-leaders");
    let db = optcg_cards::testing::set_db("1.45b");
    let leaders = leaders_of(&db);
    let tested_colors: Vec<_> = leaders.iter().filter(|l| l.tested).flat_map(|l| l.colors.clone()).collect();
    let card = (0..db.len() as u16)
        .map(|i| db.def(optcg_cards::CardIdx(i)))
        .find(|d| {
            d.kind == optcg_cards::CardKind::Character
                && !d.id.is_empty()
                && d.unsupported.is_empty()
                && d.actions.is_empty()
                && d.colors.iter().all(|c| !tested_colors.contains(c))
                && leaders.iter().any(|l| l.colors.iter().any(|c| d.colors.contains(c)))
        })
        .expect("a card of a color that has no tested Leader but has a Leader with every piece");
    let out_file = scratch("playlist-leaders-out").join("p.json");
    let out = optcg(&["--root", path_str(&root), "--set", "1.45b", "playlist", "--cards", &card.id, "--games", "4", "--out", path_str(&out_file)]);
    assert!(out.status.success(), "no Leader is tested in its color, and one with every piece takes the deck: {}{}", text(&out.stdout), text(&out.stderr));
    let list: serde_json::Value = serde_json::from_str(&fs::read_to_string(&out_file).unwrap()).unwrap();
    for text in deck_texts(&list) {
        let deck = optcg_cards::parse_deck(&text, &db).unwrap_or_else(|e| panic!("{e}\n{text}"));
        let leader = db.def(deck.leader);
        assert!(leader.unsupported.is_empty() && !leader.tested, "{} is a Leader with every piece, not yet tested", leader.id);
        assert!(leader.colors.iter().any(|c| card.colors.contains(c)));
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_playlist_takes_a_tested_leader_before_one_that_is_not_tested_yet() {
    let root = newer_root("playlist-tested-leaders");
    let db = optcg_cards::testing::set_db("1.45b");
    let leaders = leaders_of(&db);
    let (tested, untested): (Vec<&optcg_cards::CardDef>, Vec<&optcg_cards::CardDef>) =
        leaders.iter().copied().partition(|l| l.tested);
    let shared = tested
        .iter()
        .flat_map(|t| t.colors.iter().map(move |&c| (t, c)))
        .find(|(_, c)| untested.iter().any(|u| u.colors.contains(c)))
        .expect("a color with a tested Leader and a Leader with every piece that is not tested");
    let card = (0..db.len() as u16)
        .map(|i| db.def(optcg_cards::CardIdx(i)))
        .find(|d| d.kind == optcg_cards::CardKind::Character && !d.id.is_empty() && d.unsupported.is_empty() && d.actions.is_empty() && d.colors == [shared.1])
        .expect("a plain Character of that color");
    let out_file = scratch("playlist-tested-leaders-out").join("p.json");
    let out = optcg(&["--root", path_str(&root), "--set", "1.45b", "playlist", "--cards", &card.id, "--games", "12", "--out", path_str(&out_file)]);
    assert!(out.status.success(), "{}{}", text(&out.stdout), text(&out.stderr));
    let list: serde_json::Value = serde_json::from_str(&fs::read_to_string(&out_file).unwrap()).unwrap();
    for text in deck_texts(&list) {
        let deck = optcg_cards::parse_deck(&text, &db).unwrap();
        let leader = db.def(deck.leader);
        assert!(leader.tested, "{} is not tested although {} is, in the same color", leader.id, shared.0.id);
    }
    let _ = fs::remove_dir_all(&root);
}

/// A copy of the repo's folders where a newer set, `1.45b`, has a tested list too, so it is the
/// current set. The cards and cases are links to the real ones.
fn newer_root(name: &str) -> PathBuf {
    let root = scratch(name);
    let real = |p: &str| repo_path(p);
    for dir in ["data", "engine/cards"] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    let link = |from: PathBuf, to: PathBuf| std::os::unix::fs::symlink(from, to).unwrap();
    link(real("data/cards_dump.jsonl"), root.join("data/cards_dump.jsonl"));
    link(real("data/card_text.jsonl"), root.join("data/card_text.jsonl"));
    link(real("data/1.45b"), root.join("data/1.45b"));
    link(real("decks"), root.join("decks"));
    link(real("engine/playtests"), root.join("engine/playtests"));
    let list = fs::read_to_string(real("engine/cards/tested-1.44a.txt")).unwrap();
    fs::write(root.join("engine/cards/tested-1.44a.txt"), &list).unwrap();
    fs::write(root.join("engine/cards/tested-1.45b.txt"), list).unwrap();
    root
}

#[test]
fn a_newer_current_set_is_current_in_the_made_up_root() {
    let root = newer_root("newer-root");
    let listed = text(&optcg(&["--root", path_str(&root), "sets"]).stdout);
    let current = listed.lines().find(|l| l.contains("(current)")).unwrap_or_else(|| panic!("{listed}"));
    assert!(current.starts_with("1.45b"), "{listed}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn cli_check_cases_gives_each_case_the_set_its_file_was_saved_with() {
    let root = newer_root("cases-own-set");
    let dir = scratch("cases-own-set-dir");
    let s = played(2);
    let label = labels_at(&s, 2)[0].clone();
    write_case(&dir, "old-set.json", &s, 2, vec![Expect::Offered(label)]);
    let out = optcg(&["--root", path_str(&root), "playtest", "--check-cases", path_str(&dir)]);
    let stdout = text(&out.stdout);
    assert!(out.status.success(), "a case saved on 1.44a while 1.45b is current: {stdout}{}", text(&out.stderr));
    assert!(stdout.lines().any(|l| l == "1 case, 0 failed"), "{stdout}");

    let saved = optcg(&["--root", path_str(&root), "playtest", "--check-cases"]);
    assert!(saved.status.success(), "{}{}", text(&saved.stdout), text(&saved.stderr));
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&dir);
}
