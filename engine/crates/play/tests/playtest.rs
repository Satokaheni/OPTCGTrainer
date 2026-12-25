//! Autosave and resume: a playtest file replays to the same game, bot stream included.

mod common;

use optcg_core::Seat;
use optcg_core::rng::Rng;
use optcg_play::log::LogKind;
use optcg_play::playtest::{Playtest, PlaytestError, latest_unfinished};
use optcg_play::session::{First, ResumeError, Session, Waiting};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;

#[test]
fn resume_continues_the_same_game() {
    for (me, seed) in [(P0, 11), (P1, 23)] {
        let mut a = common::start(me, First::CoinFlip, seed);
        let mut rng = Rng::new(seed ^ 0x55);
        while a.serial() < 80 {
            if a.serial() % 17 == 3 {
                a.flag("odd");
            }
            assert!(common::step_only(&mut a, &mut rng));
        }
        let dir = common::temp_dir("resume");
        let path = a.save(&dir).expect("autosave");
        assert_eq!(
            path.file_name().expect("name").to_string_lossy(),
            a.playtest().file_name()
        );
        let loaded = Playtest::load(&path).expect("the file loads");
        assert_eq!(&loaded, a.playtest());

        let mut b = Session::resume(common::db(), loaded).expect("the file resumes");
        assert_eq!(b.me(), a.me());
        assert_eq!(b.serial(), a.serial());
        assert_eq!(b.board(true), a.board(true));
        assert_eq!(b.waiting(), a.waiting());
        assert_eq!(
            b.log(),
            a.log(),
            "lines and their kinds come back, flags in place"
        );
        assert_eq!(b.playtest(), a.playtest());

        let (mut ra, mut rb) = (Rng::new(99), Rng::new(99));
        for _ in 0..200 {
            let more_a = common::step_only(&mut a, &mut ra);
            let more_b = common::step_only(&mut b, &mut rb);
            assert_eq!(more_a, more_b);
            assert_eq!(b.board(true), a.board(true));
            let texts = |s: &Session| s.log().iter().map(|l| l.text.clone()).collect::<Vec<_>>();
            assert_eq!(texts(&b), texts(&a));
            if !more_a {
                break;
            }
        }
        assert_eq!(b.playtest(), a.playtest());
        std::fs::remove_dir_all(&dir).expect("clean up");
    }
}

/// A saved game cut after the step whose recorded choice is flipped, so that replaying it
/// succeeds and only the bot's stream can tell.
fn flipped_bot_choice(s: &Session, at_least: usize) -> (Playtest, usize) {
    let me = s.me();
    let mut saved = s.playtest().saved.clone();
    for k in at_least..saved.choices.len() {
        let mut prefix = saved.clone();
        prefix.choices.truncate(k);
        let game = prefix.replay(common::db()).expect("a prefix replays");
        let decision = game.decision();
        if decision.actor != me && decision.options.len() > 1 {
            let was = saved.choices[k] as usize;
            saved.choices[k] = u32::try_from((was + 1) % decision.options.len()).expect("small");
            saved.choices.truncate(k + 1);
            let mut playtest = s.playtest().clone();
            playtest.saved = saved;
            return (playtest, k);
        }
    }
    panic!("no bot decision with a choice after step {at_least}");
}

#[test]
fn resume_refuses_a_changed_bot() {
    let mut s = common::start(P0, First::Me, 11);
    let mut rng = Rng::new(8);
    while s.serial() < 60 {
        common::step(&mut s, &mut rng);
    }
    for at_least in [0, 30] {
        let (changed, k) = flipped_bot_choice(&s, at_least);
        assert!(k >= at_least);
        match Session::resume(common::db(), changed) {
            Err(ResumeError::BotDisagrees { step }) => assert_eq!(step, k),
            other => panic!("expected BotDisagrees at {k}, got {:?}", other.map(|_| ())),
        }
    }
}

#[test]
fn resume_refuses_another_engine_or_card_data() {
    let s = common::start(P0, First::Me, 11);
    let mut other_engine = s.playtest().clone();
    other_engine.saved.engine_version = "0.0.0".to_owned();
    assert!(matches!(
        Session::resume(common::db(), other_engine),
        Err(ResumeError::Replay(_))
    ));
    let mut other_cards = s.playtest().clone();
    other_cards.saved.cards_version = "other".to_owned();
    assert!(matches!(
        Session::resume(common::db(), other_cards),
        Err(ResumeError::Replay(_))
    ));
}

#[test]
fn a_conceded_file_resumes_as_over() {
    let mut s = common::start(P0, First::Me, 5);
    let mut rng = Rng::new(3);
    while s.serial() < 12 {
        common::step(&mut s, &mut rng);
    }
    s.flag("before");
    s.concede();
    s.flag("after");
    let serial = s.serial();

    let mut resumed = Session::resume(common::db(), s.playtest().clone()).expect("resumes");
    assert!(matches!(resumed.waiting(), Waiting::Over(t) if t.starts_with("You lost")));
    assert_eq!(resumed.serial(), serial);
    assert_eq!(resumed.log(), s.log());
    assert!(!resumed.bot_move());
}

#[test]
fn latest_unfinished_skips_finished_games() {
    let dir = common::temp_dir("latest");
    assert_eq!(latest_unfinished(&dir), None, "an empty folder has none");

    let make = |started: u64, finished: bool, moves: usize| {
        let mut s = common::start(P0, First::Me, started);
        let mut rng = Rng::new(started);
        for _ in 0..moves {
            common::step(&mut s, &mut rng);
        }
        let mut file = s.playtest().clone();
        file.started_unix = started;
        file.result = finished.then(|| "You lost: you conceded.".to_owned());
        let path = dir.join(file.file_name());
        std::fs::write(&path, serde_json::to_string(&file).expect("json")).expect("write");
        path
    };
    let older_open = make(1_000, false, 3);
    let _newer_done = make(3_000, true, 3);
    assert_eq!(latest_unfinished(&dir), Some(older_open.clone()));
    let newer_open = make(2_000, false, 5);
    assert_eq!(latest_unfinished(&dir), Some(newer_open.clone()));
    std::fs::write(dir.join("junk.json"), "not json").expect("write");
    std::fs::write(dir.join("notes.txt"), "{}").expect("write");
    assert_eq!(
        latest_unfinished(&dir),
        Some(newer_open),
        "other files are skipped"
    );
    assert_eq!(latest_unfinished(&dir.join("missing")), None);
    std::fs::remove_dir_all(&dir).expect("clean up");
}

#[test]
fn playtest_json_round_trips() {
    let mut s = common::start(P1, First::Bot, 14);
    let mut rng = Rng::new(14);
    for _ in 0..30 {
        common::step(&mut s, &mut rng);
    }
    s.flag("check this \"quote\"");
    let file = s.playtest();
    assert_eq!(
        file.file_name(),
        format!("{}-rocks-vs-buggy_user.json", common::STARTED)
    );

    let text = serde_json::to_string_pretty(file).expect("serialises");
    let back: Playtest = serde_json::from_str(&text).expect("parses");
    assert_eq!(&back, file);
    assert_eq!(back.format, 1);
    assert_eq!(back.me, P1);

    let dir = common::temp_dir("json");
    let path = s.save(&dir).expect("saves");
    assert_eq!(Playtest::load(&path).expect("loads"), *file);
    assert!(
        !dir.read_dir().expect("dir").any(|e| {
            e.expect("entry")
                .file_name()
                .to_string_lossy()
                .ends_with(".tmp")
        }),
        "no half-written file is left behind"
    );
    std::fs::write(dir.join("bad.json"), "{").expect("write");
    assert!(matches!(
        Playtest::load(&dir.join("bad.json")),
        Err(PlaytestError::Json(_))
    ));
    assert!(matches!(
        Playtest::load(&dir.join("missing.json")),
        Err(PlaytestError::Io(_))
    ));
    let mut future = serde_json::to_value(file).expect("value");
    future["format"] = serde_json::json!(2);
    std::fs::write(dir.join("future.json"), future.to_string()).expect("write");
    match Playtest::load(&dir.join("future.json")) {
        Err(PlaytestError::Json(e)) => assert!(e.to_string().contains("format 2"), "{e}"),
        other => panic!("expected a format error, got {:?}", other.map(|_| ())),
    }
    std::fs::write(dir.join("noformat.json"), "{}").expect("write");
    assert!(matches!(
        Playtest::load(&dir.join("noformat.json")),
        Err(PlaytestError::Json(_))
    ));
    std::fs::remove_dir_all(&dir).expect("clean up");
}

#[test]
fn a_log_line_kind_survives_the_file() {
    let mut s = common::start(P0, First::Bot, 9);
    let mut rng = Rng::new(9);
    for _ in 0..40 {
        common::step_only(&mut s, &mut rng);
    }
    let resumed = Session::resume(common::db(), s.playtest().clone()).expect("resumes");
    let kinds = |s: &Session| s.log().iter().map(|l| l.kind).collect::<Vec<LogKind>>();
    assert_eq!(kinds(&resumed), kinds(&s));
}

/// A result says "the AI" in a new game, and a game saved when results said "the bot" is read as
/// "the AI" while its file keeps its words.
#[test]
fn results_name_the_ai() {
    for seed in 1..40u64 {
        let mut s = common::start(P0, First::Me, seed);
        let mut rng = Rng::new(seed);
        common::play_to_end(&mut s, &mut rng, 4_000);
        let Waiting::Over(result) = s.waiting() else { panic!("the game is over") };
        assert!(!result.to_lowercase().contains("bot"), "seed {seed}: {result}");
        if !result.contains("AI") {
            continue;
        }
        let mut old = s.playtest().clone();
        old.result = Some(result.replace("the AI", "the bot"));
        assert!(old.result.as_deref().is_some_and(|r| r.contains("the bot")));
        let again = Session::resume(common::db(), old).expect("the old file resumes");
        assert_eq!(again.waiting(), Waiting::Over(result), "seed {seed}: the old words read as the new");
        return;
    }
    panic!("no game of 40 ended with the AI in its result");
}
