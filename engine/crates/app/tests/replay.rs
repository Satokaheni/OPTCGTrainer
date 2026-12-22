//! The replay screen, look only: a saved game opens at its deal and is stepped through, and
//! nothing in it plays a move or writes a file.

mod common;

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use common::*;
use bevy::picking::pointer::{PointerAction, PointerButton};
use bevy::ui_widgets::{SliderRange, SliderThumb, SliderValue};
use optcg_app::{
    BotSpeed, CloseReplayButton, ConfirmButton, DontUseTrigger, EndTurnButton, Library, MoveCounter,
    MoveSpot, MyHand, NoneButton, OlderRulesNote, OptionButton, PlayFromHereButton, PopUpCards, PutBackButton,
    PopUpWindow, ReplayBar, ReplayChip, ReplaySlider, Screen, SendPicks, StartNotice, ToolsPanel, Transport,
    TransportButton, TurnChip, UiCommand, UseTrigger, keys,
};
use optcg_play::session::{First, Waiting};

fn fits(app: &App) -> usize {
    play(app).replay.as_ref().expect("a replay").replay.fits()
}

fn at(app: &App) -> usize {
    play(app).replay.as_ref().expect("a replay").at
}

fn playing(app: &App) -> bool {
    play(app).replay.as_ref().expect("a replay").playing
}

fn dir_of(app: &App) -> PathBuf {
    app.world().resource::<Library>().playtests_dir.clone()
}

/// `app` with the keys system, which a window's input feeds.
fn with_keys(mut app: App) -> App {
    app.init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Update, keys.run_if(resource_exists::<optcg_app::Play>));
    app
}

/// A press of `key`, let go again, with the updates that carry its command out.
fn press(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    input.clear();
    input.release(key);
    input.clear();
    app.update();
    app.update();
}

fn count<C: Component>(app: &mut App) -> usize {
    let mut q = app.world_mut().query_filtered::<(), With<C>>();
    q.iter(app.world()).count()
}

fn texts_under(app: &mut App, root: Entity) -> Vec<String> {
    let mut q = app.world_mut().query::<(Entity, &Text)>();
    let all: Vec<(Entity, String)> = q.iter(app.world()).map(|(e, t)| (e, t.0.clone())).collect();
    all.into_iter()
        .filter(|(e, _)| under(app, *e, root))
        .map(|(_, t)| t)
        .collect()
}

fn log_texts(app: &App) -> Vec<String> {
    play(app)
        .session
        .log()
        .iter()
        .map(|l| l.text.clone())
        .collect()
}

#[test]
fn a_replay_opens_at_the_deal() {
    let dir = TempDir::new("replay-opens");
    let app = replayed(&dir.0);
    assert_eq!(serial(&app), 0);
    assert!(log_texts(&app).is_empty(), "no line at the deal: {:?}", log_texts(&app));
    assert!(play(&app).replaying());
    assert_eq!(screen(&app), Screen::Playing);
    assert!(!play(&app).show_all, "Show everything starts off");
    assert_eq!(at(&app), 0);
    assert!(!playing(&app));
    assert!(fits(&app) as u64 >= REPLAY_MOVES, "the game's moves replay");
    assert!(play(&app).session.read_only());
}

#[test]
fn replay_to_shows_that_move() {
    let dir = TempDir::new("replay-to");
    let mut app = replayed(&dir.0);
    let saved: Vec<String> = play(&app)
        .replay
        .as_ref()
        .expect("a replay")
        .replay
        .playtest()
        .log
        .clone();
    send(&mut app, UiCommand::ReplayTo(10));
    updates(&mut app, 2);
    let at_ten = log_texts(&app).len();
    send(&mut app, UiCommand::ReplayTo(30));
    updates(&mut app, 2);
    assert_eq!(serial(&app), 30);
    assert_eq!(at(&app), 30);
    let lines = log_texts(&app);
    assert!(lines.len() > at_ten && lines.len() < saved.len(), "move 30's lines are in between");
    assert_eq!(lines[..], saved[..lines.len()], "the saved log's lines through move 30");
    send(&mut app, UiCommand::ReplayTo(10_000));
    updates(&mut app, 2);
    let end = fits(&app);
    assert_eq!(serial(&app), end as u64);
    assert_eq!(at(&app), end);
}

#[test]
fn several_replay_tos_in_one_frame_apply_the_last() {
    let dir = TempDir::new("replay-last");
    let mut app = replayed(&dir.0);
    let search = to_my_search(&mut app);
    // A move with no window, where the trash look can be open.
    let plain = (0..search)
        .rev()
        .find(|&k| {
            let board = play(&app).replay.as_ref().expect("a replay").replay.at(k).board(false);
            board.popup.is_none()
        })
        .expect("a move before the search with no window");
    send(&mut app, UiCommand::ReplayTo(plain));
    send(&mut app, UiCommand::ShowTrash(Some(optcg_app::Whose::Mine)));
    updates(&mut app, 2);
    assert!(play(&app).trash.is_some());
    // The search's window would close the look. Only the last move of the frame is shown.
    send(&mut app, UiCommand::ReplayTo(search));
    send(&mut app, UiCommand::ReplayTo(plain));
    app.update();
    assert_eq!(serial(&app), plain as u64);
    assert!(play(&app).trash.is_some(), "the move in between was never shown");
}

#[test]
fn a_move_that_does_not_change_leaves_the_look_open() {
    let dir = TempDir::new("replay-same");
    let mut app = replayed(&dir.0);
    let search = to_my_search(&mut app);
    send(&mut app, UiCommand::ShowTrash(Some(optcg_app::Whose::Mine)));
    updates(&mut app, 2);
    assert!(play(&app).trash.is_some());
    send(&mut app, UiCommand::ReplayTo(search));
    updates(&mut app, 2);
    assert!(play(&app).trash.is_some(), "no move happened, so the look stays");
}

#[test]
fn opening_a_replay_clears_the_last_games_save_error() {
    let dir = TempDir::new("replay-problem");
    let mut app = replayed(&dir.0);
    let file = files(&dir_of(&app)).pop().expect("the game's file");
    send(&mut app, UiCommand::BackToStart);
    updates(&mut app, 2);
    app.world_mut().resource_mut::<optcg_app::SaveProblem>().0 =
        Some("Couldn't save this game: the last game's".to_owned());
    send(&mut app, UiCommand::OpenReplay(file));
    updates(&mut app, 2);
    assert!(play(&app).replaying());
    assert!(app.world().resource::<optcg_app::SaveProblem>().0.is_none());
}

#[test]
fn a_replay_at_step_speed_draws_no_bot_button() {
    let dir = TempDir::new("replay-step-speed");
    let mut app = replay_in(layout_app(&dir.0), |p| p.speed = BotSpeed::Step);
    assert_eq!(play(&app).speed, BotSpeed::Step);
    let mut bot_waits = 0;
    for k in 0..=fits(&app) {
        send(&mut app, UiCommand::ReplayTo(k));
        updates(&mut app, 2);
        if play(&app).session.waiting() == optcg_play::session::Waiting::Bot {
            bot_waits += 1;
        }
        let mut q = app.world_mut().query::<&Text>();
        let said: Vec<String> = q.iter(app.world()).map(|t| t.0.clone()).collect();
        assert!(!said.iter().any(|t| t == "Next bot move"), "move {k}");
        assert!(!said.iter().any(|t| t.starts_with("Play again")), "move {k}");
    }
    assert!(bot_waits > 0, "the bot was to move at some move walked");
}

#[test]
fn play_steps_on_and_stops_at_the_end() {
    let dir = TempDir::new("replay-step");
    let mut app = replayed(&dir.0);
    // The bot's speed in the game doesn't move the replay, which has its own.
    send(&mut app, UiCommand::TogglePlaying);
    app.update();
    assert!(playing(&app));
    let mut frames = Vec::new();
    for frame in 1..=40 {
        let before = serial(&app);
        app.update();
        assert!(serial(&app) <= before + 1, "one move at a time");
        if serial(&app) != before {
            frames.push(frame);
        }
    }
    assert!(frames.len() >= 5, "the replay steps on: {frames:?}");
    let gaps: Vec<i32> = frames.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(
        gaps.iter().all(|&g| g == 6),
        "one move each 600 ms, six updates of 100 ms: {gaps:?}"
    );
    // Faster, to the end.
    send(&mut app, UiCommand::CycleSpeed);
    for _ in 0..2_000 {
        if !playing(&app) {
            break;
        }
        app.update();
    }
    assert!(!playing(&app), "it paused at the end");
    assert_eq!(at(&app), fits(&app));
    assert_eq!(serial(&app), fits(&app) as u64);
    updates(&mut app, 30);
    assert_eq!(serial(&app), fits(&app) as u64, "and stays there");
    // Play at the end starts again from move 0.
    send(&mut app, UiCommand::TogglePlaying);
    app.update();
    assert!(playing(&app));
    assert!(at(&app) <= 1, "from move 0, not past it: {}", at(&app));
}

#[test]
fn a_replay_never_writes_its_file() {
    let dir = TempDir::new("replay-readonly");
    // The file as the game left it, before the replay opens, so a write while opening shows too.
    let mut before = None;
    let mut app = with_keys(replay_watching(app(&dir.0), |_| {}, |file| {
        before = Some((
            std::fs::read(file).expect("the file"),
            std::fs::metadata(file).and_then(|m| m.modified()).expect("a time"),
        ));
    }));
    let (bytes, modified) = before.expect("the file was seen");
    let search = to_my_search(&mut app);
    let games = dir_of(&app);
    let file = files(&games).pop().expect("the game's file");
    let list = files(&games);
    // The bot would move if the replay let it.
    play_mut(&mut app).speed = BotSpeed::Fast;
    play_mut(&mut app).play_only_choices = true;
    let game = play(&app).game_id();
    for k in [0, 1, 17, search, 30, fits(&app)] {
        send(&mut app, UiCommand::ReplayTo(k));
        updates(&mut app, 2);
        let now = serial(&app);
        assert_eq!(now, k as u64);
        let me = play(&app).session.board(false).me.hand.iter().find_map(|b| b.uid);
        let mut commands = vec![
            UiCommand::Choose { serial: now, index: 0 },
            UiCommand::Arrange { serial: now, order: Vec::new() },
            UiCommand::ChooseMany { serial: now, picks: Vec::new() },
            UiCommand::Concede,
            UiCommand::NextBotMove,
            UiCommand::HidePopUp,
            UiCommand::ShowPopUp,
            UiCommand::ToggleShowAll,
            UiCommand::ToggleShowAll,
            UiCommand::TogglePlayOnlyChoices,
            // A flag in a replay now makes a copy; the forks' tests below cover it.
            UiCommand::CycleSpeed,
            UiCommand::Rematch,
        ];
        if let Some(uid) = me {
            commands.push(UiCommand::GiveDon { serial: now, target: uid, count: 1 });
            commands.push(UiCommand::TogglePick { serial: now, uid });
            commands.push(UiCommand::DropPutBack { serial: now, dragged: uid, onto: uid });
        }
        for command in commands {
            send(&mut app, command.clone());
            updates(&mut app, 3);
            assert_eq!(serial(&app), now, "{command:?} played nothing");
            assert!(play(&app).replaying(), "{command:?} left the replay");
        }
        for key in [KeyCode::ArrowLeft, KeyCode::ArrowRight, KeyCode::Home, KeyCode::End, KeyCode::Escape] {
            press(&mut app, key);
        }
        // Keys moved the replay; back to where this round began.
        send(&mut app, UiCommand::ReplayTo(k));
        updates(&mut app, 30);
        assert_eq!(serial(&app), k as u64, "the bot never moved");
        assert_eq!(play(&app).game_id(), game, "no new game");
    }
    assert!(
        app.world().resource::<optcg_app::SaveProblem>().0.is_none(),
        "nothing tried to save"
    );
    assert!(play(&app).play_only_choices, "the switch was left alone");
    assert_eq!(play(&app).speed, BotSpeed::Fast);
    send(&mut app, UiCommand::BackToStart);
    updates(&mut app, 3);
    assert_eq!(std::fs::read(&file).expect("the file"), bytes, "the bytes");
    assert_eq!(
        std::fs::metadata(&file).and_then(|m| m.modified()).expect("a time"),
        modified,
        "the modified time"
    );
    assert_eq!(files(&games), list, "no file came or went");
    assert_eq!(
        std::fs::read_dir(&games).expect("the folder").count(),
        list.len(),
        "nothing else in the folder"
    );
}

/// Whether one of the options `session` offers me is an Activate naming a card on my mat.
fn offers_an_activate(session: &optcg_play::session::Session) -> bool {
    let board = session.board(false);
    let mat: Vec<optcg_core::Uid> = std::iter::once(&board.me.leader)
        .chain(&board.me.characters)
        .chain(&board.me.stage)
        .filter_map(|b| b.uid)
        .collect();
    optcg_play::options::my_options(session.game(), session.me())
        .iter()
        .any(|o| {
            matches!(o.action, optcg_core::Action::Activate { .. })
                && o.card.is_some_and(|c| mat.contains(&c))
        })
}

/// Nothing in a replay acts: where the game offered me an Activate on a card of my mat, the
/// replay of that move shows no spot, though the engine still offers one there, and a stale
/// selection of that card draws none.
#[test]
fn a_replay_shows_no_spot_where_play_offered_one() {
    let dir = TempDir::new("replay-no-activate");
    let mut app = layout_app(&dir.0);
    let setup = setup(&app, First::Me, 3);
    send(&mut app, UiCommand::Start(setup));
    app.update();
    play_mut(&mut app).speed = BotSpeed::Step;
    let mut rng = optcg_core::rng::Rng::new(3);
    let mut offered = None;
    for _ in 0..600 {
        match play(&app).session.waiting() {
            Waiting::Over(_) => break,
            Waiting::Bot => {
                send(&mut app, UiCommand::NextBotMove);
                app.update();
            }
            _ => {
                if offers_an_activate(&play(&app).session) {
                    offered = Some(serial(&app));
                    break;
                }
                update_choosing(&mut app, &mut rng);
            }
        }
    }
    let k = offered.expect("a random game reaches an Activate on my mat in 600 updates");
    updates(&mut app, 2);
    let board = play(&app).session.board(false);
    let options = play(&app).session.options();
    let activated = std::iter::once(&board.me.leader)
        .chain(&board.me.characters)
        .chain(&board.me.stage)
        .filter_map(|b| b.uid)
        .find(|&uid| {
            options
                .iter()
                .any(|o| o.card == Some(uid) && matches!(o.action, optcg_core::Action::Activate { .. }))
        })
        .expect("a card of my mat the engine offers an Activate on");
    send(&mut app, UiCommand::Select(activated));
    updates(&mut app, 2);
    assert_eq!(count::<MoveSpot>(&mut app), 1, "in play, its spot fills at move {k}");
    send(&mut app, UiCommand::Deselect);
    updates(&mut app, 2);
    let file = files(&dir_of(&app)).pop().expect("the game's file");
    send(&mut app, UiCommand::BackToStart);
    updates(&mut app, 2);
    send(&mut app, UiCommand::OpenReplay(file));
    updates(&mut app, 2);
    send(&mut app, UiCommand::ReplayTo(k as usize));
    updates(&mut app, 3);
    assert_eq!(serial(&app), k);
    send(&mut app, UiCommand::Select(activated));
    updates(&mut app, 2);
    assert_eq!(count::<MoveSpot>(&mut app), 0, "a stale selection draws no spot");
    assert_eq!(count::<OptionButton>(&mut app), 0);
    let session = play(&app).replay.as_ref().expect("a replay").replay.at(k as usize);
    assert!(offers_an_activate(&session), "the engine still offers an Activate there");
}

/// Ruling R72: a replay shows no spot, at any move, with the pop-up window up or hidden, even
/// with a card of mine selected.
#[test]
fn a_replay_shows_no_spot() {
    let dir = TempDir::new("replay-no-spot");
    let mut app = replay_in(layout_app(&dir.0), |_| {});
    let end = fits(&app);
    let (mut windows, mut hidden) = (0, 0);
    for k in 0..=end {
        send(&mut app, UiCommand::ReplayTo(k));
        updates(&mut app, 2);
        let mine = play(&app).session.board(false).me.leader.uid.expect("a uid");
        send(&mut app, UiCommand::Select(mine));
        updates(&mut app, 2);
        assert_eq!(count::<MoveSpot>(&mut app), 0, "move {k}");
        if count::<PopUpWindow>(&mut app) > 0 {
            windows += 1;
            send(&mut app, UiCommand::HidePopUp);
            updates(&mut app, 2);
            assert_eq!(count::<MoveSpot>(&mut app), 0, "move {k}, the window hidden");
            hidden += usize::from(count::<optcg_app::PopUpBar>(&mut app) > 0);
            send(&mut app, UiCommand::ShowPopUp);
        }
        send(&mut app, UiCommand::Deselect);
    }
    assert!(windows > 0 && hidden > 0, "windows {windows}, hidden {hidden}");
}

#[test]
fn a_replay_draws_nothing_that_acts() {
    let dir = TempDir::new("replay-draws");
    let mut app = replay_in(layout_app(&dir.0), |_| {});
    let search = to_my_search(&mut app);
    let end = fits(&app);
    // The pass with Show everything on must meet the bot's windows, or it checks little.
    let bot_windows = (0..=end)
        .filter(|&k| {
            let session = play(&app).replay.as_ref().expect("a replay").replay.at(k);
            let board = session.board(true);
            !board.my_decision && board.popup.is_some()
        })
        .count();
    assert!(bot_windows > 0, "no bot window in this replay's {end} moves");
    for show_all in [false, true] {
        if play(&app).show_all != show_all {
            send(&mut app, UiCommand::ToggleShowAll);
        }
        for k in 0..=end {
            send(&mut app, UiCommand::ReplayTo(k));
            updates(&mut app, 2);
            assert_eq!(serial(&app), k as u64);
            assert_eq!(count::<OptionButton>(&mut app), 0, "move {k}");
            assert_eq!(count::<MoveSpot>(&mut app), 0, "move {k}");
            assert_eq!(count::<EndTurnButton>(&mut app), 0, "move {k}");
            assert_eq!(count::<ConfirmButton>(&mut app), 0, "move {k}");
            assert_eq!(count::<NoneButton>(&mut app), 0, "move {k}");
            assert_eq!(count::<UseTrigger>(&mut app), 0, "move {k}");
            assert_eq!(count::<DontUseTrigger>(&mut app), 0, "move {k}");
            assert_eq!(count::<SendPicks>(&mut app), 0, "move {k}");
            assert_eq!(count::<PutBackButton>(&mut app), 0, "move {k}");
        }
    }
    // A click on a card of Zach's window opens the reader and selects nothing.
    if play(&app).show_all {
        send(&mut app, UiCommand::ToggleShowAll);
    }
    send(&mut app, UiCommand::ReplayTo(search));
    updates(&mut app, 3);
    let list = {
        let mut q = app.world_mut().query_filtered::<Entity, With<PopUpCards>>();
        q.iter(app.world()).next().expect("the window's cards")
    };
    let card = {
        let mut q = app
            .world_mut()
            .query::<(Entity, &optcg_app::CardNode)>();
        let found: Vec<Entity> = q.iter(app.world()).map(|(e, _)| e).collect();
        found
            .into_iter()
            .find(|&e| under(&app, e, list))
            .expect("a card in the window")
    };
    assert!(play(&app).reading.is_none());
    app.world_mut()
        .trigger(bevy::ui_widgets::Activate { entity: card });
    updates(&mut app, 3);
    assert!(play(&app).reading.is_some(), "the click opened the reader");
    assert!(play(&app).picked().is_empty());
    assert_eq!(serial(&app), search as u64);
    // And so does a click on a card of my hand.
    send(&mut app, UiCommand::CloseReader);
    updates(&mut app, 2);
    let hand = {
        let mut q = app.world_mut().query_filtered::<Entity, With<MyHand>>();
        q.iter(app.world()).next().expect("my hand")
    };
    let in_hand = {
        let mut q = app
            .world_mut()
            .query::<(Entity, &optcg_app::CardNode)>();
        let found: Vec<Entity> = q.iter(app.world()).map(|(e, _)| e).collect();
        found.into_iter().find(|&e| under(&app, e, hand))
    };
    if let Some(card) = in_hand {
        app.world_mut()
            .trigger(bevy::ui_widgets::Activate { entity: card });
        updates(&mut app, 3);
        assert!(play(&app).reading.is_some(), "a hand card is read");
        assert!(play(&app).selected.is_none(), "and has no spot");
    }
}

/// A card the board marks as actionable at Zach's decision still only opens the reader.
#[test]
fn a_card_with_moves_only_opens_the_reader_in_a_replay() {
    let dir = TempDir::new("replay-cards");
    let mut app = replay_in(layout_app(&dir.0), |_| {});
    let found = (0..=fits(&app)).find(|&k| {
        let session = play(&app).replay.as_ref().expect("a replay").replay.at(k);
        let board = session.board(false);
        board.popup.is_none() && board.me.hand.iter().any(|b| b.actionable && b.uid.is_some())
    });
    let k = found.expect("a move where a card of my hand is marked actionable");
    send(&mut app, UiCommand::ReplayTo(k));
    updates(&mut app, 3);
    let uid = play(&app)
        .session
        .board(false)
        .me
        .hand
        .iter()
        .find(|b| b.actionable)
        .and_then(|b| b.uid)
        .expect("an actionable card");
    let card = {
        let mut q = app.world_mut().query::<(Entity, &optcg_app::CardNode)>();
        q.iter(app.world())
            .find(|(_, c)| c.uid == Some(uid))
            .map(|(e, _)| e)
            .expect("the card is drawn")
    };
    app.world_mut()
        .trigger(bevy::ui_widgets::Activate { entity: card });
    updates(&mut app, 3);
    assert!(play(&app).reading.is_some(), "the click read the card");
    assert!(play(&app).selected.is_none(), "and filled no spot");
    assert_eq!(count::<MoveSpot>(&mut app), 0);
}

#[test]
fn the_tools_menu_in_a_replay() {
    let dir = TempDir::new("replay-tools");
    let mut app = replay_in(layout_app(&dir.0), |_| {});
    send(&mut app, UiCommand::ToggleTools);
    updates(&mut app, 3);
    let menu = |app: &mut App| {
        let panel = {
            let mut q = app.world_mut().query_filtered::<Entity, With<ToolsPanel>>();
            q.iter(app.world()).next().expect("the tools menu")
        };
        texts_under(app, panel)
    };
    let said = menu(&mut app);
    for want in ["Replay speed: Normal", "Flag this moment", "New game", "Log: Simple"] {
        assert!(said.iter().any(|t| t == want), "{want:?} in {said:?}");
    }
    for not in ["Concede", "Play my only-choice moves", "Show everything"] {
        assert!(!said.iter().any(|t| t.starts_with(not)), "no {not:?} in {said:?}");
    }
    assert!(!said.iter().any(|t| t.starts_with("Bot speed")), "{said:?}");
    let before = play(&app).speed;
    send(&mut app, UiCommand::CycleSpeed);
    updates(&mut app, 3);
    assert!(menu(&mut app).iter().any(|t| t == "Replay speed: Fast"));
    send(&mut app, UiCommand::CycleSpeed);
    updates(&mut app, 3);
    assert!(menu(&mut app).iter().any(|t| t == "Replay speed: Slow"), "Fast, then Slow");
    assert_eq!(play(&app).speed, before, "the game's speed is left alone");
}

#[test]
fn keys_step_the_replay_unless_the_flag_dialog_is_open() {
    let dir = TempDir::new("replay-keys");
    let mut app = with_keys(replayed(&dir.0));
    press(&mut app, KeyCode::ArrowRight);
    assert_eq!(serial(&app), 1);
    press(&mut app, KeyCode::ArrowRight);
    assert_eq!(serial(&app), 2);
    press(&mut app, KeyCode::ArrowLeft);
    assert_eq!(serial(&app), 1);
    press(&mut app, KeyCode::End);
    assert_eq!(serial(&app), fits(&app) as u64);
    press(&mut app, KeyCode::ArrowRight);
    assert_eq!(serial(&app), fits(&app) as u64, "no further than the end");
    press(&mut app, KeyCode::Home);
    assert_eq!(serial(&app), 0);
    press(&mut app, KeyCode::ArrowLeft);
    assert_eq!(serial(&app), 0, "no earlier than the start");
    // A key pauses a replay that plays.
    send(&mut app, UiCommand::TogglePlaying);
    app.update();
    assert!(playing(&app));
    press(&mut app, KeyCode::ArrowRight);
    assert!(!playing(&app));
    // With the flag dialog open the arrows do nothing; Esc closes it and they work again.
    let now = serial(&app);
    send(&mut app, UiCommand::OpenFlag);
    app.update();
    assert!(play(&app).flag_open);
    for key in [KeyCode::ArrowRight, KeyCode::ArrowLeft, KeyCode::Home, KeyCode::End] {
        press(&mut app, key);
        assert_eq!(serial(&app), now, "{key:?} with the dialog open");
    }
    press(&mut app, KeyCode::Escape);
    assert!(!play(&app).flag_open);
    press(&mut app, KeyCode::ArrowRight);
    assert_eq!(serial(&app), now + 1);
}

#[test]
fn escape_never_closes_a_replay() {
    let dir = TempDir::new("replay-esc");
    let mut app = with_keys(replayed(&dir.0));
    let search = to_my_search(&mut app);
    for _ in 0..3 {
        press(&mut app, KeyCode::Escape);
    }
    assert!(play(&app).replaying());
    assert_eq!(screen(&app), Screen::Playing);
    assert_eq!(serial(&app), search as u64);
    // It still closes what is open over the table, one at a time.
    let card = play(&app).session.board(false).popup.expect("a window").cards[0].card;
    send(&mut app, UiCommand::Read(card.into()));
    app.update();
    assert!(play(&app).reading.is_some());
    press(&mut app, KeyCode::Escape);
    assert!(play(&app).reading.is_none());
    send(&mut app, UiCommand::HidePopUp);
    app.update();
    for _ in 0..3 {
        press(&mut app, KeyCode::Escape);
    }
    assert!(play(&app).replaying());
    assert_eq!(screen(&app), Screen::Playing);
}

#[test]
fn a_replay_opens_with_the_last_games_speed_and_panels() {
    let dir = TempDir::new("replay-kept");
    let app = replay_in(app(&dir.0), |p| {
        p.speed = BotSpeed::Step;
        p.play_only_choices = true;
        p.tools_open = true;
        p.log_open = true;
    });
    assert_eq!(play(&app).speed, BotSpeed::Step);
    assert!(play(&app).play_only_choices);
    assert!(play(&app).tools_open && play(&app).log_open);
    assert_eq!(
        play(&app).replay.as_ref().expect("a replay").speed,
        BotSpeed::Normal,
        "Step is made Normal in a replay"
    );
    let fast = replay_in(app_in(&dir), |p| p.speed = BotSpeed::Fast);
    assert_eq!(
        play(&fast).replay.as_ref().expect("a replay").speed,
        BotSpeed::Fast
    );
    assert_eq!(play(&fast).speed, BotSpeed::Fast);
}

/// A second app on a sub-folder of `dir`, so its game files are its own.
fn app_in(dir: &TempDir) -> App {
    let sub = dir.0.join("second");
    std::fs::create_dir_all(&sub).expect("a folder");
    app(&sub)
}

#[test]
fn a_game_that_can_t_open_says_why_on_the_start_screen() {
    let dir = TempDir::new("replay-missing");
    let mut app = app(&dir.0);
    send(&mut app, UiCommand::OpenReplay(Path::new("no-such-game.json").to_owned()));
    updates(&mut app, 2);
    let notice = app.world().resource::<StartNotice>().0.clone().expect("a notice");
    assert!(
        notice.starts_with("This game can't be replayed: ") && notice.ends_with('.'),
        "{notice}"
    );
    assert!(app.world().get_resource::<optcg_app::Play>().is_none());
    assert_eq!(screen(&app), Screen::Start);
}

// The replay bar (ruling R66).

/// A click where the mouse isn't yet: it moves there first.
fn click(app: &mut App, at: Vec2) {
    mouse(app, at, PointerAction::Move { delta: Vec2::ZERO });
    click_at(app, at);
}

fn moves_of(app: &App) -> usize {
    play(app).replay.as_ref().expect("a replay").replay.moves()
}

/// A replay in a laid-out board that picking can see, opened on its first move.
fn picked(dir: &TempDir) -> App {
    let mut app = layout_app(&dir.0);
    pickable(&mut app);
    let mut app = replay_in(app, |_| {});
    updates(&mut app, 5);
    app
}

fn transport(app: &mut App, which: Transport) -> Vec2 {
    let mut q = app.world_mut().query::<(Entity, &TransportButton)>();
    let button = q
        .iter(app.world())
        .find(|(_, t)| t.0 == which)
        .unwrap_or_else(|| panic!("the {which:?} button"))
        .0;
    rect(app, button).center()
}

fn counter(app: &mut App) -> String {
    let e = one::<MoveCounter>(app);
    app.world().get::<Text>(e).expect("the counter's words").0.clone()
}

fn bar_texts(app: &mut App) -> Vec<String> {
    let bar = one::<ReplayBar>(app);
    texts_under(app, bar)
}

#[test]
fn transport_buttons_step() {
    let dir = TempDir::new("replay-transport");
    let mut app = picked(&dir);
    let end = fits(&app);
    // Play must not move on by itself between the clicks.
    play_mut(&mut app).replay.as_mut().expect("a replay").speed = BotSpeed::Slow;
    for (which, want) in [
        (Transport::First, 0),
        (Transport::Previous, 9),
        (Transport::PlayPause, 10),
        (Transport::Next, 11),
        (Transport::Last, end),
    ] {
        send(&mut app, UiCommand::ReplayTo(10));
        updates(&mut app, 5);
        assert_eq!(at(&app), 10);
        let spot = transport(&mut app, which);
        click(&mut app, spot);
        updates(&mut app, 3);
        assert_eq!(at(&app), want, "{which:?}");
        assert_eq!(serial(&app), want as u64, "{which:?}");
        assert_eq!(playing(&app), which == Transport::PlayPause, "{which:?}");
        assert_eq!(counter(&mut app), format!("{want} / {}", moves_of(&app)), "{which:?}");
    }
    // Play says Pause while it plays, and a step stops it.
    send(&mut app, UiCommand::ReplayTo(10));
    updates(&mut app, 3);
    let spot = transport(&mut app, Transport::PlayPause);
    click(&mut app, spot);
    updates(&mut app, 3);
    assert!(bar_texts(&mut app).iter().any(|t| t == "Pause"));
    let spot = transport(&mut app, Transport::Next);
    click(&mut app, spot);
    updates(&mut app, 3);
    assert!(!playing(&app), "a step pauses");
    assert!(bar_texts(&mut app).iter().any(|t| t == "Play"));
    for words in ["|<", "<", ">", ">|"] {
        assert!(bar_texts(&mut app).iter().any(|t| t == words), "{words:?}");
    }
}

#[test]
fn the_slider_survives_a_drag() {
    let dir = TempDir::new("replay-drag");
    let mut app = picked(&dir);
    let end = fits(&app);
    let slider = one::<ReplaySlider>(&mut app);
    assert_eq!(app.world().get::<SliderRange>(slider).map(|r| r.end()), Some(end as f32));
    let thumb = {
        let mut q = app.world_mut().query_filtered::<Entity, With<SliderThumb>>();
        q.iter(app.world()).next().expect("the thumb")
    };
    let (from, track) = (rect(&app, thumb).center(), rect(&app, slider));
    mouse(&mut app, from, PointerAction::Move { delta: Vec2::ZERO });
    mouse(&mut app, from, PointerAction::Press(PointerButton::Primary));
    let mut seen = vec![at(&app)];
    let mut now = from;
    for step in 1..=10 {
        let next = Vec2::new(from.x + (track.max.x - from.x) * step as f32 / 10.0, from.y);
        mouse(&mut app, next, PointerAction::Move { delta: next - now });
        now = next;
        assert_eq!(one::<ReplaySlider>(&mut app), slider, "the same slider at step {step}");
        seen.push(at(&app));
    }
    mouse(&mut app, now, PointerAction::Release(PointerButton::Primary));
    updates(&mut app, 3);
    assert_eq!(one::<ReplaySlider>(&mut app), slider, "the same slider after the drag");
    assert!(seen.windows(2).all(|w| w[0] <= w[1]), "the drag only goes on: {seen:?}");
    assert!(seen.iter().any(|&k| k > 0 && k < end), "the table followed the drag: {seen:?}");
    assert_eq!(at(&app), end);
    assert_eq!(serial(&app), end as u64);
    assert!(!playing(&app));
    assert_eq!(counter(&mut app), format!("{end} / {}", moves_of(&app)));
    assert_eq!(app.world().get::<SliderValue>(slider).map(|v| v.0), Some(end as f32));
}

#[test]
fn a_click_on_the_track_goes_there_and_pauses() {
    let dir = TempDir::new("replay-track");
    let mut app = picked(&dir);
    send(&mut app, UiCommand::TogglePlaying);
    updates(&mut app, 2);
    let slider = one::<ReplaySlider>(&mut app);
    let track = rect(&app, slider);
    let spot = Vec2::new(track.center().x, track.center().y);
    click(&mut app, spot);
    updates(&mut app, 3);
    let (k, end) = (at(&app), fits(&app));
    assert!(k > end / 4 && k < end * 3 / 4, "the middle of the track is near the middle: {k} of {end}");
    assert!(!playing(&app));
    assert_eq!(one::<ReplaySlider>(&mut app), slider);
}

#[test]
fn the_bar_leaves_with_the_replay() {
    let dir = TempDir::new("replay-bar-leaves");
    let mut app = picked(&dir);
    assert_eq!(count::<ReplayBar>(&mut app), 1);
    assert_eq!(count::<ReplayChip>(&mut app), 1);
    let spot = rect_of::<CloseReplayButton>(&mut app).center();
    click(&mut app, spot);
    updates(&mut app, 3);
    assert_eq!(screen(&app), Screen::PastGames, "Close leads back to the list the replay came from");
    assert_eq!(count::<ReplayBar>(&mut app), 0);
    // Opening one again brings one bar, and a game of play has none.
    let file = files(&dir_of(&app)).pop().expect("the game's file");
    send(&mut app, UiCommand::OpenReplay(file));
    updates(&mut app, 5);
    assert_eq!(count::<ReplayBar>(&mut app), 1);
    send(&mut app, UiCommand::BackToStart);
    updates(&mut app, 3);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 5);
    assert_eq!(count::<ReplayBar>(&mut app), 0);
    assert_eq!(count::<ReplayChip>(&mut app), 0);
}

#[test]
fn the_chip_sits_beside_the_turn_chip() {
    let dir = TempDir::new("replay-chip");
    let mut app = picked(&dir);
    let (chip, turn) = (one::<ReplayChip>(&mut app), one::<TurnChip>(&mut app));
    assert_eq!(texts_under(&mut app, chip), ["Replay"]);
    let (c, t) = (rect(&app, chip), rect(&app, turn));
    assert!(c.min.x >= t.max.x - 0.5 && (c.center().y - t.center().y).abs() < 20.0, "{c:?} {t:?}");
}

#[test]
fn a_short_replay_shows_its_note() {
    let dir = TempDir::new("replay-short");
    let mut app = picked(&dir);
    let moves = moves_of(&app);
    assert_eq!(count::<OlderRulesNote>(&mut app), 0, "no note on a whole game");
    open_short_copy(&mut app);
    assert_eq!(fits(&app), 40);
    let note = one::<OlderRulesNote>(&mut app);
    assert_eq!(
        app.world().get::<Text>(note).expect("the note's words").0,
        "From move 41 this game was played under older rules."
    );
    let slider = one::<ReplaySlider>(&mut app);
    assert_eq!(app.world().get::<SliderRange>(slider).map(|r| r.end()), Some(40.0));
    let spot = transport(&mut app, Transport::Last);
    click(&mut app, spot);
    updates(&mut app, 3);
    assert_eq!(at(&app), 40);
    assert_eq!(counter(&mut app), format!("40 / {moves}"));
}

#[test]
fn the_game_is_over_here() {
    let dir = TempDir::new("replay-over");
    // A game the engine ends, played with random picks in a logic app.
    let mut game = app(&dir.0);
    let setup = setup(&game, First::Me, 3);
    send(&mut game, UiCommand::Start(setup));
    game.update();
    play_mut(&mut game).speed = BotSpeed::Fast;
    let mut rng = optcg_core::rng::Rng::new(7);
    for _ in 0..40_000 {
        if matches!(play(&game).session.waiting(), Waiting::Over(_)) {
            break;
        }
        update_choosing(&mut game, &mut rng);
    }
    assert!(matches!(play(&game).session.waiting(), Waiting::Over(_)), "the game ends");
    let file = files(&dir.0).pop().expect("the game's file");
    let mut app = layout_app(&dir.0);
    pickable(&mut app);
    send(&mut app, UiCommand::OpenReplay(file));
    updates(&mut app, 5);
    assert_eq!(fits(&app), moves_of(&app), "it replays to its end");
    const WORDS: &str = "The game is over here. Step back to play on.";
    // Part way through, the game goes on.
    assert_eq!(count::<PlayFromHereButton>(&mut app), 1);
    assert!(!bar_texts(&mut app).iter().any(|t| t == WORDS));
    send(&mut app, UiCommand::ReplayTo(10_000));
    updates(&mut app, 5);
    assert_eq!(count::<PlayFromHereButton>(&mut app), 0);
    assert!(bar_texts(&mut app).iter().any(|t| t == WORDS), "{:?}", bar_texts(&mut app));
    assert_eq!(count::<CloseReplayButton>(&mut app), 1, "Close stays");
    let last = fits(&app) - 1;
    send(&mut app, UiCommand::ReplayTo(last));
    updates(&mut app, 5);
    assert_eq!(count::<PlayFromHereButton>(&mut app), 1, "one move back it goes on");
}

#[test]
fn the_bar_has_a_switch_and_a_flag_notice() {
    let dir = TempDir::new("replay-switch");
    let mut app = picked(&dir);
    assert!(bar_texts(&mut app).iter().any(|t| t == "Show everything"));
    assert!(bar_texts(&mut app).iter().any(|t| t == "Play from here"));
    assert!(bar_texts(&mut app).iter().any(|t| t == "Close"));
    assert!(!bar_texts(&mut app).iter().any(|t| t.starts_with("Flag saved")));
    assert!(!play(&app).show_all);
    let switch = {
        let mut q = app.world_mut().query::<(Entity, &Text)>();
        let found: Vec<(Entity, String)> = q.iter(app.world()).map(|(e, t)| (e, t.0.clone())).collect();
        found.into_iter().find(|(_, t)| t == "Show everything").expect("the switch").0
    };
    let parent = app.world().get::<ChildOf>(switch).expect("a button's label").parent();
    let spot = rect(&app, parent).center();
    click(&mut app, spot);
    updates(&mut app, 5);
    assert!(play(&app).show_all, "the switch turns Show everything on");
    play_mut(&mut app).replay.as_mut().expect("a replay").notice =
        Some("Flag saved in a new game file: x.json".to_owned());
    updates(&mut app, 3);
    assert!(bar_texts(&mut app).iter().any(|t| t == "Flag saved in a new game file: x.json"));
}

#[test]
fn a_click_on_pause_survives_moves_going_by() {
    let dir = TempDir::new("replay-pause");
    let mut app = picked(&dir);
    play_mut(&mut app).replay.as_mut().expect("a replay").speed = BotSpeed::Fast;
    send(&mut app, UiCommand::ReplayTo(10));
    send(&mut app, UiCommand::TogglePlaying);
    updates(&mut app, 3);
    assert!(playing(&app));
    let button = |app: &mut App| {
        let mut q = app.world_mut().query::<(Entity, &TransportButton)>();
        q.iter(app.world()).find(|(_, t)| t.0 == Transport::PlayPause).expect("Pause").0
    };
    let (pause, spot) = (button(&mut app), transport(&mut app, Transport::PlayPause));
    mouse(&mut app, spot, PointerAction::Move { delta: Vec2::ZERO });
    mouse(&mut app, spot, PointerAction::Press(PointerButton::Primary));
    let before = at(&app);
    updates(&mut app, 8);
    assert!(at(&app) > before, "moves went by while the button was held");
    assert_eq!(button(&mut app), pause, "the same button after the moves");
    mouse(&mut app, spot, PointerAction::Release(PointerButton::Primary));
    updates(&mut app, 3);
    assert!(!playing(&app), "the click paused the replay");
}

#[test]
fn the_other_buttons_last_across_moves_too() {
    let dir = TempDir::new("replay-lasting");
    let mut app = picked(&dir);
    let (close, slider) = (one::<CloseReplayButton>(&mut app), one::<ReplaySlider>(&mut app));
    let counter_entity = one::<MoveCounter>(&mut app);
    for k in [1, 2, 3] {
        send(&mut app, UiCommand::ReplayTo(k));
        updates(&mut app, 3);
    }
    assert_eq!(one::<CloseReplayButton>(&mut app), close);
    assert_eq!(one::<ReplaySlider>(&mut app), slider);
    assert_eq!(one::<MoveCounter>(&mut app), counter_entity);
    assert_eq!(counter(&mut app), format!("3 / {}", moves_of(&app)));
}

// ---- Play from here, and flagging in a replay (ruling R68) ----

fn old_name(app: &App) -> String {
    play(app)
        .replay
        .as_ref()
        .expect("a replay")
        .replay
        .playtest()
        .file_name()
}

fn load(path: &Path) -> optcg_play::playtest::Playtest {
    optcg_play::playtest::Playtest::load(path).expect("the file loads")
}

/// The files in `dir` besides `old`.
fn new_files(dir: &Path, old: &str) -> Vec<PathBuf> {
    files(dir)
        .into_iter()
        .filter(|p| p.file_name().is_some_and(|n| n != old))
        .collect()
}

#[test]
fn play_from_here_plays_on() {
    let dir = TempDir::new("replay-play-on");
    let mut app = replay_in(app(&dir.0), |p| p.speed = BotSpeed::Fast);
    let old = old_name(&app);
    send(&mut app, UiCommand::ReplayTo(30));
    send(&mut app, UiCommand::ToggleTools);
    send(&mut app, UiCommand::ToggleLog);
    send(&mut app, UiCommand::ToggleLogDetail);
    send(&mut app, UiCommand::ToggleShowAll);
    updates(&mut app, 2);
    assert!(play(&app).replay.as_ref().is_some_and(|r| r.at == 30));
    assert!(play(&app).show_all);
    send(&mut app, UiCommand::PlayFromHere);
    updates(&mut app, 2);
    assert!(!play(&app).replaying());
    assert_eq!(screen(&app), Screen::Playing);
    assert_eq!(serial(&app), 30);
    let made = new_files(&dir.0, &old);
    assert_eq!(made.len(), 1, "one new file: {made:?}");
    let copy = load(&made[0]);
    assert_eq!(
        copy.copied_from,
        Some(optcg_play::playtest::CopiedFrom { file: old.clone(), at: 30, flag: false })
    );
    assert!(copy.result.is_none());
    let p = play(&app);
    assert!(p.tools_open && p.log_open, "the panels carry over");
    assert!(!p.simple_log, "the log mode carries over");
    assert!(!p.show_all, "Show everything goes off");
    assert_eq!(p.speed, BotSpeed::Fast, "the bot's speed is the game's before the replay");
    assert!(p.reading.is_none() && p.selected.is_none() && p.trash.is_none());
    assert_eq!(count::<ReplayBar>(&mut app), 0);
    assert!(app.world().resource::<optcg_app::SaveProblem>().0.is_none());
}

#[test]
fn play_from_here_lets_the_bot_move_on() {
    let dir = TempDir::new("replay-bot-on");
    let mut app = replay_in(app(&dir.0), |p| p.speed = BotSpeed::Normal);
    // A move where the bot is to move.
    let k = (1..fits(&app))
        .find(|&k| {
            let r = &play(&app).replay.as_ref().expect("a replay").replay;
            r.can_play_from(k) && matches!(r.at(k).waiting(), Waiting::Bot)
        })
        .expect("the bot is to move somewhere");
    send(&mut app, UiCommand::ReplayTo(k));
    app.update();
    send(&mut app, UiCommand::PlayFromHere);
    app.update();
    app.update();
    let at_start = serial(&app);
    assert_eq!(at_start as usize, k);
    assert!(matches!(play(&app).session.waiting(), Waiting::Bot));
    // Not at once: after the bot's delay.
    updates(&mut app, 40);
    assert!(serial(&app) > at_start, "the bot plays on");
}

#[test]
fn play_from_a_conceded_end_plays_on() {
    let dir = TempDir::new("replay-conceded");
    let mut game = started(&dir.0, First::Me, 3, BotSpeed::Fast);
    let mut rng = optcg_core::rng::Rng::new(7);
    for _ in 0..20_000 {
        if serial(&game) >= 12 {
            break;
        }
        update_choosing(&mut game, &mut rng);
    }
    send(&mut game, UiCommand::Concede);
    game.update();
    assert!(matches!(play(&game).session.waiting(), Waiting::Over(_)));
    let file = files(&dir.0).pop().expect("the game's file");
    send(&mut game, UiCommand::BackToStart);
    updates(&mut game, 2);
    send(&mut game, UiCommand::OpenReplay(file));
    updates(&mut game, 2);
    send(&mut game, UiCommand::ReplayTo(10_000));
    updates(&mut game, 2);
    let end = at(&game);
    assert!(play(&game).replay.as_ref().expect("a replay").replay.can_play_from(end));
    let old = old_name(&game);
    send(&mut game, UiCommand::PlayFromHere);
    updates(&mut game, 2);
    assert!(!play(&game).replaying());
    assert!(!matches!(play(&game).session.waiting(), Waiting::Over(_)), "a live game");
    assert_eq!(serial(&game) as usize, end);
    assert_eq!(new_files(&dir.0, &old).len(), 1);
}

#[test]
fn a_flag_in_a_replay_makes_a_copy() {
    let dir = TempDir::new("replay-flag");
    let mut app = replay_in(layout_app(&dir.0), |_| {});
    let old = old_name(&app);
    let old_path = dir.0.join(&old);
    send(&mut app, UiCommand::ReplayTo(20));
    send(&mut app, UiCommand::OpenFlag);
    app.update();
    assert!(play(&app).flag_open);
    send(&mut app, UiCommand::SaveFlag("odd".into()));
    updates(&mut app, 2);
    let made = new_files(&dir.0, &old);
    assert_eq!(made.len(), 1, "one new file: {made:?}");
    let copy = load(&made[0]);
    assert_eq!(copy.flags.len(), 1);
    assert_eq!(copy.flags[0].decision, 20);
    assert_eq!(copy.flags[0].note, "odd");
    assert_eq!(
        copy.copied_from,
        Some(optcg_play::playtest::CopiedFrom { file: old.clone(), at: 20, flag: true })
    );
    assert_eq!(copy.log.last().map(String::as_str), Some("Flag 1 saved at move 20."));
    let name = made[0].file_name().expect("a name").to_string_lossy().into_owned();
    let p = play(&app);
    assert!(!p.flag_open, "the dialog closes");
    assert!(p.replaying());
    assert_eq!(at(&app), 20);
    assert_eq!(
        p.replay.as_ref().and_then(|r| r.notice.clone()),
        Some(format!("Flag saved in a new game file: {name}"))
    );
    let db = app.world().resource::<Library>().db.clone();
    assert!(optcg_play::cases::moment_at(db, &copy, 20).is_ok());
    assert_eq!(optcg_play::playtest::latest_unfinished(&dir.0), Some(old_path));
    // The notice is drawn in the bar.
    updates(&mut app, 2);
    let words = format!("Flag saved in a new game file: {name}");
    assert!(
        bar_texts(&mut app).iter().any(|t| t == &words),
        "the bar says: {:?}",
        bar_texts(&mut app)
    );
}

#[test]
fn two_forks_in_one_second_get_two_files() {
    let dir = TempDir::new("replay-two-forks");
    let mut app = replay_in(app(&dir.0), |_| {});
    let old = old_name(&app);
    send(&mut app, UiCommand::ReplayTo(20));
    updates(&mut app, 2);
    for note in ["one", "two"] {
        send(&mut app, UiCommand::OpenFlag);
        app.update();
        send(&mut app, UiCommand::SaveFlag(note.into()));
        updates(&mut app, 2);
    }
    let made = new_files(&dir.0, &old);
    assert_eq!(made.len(), 2, "two new files: {made:?}");
    let mut notes: Vec<String> = made.iter().map(|p| load(p).flags[0].note.clone()).collect();
    notes.sort();
    assert_eq!(notes, ["one", "two"]);
}

#[test]
fn forks_leave_the_old_file_as_it_was() {
    let dir = TempDir::new("replay-old-file");
    let mut app = replay_in(app(&dir.0), |_| {});
    let old = old_name(&app);
    let path = dir.0.join(&old);
    let bytes = std::fs::read(&path).expect("the old file");
    let modified = std::fs::metadata(&path).and_then(|m| m.modified()).expect("a time");
    send(&mut app, UiCommand::ReplayTo(20));
    send(&mut app, UiCommand::OpenFlag);
    app.update();
    send(&mut app, UiCommand::SaveFlag("odd".into()));
    updates(&mut app, 2);
    send(&mut app, UiCommand::ReplayTo(30));
    app.update();
    send(&mut app, UiCommand::PlayFromHere);
    updates(&mut app, 3);
    assert_eq!(new_files(&dir.0, &old).len(), 2);
    assert_eq!(std::fs::read(&path).expect("the old file"), bytes);
    assert_eq!(
        std::fs::metadata(&path).and_then(|m| m.modified()).expect("a time"),
        modified
    );
}

/// The cards drawn in the window now, each with its uid, its outline and whether it is faded.
fn window_look(app: &mut App) -> Vec<(optcg_core::Uid, Entity, f32, Color, bool)> {
    let list = one::<PopUpCards>(app);
    let mut q = app
        .world_mut()
        .query::<(Entity, &optcg_app::CardNode, &Outline, Has<optcg_app::Faded>)>();
    let found: Vec<_> = q
        .iter(app.world())
        .filter(|(e, ..)| under(app, *e, list))
        .filter_map(|(e, c, o, faded)| {
            let width = match o.width {
                Val::Px(w) => w,
                _ => 0.0,
            };
            c.uid.map(|uid| (uid, e, width, o.color, faded))
        })
        .collect();
    found
}

/// The window's cards look as in play: the offered ones outlined, the rest faded; and a click on
/// one only reads it. `some_not_offered` says the window must also hold a card that isn't.
fn assert_window_looks_as_in_play(app: &mut App, offered: &[optcg_core::Uid], some_not_offered: bool) {
    use optcg_app::style::ACTIONABLE;
    assert!(!offered.is_empty(), "the window offers cards");
    let cards = window_look(app);
    let others = cards.iter().filter(|c| !offered.contains(&c.0)).count();
    assert!(!some_not_offered || others > 0, "some card is not offered");
    for (uid, _, width, color, faded) in &cards {
        if offered.contains(uid) {
            assert!(*width > 0.0 && *color == ACTIONABLE, "{uid:?} is outlined");
            assert!(!faded, "{uid:?} is not faded");
        } else {
            assert!(*faded, "{uid:?} is faded");
            assert!(*width == 0.0, "{uid:?} has no outline");
        }
    }
    let serial_before = serial(app);
    // The window is drawn again after the reader closes, so each card is found again.
    let mut uids = vec![cards.iter().find(|c| offered.contains(&c.0)).expect("an offered card").0];
    uids.extend(cards.iter().find(|c| !offered.contains(&c.0)).map(|c| c.0));
    for uid in uids {
        let target = window_look(app).iter().find(|c| c.0 == uid).expect("the card is drawn").1;
        app.world_mut().trigger(bevy::ui_widgets::Activate { entity: target });
        updates(app, 3);
        assert!(play(app).reading.is_some(), "the click on {uid:?} opened the reader");
        assert!(play(app).picked().is_empty(), "and picked nothing");
        assert!(play(app).selected.is_none(), "and opened no menu");
        assert_eq!(serial(app), serial_before);
        send(app, UiCommand::CloseReader);
        updates(app, 2);
        assert_eq!(window_look(app).len(), cards.len());
    }
}

#[test]
fn my_window_in_a_replay_is_outlined_and_faded_and_only_reads() {
    let dir = TempDir::new("replay-look-mine");
    let mut app = replay_in(layout_app(&dir.0), |_| {});
    to_my_search(&mut app);
    let offered = play(&app).session.board(false).popup.and_then(|p| p.take).expect("a take").offered;
    assert_window_looks_as_in_play(&mut app, &offered, true);
}

#[test]
fn the_bots_window_in_a_replay_is_outlined_and_faded_and_only_reads() {
    let dir = TempDir::new("replay-look-bots");
    let mut app = replay_in(layout_app(&dir.0), |_| {});
    let end = fits(&app);
    let k = (0..=end)
        .find(|&k| {
            let board = play(&app).replay.as_ref().expect("a replay").replay.at(k).board(true);
            !board.my_decision
                && board.popup.as_ref().is_some_and(|p| {
                    p.take.as_ref().is_some_and(|t| !t.offered.is_empty())
                })
        })
        .expect("a bot window that offers cards");
    send(&mut app, UiCommand::ToggleShowAll);
    send(&mut app, UiCommand::ReplayTo(k));
    updates(&mut app, 3);
    let offered = play(&app)
        .session
        .board(true)
        .popup
        .and_then(|p| p.take)
        .expect("a take")
        .offered;
    assert_window_looks_as_in_play(&mut app, &offered, false);
}
