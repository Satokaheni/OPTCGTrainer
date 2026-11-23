//! The app's logic without a window: commands, the bot driver, autosave and continue, driven one
//! update at a time with 100 ms per update.

mod common;

use bevy::prelude::*;
use common::*;
use optcg_app::{BotSpeed, Library, SaveProblem, Screen, UiCommand};
use optcg_core::rng::Rng;
use optcg_play::playtest::{Playtest, latest_unfinished};
use optcg_play::session::{First, GameSetup, Waiting};

#[test]
fn start_command_begins_a_game() {
    let dir = TempDir::new("start");
    let mut app = app(&dir.0);
    let setup = setup(&app, First::Me, 5);
    send(&mut app, UiCommand::Start(setup.clone()));
    app.update();
    assert_eq!(screen(&app), Screen::Playing);
    assert_eq!(play(&app).setup, setup);
    assert_eq!(files(&dir.0).len(), 1, "the new game is saved at once");
}

#[test]
fn bot_waits_for_its_delay() {
    let dir = TempDir::new("delay");
    let mut app = started(&dir.0, First::Bot, 5, BotSpeed::Normal);
    send(&mut app, UiCommand::NextBotMove);
    updates(&mut app, 3);
    assert_eq!(
        serial(&app),
        0,
        "300 ms in, the bot is still waiting, Next bot move or not"
    );
    updates(&mut app, 2);
    assert_eq!(serial(&app), 0, "500 ms in, the bot is still waiting");
    updates(&mut app, 3);
    assert!(serial(&app) >= 1, "800 ms in, the bot has moved");
}

/// Ruling R9: the bot's option count depends on its hidden cards, so each of its decisions waits
/// the same time, a single option included. My lone options wait 300 ms when the app plays them,
/// except the ones it plays at once (rulings R28 and R37).
#[test]
fn every_bot_decision_waits_the_same_delay() {
    let dir = TempDir::new("same-delay");
    let mut app = started(&dir.0, First::Bot, 11, BotSpeed::Normal);
    play_mut(&mut app).play_only_choices = true;
    let mut rng = Rng::new(3);
    let (mut since, mut bot_moves, mut only_moves, mut at_once) = (0usize, 0, 0, 0);
    for _ in 0..2_000 {
        if serial(&app) >= 120 || matches!(play(&app).session.waiting(), Waiting::Over(_)) {
            break;
        }
        let (before, waiting) = (serial(&app), play(&app).session.waiting());
        let only = waiting == Waiting::Me && play(&app).session.only_choice();
        let now = play(&app).session.at_once().is_some();
        if only {
            app.update();
        } else {
            update_choosing(&mut app, &mut rng);
        }
        since += 1;
        if serial(&app) != before {
            match waiting {
                Waiting::Bot => {
                    assert_eq!(
                        since, 6,
                        "a bot decision at move {before} waited {since} updates"
                    );
                    bot_moves += 1;
                }
                Waiting::Me if now => {
                    assert_eq!(since, 1, "move {before} was played at once");
                    at_once += 1;
                }
                Waiting::Me if only => {
                    assert_eq!(
                        since, 3,
                        "my lone option at move {before} waited {since} updates"
                    );
                    only_moves += 1;
                }
                _ => {}
            }
            since = 0;
        }
    }
    assert!(bot_moves >= 20, "the bot moved {bot_moves} times");
    assert!(only_moves >= 1, "I had {only_moves} lone options");
    assert!(at_once >= 1, "{at_once} of my moves were played at once");
}

#[test]
fn step_speed_waits_for_next_bot_move() {
    let dir = TempDir::new("step");
    let mut app = started(&dir.0, First::Bot, 5, BotSpeed::Step);
    updates(&mut app, 20);
    assert_eq!(serial(&app), 0, "at Step the bot waits for Next bot move");
    send(&mut app, UiCommand::NextBotMove);
    app.update();
    assert_eq!(serial(&app), 1);
    assert_eq!(files(&dir.0).len(), 1);
    let saved = Playtest::load(&files(&dir.0)[0]).expect("saved file loads");
    assert_eq!(saved.saved.choices.len(), 1, "the bot's move is saved");
}

/// Plays at `Step` until I decide at a move after the first, my moves taking option 0.
fn to_my_later_decision(app: &mut App) {
    for _ in 0..100 {
        if serial(app) > 0 && play(app).session.waiting() == Waiting::Me {
            return;
        }
        match play(app).session.waiting() {
            Waiting::Me => {
                let serial = serial(app);
                send(app, UiCommand::Choose { serial, index: 0 });
            }
            Waiting::Bot => send(app, UiCommand::NextBotMove),
            Waiting::Over(text) => panic!("the game ended early: {text}"),
        }
        app.update();
    }
    panic!("no decision of mine after the first within 100 updates");
}

#[test]
fn stale_click_command_is_ignored() {
    let dir = TempDir::new("stale");
    let mut app = started(&dir.0, First::Me, 5, BotSpeed::Step);
    to_my_later_decision(&mut app);
    let now = serial(&app);
    let board = play(&app).session.board(true);
    send(
        &mut app,
        UiCommand::Choose {
            serial: now - 1,
            index: 0,
        },
    );
    app.update();
    assert_eq!(
        serial(&app),
        now,
        "a click for an earlier decision changes nothing"
    );
    assert_eq!(play(&app).session.board(true), board);

    send(
        &mut app,
        UiCommand::Choose {
            serial: now,
            index: 0,
        },
    );
    send(
        &mut app,
        UiCommand::Choose {
            serial: now,
            index: 0,
        },
    );
    app.update();
    assert_eq!(serial(&app), now + 1, "a double click plays once");
}

#[test]
fn a_choice_out_of_range_changes_nothing() {
    let dir = TempDir::new("range");
    let mut app = started(&dir.0, First::Me, 5, BotSpeed::Step);
    to_my_later_decision(&mut app);
    let now = serial(&app);
    let board = play(&app).session.board(true);
    let index = play(&app).session.options().len();
    play_mut(&mut app).dirty = false;
    send(&mut app, UiCommand::Choose { serial: now, index });
    app.update();
    assert_eq!(serial(&app), now);
    assert_eq!(play(&app).session.board(true), board);
    assert!(!play(&app).dirty, "nothing changed, so nothing redraws");
}

#[test]
fn a_move_clears_the_selection_and_unchanged_views_dont_redraw() {
    let dir = TempDir::new("select");
    let mut app = started(&dir.0, First::Me, 5, BotSpeed::Step);
    send(&mut app, UiCommand::Select(7));
    app.update();
    assert_eq!(play(&app).selected, Some(7));

    play_mut(&mut app).dirty = false;
    send(&mut app, UiCommand::Select(7));
    send(&mut app, UiCommand::Hover(None));
    send(&mut app, UiCommand::CloseFlag);
    app.update();
    assert!(
        !play(&app).dirty,
        "the same selection, hover and closed dialog again redraw nothing"
    );

    let now = serial(&app);
    send(
        &mut app,
        UiCommand::Choose {
            serial: now,
            index: 0,
        },
    );
    app.update();
    assert_eq!(serial(&app), now + 1);
    assert_eq!(
        play(&app).selected,
        None,
        "after a move the selected card may be elsewhere"
    );
    assert!(play(&app).dirty);
}

#[test]
fn continue_resumes_the_saved_game() {
    let dir = TempDir::new("continue");
    let mut first = started(&dir.0, First::Me, 7, BotSpeed::Fast);
    let mut rng = Rng::new(9);
    for _ in 0..1_000 {
        if serial(&first) >= 30 {
            break;
        }
        update_choosing(&mut first, &mut rng);
    }
    assert!(
        serial(&first) >= 30,
        "30 moves are played within 1,000 updates"
    );
    play_mut(&mut first).speed = BotSpeed::Step;
    let file = latest_unfinished(&dir.0).expect("the game in progress is saved");

    let mut second = app(&dir.0);
    send(&mut second, UiCommand::Continue(file));
    second.update();
    play_mut(&mut second).speed = BotSpeed::Step;
    assert_eq!(screen(&second), Screen::Playing);
    assert_eq!(
        play(&second).setup,
        play(&first).setup,
        "decks, seat, first player and seed"
    );

    // Both go on the same way: my picks from one stream, the bot's at Next bot move.
    for step in 0..60 {
        assert_eq!(serial(&second), serial(&first), "step {step}");
        assert_eq!(
            play(&second).session.board(true),
            play(&first).session.board(true),
            "step {step}"
        );
        assert_eq!(
            play(&second).session.log(),
            play(&first).session.log(),
            "step {step}"
        );
        let command = match play(&first).session.waiting() {
            Waiting::Me => {
                let n = u32::try_from(play(&first).session.options().len()).expect("few options");
                let index = rng.below(n) as usize;
                UiCommand::Choose {
                    serial: serial(&first),
                    index,
                }
            }
            Waiting::Bot => UiCommand::NextBotMove,
            Waiting::Over(_) => break,
        };
        for app in [&mut first, &mut second] {
            send(app, command.clone());
            app.update();
        }
    }
}

#[test]
fn game_over_stops_the_driver() {
    let dir = TempDir::new("over");
    let mut app = started(&dir.0, First::Me, 21, BotSpeed::Fast);
    let mut rng = Rng::new(4);
    let mut updates_left = 20_000;
    while !matches!(play(&app).session.waiting(), Waiting::Over(_)) {
        update_choosing(&mut app, &mut rng);
        updates_left -= 1;
        assert!(updates_left > 0, "the game should end");
    }
    let end = serial(&app);
    updates(&mut app, 10);
    assert_eq!(serial(&app), end, "the driver stops when the game ends");
    play_mut(&mut app).speed = BotSpeed::Step;
    send(&mut app, UiCommand::NextBotMove);
    send(
        &mut app,
        UiCommand::Choose {
            serial: end,
            index: 0,
        },
    );
    app.update();
    assert_eq!(serial(&app), end, "no move is applied after the game ends");
    let saved = Playtest::load(&files(&dir.0)[0]).expect("saved file loads");
    assert!(saved.result.is_some(), "the file is marked finished");
    assert_eq!(saved.saved.choices.len() as u64, end);
    assert_eq!(latest_unfinished(&dir.0), None);
}

#[test]
fn concede_stops_the_driver() {
    let dir = TempDir::new("concede");
    let mut app = started(&dir.0, First::Bot, 5, BotSpeed::Fast);
    updates(&mut app, 2);
    send(&mut app, UiCommand::Concede);
    app.update();
    let end = serial(&app);
    assert!(matches!(play(&app).session.waiting(), Waiting::Over(_)));
    updates(&mut app, 10);
    assert_eq!(
        serial(&app),
        end,
        "the bot doesn't move after the concession"
    );
    let saved = Playtest::load(&files(&dir.0)[0]).expect("saved file loads");
    assert!(saved.result.is_some(), "the file is marked finished");
}

#[test]
fn rematch_keeps_the_decks_and_settings_with_a_new_seed() {
    let dir = TempDir::new("rematch");
    let mut app = started(&dir.0, First::Bot, 5, BotSpeed::Step);
    play_mut(&mut app).play_only_choices = true;
    let before = play(&app).setup.clone();
    send(&mut app, UiCommand::Concede);
    app.update();
    send(&mut app, UiCommand::Rematch);
    app.update();
    let after = play(&app).setup.clone();
    assert_eq!(serial(&app), 0);
    assert_ne!(after.seed, before.seed);
    assert_eq!(
        GameSetup {
            seed: before.seed,
            ..after
        },
        before
    );
    assert_eq!(
        (play(&app).speed, play(&app).play_only_choices),
        (BotSpeed::Step, true)
    );
    assert_eq!(
        files(&dir.0).len(),
        2,
        "the conceded game and the rematch are separate files"
    );

    send(&mut app, UiCommand::BackToStart);
    app.update();
    assert_eq!(screen(&app), Screen::Start);
    assert!(app.world().get_resource::<optcg_app::Play>().is_none());
}

#[test]
fn a_failed_save_is_reported_and_play_goes_on() {
    let dir = TempDir::new("save-problem");
    let not_a_folder = dir.0.join("a-file");
    std::fs::write(&not_a_folder, "").expect("write");
    let mut app = app(&not_a_folder);
    let setup = setup(&app, First::Bot, 5);
    send(&mut app, UiCommand::Start(setup));
    app.update();
    play_mut(&mut app).speed = BotSpeed::Step;
    let problem = app
        .world()
        .resource::<SaveProblem>()
        .0
        .clone()
        .expect("a problem");
    assert!(
        problem.starts_with("Couldn't save this game: "),
        "{problem}"
    );
    assert_eq!(screen(&app), Screen::Playing);

    send(&mut app, UiCommand::NextBotMove);
    app.update();
    assert_eq!(serial(&app), 1, "play goes on");
    assert!(app.world().resource::<SaveProblem>().0.is_some());

    app.world_mut().resource_mut::<Library>().playtests_dir = dir.0.join("playtests");
    send(&mut app, UiCommand::SaveFlag(String::new()));
    app.update();
    assert_eq!(
        app.world().resource::<SaveProblem>().0,
        None,
        "a save that works clears it"
    );
    assert_eq!(files(&dir.0.join("playtests")).len(), 1);
}

/// Review Focus 2 for the put-back row: a drop or an order sent for an earlier decision is
/// ignored, never applied to the decision now, and never undoes the drag made for it.
#[test]
fn stale_put_back_commands_are_ignored() {
    let dir = TempDir::new("stale-put-back");
    let mut app = started(&dir.0, First::Me, 1, BotSpeed::Step);
    let session = put_back_session(&app);
    play_mut(&mut app).session = session;
    let now = serial(&app);
    let board = play(&app).session.board(true);
    let view = board.arrange.clone().expect("a put-back");
    let engine: Vec<_> = view.cards.iter().filter_map(|c| c.uid).collect();
    let mut reversed = engine.clone();
    reversed.reverse();

    send(
        &mut app,
        UiCommand::DropPutBack {
            serial: now,
            dragged: engine[0],
            onto: engine[1],
        },
    );
    app.update();
    let mut dragged = engine.clone();
    dragged.swap(0, 1);
    assert_eq!(
        play(&app).put_back_order(&view),
        dragged,
        "this decision's drop moves it"
    );

    send(
        &mut app,
        UiCommand::DropPutBack {
            serial: now - 1,
            dragged: engine[2],
            onto: engine[0],
        },
    );
    send(
        &mut app,
        UiCommand::Arrange {
            serial: now - 1,
            order: reversed.clone(),
        },
    );
    app.update();
    assert_eq!(
        serial(&app),
        now,
        "an earlier decision's order plays nothing"
    );
    assert_eq!(play(&app).session.board(true), board);
    assert_eq!(
        play(&app).put_back_order(&view),
        dragged,
        "an earlier decision's drop neither moves a card nor undoes the drag"
    );

    send(
        &mut app,
        UiCommand::Arrange {
            serial: now,
            order: reversed,
        },
    );
    app.update();
    assert!(serial(&app) > now, "this decision's order plays");
    assert!(play(&app).session.board(false).arrange.is_none());
}

/// Ruling R28: a card choice of mine with only "Done choosing" is played at once, with the
/// only-choice switch off, as a recorded move with a line saying so. Zach's game at move 77:
/// Alvida's lock leaves Crocodile & Mihawk's play step nothing to choose.
#[test]
fn an_empty_choice_is_played_at_once() {
    let dir = TempDir::new("empty-choice");
    let mut playtest = Playtest::load(&optcg_cards::repo_path(
        "engine/playtests/1794778334-buggy_user-vs-rocks.json",
    ))
    .expect("Zach's game loads");
    playtest.saved.choices.truncate(77);
    playtest.flags.retain(|f| f.decision <= 77);
    playtest.log.clear();
    playtest.result = None;
    let path = dir.0.join("alvida.json");
    std::fs::write(&path, serde_json::to_string(&playtest).expect("serializes")).expect("written");
    let mut app = app(&dir.0);
    send(&mut app, UiCommand::Continue(path));
    app.update();
    assert!(!play(&app).play_only_choices, "the switch is off");
    assert_eq!(serial(&app), 78, "the empty choice was played");
    let lines: Vec<String> = play(&app)
        .session
        .log()
        .iter()
        .map(|l| l.text.clone())
        .collect();
    assert!(
        lines.contains(&"Crocodile & Mihawk's effect: no card can be chosen.".to_owned()),
        "{lines:?}"
    );
}

/// Ruling R37: a block of mine with only "Don't block" is played at once, with the only-choice
/// switch off, as a recorded move with a line saying why. Zach's third play-test game at move 76:
/// none of Zach's Characters had [Blocker].
#[test]
fn a_lone_dont_block_is_played_at_once() {
    let dir = TempDir::new("lone-dont-block");
    let mut playtest = Playtest::load(&optcg_cards::repo_path(
        "engine/playtests/1794844682-buggy_user-vs-rocks.json",
    ))
    .expect("Zach's game loads");
    playtest.saved.choices.truncate(76);
    playtest.flags.retain(|f| f.decision <= 76);
    playtest.log.clear();
    playtest.result = None;
    let path = dir.0.join("no-blocker.json");
    std::fs::write(&path, serde_json::to_string(&playtest).expect("serializes")).expect("written");
    let mut app = app(&dir.0);
    send(&mut app, UiCommand::Continue(path));
    app.update();
    assert!(!play(&app).play_only_choices, "the switch is off");
    assert_eq!(serial(&app), 77, "the lone \"Don't block\" was played");
    let lines: Vec<String> = play(&app)
        .session
        .log()
        .iter()
        .map(|l| l.text.clone())
        .collect();
    assert_eq!(
        lines
            .iter()
            .rev()
            .find(|l| l.starts_with("You"))
            .map(String::as_str),
        Some("You have no Blocker that can block."),
        "{lines:?}"
    );
}
