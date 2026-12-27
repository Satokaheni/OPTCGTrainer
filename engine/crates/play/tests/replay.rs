//! Replays: a saved game opened read-only, at any move it replays to.

mod common;

use std::fs;
use std::rc::Rc;

use optcg_core::Seat;
use optcg_core::rng::Rng;
use optcg_play::cases::moment_at;
use optcg_play::popup::{PopUp, PopUpKind};
use optcg_play::playtest::{CopiedFrom, Playtest, latest_unfinished};
use optcg_play::replay::{Replay, ReplayOpenError, past_game, past_games};
use optcg_play::session::{ChooseError, First, Session, Waiting};

const CAP: u64 = 3000;

/// The session's game as a file: saved to a temp folder and loaded back.
fn reload(s: &Session) -> Playtest {
    let dir = common::temp_dir("replay-game");
    let path = s.save(&dir).expect("the game saves");
    let playtest = Playtest::load(&path).expect("the file loads");
    fs::remove_dir_all(&dir).expect("temp folder goes");
    playtest
}

/// A game played to its end with random picks of mine, saved and loaded.
fn whole_game(me: Seat, seed: u64) -> Playtest {
    let mut s = common::start(me, First::Me, seed);
    let mut rng = Rng::new(seed ^ 0x51);
    while common::step(&mut s, &mut rng) {
        assert!(s.serial() <= CAP, "the game should end within {CAP} moves");
    }
    reload(&s)
}

/// A game played `moves` moves on, saved and loaded, then still going.
fn part_game(seed: u64, moves: u64, then: impl FnOnce(&mut Session)) -> Playtest {
    let mut s = common::start(Seat::P0, First::Me, seed);
    let mut rng = Rng::new(seed ^ 0x51);
    while s.serial() < moves {
        assert!(common::step(&mut s, &mut rng), "the game lasts {moves} moves");
    }
    then(&mut s);
    reload(&s)
}

fn open(playtest: Playtest) -> Replay {
    Replay::open(common::db(), playtest).expect("the game deals")
}

fn texts(s: &Session) -> Vec<String> {
    s.log().iter().map(|l| l.text.clone()).collect()
}

#[test]
fn a_whole_game_replays_to_its_end() {
    for seed in 1..=20 {
        let me = if seed % 2 == 0 { Seat::P0 } else { Seat::P1 };
        let playtest = whole_game(me, seed);
        let replay = open(playtest.clone());
        assert_eq!(replay.moves(), playtest.saved.choices.len(), "seed {seed}");
        assert_eq!(replay.fits(), replay.moves(), "seed {seed}");
        assert_eq!(replay.older_rules(), None, "seed {seed}");
        for k in 0..=replay.fits() {
            let at = replay.at(k);
            assert_eq!(at.serial(), k as u64, "seed {seed}, move {k}");
            let cut = moment_at(common::db(), &playtest, k).expect("the file cut at k resumes");
            assert_eq!(texts(&at), cut.log, "seed {seed}, move {k}");
        }
    }
}

/// The saved log's index where move `k`'s lines begin: the end of move `k - 1`'s.
fn log_before(playtest: &Playtest, k: usize) -> usize {
    moment_at(common::db(), playtest, k - 1)
        .expect("the file cut resumes")
        .log
        .len()
}

#[test]
fn a_changed_log_line_stops_the_replay_before_it() {
    let mut playtest = whole_game(Seat::P0, 3);
    assert!(playtest.saved.choices.len() > 50, "the game is long enough");
    let at = log_before(&playtest, 41);
    playtest.log[at].push_str(" (changed)");
    let replay = open(playtest);
    assert_eq!(replay.fits(), 40);
    assert_eq!(
        replay.older_rules().as_deref(),
        Some("From move 41 this game was played under older rules.")
    );
    assert_eq!(replay.at(40).serial(), 40);
}

#[test]
fn a_line_a_move_no_longer_writes_stops_the_replay_at_that_move() {
    let mut playtest = whole_game(Seat::P0, 3);
    assert!(playtest.saved.choices.len() > 50, "the game is long enough");
    // A line saved after move 40's lines that today's engine doesn't write there.
    let at = log_before(&playtest, 41);
    playtest.log.insert(at, "A line the engine no longer writes.".to_owned());
    // The marks of the moves lie on lines of their own: the new line is not one.
    playtest.opens = playtest.opens.iter().map(|&i| if i >= at { i + 1 } else { i }).collect();
    let replay = open(playtest);
    assert_eq!(replay.fits(), 39);
    assert_eq!(
        replay.older_rules().as_deref(),
        Some("From move 40 this game was played under older rules.")
    );
    assert_eq!(replay.at(39).serial(), 39);
}

/// The saved game whose move 50 is saved with a second line ("You put Buggy at the bottom of your
/// deck.") that today's engine doesn't write, read from the repo's playtests and never written.
#[test]
fn a_real_game_stops_at_the_move_whose_lines_changed() {
    let path = optcg_cards::repo_path("engine/playtests/1794938824-buggy_user-vs-rocks.json");
    let replay = open(Playtest::load(&path).expect("the file loads"));
    assert_eq!(replay.fits(), 49);
    assert_eq!(
        replay.older_rules().as_deref(),
        Some("From move 50 this game was played under older rules.")
    );
}

#[test]
fn a_refused_choice_stops_the_replay() {
    let mut playtest = whole_game(Seat::P0, 4);
    assert!(playtest.saved.choices.len() > 50, "the game is long enough");
    playtest.saved.choices[29] = 1000;
    let replay = open(playtest);
    assert_eq!(replay.fits(), 29);
    assert_eq!(
        replay.older_rules().as_deref(),
        Some("From move 30 this game was played under older rules.")
    );
}

#[test]
fn a_bot_pick_it_wouldnt_make_stops_the_replay() {
    let mut playtest = whole_game(Seat::P0, 5);
    let (at, options) = (0..playtest.saved.choices.len())
        .find_map(|at| {
            let mut saved = playtest.saved.clone();
            saved.choices.truncate(at);
            let game = saved.replay(common::db()).expect("a prefix replays");
            (game.outcome().is_none()
                && game.decision().actor != playtest.me
                && game.decision().options.len() > 1)
                .then(|| (at, game.decision().options.len() as u32))
        })
        .expect("the bot decides among several options somewhere");
    playtest.saved.choices[at] = (playtest.saved.choices[at] + 1) % options;
    let replay = open(playtest);
    assert_eq!(replay.fits(), at, "the bot check comes before the move is applied");
    assert_eq!(replay.at(at).serial(), at as u64);
}

#[test]
fn other_versions_still_replay() {
    let mut playtest = whole_game(Seat::P0, 6);
    playtest.saved.engine_version = "0.0.0".to_owned();
    playtest.saved.cards_version = "old".to_owned();
    let replay = open(playtest);
    assert_eq!(replay.fits(), replay.moves());
    assert_eq!(replay.older_rules(), None);
}

#[test]
fn a_conceded_game_ends_with_its_concession() {
    let playtest = part_game(7, 25, Session::concede);
    assert!(playtest.result.is_some(), "the game was conceded");
    let replay = open(playtest);
    assert_eq!(replay.moves(), 25);
    assert_eq!(replay.fits(), 25);
    let end = replay.at(25);
    assert_eq!(
        end.log().last().map(|l| l.text.as_str()),
        Some("You lost: you conceded.")
    );
    assert!(matches!(end.waiting(), Waiting::Over(_)));
    let before = replay.at(24);
    assert!(
        before.log().iter().all(|l| !l.text.starts_with("You lost")),
        "no result line before the end"
    );
}

#[test]
fn flags_show_at_their_move() {
    let playtest = part_game(8, 12, |s| {
        assert_eq!(s.flag("odd"), 1);
    });
    // Play the game on in the file's copy: more moves after the flag.
    let mut s = Session::resume(common::db(), playtest.clone()).expect("the file resumes");
    let mut rng = Rng::new(99);
    for _ in 0..10 {
        assert!(common::step(&mut s, &mut rng));
    }
    let playtest = reload(&s);
    let replay = open(playtest);
    assert_eq!(replay.fits(), replay.moves());
    assert_eq!(
        replay.at(12).log().last().map(|l| l.text.as_str()),
        Some("Flag 1 saved at move 12.")
    );
    assert!(replay.at(11).playtest().flags.is_empty());
    assert_eq!(replay.at(12).playtest().flags.len(), 1);
    assert!(
        replay
            .at(11)
            .log()
            .iter()
            .all(|l| !l.text.starts_with("Flag ")),
        "no flag line before its move"
    );
    assert!(
        replay
            .at(13)
            .log()
            .iter()
            .any(|l| l.text == "Flag 1 saved at move 12."),
        "the flag stays after its move"
    );
}

#[test]
fn a_replay_session_is_read_only() {
    let playtest = part_game(9, 40, |s| {
        s.flag("odd");
    });
    let replay = open(playtest);
    let dir = common::temp_dir("replay-readonly");
    for k in 0..=replay.fits() {
        let mut at = replay.at(k);
        assert!(at.options().is_empty(), "move {k}");
        assert!(!at.only_choice(), "move {k}");
        assert_eq!(at.at_once(), None, "move {k}");
        assert_eq!(at.choose(at.serial(), 0), Err(ChooseError::ReadOnly), "move {k}");
        assert_eq!(at.arrange(at.serial(), &[]), Err(ChooseError::ReadOnly), "move {k}");
        assert_eq!(at.choose_many(at.serial(), &[]), Err(ChooseError::ReadOnly), "move {k}");
        assert_eq!(at.give_don(at.serial(), 1, 1), Err(ChooseError::ReadOnly), "move {k}");
        assert!(!at.bot_move(), "move {k}");
        assert!(!at.choose_only(), "move {k}");
        assert!(!at.play_at_once(), "move {k}");
        assert!(!at.play_nothing_to_choose(), "move {k}");
        let (log, flags, serial) = (texts(&at), at.playtest().flags.clone(), at.serial());
        at.concede();
        assert_eq!(at.flag("late"), 0);
        assert_eq!((texts(&at), at.playtest().flags.clone(), at.serial()), (log, flags, serial));
        let error = at.save(&dir).expect_err("a replay doesn't save");
        assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
    }
    assert_eq!(
        fs::read_dir(&dir).expect("the folder reads").count(),
        0,
        "nothing was written"
    );
    fs::remove_dir_all(&dir).expect("temp folder goes");
}

#[test]
fn the_bots_first_move_is_drawn_from_my_side() {
    let fresh = common::start(Seat::P1, First::Bot, 12);
    let playtest = reload(&fresh);
    let replay = open(playtest);
    assert_eq!(replay.at(0).board(false), fresh.board(false));
}

#[test]
fn an_only_choice_line_still_matches() {
    let mut s = common::start(Seat::P0, First::Me, 13);
    let mut rng = Rng::new(13 ^ 0x51);
    while common::step_only(&mut s, &mut rng) {
        assert!(s.serial() <= CAP, "the game should end within {CAP} moves");
    }
    let playtest = reload(&s);
    assert!(
        playtest.log.iter().any(|l| l.ends_with(" (only choice)")),
        "the game has a move taken as the only choice"
    );
    let replay = open(playtest.clone());
    assert_eq!(replay.fits(), replay.moves());
    assert_eq!(texts(&replay.at(replay.moves())), playtest.log);
}

#[test]
fn lines_left_after_the_last_move_must_be_the_concession() {
    // A won game with a line the replay doesn't make after its last move.
    let mut playtest = whole_game(Seat::P0, 14);
    assert!(
        playtest.result.as_deref().is_some_and(|r| !r.contains("conceded")),
        "the game was won or lost on the board"
    );
    let moves = playtest.saved.choices.len();
    let mut extra = playtest.clone();
    extra.log.push("Something the rules no longer write.".to_owned());
    let replay = open(extra);
    assert_eq!(replay.fits(), moves - 1);
    assert_eq!(
        replay.older_rules().as_deref(),
        Some(format!("From move {moves} this game was played under older rules.").as_str())
    );
    // Its result line gone, the result still set.
    playtest.log.pop();
    assert_eq!(open(playtest.clone()).fits(), moves - 1);
    // A flag at the end is not a line the rules write.
    let flagged = part_game(15, 30, |s| {
        s.flag("end");
    });
    let replay = open(flagged);
    assert_eq!(replay.fits(), replay.moves());
}

#[test]
fn a_deck_that_wont_parse_is_refused_in_plain_words() {
    let mut playtest = whole_game(Seat::P0, 16);
    playtest.saved.decks[1] = "not a deck".to_owned();
    let Err(error) = Replay::open(common::db(), playtest) else {
        panic!("a deck that won't parse can't be dealt");
    };
    assert!(matches!(error, ReplayOpenError::Deck { seat: 1, .. }));
    let words = error.to_string();
    assert!(words.starts_with("the deck of seat 1: "), "{words}");
}

/// A cut of `replay` at `k` resumes, and shows what the replay shows at `k`: the same board and
/// the same log, except at a conceded end, where the cut is live and the replay shows the
/// concession.
fn cut_matches_replay(replay: &Replay, k: usize, show_all: bool) {
    let cut = replay.cut(k, 1, false);
    let resumed = Session::resume(common::db(), cut)
        .unwrap_or_else(|e| panic!("the cut at move {k} resumes: {e}"));
    let at = replay.at(k);
    assert_eq!(resumed.board(show_all), at.board(show_all), "move {k}");
    let conceded = replay.can_play_from(k) && matches!(at.waiting(), Waiting::Over(_));
    if !conceded {
        assert_eq!(texts(&resumed), texts(&at), "move {k}");
    }
}

#[test]
fn a_cut_resumes_at_every_move_the_replay_reaches() {
    let today = common::start(Seat::P0, First::Me, 1).playtest().saved.clone();
    for seed in [21, 22, 23] {
        let mut playtest = whole_game(Seat::P0, seed);
        if seed == 22 {
            playtest.saved.engine_version = "0.0.0".to_owned();
            playtest.saved.cards_version = "old".to_owned();
        }
        let replay = open(playtest);
        let cut = replay.cut(replay.fits() / 2, 1, false);
        assert_eq!(cut.saved.engine_version, today.engine_version);
        assert_eq!(cut.saved.cards_version, today.cards_version);
        for k in 0..=replay.fits() {
            cut_matches_replay(&replay, k, false);
        }
    }
    let mut early = whole_game(Seat::P0, 24);
    let at = log_before(&early, 31);
    early.log[at].push_str(" (changed)");
    let replay = open(early);
    assert_eq!(replay.fits(), 30);
    for k in 0..=replay.fits() {
        cut_matches_replay(&replay, k, false);
    }
}

#[test]
fn a_cut_keeps_earlier_flags_and_their_lines() {
    let mut s = common::start(Seat::P0, First::Me, 25);
    let mut rng = Rng::new(25 ^ 0x51);
    while s.serial() < 20 {
        if s.serial() == 5 {
            s.flag("first");
        }
        assert!(common::step(&mut s, &mut rng));
    }
    s.flag("second");
    let replay = open(reload(&s));
    let cut = replay.cut(12, 7, false);
    assert_eq!(cut.flags.len(), 1);
    assert_eq!(cut.flags[0].decision, 5);
    assert!(cut.log.iter().any(|l| l == "Flag 1 saved at move 5."));
    assert!(!cut.log.iter().any(|l| l.starts_with("Flag 2")));
    assert_eq!(cut.started_unix, 7);
    assert_eq!(cut.result, None);
    let mut resumed = Session::resume(common::db(), cut).expect("the cut resumes");
    assert_eq!(resumed.flag("x"), 2);
    assert_eq!(
        resumed.log().last().map(|l| l.text.as_str()),
        Some("Flag 2 saved at move 12.")
    );
}

#[test]
fn play_from_a_conceded_end_is_live() {
    let replay = open(part_game(7, 25, Session::concede));
    assert!(replay.can_play_from(25));
    let cut = replay.cut(25, 1, false);
    assert_eq!(cut.result, None);
    assert!(cut.log.iter().all(|l| !l.starts_with("You lost")));
    let resumed = Session::resume(common::db(), cut).expect("the cut resumes");
    assert!(matches!(resumed.waiting(), Waiting::Me | Waiting::Bot));
    let mut flagged = part_game(7, 25, |s| {
        s.concede();
        assert_eq!(s.flag("after"), 1);
    });
    flagged.started_unix = 5;
    let replay = open(flagged);
    assert_eq!(replay.fits(), 25);
    let cut = replay.cut(25, 1, false);
    assert_eq!(cut.flags.len(), 1);
    assert!(cut.log.iter().any(|l| l == "Flag 1 saved at move 25."));
    assert!(cut.log.iter().all(|l| !l.starts_with("You lost")));
    let mut resumed = Session::resume(common::db(), cut).expect("the cut resumes");
    assert_eq!(resumed.flag("x"), 2);
    assert_eq!(
        resumed.log().last().map(|l| l.text.as_str()),
        Some("Flag 2 saved at move 25.")
    );
    let won = open(whole_game(Seat::P0, 14));
    assert!(!won.can_play_from(won.moves()));
    assert!(won.can_play_from(won.moves() - 1));
}

#[test]
fn copied_from_is_left_out_when_none() {
    let playtest = whole_game(Seat::P0, 26);
    assert_eq!(playtest.copied_from, None);
    let json = serde_json::to_string_pretty(&playtest).expect("it serializes");
    assert!(!json.contains("copied_from"));
    let back: Playtest = serde_json::from_str(&json).expect("a file without it loads");
    assert_eq!(back.copied_from, None);

    let replay = open(playtest.clone());
    let cut = replay.cut(10, 5, true);
    let copied = CopiedFrom { file: playtest.file_name(), at: 10, flag: true };
    assert_eq!(cut.copied_from, Some(copied));
    let dir = common::temp_dir("replay-copied");
    let path = dir.join(cut.file_name());
    fs::write(&path, serde_json::to_string_pretty(&cut).expect("serializes")).expect("writes");
    assert_eq!(Playtest::load(&path).expect("loads"), cut);
    let resumed = Session::resume(common::db(), cut.clone()).expect("the cut resumes");
    let saved = resumed.save(&dir).expect("the resumed copy saves");
    let loaded = Playtest::load(&saved).expect("it loads");
    assert_eq!(loaded.copied_from, cut.copied_from);
    fs::remove_dir_all(&dir).expect("temp folder goes");
}

fn write(dir: &std::path::Path, playtest: &Playtest) -> std::path::PathBuf {
    let path = dir.join(playtest.file_name());
    fs::write(&path, serde_json::to_string_pretty(playtest).expect("serializes")).expect("writes");
    path
}

#[test]
fn continue_skips_flag_copies() {
    let dir = common::temp_dir("replay-continue");
    let mut game = part_game(27, 30, |_| {});
    game.started_unix = 100;
    let game_path = write(&dir, &game);
    let replay = open(game);
    let flag_copy = replay.cut(10, 200, true);
    write(&dir, &flag_copy);
    assert_eq!(latest_unfinished(&dir), Some(game_path));
    let played_on = replay.cut(10, 300, false);
    let played_path = write(&dir, &played_on);
    assert_eq!(latest_unfinished(&dir), Some(played_path));
    fs::remove_dir_all(&dir).expect("temp folder goes");
}

#[test]
fn past_games_lists_newest_first() {
    let dir = common::temp_dir("replay-past");
    let mut a = whole_game(Seat::P0, 28);
    a.started_unix = 100;
    let mut b = part_game(29, 30, |s| {
        s.flag("odd");
    });
    b.started_unix = 300;
    let mut c = whole_game(Seat::P0, 30);
    c.started_unix = 200;
    c.saved.decks[1] = "not a deck".to_owned();
    for p in [&a, &b, &c] {
        write(&dir, p);
    }
    fs::write(dir.join("bad.json"), "not json").expect("writes");
    fs::write(dir.join("1-x-vs-y.json.tmp"), "{}").expect("writes");
    fs::create_dir_all(dir.join("cases")).expect("folder");
    write(&dir.join("cases"), &a);

    let rows = past_games(&dir, &common::db());
    assert_eq!(rows.len(), 4);
    let names: Vec<&str> = rows.iter().map(|r| r.file.as_str()).collect();
    assert_eq!(names, [b.file_name(), c.file_name(), a.file_name(), "bad.json".to_owned()]);
    let b_row = rows[0].read.as_ref().expect("b reads");
    assert_eq!((b_row.moves, b_row.flags), (30, 1));
    assert_eq!(b_row.fits, Ok(30));
    assert_eq!(b_row.started_unix, 300);
    assert_eq!(b_row.deck_names, b.deck_names);
    let c_row = rows[1].read.as_ref().expect("c reads");
    assert!(c_row.fits.as_ref().is_err_and(|e| e.starts_with("the deck of seat 1: ")));
    let a_row = rows[2].read.as_ref().expect("a reads");
    assert_eq!(a_row.fits, Ok(a.saved.choices.len()));
    assert_eq!(a_row.result, a.result);
    let words = rows[3].read.as_ref().expect_err("bad.json doesn't load");
    assert!(!words.contains("playtest file"), "the reason is the reader's own words: {words}");
    assert!(words.contains("line 1 column"), "{words}");
    assert_eq!((a_row.moves, a_row.flags), (a.saved.choices.len(), 0));
    assert_eq!(rows[3].path, dir.join("bad.json"));
    assert_eq!(past_game(&dir.join("bad.json"), &common::db()).file, "bad.json");
    fs::remove_dir_all(&dir).expect("temp folder goes");
}

/// The hidden-card check: with Show everything off, a replay shows at every move what play showed
/// at it, with me in either seat.
#[test]
fn a_replay_shows_what_play_showed() {
    for (seed, me) in [
        (31, Seat::P0),
        (32, Seat::P0),
        (33, Seat::P0),
        (34, Seat::P1),
        (35, Seat::P1),
        (36, Seat::P1),
    ] {
        let replay = open(whole_game(me, seed));
        for k in 0..=replay.fits() {
            cut_matches_replay(&replay, k, false);
        }
    }
}

/// Seeded games, me in alternate seats, each walked move by move with Show everything on. For each
/// move where the bot decides and the board has a window: that game's replay, the move and the
/// window. With `stop_at_search`, the walk ends at the first Search.
fn bot_windows(stop_at_search: bool) -> Vec<(Rc<Replay>, usize, PopUp)> {
    let mut found = Vec::new();
    for seed in 1..=10 {
        let me = if seed % 2 == 0 { Seat::P0 } else { Seat::P1 };
        let replay = Rc::new(open(whole_game(me, seed)));
        for k in 0..=replay.fits() {
            let at = replay.at(k);
            if at.waiting() != Waiting::Bot {
                continue;
            }
            if let Some(window) = at.board(true).popup {
                let search = window.kind == PopUpKind::Search;
                found.push((Rc::clone(&replay), k, window));
                if stop_at_search && search {
                    return found;
                }
            }
        }
    }
    found
}

#[test]
fn the_bots_searches_open_a_window_only_with_show_everything() {
    let windows = bot_windows(false);
    let searches: Vec<_> = windows
        .iter()
        .filter(|(_, _, window)| window.kind == PopUpKind::Search)
        .collect();
    assert!(!searches.is_empty(), "no walked game reached a bot search");
    for (replay, k, window) in searches {
        let at = replay.at(*k);
        assert_eq!(at.waiting(), Waiting::Bot, "move {k}");
        assert!(!window.cards.is_empty(), "move {k}: the cards the bot looks at");
        let title = &window.title;
        assert!(
            title.ends_with("cards of the AI's deck") || title.ends_with("card of the AI's deck"),
            "move {k}: {title}"
        );
        let words = title.rsplit("the top ").next().unwrap_or_default();
        let shown = words.split_whitespace().next().unwrap_or_default();
        let count = if shown == "card" { 1 } else { shown.parse().unwrap_or(0) };
        assert_eq!(window.cards.len(), count, "move {k}: {title}");
        let take = window.take.as_ref().expect("a search takes");
        assert_eq!(take.none, None, "move {k}: the window has no buttons");
        for uid in &take.offered {
            assert!(
                window.cards.iter().any(|c| c.uid == Some(*uid)),
                "move {k}: offered card {uid} is not in the window"
            );
        }
        assert_eq!(at.board(false).popup, None, "move {k}");
    }
}

#[test]
fn the_bots_window_never_says_your() {
    let windows = bot_windows(false);
    assert!(!windows.is_empty(), "no walked game reached a bot window");
    for (_, k, window) in &windows {
        let flow = window.flow.clone().unwrap_or_default();
        let words = format!("{} {flow}", window.title);
        assert!(!words.to_lowercase().contains("your"), "move {k}: {words}");
        let kind = window.kind;
        assert!(
            matches!(kind, PopUpKind::Search | PopUpKind::TrashPick | PopUpKind::Pick),
            "move {k}: {kind:?}"
        );
    }
}

#[test]
fn play_never_opens_the_bots_window() {
    let windows = bot_windows(true);
    let (replay, k, _) = windows
        .iter()
        .find(|(_, _, window)| window.kind == PopUpKind::Search)
        .expect("a walked game reaches a bot search");
    let live = Session::resume(common::db(), replay.cut(*k, 1, false)).expect("the cut resumes");
    assert!(!live.read_only());
    assert_eq!(live.waiting(), Waiting::Bot);
    assert_eq!(live.board(true).popup, None);
}

/// Where `text` stands in a saved game's log.
fn line_of(playtest: &Playtest, text: &str) -> usize {
    playtest
        .log
        .iter()
        .position(|line| line == text)
        .unwrap_or_else(|| panic!("{text:?} is in the log: {:#?}", playtest.log))
}

/// Ruling R70: a game saved with the mulligan words the core used to write ("You kept their
/// opening hand.") replays whole, and the replay shows today's words.
#[test]
fn a_game_saved_with_old_words_replays_whole_and_shows_today_s() {
    for (today, old) in [
        ("You kept your opening hand.", "You kept their opening hand."),
        ("You redrew your opening hand.", "You redrew their opening hand."),
    ] {
        // Whichever of the two the game's first mulligan was.
        let playtest = (1..30)
            .map(|seed| whole_game(Seat::P0, seed))
            .find(|p| p.log.iter().any(|line| line == today))
            .expect("some game of 29 has that line");
        let mut saved = playtest.clone();
        let at = line_of(&saved, today);
        saved.log[at] = old.to_owned();
        let replay = open(saved.clone());
        assert_eq!(replay.fits(), replay.moves(), "{old}");
        for k in 0..=replay.fits() {
            let shown = texts(&replay.at(k));
            assert!(!shown.iter().any(|line| line == old), "{old} at {k}");
            if k == replay.moves() {
                assert_eq!(shown, playtest.log, "the whole game reads as it does today");
            }
        }
        assert!(
            texts(&replay.at(1)).iter().any(|line| line == today),
            "move 1 shows {today}"
        );
        assert!(
            replay.cut(replay.fits(), 1, false).log.contains(&old.to_owned()),
            "a copy keeps the words it was saved with"
        );
    }
}

/// A line the list doesn't cover stops the replay where it did, even next to one it does.
#[test]
fn a_changed_line_no_rule_covers_still_stops_the_replay() {
    let mut playtest = whole_game(Seat::P0, 3);
    let kept = playtest
        .log
        .iter()
        .position(|l| l.starts_with("You kept your") || l.starts_with("You redrew your"))
        .expect("a mulligan line");
    playtest.log[kept] = playtest.log[kept].replace("your", "their");
    assert!(playtest.saved.choices.len() > 50, "the game is long enough");
    let at = log_before(&playtest, 41);
    playtest.log[at].push_str(" (changed)");
    let replay = open(playtest.clone());
    assert_eq!(
        replay.fits(),
        40,
        "the old mulligan words pass, the changed line doesn't"
    );
    // The same words about another event: kept where the game redrew, or the other way.
    let other = if playtest.log[kept].starts_with("You kept") {
        "You redrew their opening hand."
    } else {
        "You kept their opening hand."
    };
    let mut wrong = whole_game(Seat::P0, 3);
    wrong.log[kept] = other.to_owned();
    assert_eq!(open(wrong).fits(), 0, "another event is not a rewording");
}

/// The saved games of the repo's playtests (read, never written): the moves each replays to
/// with the list of rewordings. Two replay whole. The others stop at a put-back whose cards the
/// engine now moves after the next choice (not a rewording), and the first, which has a
/// game-over line the board no longer writes, stops at its one move.
#[test]
fn every_saved_game_replays_as_far_as_its_words_allow() {
    let expected = [
        ("1794704781-rocks-vs-buggy_user.json", 0, 1),
        ("1794704800-buggy_user-vs-rocks.json", 6, 6),
        ("1794778334-buggy_user-vs-rocks.json", 5, 85),
        ("1794807679-buggy_user-vs-rocks.json", 8, 33),
        ("1794844682-buggy_user-vs-rocks.json", 11, 103),
        ("1794938824-buggy_user-vs-rocks.json", 49, 166),
        ("1795046040-buggy_user-vs-rocks.json", 4, 31),
        ("1796493667-buggy_user-vs-rocks.json", 5, 5),
    ];
    for (file, fits, moves) in expected {
        let path = optcg_cards::repo_path(&format!("engine/playtests/{file}"));
        let replay = open(Playtest::load(&path).expect("the file loads"));
        assert_eq!((replay.fits(), replay.moves()), (fits, moves), "{file}");
    }
}

/// Marks that don't fit the file make no game look old: the file is read by the words of its
/// lines, as a file without marks is.
#[test]
fn marks_that_do_not_fit_read_as_an_old_file() {
    let good = whole_game(Seat::P0, 3);
    assert!(!good.opens.is_empty(), "a game of today carries marks");
    let moves = good.saved.choices.len();
    let n = good.opens.len();
    let mut shifted = good.clone();
    shifted.opens = shifted.opens.iter().map(|&i| i + 1).collect();
    let mut reversed = good.clone();
    reversed.opens.reverse();
    let mut one = good.clone();
    one.opens = vec![good.opens[0]];
    let mut outside = good.clone();
    outside.opens[n - 1] = good.log.len() + 5;
    let mut twice = good.clone();
    twice.opens[1] = twice.opens[0];
    for (what, playtest) in [("shifted", shifted), ("reversed", reversed), ("one", one), ("outside", outside), ("twice", twice)] {
        let replay = open(playtest);
        assert_eq!((replay.fits(), replay.older_rules()), (moves, None), "{what}");
    }
    // "opens": null, or a wrong kind of value, is no mark either.
    for value in [serde_json::Value::Null, serde_json::json!("x"), serde_json::json!([1, "a"])] {
        let mut json = serde_json::to_value(&good).expect("serializes");
        json["opens"] = value.clone();
        let playtest: Playtest = serde_json::from_value(json).unwrap_or_else(|e| panic!("{value}: {e}"));
        let replay = open(playtest);
        assert_eq!((replay.fits(), replay.older_rules()), (moves, None), "{value}");
    }
}

/// The bot's choices are written from Zach's side ("Bot: Add Kyo to its hand"), and a game saved
/// with the old words ("... to your hand") still replays whole, showing today's words.
#[test]
fn the_bots_old_words_in_a_saved_game_still_replay() {
    let mut found = None;
    for seed in 1..40 {
        let playtest = whole_game(Seat::P0, seed);
        if playtest.log.iter().any(|l| l.starts_with("Bot: ") && l.contains(" its ")) {
            found = Some(playtest);
            break;
        }
    }
    let playtest = found.expect("a bot's choice with its own things in it, in 40 games");
    assert!(
        playtest.log.iter().all(|l| !(l.starts_with("Bot: ") && (l.contains("your opponent") || l.contains("Your opponent")))),
        "the bot's lines never call Zach the opponent"
    );
    let moves = playtest.saved.choices.len();
    // The file as it was written before: the bot's own things were "your".
    let mut old = playtest.clone();
    let mut changed = 0;
    for l in &mut old.log {
        if l.starts_with("Bot: ") && l.contains(" its ") {
            *l = l.replace(" its ", " your ");
            changed += 1;
        }
    }
    assert!(changed > 0);
    let replay = open(old);
    assert_eq!((replay.fits(), replay.older_rules()), (moves, None));
    let shown = replay.at(moves).log().iter().map(|l| l.text.clone()).collect::<Vec<_>>();
    assert!(shown.iter().any(|l| l.starts_with("Bot: ") && l.contains(" its ")), "it shows today's words");
}

/// The choices that show a card of a hand, with the card: "You: Play Nami (cost 1)", "Bot: Use X's
/// [Counter]", "You: Use X's effect". The lines of the move follow the choice's own.
fn shows_a_card(choice: &str) -> Option<String> {
    let label = choice.strip_prefix("You: ").or_else(|| choice.strip_prefix("Bot: "))?;
    let label = label.strip_suffix(" (only choice)").unwrap_or(label);
    match (label.strip_prefix("Play "), label.strip_prefix("Use ")) {
        (Some(card), _) => Some(card.rsplit_once(" (cost ").map_or(card, |(name, _)| name).to_owned()),
        (_, Some(card)) => card.rsplit_once("'s ").map(|(name, _)| name.to_owned()),
        _ => None,
    }
}

/// Until 2026-12-20 the log told "revealed X" for a card shown from a hand only when the other
/// seat hadn't known it, which gave a second copy away. Now it is told each time a card is shown,
/// so an old game lacks the line at some moves, and has one at others that isn't told any more.
/// The game is the same: it replays whole.
#[test]
fn an_old_game_replays_whole_with_a_reveal_more_or_less() {
    let (mut less, mut more) = (0, 0);
    let mut kinds = [0; 3];
    for seed in 0..40 {
        let game = whole_game(Seat::P0, seed);
        let moves = game.saved.choices.len();
        for (k, &at) in game.opens.iter().enumerate() {
            let Some(card) = shows_a_card(&game.log[at]) else { continue };
            let end = game.opens.get(k + 1).copied().unwrap_or(game.log.len());
            let told = (at..end).find(|&i| game.log[i].ends_with(&format!(" revealed {card}.")));
            let mut old = game.clone();
            old.opens.clear();
            match told {
                Some(i) if less < 30 => {
                    old.log.remove(i);
                    less += 1;
                    let choice = &game.log[at];
                    kinds[if choice.contains("'s [") { 0 } else if choice.contains("'s effect") { 1 } else { 2 }] += 1;
                }
                None if more < 5 => {
                    let who = if game.log[at].starts_with("You: ") { "You" } else { "Your opponent" };
                    old.log.insert(at + 1, format!("{who} revealed {card}."));
                    more += 1;
                }
                _ => continue,
            }
            let replay = open(old);
            assert_eq!(replay.fits(), moves, "seed {seed}, move {k}, {card}: {:?}", replay.older_rules());
        }
    }
    assert_eq!((less, more), (30, 5), "games with both were tried");
    assert!(kinds[0] > 0 && kinds[1] > 0, "a [Counter] and a \"Use X's effect\" among them: {kinds:?}");
}

/// Only that line, about the card the choice itself names, and only in an old file.
#[test]
fn a_reveal_of_another_card_still_stops_an_old_game() {
    let game = whole_game(Seat::P0, 3);
    let (k, at) = game.opens.iter().copied().enumerate().find(|&(_, at)| shows_a_card(&game.log[at]).is_some()).expect("a card is played");
    for line in ["You revealed Somebody Else.", "Your opponent revealed Somebody Else."] {
        let mut old = game.clone();
        old.opens.clear();
        old.log.insert(at + 1, line.to_owned());
        assert_eq!(open(old).fits(), k, "{line}");
    }
}

/// What the log of an old game names and today's keeps hidden, or the other way round: which card
/// the bot put back is told by what I know, and that rule was mended on 2026-12-20. The same event
/// at the same place, only the name is "a card": the game is the same. In a file with marks, which
/// today's rule wrote, it is a difference.
#[test]
fn an_old_game_replays_whole_when_only_a_hidden_card_is_named() {
    let (mut named, mut hidden) = (0, 0);
    for seed in 0..40 {
        let game = whole_game(Seat::P0, seed);
        let moves = game.saved.choices.len();
        let at = |what: &dyn Fn(&str) -> bool| game.log.iter().position(|l| l.starts_with("Your opponent put ") && what(l));
        if let Some(i) = at(&|l| l.contains(" put a card at the bottom")).filter(|_| named < 5) {
            let mut old = game.clone();
            old.log[i] = old.log[i].replace(" a card ", " Gecko Moria ");
            assert!(open(old.clone()).fits() < moves, "with marks it is a difference");
            old.opens.clear();
            assert_eq!(open(old).fits(), moves, "seed {seed}: the old file names it");
            named += 1;
        }
        if let Some(i) = at(&|l| !l.contains(" put a card ") && l.contains(" at the bottom")).filter(|_| hidden < 2) {
            let mut old = game.clone();
            let tail = old.log[i].rfind(" at the bottom").expect("the tail");
            old.log[i] = format!("Your opponent put a card{}", &old.log[i][tail..]);
            old.opens.clear();
            assert_eq!(open(old).fits(), moves, "seed {seed}: the old file hides it");
            hidden += 1;
        }
    }
    assert_eq!(named, 5, "games where the bot puts a hidden card back");
    // "A card's effect ended." names the card now.
    let game = whole_game(Seat::P0, 3);
    let i = game.log.iter().position(|l| l.ends_with("'s effect ended.")).expect("an effect ends");
    let mut old = game.clone();
    old.opens.clear();
    old.log[i] = "A card's effect ended.".to_owned();
    assert_eq!(open(old).fits(), game.saved.choices.len(), "{}", game.log[i]);
    // Another event at the same place is still a difference.
    let game = whole_game(Seat::P0, 3);
    let i = game.log.iter().position(|l| l.starts_with("Your opponent put a card at the bottom")).or_else(|| game.log.iter().position(|l| l == "Your opponent drew a card.")).expect("a hidden card moves");
    let mut old = game.clone();
    old.opens.clear();
    old.log[i] = "Your opponent trashed Gecko Moria.".to_owned();
    assert!(open(old).fits() < game.saved.choices.len());
}

/// Review M4 of wave 8a fix round 1 (taken over from the review of fix round 2, `rv_each_old_line_alone_and_never_shown`,
/// with N3): a game saved on update 10 named the bot's hidden [Trigger] card in its answer ("Bot: Add X to its hand",
/// "Bot: Activate the [Trigger] of X"); today's line names no card. Each old line stands for its own new line only, and
/// only with the card the bot really kept or used: it replays, it never shows (the replay at the end and a game cut from
/// it carry today's words), and the other old line in its place, or another card's name, stops the replay.
#[test]
fn each_old_line_alone_and_never_shown() {
    let pairs = [
        ("Bot: Add the card to its hand", "Bot: Add {} to its hand", "Bot: Activate the [Trigger] of {}"),
        ("Bot: Activate the card's [Trigger]", "Bot: Activate the [Trigger] of {}", "Bot: Add {} to its hand"),
    ];
    for (new, old, cross) in pairs {
        let (playtest, at, card) = (1..=200)
            .find_map(|seed| {
                let p = whole_game(Seat::P0, seed);
                let at = p.log.iter().position(|l| l == new)?;
                let card = open(p.clone()).at(p.saved.choices.len()).log()[at].hidden.clone()?;
                Some((p, at, card))
            })
            .unwrap_or_else(|| panic!("a game with {new}"));
        let moves = playtest.saved.choices.len();
        let old = old.replace("{}", &card);
        let mut saved = playtest.clone();
        saved.log[at] = old.clone();
        let replay = open(saved);
        assert_eq!(replay.fits(), moves, "{old} stands for {new}");
        let shown = texts(&replay.at(moves));
        assert!(!shown.contains(&old), "the old line shows in the replay");
        assert!(shown.iter().any(|l| l == new), "today's words show: {shown:?}");
        let cut = Session::resume(common::db(), replay.cut(moves, 1, false)).expect("the cut resumes");
        assert!(!texts(&cut).contains(&old), "the old line is carried into the copy");
        let mut crossed = playtest.clone();
        crossed.log[at] = cross.replace("{}", &card);
        assert!(open(crossed).fits() < moves, "{cross} accepted for {new}");
        // N3: another card's name in the old line stops the replay there.
        let other = if card == "Marshall.D.Teach" { "Gordon" } else { "Marshall.D.Teach" };
        let mut renamed = playtest.clone();
        renamed.log[at] = old.replace(&card, other);
        assert!(open(renamed).fits() < moves, "{other} accepted for {card}");
    }
}
