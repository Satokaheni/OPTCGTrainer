//! Cases: a flagged moment kept as a test. A case replays a playtest to one move and checks what
//! that decision offers, whoever decides.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use optcg_cards::repo_path;
use optcg_core::Seat;
use optcg_core::rng::Rng;
use optcg_play::cases::{Expect, PlaytestCase, check_case, load_cases, moment_at};
use optcg_play::playtest::Playtest;
use optcg_play::session::{First, Session, Waiting};

const KEEP: &str = "Keep this hand";

fn case(playtest: &Playtest, at: usize, expect: Vec<Expect>) -> PlaytestCase {
    PlaytestCase {
        about: "a test case".to_owned(),
        playtest: playtest.clone(),
        at,
        expect,
    }
}

/// A game with Zach to mulligan first, played `moves` moves on.
fn played(seed: u64, moves: u64) -> Session {
    let mut s = common::start(Seat::P0, First::Me, seed);
    let mut rng = Rng::new(seed ^ 0x77);
    while s.serial() < moves {
        assert!(
            common::step(&mut s, &mut rng),
            "the game lasts {moves} moves"
        );
    }
    s
}

/// The labels the game offers at move `at`, read from the real game.
fn labels_at(playtest: &Playtest, at: usize) -> Vec<String> {
    let mut saved = playtest.saved.clone();
    saved.choices.truncate(at);
    saved
        .replay(common::db())
        .expect("a prefix replays")
        .decision()
        .labels
        .clone()
}

/// The first move at which the bot decides with more than one option, and that move's labels.
fn bot_moment(s: &Session) -> (usize, Vec<String>) {
    let playtest = s.playtest();
    for at in 0..=playtest.saved.choices.len() {
        let mut saved = playtest.saved.clone();
        saved.choices.truncate(at);
        let game = saved.replay(common::db()).expect("a prefix replays");
        if game.outcome().is_none()
            && game.decision().actor != playtest.me
            && game.decision().labels.len() > 1
        {
            return (at, game.decision().labels.clone());
        }
    }
    panic!(
        "the bot decides somewhere in {} moves",
        playtest.saved.choices.len()
    );
}

#[test]
fn a_case_checks_offered_labels() {
    let s = common::start(Seat::P0, First::Me, 11);
    let playtest = s.playtest();

    check_case(
        common::db(),
        &case(playtest, 0, vec![Expect::Offered(KEEP.into())]),
    )
    .expect("the mulligan offers Keep this hand");

    let err = check_case(
        common::db(),
        &case(playtest, 0, vec![Expect::NotOffered(KEEP.into())]),
    )
    .expect_err("Keep this hand is offered, so NotOffered fails");
    assert!(err.contains(KEEP), "the message names the label: {err}");

    let err = check_case(
        common::db(),
        &case(playtest, 0, vec![Expect::Offered("Fly to the moon".into())]),
    )
    .expect_err("an unoffered label fails Offered");
    assert!(err.contains("Fly to the moon"), "{err}");
    assert!(
        err.contains(KEEP),
        "the message lists what was offered: {err}"
    );

    check_case(
        common::db(),
        &case(
            playtest,
            0,
            vec![Expect::NotOffered("Fly to the moon".into())],
        ),
    )
    .expect("a label the game doesn't offer passes NotOffered");
}

#[test]
fn the_first_failing_expectation_is_the_one_reported() {
    let s = common::start(Seat::P0, First::Me, 11);
    let err = check_case(
        common::db(),
        &case(
            s.playtest(),
            0,
            vec![
                Expect::Offered(KEEP.into()),
                Expect::Offered("First wrong".into()),
                Expect::Offered("Second wrong".into()),
            ],
        ),
    )
    .expect_err("the second expectation fails");
    assert!(err.contains("First wrong"), "{err}");
    assert!(!err.contains("Second wrong"), "{err}");
}

#[test]
fn a_case_checks_the_bots_labels_too() {
    let s = played(23, 60);
    let (at, labels) = bot_moment(&s);
    let db = common::db();
    let playtest = s.playtest();
    for label in &labels {
        check_case(
            db.clone(),
            &case(playtest, at, vec![Expect::Offered(label.clone())]),
        )
        .unwrap_or_else(|e| panic!("the bot's own label {label} is offered at move {at}: {e}"));
    }
    let err = check_case(
        db,
        &case(playtest, at, vec![Expect::NotOffered(labels[0].clone())]),
    )
    .expect_err("an offered label of the bot's fails NotOffered");
    assert!(err.contains(&labels[0]), "{err}");
}

#[test]
fn a_case_that_no_longer_replays_fails() {
    let s = played(11, 6);
    let mut playtest = s.playtest().clone();
    playtest.saved.choices[2] = 99;
    let err = check_case(common::db(), &case(&playtest, 5, vec![]))
        .expect_err("a prefix with an impossible choice can't replay");
    assert!(
        err.contains("decision 2"),
        "the message names the step: {err}"
    );
    assert!(err.contains("99"), "{err}");
}

#[test]
fn a_choice_after_the_moment_does_not_matter() {
    let s = played(11, 6);
    let mut playtest = s.playtest().clone();
    playtest.saved.choices[4] = 99;
    check_case(
        common::db(),
        &case(
            &playtest,
            3,
            vec![Expect::Offered(labels_at(&playtest, 3)[0].clone())],
        ),
    )
    .expect("only the moves before the moment are replayed");
}

#[test]
fn a_moment_past_the_end_of_the_game_fails() {
    let s = played(11, 6);
    let err = check_case(common::db(), &case(s.playtest(), 7, vec![]))
        .expect_err("move 7 never happened in a 6-move file");
    assert!(err.contains("past the end"), "{err}");
    assert!(
        err.contains('7') && err.contains('6'),
        "the message says which: {err}"
    );
}

#[test]
fn a_case_from_another_card_data_fails_plainly() {
    let s = played(11, 4);
    let mut playtest = s.playtest().clone();
    playtest.saved.cards_version = "some other card data".to_owned();
    let err = check_case(common::db(), &case(&playtest, 2, vec![]))
        .expect_err("a file from other card data can't replay");
    assert!(err.contains("some other card data"), "{err}");
}

#[test]
fn after_choosing_reads_the_moves_log() {
    let s = common::start(Seat::P0, First::Me, 11);
    let db = common::db();
    let ok = |log_has: &str| {
        check_case(
            db.clone(),
            &case(
                s.playtest(),
                0,
                vec![Expect::AfterChoosing {
                    label: KEEP.into(),
                    log_has: log_has.into(),
                }],
            ),
        )
    };
    ok("opening hand").expect("the event line says the opening hand was kept");
    ok("You: Keep this hand").expect("the choice line is part of the move's log");
    let err = ok("a line nothing says").expect_err("a missing line fails");
    assert!(err.contains("a line nothing says"), "{err}");
    assert!(err.contains(KEEP), "{err}");

    let err = check_case(
        db.clone(),
        &case(
            s.playtest(),
            0,
            vec![Expect::AfterChoosing {
                label: "Fly to the moon".into(),
                log_has: "x".into(),
            }],
        ),
    )
    .expect_err("a label that isn't offered can't be chosen");
    assert!(
        err.contains("Fly to the moon") && err.contains(KEEP),
        "{err}"
    );
}

#[test]
fn after_choosing_checks_only_that_moves_lines() {
    let s = played(23, 60);
    let (at, labels) = bot_moment(&s);
    let db = common::db();
    check_case(
        db.clone(),
        &case(
            s.playtest(),
            at,
            vec![Expect::AfterChoosing {
                label: labels[0].clone(),
                log_has: format!("Bot: {}", labels[0]),
            }],
        ),
    )
    .expect("the bot's move has its own choice line");
    let err = check_case(
        db,
        &case(
            s.playtest(),
            at,
            vec![Expect::AfterChoosing {
                label: labels[0].clone(),
                log_has: "You: ".into(),
            }],
        ),
    )
    .expect_err("an earlier line of the game is not in this move's log");
    assert!(err.contains("You: "), "{err}");
}

#[test]
fn a_case_file_round_trips_and_loads() {
    let s = played(11, 4);
    let c = case(
        s.playtest(),
        2,
        vec![
            Expect::Offered(labels_at(s.playtest(), 2)[0].clone()),
            Expect::NotOffered("Fly to the moon".into()),
            Expect::AfterChoosing {
                label: labels_at(s.playtest(), 2)[0].clone(),
                log_has: "You".into(),
            },
        ],
    );
    let dir = common::temp_dir("cases-roundtrip");
    fs::write(
        dir.join("b.json"),
        serde_json::to_string_pretty(&c).expect("serializes"),
    )
    .expect("write");
    fs::write(dir.join("a.json"), "{ not json").expect("write");
    fs::write(dir.join("README.md"), "# not a case").expect("write");
    fs::write(dir.join("notes.txt"), "{ not json").expect("write");
    fs::create_dir_all(dir.join("sub.json")).expect("a folder named like a case is not a case");

    let loaded = load_cases(&dir);
    let names: Vec<_> = loaded
        .iter()
        .map(|(p, _)| p.file_name().expect("name").to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["a.json", "b.json"], "sorted, JSON files only");
    let err = loaded[0].1.as_ref().expect_err("a.json isn't a case");
    assert!(err.contains("a.json"), "the message names the file: {err}");
    let back = loaded[1].1.as_ref().expect("b.json loads");
    assert_eq!(back, &c);
    check_case(common::db(), back).expect("the case it holds passes");
    fs::remove_dir_all(&dir).expect("clean up");
}

#[test]
fn a_missing_folder_is_one_failed_load() {
    let loaded = load_cases(Path::new("/definitely/not/a/folder"));
    assert_eq!(loaded.len(), 1);
    assert!(loaded[0].1.is_err());
}

#[test]
fn every_saved_case_passes() {
    let dir: PathBuf = repo_path("engine/playtests/cases");
    let db = common::db();
    for (path, loaded) in load_cases(&dir) {
        let case = loaded.unwrap_or_else(|e| panic!("{} doesn't load: {e}", path.display()));
        check_case(db.clone(), &case).unwrap_or_else(|e| panic!("{} fails: {e}", path.display()));
    }
}

#[test]
fn an_empty_folder_passes() {
    let dir = common::temp_dir("cases-empty");
    assert!(load_cases(&dir).is_empty());
    fs::remove_dir_all(&dir).expect("clean up");
}

#[test]
fn a_moments_log_is_the_sessions_log() {
    let mut s = common::start(Seat::P0, First::Me, 23);
    let mut rng = Rng::new(5);
    let mut checked = 0;
    while s.serial() < 120 {
        let texts: Vec<String> = s.log().iter().map(|l| l.text.clone()).collect();
        let at = usize::try_from(s.serial()).expect("small");
        let moment = moment_at(common::db(), s.playtest(), at).expect("the file replays");
        assert_eq!(moment.log, texts, "at move {at}");
        assert_eq!(moment.game.decision().labels, labels_at(s.playtest(), at));
        checked += 1;
        assert!(common::step(&mut s, &mut rng));
    }
    assert_eq!(checked, 120);
}

#[test]
fn a_finished_moment_ends_with_the_result() {
    let mut s = common::start(Seat::P0, First::Me, 11);
    let mut rng = Rng::new(5);
    common::play_to_end(&mut s, &mut rng, 1_500);
    let end = s.playtest().saved.choices.len();
    let moment = moment_at(common::db(), s.playtest(), end).expect("the file replays");
    assert_eq!(moment.log.last(), s.log().last().map(|l| &l.text));
    assert!(moment_at(common::db(), s.playtest(), end + 1).is_err());
}

#[test]
fn a_moment_with_a_bad_step_names_it() {
    let s = played(11, 6);
    let mut playtest = s.playtest().clone();
    playtest.saved.choices[2] = 99;
    let Err(err) = moment_at(common::db(), &playtest, 5) else {
        panic!("a bad choice can't replay");
    };
    assert!(err.contains("decision 2") && err.contains("99"), "{err}");
}

#[test]
fn a_moment_in_a_longer_file_has_the_log_it_had_then() {
    let mut s = common::start(Seat::P1, First::CoinFlip, 31);
    let mut rng = Rng::new(9);
    let mut logs = Vec::new();
    while s.serial() < 90 {
        logs.push(s.log().iter().map(|l| l.text.clone()).collect::<Vec<_>>());
        assert!(common::step(&mut s, &mut rng));
    }
    for at in [0, 1, 17, 45, 89] {
        let moment = moment_at(common::db(), s.playtest(), at).expect("the file replays");
        assert_eq!(moment.log, logs[at], "at move {at}");
        assert!(moment.game.outcome().is_none());
    }
}

#[test]
fn a_conceded_game_is_over_in_its_last_moment_and_logs_the_same() {
    let mut s = common::start(Seat::P0, First::Me, 11);
    let mut rng = Rng::new(5);
    while s.serial() < 60 {
        if s.serial() == 20 {
            s.flag("odd");
        }
        assert!(common::step_only(&mut s, &mut rng));
    }
    s.concede();
    assert!(matches!(s.waiting(), Waiting::Over(_)));
    let end = s.playtest().saved.choices.len();
    let texts: Vec<String> = s.log().iter().map(|l| l.text.clone()).collect();
    assert!(
        texts.iter().any(|t| t.ends_with("(only choice)")),
        "the game has a move taken with choose_only"
    );
    assert!(texts.iter().any(|t| t.starts_with("Flag 1")));

    let moment = moment_at(common::db(), s.playtest(), end).expect("the file replays");
    assert!(
        moment.game.outcome().is_some(),
        "the concession is replayed"
    );
    assert_eq!(
        moment.log, texts,
        "the log is the file's, concession line too"
    );
    let before = moment_at(common::db(), s.playtest(), end - 1).expect("the file replays");
    assert!(
        before.game.outcome().is_none(),
        "one move earlier, the game is on"
    );
}

#[test]
fn a_case_at_the_end_of_a_conceded_game_sees_no_options() {
    let mut s = common::start(Seat::P0, First::Me, 11);
    let mut rng = Rng::new(5);
    while s.serial() < 30 {
        assert!(common::step(&mut s, &mut rng));
    }
    s.concede();
    let end = s.playtest().saved.choices.len();
    let db = common::db();
    check_case(
        db.clone(),
        &case(
            s.playtest(),
            end,
            vec![Expect::NotOffered("End turn".into())],
        ),
    )
    .expect("a finished game offers nothing");
    let err = check_case(
        db,
        &case(
            s.playtest(),
            end,
            vec![Expect::AfterChoosing {
                label: "End turn".into(),
                log_has: "x".into(),
            }],
        ),
    )
    .expect_err("nothing can be chosen in a finished game");
    assert!(err.contains("End turn"), "{err}");
}

#[test]
fn a_case_file_with_an_unknown_field_is_refused() {
    let ok: Result<Expect, _> =
        serde_json::from_str(r#"{"AfterChoosing":{"label":"a","log_has":"b"}}"#);
    assert!(ok.is_ok());
    let typo: Result<Expect, _> =
        serde_json::from_str(r#"{"AfterChoosing":{"label":"a","log_has":"b","logs_has":"c"}}"#);
    assert!(
        typo.is_err(),
        "a misspelt field is an error, not an ignored one"
    );
}

#[cfg(unix)]
#[test]
fn an_entry_that_cant_be_read_is_a_failed_case() {
    let dir = common::temp_dir("cases-dangling");
    std::os::unix::fs::symlink(dir.join("nowhere"), dir.join("dangling.json")).expect("link");
    let loaded = load_cases(&dir);
    assert_eq!(loaded.len(), 1, "the broken entry isn't dropped silently");
    let err = loaded[0].1.as_ref().expect_err("it can't be read");
    assert!(err.contains("dangling.json"), "{err}");
    fs::remove_dir_all(&dir).expect("clean up");
}
