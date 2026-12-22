//! The app's logic without a window: commands, the bot driver, autosave and continue, driven one
//! update at a time with 100 ms per update.

mod common;

use bevy::prelude::*;
use common::*;
use optcg_app::{
    BoardPlugin, BotSpeed, CardNode, Faded, Library, NoneButton, PopUpCards, PopUpWindow,
    SaveProblem, Screen, ToolsButton, ToolsPanel, UiCommand,
};
use optcg_core::Seat;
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
    send(&mut app, UiCommand::CloseFlag);
    app.update();
    assert!(
        !play(&app).dirty,
        "the same selection and closed dialog again redraw nothing"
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
    app.add_plugins(BoardPlugin);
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

    // The chip beside the tools button says so, and the panel holds the reason (ruling R57).
    app.update();
    let chip = "Not saved".to_owned();
    assert!(
        shown(&mut app).contains(&chip),
        "the Not saved chip shows beside the tools button: {:?}",
        shown(&mut app)
    );
    assert!(
        !shown(&mut app).contains(&problem),
        "the reason waits in the tools menu"
    );
    send(&mut app, UiCommand::ToggleTools);
    app.update();
    assert!(shown(&mut app).contains(&problem), "the open menu holds the reason");
    assert_eq!(
        app.world_mut().query::<&ToolsPanel>().iter(app.world()).count(),
        1
    );
    assert_eq!(
        app.world_mut().query::<&ToolsButton>().iter(app.world()).count(),
        1
    );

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
    app.update();
    assert!(
        !shown(&mut app).contains(&chip),
        "the chip goes with the problem"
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

/// Every text on the board.
fn shown(app: &mut App) -> Vec<String> {
    let mut q = app.world_mut().query::<&Text>();
    q.iter(app.world()).map(|t| t.0.clone()).collect()
}

/// Ruling R57: the tools menu and the Log start closed, and each keeps its value across Play again
/// and New game.
#[test]
fn the_panels_start_closed_and_keep_their_value() {
    let dir = TempDir::new("panels");
    let mut app = started(&dir.0, First::Bot, 5, BotSpeed::Step);
    assert!(!play(&app).tools_open && !play(&app).log_open, "both start closed");

    send(&mut app, UiCommand::ToggleTools);
    app.update();
    assert!(play(&app).tools_open && !play(&app).log_open);
    send(&mut app, UiCommand::ToggleLog);
    app.update();
    assert!(play(&app).tools_open && play(&app).log_open);

    send(&mut app, UiCommand::Concede);
    app.update();
    send(&mut app, UiCommand::Rematch);
    app.update();
    assert!(
        play(&app).tools_open && play(&app).log_open,
        "Play again keeps both"
    );

    send(&mut app, UiCommand::ToggleTools);
    app.update();
    send(&mut app, UiCommand::BackToStart);
    app.update();
    let setup = setup(&app, First::Bot, 6);
    send(&mut app, UiCommand::Start(setup));
    app.update();
    assert_eq!(screen(&app), Screen::Playing);
    assert!(
        !play(&app).tools_open && play(&app).log_open,
        "New game keeps each as it was left"
    );
}

/// A board with the window, at Mr. 3's search of four cards, `top`.
fn searching_with_a_window(dir: &std::path::Path, top: [&str; 4]) -> App {
    let mut app = app(dir);
    app.add_plugins(BoardPlugin);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 2);
    play_mut(&mut app).speed = BotSpeed::Step;
    mr3_search(&mut app, 5, top);
    app
}

fn count_of<C: Component>(app: &mut App) -> usize {
    let mut q = app.world_mut().query_filtered::<(), With<C>>();
    q.iter(app.world()).count()
}

fn log_lines(app: &App) -> Vec<String> {
    play(app).session.log().iter().map(|l| l.text.clone()).collect()
}

/// Ruling R28 as ruling R59 amends it: a search with nothing to take waits in the window for
/// None, however long. Pressing None plays the same move, with the same log line, as the rule that
/// played it at once.
#[test]
fn a_search_with_nothing_to_take_waits_for_none() {
    let dir = TempDir::new("search-waits");
    let mut app = searching_with_a_window(&dir.0, NOTHING_TO_TAKE);
    assert!(play(&app).session.at_once().is_some(), "R28 would play it");
    let waiting = serial(&app);
    updates(&mut app, 30);
    assert_eq!(serial(&app), waiting, "nothing plays it");
    assert_eq!(count_of::<PopUpWindow>(&mut app), 1, "the window is drawn");
    let mut q = app
        .world_mut()
        .query_filtered::<(), (With<CardNode>, With<Faded>)>();
    let faded = q.iter(app.world()).count();
    let mut q = app.world_mut().query::<(Entity, &PopUpCards)>();
    let list = q.single(app.world()).expect("the list").0;
    let in_window = app
        .world()
        .get::<Children>(list)
        .map_or(0, |c| c.len());
    assert_eq!((in_window, faded), (4, 4), "its four cards are all faded");

    // R28's own line, in a copy of the same game.
    let dir2 = TempDir::new("search-waits-copy");
    let mut copy = searching_with_a_window(&dir2.0, NOTHING_TO_TAKE);
    let before = log_lines(&copy).len();
    assert!(play_mut(&mut copy).session.play_at_once());
    let rule = log_lines(&copy)[before..].to_vec();
    assert!(!rule.is_empty());

    let none = {
        let mut q = app.world_mut().query_filtered::<Entity, With<NoneButton>>();
        q.single(app.world()).expect("a None button")
    };
    let before = log_lines(&app).len();
    app.world_mut()
        .trigger(bevy::ui_widgets::Activate { entity: none });
    app.update();
    assert_eq!(serial(&app), waiting + 1, "None plays Done choosing");
    assert_eq!(log_lines(&app)[before..], rule[..], "with the line R28 writes");
    assert!(
        rule.iter().any(|l| l.contains("Done choosing") || l.contains("no card")),
        "{rule:?}"
    );
}

/// "Play my only-choice moves", when on, still plays it, with the line R28 writes.
#[test]
fn the_only_choice_switch_still_plays_a_search_with_nothing_to_take() {
    let dir = TempDir::new("search-only-choice");
    let mut app = searching_with_a_window(&dir.0, NOTHING_TO_TAKE);
    let waiting = serial(&app);
    let before = log_lines(&app).len();
    play_mut(&mut app).play_only_choices = true;
    updates(&mut app, 10);
    assert!(serial(&app) > waiting, "the switch plays it");

    // R28's own line, in a copy of the same game.
    let dir2 = TempDir::new("search-only-choice-copy");
    let mut copy = searching_with_a_window(&dir2.0, NOTHING_TO_TAKE);
    let before_copy = log_lines(&copy).len();
    assert!(play_mut(&mut copy).session.play_at_once());
    let rule = log_lines(&copy)[before_copy..].to_vec();
    assert!(!rule.is_empty());
    assert_eq!(log_lines(&app)[before..][..rule.len()], rule[..], "with the line R28 writes");
}

/// Continuing a game saved at a search opens the window with nothing selected.
#[test]
fn continuing_mid_search_opens_the_window() {
    let dir = TempDir::new("continue-search");
    let mut first = app(&dir.0);
    first.add_plugins(BoardPlugin);
    let setup = setup(&first, First::Me, 1);
    send(&mut first, UiCommand::Start(setup));
    updates(&mut first, 2);
    let session = search_session(&first);
    let file = session.save(&dir.0).expect("the game saves");
    drop(first);

    let mut second = app(&dir.0);
    second.add_plugins(BoardPlugin);
    send(&mut second, UiCommand::Continue(file));
    updates(&mut second, 3);
    assert!(
        play(&second).session.board(false).popup.is_some_and(|p| {
            p.kind == optcg_play::popup::PopUpKind::Search
        }),
        "the game is at the search"
    );
    assert_eq!(count_of::<PopUpWindow>(&mut second), 1, "the window is drawn");
    assert!(!play(&second).popup_is_hidden(), "the window isn't hidden");
    assert_eq!(play(&second).picked(), Vec::<optcg_core::Uid>::new(), "nothing is selected");
}

/// The option that picks `uid` in the window.
fn pick_option(app: &App, uid: optcg_core::Uid) -> usize {
    play(app)
        .session
        .options()
        .iter()
        .find(|o| o.card == Some(uid) && matches!(o.action, optcg_core::Action::Pick(_)))
        .map(|o| o.index)
        .expect("an option that picks the card")
}

/// Hide lasts for the decision it was pressed in (ruling R62): after Show, a selection and a
/// confirm, the next decision's window is drawn and isn't hidden. So it is when the move is played
/// from under the bar.
#[test]
fn a_new_decision_shows_the_window() {
    let dir = TempDir::new("hide-new-decision");
    let mut app = searching_with_a_window(&dir.0, CROSS_GUILD_TOP);
    let now = serial(&app);
    send(&mut app, UiCommand::HidePopUp);
    updates(&mut app, 2);
    assert!(play(&app).popup_is_hidden());
    assert_eq!(count_of::<PopUpWindow>(&mut app), 0, "the window is tucked away");
    send(&mut app, UiCommand::ShowPopUp);
    updates(&mut app, 2);
    assert!(!play(&app).popup_is_hidden());
    assert_eq!(count_of::<PopUpWindow>(&mut app), 1);
    let uid = play(&app)
        .session
        .board(false)
        .popup
        .and_then(|p| p.take)
        .expect("the search takes")
        .offered[0];
    send(&mut app, UiCommand::TogglePick { serial: now, uid });
    app.update();
    let index = pick_option(&app, uid);
    send(&mut app, UiCommand::Choose { serial: now, index });
    updates(&mut app, 2);
    assert!(serial(&app) > now, "the pick played");
    assert_eq!(
        play(&app).session.board(false).popup.map(|p| p.kind),
        Some(optcg_play::popup::PopUpKind::PutBack),
        "the put-back follows"
    );
    assert!(!play(&app).popup_is_hidden(), "it isn't hidden");
    assert_eq!(count_of::<PopUpWindow>(&mut app), 1, "its window is drawn");

    // The same, with the move played while the window is hidden.
    let dir = TempDir::new("hide-new-decision-hidden");
    let mut app = searching_with_a_window(&dir.0, CROSS_GUILD_TOP);
    let now = serial(&app);
    send(&mut app, UiCommand::HidePopUp);
    app.update();
    let uid = play(&app).session.board(false).popup.and_then(|p| p.take).expect("takes").offered[0];
    let index = pick_option(&app, uid);
    send(&mut app, UiCommand::Choose { serial: now, index });
    updates(&mut app, 2);
    assert!(!play(&app).popup_is_hidden());
    assert_eq!(count_of::<PopUpWindow>(&mut app), 1);
    assert_eq!(
        play(&app).session.board(false).popup.map(|p| p.kind),
        Some(optcg_play::popup::PopUpKind::PutBack)
    );
}

/// While hidden, the driver plays nothing for the window; "Play my only-choice moves", when on,
/// still does, and the next decision shows its window again.
#[test]
fn a_hidden_window_is_played_only_by_the_only_choice_switch() {
    let dir = TempDir::new("hide-only-choice");
    let mut app = searching_with_a_window(&dir.0, NOTHING_TO_TAKE);
    let waiting = serial(&app);
    send(&mut app, UiCommand::HidePopUp);
    updates(&mut app, 30);
    assert_eq!(serial(&app), waiting, "the switch off, nothing plays it");
    assert!(play(&app).popup_is_hidden());
    play_mut(&mut app).play_only_choices = true;
    updates(&mut app, 10);
    assert!(serial(&app) > waiting, "the switch plays it");
    assert!(!play(&app).popup_is_hidden(), "the next decision isn't hidden");
}

/// A game where I have just played Senor Pink with `trash` in my trash, the board drawn.
fn pink_played(dir: &std::path::Path, trash: &[&str]) -> App {
    let mut app = app(dir);
    app.add_plugins(BoardPlugin);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 2);
    play_mut(&mut app).speed = BotSpeed::Step;
    put_in_position_of(&mut app, ["OP09-042", "OP17-039"], |s| {
        s.hand(Seat::P0, &[PINK]).trash(Seat::P0, trash).don(Seat::P0, 10, 0, 0)
    });
    let pink = play(&app).session.board(false).me.hand.iter().find_map(|b| b.uid).expect("Pink");
    let deploy = play(&app)
        .session
        .options()
        .into_iter()
        .find(|o| o.card == Some(pink) && o.label.starts_with("Play"))
        .expect("Pink can be played");
    let now = serial(&app);
    send(&mut app, UiCommand::Choose { serial: now, index: deploy.index });
    updates(&mut app, 2);
    // His "DON!! −1" is paid by choosing the DON!! to return (wave 2): the window comes after.
    let pay = play(&app)
        .session
        .options()
        .into_iter()
        .find(|o| matches!(o.action, optcg_core::Action::PickDon(_)))
        .expect("the DON!! to return is chosen first");
    let now = serial(&app);
    send(&mut app, UiCommand::Choose { serial: now, index: pay.index });
    app
}

/// Ruling R28 waits in the window so the cards are never skipped unseen. A window with no cards
/// has nothing to see: Senor Pink with an empty trash is played at once, with R28's own line.
#[test]
fn an_empty_window_is_played_at_once() {
    let dir = TempDir::new("empty-window");
    let dir2 = TempDir::new("empty-window-copy");
    // The copy stands still (the driver waits while the flag box is open) so it can be played by hand.
    let mut copy = pink_played(&dir2.0, &[]);
    play_mut(&mut copy).flag_open = true;
    updates(&mut copy, 5);
    assert!(play(&copy).session.board(false).popup.is_some_and(|p| p.cards.is_empty()), "an empty window");
    let before_copy = log_lines(&copy).len();
    assert!(play_mut(&mut copy).session.play_at_once());
    let rule = log_lines(&copy)[before_copy..].to_vec();
    assert!(!rule.is_empty());

    let mut app = pink_played(&dir.0, &[]);
    let before = log_lines(&app).len();
    updates(&mut app, 5);
    assert!(
        !play(&app).session.board(false).popup.is_some_and(|p| p.cards.is_empty()),
        "no empty window is left waiting"
    );
    let lines = log_lines(&app);
    assert!(
        lines[before..].windows(rule.len()).any(|w| w == &rule[..]),
        "the line R28 writes, {rule:?}, is in {:?}",
        &lines[before..]
    );
}

/// A window with a card in it still waits: the card is seen first.
#[test]
fn a_window_with_cards_still_waits() {
    let dir = TempDir::new("window-with-card");
    let mut app = app(&dir.0);
    app.add_plugins(BoardPlugin);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 2);
    play_mut(&mut app).speed = BotSpeed::Step;
    pink_trash_pick(&mut app, &[FILLER]);
    assert!(play(&app).session.at_once().is_some(), "R28 would play it");
    let waiting = serial(&app);
    updates(&mut app, 30);
    assert_eq!(serial(&app), waiting, "nothing plays it");
}

/// A root where a newer card set is the current one: the real card files of the set 1.44a
/// (linked), a made-up set `1.99z` with a tested list, the real decks, and a copy of the saved
/// games in `engine/playtests/`.
fn root_with_a_newer_set(tag: &str) -> TempDir {
    let root = TempDir::new(tag);
    let real = optcg_cards::repo_path("");
    let data = root.0.join("data");
    std::fs::create_dir_all(data.join("1.99z")).expect("set folder");
    for file in ["cards_dump.jsonl", "card_text.jsonl"] {
        std::os::unix::fs::symlink(real.join("data").join(file), data.join(file)).expect("link");
    }
    std::fs::write(
        data.join("1.99z/cards.jsonl"),
        "T-001\t{\"cardDefinition\":{\"cardType\":0,\"cardLife\":4}}\n",
    )
    .expect("cards");
    std::fs::write(data.join("1.99z/rules.json"), "{}").expect("rules");
    let cards = root.0.join("engine/cards");
    std::fs::create_dir_all(&cards).expect("tested folder");
    std::fs::copy(real.join("engine/cards/tested-1.44a.txt"), cards.join("tested-1.44a.txt")).expect("copy");
    std::fs::write(cards.join("tested-1.99z.txt"), "T-001\n").expect("tested list");
    std::os::unix::fs::symlink(real.join("decks"), root.0.join("decks")).expect("link");
    let playtests = root.0.join("engine/playtests");
    std::fs::create_dir_all(&playtests).expect("playtests");
    for file in files(&real.join("engine/playtests")) {
        std::fs::copy(&file, playtests.join(file.file_name().expect("a name"))).expect("copy");
    }
    root
}

fn app_on(root: &TempDir) -> App {
    let library = Library::load(&root.0).expect("the sets load");
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        bevy::state::app::StatesPlugin,
        optcg_app::LogicPlugin,
    ))
    .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(100),
    ))
    .insert_resource(library);
    app
}

/// The eight saved games in `engine/playtests/`, played with the set 1.44a, open, continue and
/// replay exactly as far as they do on a board where 1.44a is the only set, once a newer set is the current one.
#[test]
fn old_files_use_their_own_list() {
    let root = root_with_a_newer_set("newer-set");
    let mut app = app_on(&root);
    let library = app.world().resource::<Library>();
    assert_eq!(library.db.set_name(), "1.99z", "the newer set is the current one");
    assert_eq!(library.sets.names(), ["1.99z", "1.44a"]);
    let old = optcg_cards::CardSets::find(&optcg_cards::repo_path("")).named("1.44a").expect("the old set");
    assert_eq!(old.set_name(), "1.44a");
    let old_dir = optcg_cards::repo_path("engine/playtests");

    let games = files(&root.0.join("engine/playtests"));
    assert_eq!(games.len(), 8, "the eight saved games");
    let reach = |file: &std::path::Path| {
        let playtest = Playtest::load(file).expect("loads");
        let moves = playtest.saved.choices.len();
        let fits = optcg_play::replay::Replay::open(old.clone(), playtest).expect("opens on 1.44a").fits();
        (fits, moves)
    };

    // The Past games list says how far each file replays, on the file's own set.
    app.add_plugins(optcg_app::StartPlugin).insert_resource(optcg_app::Seeds { first: Some(1) });
    app.world_mut().resource_mut::<NextState<Screen>>().set(Screen::PastGames);
    updates(&mut app, 3);
    let mut said: Vec<String> = {
        let mut query = app.world_mut().query::<&Text>();
        query.iter(app.world()).map(|t| t.0.clone()).filter(|t| t.starts_with("replays to move")).collect()
    };
    let mut expected: Vec<String> = games
        .iter()
        .map(|file| reach(file))
        .filter(|(fits, moves)| fits < moves)
        .map(|(fits, _)| format!("replays to move {fits}"))
        .collect();
    said.sort();
    expected.sort();
    assert_eq!(said, expected, "the list reads each file with 1.44a, not with the current set");
    assert!(!expected.is_empty());

    for file in &games {
        let before = reach(file).0;
        send(&mut app, UiCommand::OpenReplay(file.clone()));
        app.update();
        let name = file.file_name().expect("a name");
        assert!(play(&app).replaying(), "{name:?} opens");
        assert_eq!(
            play(&app).replay.as_ref().expect("a replay").replay.fits(),
            before,
            "{name:?} replays as far as it does on 1.44a alone"
        );
        assert_eq!(
            play(&app).session.playtest().saved.cards_version,
            old.version(),
            "{name:?} is dealt with the cards it was played with"
        );
        let listed = optcg_play::replay::past_game(&old_dir.join(name), &old).read.expect("reads").fits;
        assert_eq!(listed, Ok(before));
    }

    let unfinished = latest_unfinished(&root.0.join("engine/playtests")).expect("an unfinished game");
    let moves = Playtest::load(&unfinished).expect("loads").saved.choices.len();
    send(&mut app, UiCommand::Continue(unfinished));
    app.update();
    assert_eq!(screen(&app), Screen::Playing);
    assert!(!play(&app).replaying());
    assert_eq!(serial(&app), moves as u64, "the unfinished game continues where it stopped");
    assert_eq!(play(&app).session.playtest().saved.cards_version, old.version());
}

/// **Play again** keeps the cards the game started with, and so does playing on from a replay.
#[test]
fn play_again_and_play_from_here_keep_the_games_own_set() {
    let root = root_with_a_newer_set("newer-set-again");
    let mut app = app_on(&root);
    let old = optcg_cards::CardSets::find(&optcg_cards::repo_path("")).named("1.44a").expect("the old set");
    let unfinished = latest_unfinished(&root.0.join("engine/playtests")).expect("an unfinished game");

    send(&mut app, UiCommand::Continue(unfinished.clone()));
    app.update();
    send(&mut app, UiCommand::Rematch);
    app.update();
    assert_eq!(screen(&app), Screen::Playing);
    assert!(!play(&app).replaying());
    assert_eq!(serial(&app), 0, "a new game");
    assert_eq!(play(&app).session.playtest().saved.cards_version, old.version(), "Play again uses 1.44a");

    send(&mut app, UiCommand::OpenReplay(unfinished));
    app.update();
    let end = play(&app).replay.as_ref().expect("a replay").replay.fits();
    send(&mut app, UiCommand::ReplayTo(end));
    app.update();
    send(&mut app, UiCommand::PlayFromHere);
    app.update();
    assert!(!play(&app).replaying(), "a game to play on");
    assert_eq!(serial(&app), end as u64);
    assert_eq!(play(&app).session.playtest().saved.cards_version, old.version(), "Play from here uses 1.44a");

    send(&mut app, UiCommand::BackToStart);
    app.update();
    let setup = play_setup_of_real_decks();
    send(&mut app, UiCommand::Start(setup));
    app.update();
    assert!(
        app.world().resource::<optcg_app::StartNotice>().0.as_deref().is_some_and(|n| n.contains("This game can't start")),
        "a new game starts on the current set, whose cards the decks don't use"
    );
}

fn play_setup_of_real_decks() -> GameSetup {
    let real = optcg_cards::repo_path("decks");
    let deck = |name: &str| optcg_play::decks::DeckFile {
        name: name.to_owned(),
        text: std::fs::read_to_string(real.join(format!("{name}.txt"))).expect("a deck"),
    };
    GameSetup { mine: deck("rocks"), bots: deck("buggy_user"), me: Seat::P0, first: First::Me, seed: 3 }
}
