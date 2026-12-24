//! The right part's panel: the question at its top, the card I clicked, the log or Tools, and the
//! buttons at its foot.

mod common;

use bevy::prelude::*;
use common::*;
use optcg_app::{
    Banner, BannerCard, CardNode, CardPanel, ConcedeButton, DonPicker, EndTurnButton, HiddenLists, LogLineNode, LogList,
    LogSection, NotSavedChip, OptionButton, PanelPicture, PromptButtons, SaveProblem, SeedLine, ToolsButton, ToolsPanel,
    UiCommand,
};
use optcg_core::rng::Rng;
use optcg_core::Seat;
use optcg_play::session::{First, Waiting};

const SMALL: UVec2 = UVec2::new(1280, 800);
const LARGE: UVec2 = UVec2::new(1600, 1000);

fn started(dir: &std::path::Path, size: UVec2) -> App {
    let mut app = layout_app_sized(dir, size);
    pickable(&mut app);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 4);
    app
}

fn texts_under(app: &mut App, root: Entity) -> Vec<String> {
    let mut q = app.world_mut().query::<(Entity, &Text)>();
    q.iter(app.world())
        .filter(|(e, _)| under(app, *e, root))
        .map(|(_, t)| t.0.clone())
        .collect()
}

fn all<C: Component>(app: &mut App) -> Vec<Entity> {
    let mut q = app.world_mut().query_filtered::<Entity, With<C>>();
    q.iter(app.world()).collect()
}

fn display_of(app: &App, e: Entity) -> Display {
    app.world().get::<Node>(e).expect("a node").display
}

/// A click at the middle of `target`, on a point of it that the mouse reaches.
fn click_on(app: &mut App, target: Entity) {
    let r = rect(app, target);
    let (c, half) = (r.center(), r.half_size());
    let at = (-4..=4)
        .flat_map(|y| (-4..=4).map(move |x| Vec2::new(x as f32, y as f32) / 4.5))
        .map(|f| c + half * f)
        .find(|&at| reaches(app, at, target))
        .unwrap_or_else(|| panic!("the mouse reaches {target:?} at {r:?}"));
    click_at(app, at);
    updates(app, 3);
}

/// The question lies in the same place through whole games, at both sizes, whatever it says. It
/// is in the panel, at the top of the right part under the AI's hand.
#[test]
fn the_question_never_moves() {
    let dir = TempDir::new("panel-question");
    for size in [SMALL, LARGE] {
        for seed in [1u64, 2] {
            let mut app = started(&dir.0, size);
            let first = rect_of::<Banner>(&mut app);
            let mut rng = Rng::new(seed);
            let mut asked = 0;
            for step in 0..260 {
                update_choosing(&mut app, &mut rng);
                if step % 3 == 0 {
                    assert_eq!(rect_of::<Banner>(&mut app), first, "{size}, seed {seed}, step {step}: the question moved");
                    asked += 1;
                }
                if matches!(play(&app).session.waiting(), Waiting::Over(_)) {
                    break;
                }
            }
            assert!(asked > 20, "{asked} checks");
            let right = rect_of::<optcg_app::RightPart>(&mut app);
            assert!(first.min.x >= right.min.x && first.max.x <= right.max.x, "{size}: the question is in the right part");
        }
    }
}

/// Its buttons stay in reach: each begins inside the question's box, and the box scrolls when its
/// words and buttons are more than it holds.
#[test]
fn the_questions_buttons_are_in_reach() {
    let dir = TempDir::new("panel-buttons");
    for size in [SMALL, LARGE] {
        let mut app = started(&dir.0, size);
        let mut rng = Rng::new(3);
        let mut seen = 0;
        for _ in 0..200 {
            update_choosing(&mut app, &mut rng);
            let banner = rect_of::<Banner>(&mut app);
            for row in all::<PromptButtons>(&mut app) {
                let r = rect(&app, row);
                assert!(r.min.x >= banner.min.x - 1.0 && r.min.y >= banner.min.y - 1.0 && r.min.y < banner.max.y, "{size}: a button row {r:?} starts in the question {banner:?}");
                seen += 1;
            }
            if matches!(play(&app).session.waiting(), Waiting::Over(_)) {
                break;
            }
        }
        assert!(seen > 3, "{seen} rows of buttons");
        let scroll = one::<optcg_app::BannerScroll>(&mut app);
        assert_eq!(app.world().get::<Node>(scroll).expect("node").overflow.y, OverflowAxis::Scroll);
    }
}

/// A click on a card of mine shows it in the panel, 120×168 at 1280×800, with its moves under it
/// in today's order, Give DON!! with its − and +, and at least three log lines stay in view.
#[test]
fn a_clicked_card_shows_with_its_moves() {
    let dir = TempDir::new("panel-card");
    for (size, picture) in [(SMALL, (120.0, 168.0)), (LARGE, (150.0, 210.0))] {
        let mut app = started(&dir.0, size);
        put_in_position(&mut app, |s| {
            s.field(Seat::P0, &[ACT_CHARACTER])
                .hand(Seat::P0, &[FILLER, ACT_CHARACTER])
                .don(Seat::P0, 5, 0, 5)
        });
        // The log has lines to show.
        let mut rng = Rng::new(5);
        for _ in 0..8 {
            if play(&app).session.waiting() == Waiting::Me {
                break;
            }
            update_choosing(&mut app, &mut rng);
        }
        let board = play(&app).session.board(false);
        let leader = board.me.leader.uid.expect("a uid");
        let card = {
            let mut q = app.world_mut().query::<(Entity, &CardNode)>();
            q.iter(app.world()).find(|(_, n)| n.uid == Some(leader)).map(|(e, _)| e).expect("the Leader's box")
        };
        click_on(&mut app, card);
        assert_eq!(play(&app).selected, Some(leader));
        let panel = one::<CardPanel>(&mut app);
        let pic = rect_of::<PanelPicture>(&mut app);
        assert!((pic.width() - picture.0).abs() <= 1.0 && (pic.height() - picture.1).abs() <= 1.0, "{size}: the picture is {}×{}", pic.width(), pic.height());
        let words = texts_under(&mut app, panel);
        assert!(words.iter().any(|w| w.starts_with("Give ") && w.ends_with("DON!!")), "{size}: Give DON!!, saw {words:?}");
        assert!(!words.iter().any(|w| w == "Attack"), "{size}: no Attack button: {words:?}");
        assert!(words.iter().any(|w| w == "Read card"));
        assert_eq!(all::<DonPicker>(&mut app).len(), 1, "{size}: one picker");
        let y_of = |app: &mut App, word: &str| {
            let mut q = app.world_mut().query::<(Entity, &Text)>();
            let e = q
                .iter(app.world())
                .find(|(e, t)| t.0.starts_with(word) && under(app, *e, panel))
                .map(|(e, _)| e)
                .unwrap_or_else(|| panic!("{word} in the panel"));
            rect(app, e).min.y
        };
        assert!(y_of(&mut app, "Give") < y_of(&mut app, "Read card"), "{size}: the moves, then Read card");
        assert!(y_of(&mut app, "Give") > pic.max.y - 1.0, "{size}: the moves are under the picture");
        // At least three lines of the log stay in view under it.
        let list = rect_of::<LogList>(&mut app);
        let right = rect_of::<optcg_app::RightPart>(&mut app);
        assert!(panel_in(&mut app, &right), "{size}: the panel is in the right part");
        let lines: Vec<Entity> = all::<LogLineNode>(&mut app);
        let visible = lines
            .iter()
            .filter(|e| {
                let r = rect(&app, **e);
                r.min.y >= list.min.y - 0.5 && r.max.y <= list.max.y + 0.5
            })
            .count();
        assert!(visible >= 3 || lines.len() < 3, "{size}: {visible} of {} log lines in view with a card shown", lines.len());
    }
}

fn panel_in(app: &mut App, right: &Rect) -> bool {
    let panel = one::<CardPanel>(app);
    let r = rect(app, panel);
    r.min.x >= right.min.x && r.max.x <= right.max.x + 0.5 && r.max.y <= right.max.y
}

/// Every face-up card can be shown: the AI's, one without moves, in the AI's turn and in a
/// replay. A face-down card shows nothing. Read card and a right click read it large.
#[test]
fn every_face_up_card_can_be_shown() {
    let dir = TempDir::new("panel-shown");
    let mut app = started(&dir.0, SMALL);
    put_in_position(&mut app, |s| {
        s.field(Seat::P0, &[FILLER]).field(Seat::P1, &[FILLER, FILLER]).hand(Seat::P1, &[FILLER; 4])
    });
    let board = play(&app).session.board(false);
    let theirs = board.opp.characters[0].uid.expect("a uid");
    let card = {
        let mut q = app.world_mut().query::<(Entity, &CardNode)>();
        q.iter(app.world()).find(|(_, n)| n.uid == Some(theirs)).map(|(e, _)| e).expect("its Character's box")
    };
    click_on(&mut app, card);
    assert_eq!(play(&app).selected, Some(theirs), "the AI's card is selected");
    let panel = one::<CardPanel>(&mut app);
    assert!(all::<OptionButton>(&mut app).iter().all(|b| !under(&app, *b, panel)), "it has no moves");
    assert!(texts_under(&mut app, panel).iter().any(|w| w == "Read card"));
    // Read card opens the reader.
    let read = {
        let mut q = app.world_mut().query::<(Entity, &Text)>();
        q.iter(app.world()).find(|(e, t)| t.0 == "Read card" && under(&app, *e, panel)).map(|(e, _)| e).expect("Read card")
    };
    click_on(&mut app, read);
    assert!(play(&app).reading.is_some(), "Read card opens the card large");
    send(&mut app, UiCommand::CloseReader);
    updates(&mut app, 2);

    // A back shows nothing.
    send(&mut app, UiCommand::Deselect);
    updates(&mut app, 2);
    let back = one_back(&mut app);
    click_on(&mut app, back);
    assert_eq!(all::<CardPanel>(&mut app).len(), 0, "a face-down card shows nothing");
    assert!(play(&app).selected.is_none() && play(&app).shown.is_none());

    // In the AI's turn the card can still be shown.
    let end = play(&app).session.options().iter().position(|o| o.action == optcg_core::Action::EndTurn).expect("End turn");
    let serial = serial(&app);
    send(&mut app, UiCommand::Choose { serial, index: end });
    updates(&mut app, 3);
    assert_eq!(play(&app).session.waiting(), Waiting::Bot, "the AI plays");
    let board = play(&app).session.board(false);
    let mine = board.me.leader.uid.expect("a uid");
    let leader = {
        let mut q = app.world_mut().query::<(Entity, &CardNode)>();
        q.iter(app.world()).find(|(_, n)| n.uid == Some(mine)).map(|(e, _)| e).expect("my Leader's box")
    };
    click_on(&mut app, leader);
    assert_eq!(play(&app).selected, Some(mine), "my card is shown while the AI plays");
    assert_eq!(all::<CardPanel>(&mut app).len(), 1);
}

fn one_back(app: &mut App) -> Entity {
    let backs = all::<optcg_app::CardBack>(app);
    *backs.first().expect("a back")
}

/// In a replay a click on any face-up card shows it, with nothing to press.
#[test]
fn a_replay_shows_cards_too() {
    let dir = TempDir::new("panel-replay");
    let layout = layout_app_sized(&dir.0, SMALL);
    let mut app = replay_in(layout, |_| {});
    pickable(&mut app);
    send(&mut app, UiCommand::ReplayTo(30));
    updates(&mut app, 4);
    let board = play(&app).session.board(false);
    let uid = board.me.leader.uid.expect("a uid");
    let card = {
        let mut q = app.world_mut().query::<(Entity, &CardNode)>();
        q.iter(app.world()).find(|(_, n)| n.uid == Some(uid)).map(|(e, _)| e).expect("my Leader's box")
    };
    click_on(&mut app, card);
    assert_eq!(play(&app).selected, Some(uid), "a replay shows the card");
    let panel = one::<CardPanel>(&mut app);
    assert!(all::<OptionButton>(&mut app).iter().all(|b| !under(&app, *b, panel)));
}

/// Tools take the log's place in the panel and hold every tool of today and the seed to read. The
/// question stays where it is, and Esc closes Tools.
#[test]
fn tools_take_the_logs_place() {
    let dir = TempDir::new("panel-tools");
    for size in [SMALL, LARGE] {
        let mut app = started(&dir.0, size);
        app.add_systems(Update, optcg_app::keys);
        let (question, log) = (rect_of::<Banner>(&mut app), one::<LogSection>(&mut app));
        let log_rect = rect(&app, log);
        let tools = one::<ToolsPanel>(&mut app);
        assert_eq!(display_of(&app, tools), Display::None, "{size}: closed at first");
        send(&mut app, UiCommand::ToggleTools);
        updates(&mut app, 4);
        assert_eq!(display_of(&app, log), Display::None, "{size}: the log gives its place");
        assert_eq!(display_of(&app, tools), Display::Flex);
        let in_log_place = rect(&app, tools);
        assert!((in_log_place.min.y - log_rect.min.y).abs() <= 1.0 && (in_log_place.min.x - log_rect.min.x).abs() <= 1.0, "{size}: Tools lie where the log did");
        assert_eq!(rect_of::<Banner>(&mut app), question, "{size}: the question stays");
        let words = texts_under(&mut app, tools);
        for want in ["Show everything", "Play my only-choice moves", "AI speed: Normal", "Log: Simple", "Flag this moment", "Back to start"] {
            assert!(words.iter().any(|w| w == want), "{size}: {want:?} is among {words:?}");
        }
        let seed = one::<SeedLine>(&mut app);
        assert_eq!(app.world().get::<Text>(seed).expect("text").0, format!("Seed: {}", play(&app).setup.seed));
        assert!(!words.iter().any(|w| w.starts_with("Concede")), "Concede is at the foot");
        let button = one::<ToolsButton>(&mut app);
        assert!(rect(&app, button).min.y > rect(&app, tools).max.y - 1.0, "{size}: the Tools button is at the foot");
        // Esc closes it.
        app.world_mut().write_message(bevy::input::keyboard::KeyboardInput {
            key_code: KeyCode::Escape,
            logical_key: bevy::input::keyboard::Key::Escape,
            state: bevy::input::ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        updates(&mut app, 3);
        assert!(!play(&app).tools_open, "{size}: Esc closes Tools");
        assert_eq!(display_of(&app, log), Display::Flex);
    }
}

/// Concede asks twice: the first click turns it into "Concede? Click again", the second concedes.
/// The game's end is in the question, with Play again and Back to start.
#[test]
fn concede_asks_twice_and_the_end_is_in_the_question() {
    let dir = TempDir::new("panel-concede");
    let mut app = started(&dir.0, SMALL);
    let concede = one::<ConcedeButton>(&mut app);
    click_on(&mut app, concede);
    assert_eq!(play(&app).session.waiting(), Waiting::Me, "one click only asks");
    let words = all_texts(&mut app);
    assert!(words.iter().any(|w| w == "Concede? Click again"), "{words:?}");
    let again = {
        let mut q = app.world_mut().query::<(Entity, &Text)>();
        q.iter(app.world()).find(|(_, t)| t.0 == "Concede? Click again").map(|(e, _)| e).expect("the armed button")
    };
    click_on(&mut app, again);
    assert!(matches!(play(&app).session.waiting(), Waiting::Over(_)), "the second click concedes");
    let question = one::<Banner>(&mut app);
    let words = texts_under(&mut app, question);
    let result = match play(&app).session.waiting() {
        Waiting::Over(r) => r,
        _ => unreachable!(),
    };
    assert!(words.contains(&result), "the result {result:?} is in the question: {words:?}");
    assert!(words.iter().any(|w| w == "Play again") && words.iter().any(|w| w == "Back to start"), "{words:?}");
    assert!(all::<ConcedeButton>(&mut app).is_empty(), "no Concede after the end");
    assert!(all::<EndTurnButton>(&mut app).is_empty());
}

fn all_texts(app: &mut App) -> Vec<String> {
    let mut q = app.world_mut().query::<&Text>();
    q.iter(app.world()).map(|t| t.0.clone()).collect()
}

/// A failed save stands by the question, in its place and not under another part.
#[test]
fn not_saved_stands_by_the_question() {
    let dir = TempDir::new("panel-saved");
    let mut app = started(&dir.0, SMALL);
    assert!(all::<NotSavedChip>(&mut app).is_empty());
    app.world_mut().resource_mut::<SaveProblem>().0 = Some("Couldn't save this game: disk full".to_owned());
    play_mut(&mut app).dirty = true;
    updates(&mut app, 3);
    let chip = one::<NotSavedChip>(&mut app);
    let question = one::<Banner>(&mut app);
    assert!(under(&app, chip, question), "the chip is in the question");
    let r = rect(&app, chip);
    let q = rect(&app, question);
    assert!(r.min.y >= q.min.y - 1.0 && r.min.y < q.max.y, "{r:?} is in {q:?}");
    assert!(texts_under(&mut app, question).iter().any(|t| t.contains("disk full")), "it says why");
}

/// With Show everything on, Hidden cards lie over the log, in the panel.
#[test]
fn hidden_cards_list_over_the_log() {
    let dir = TempDir::new("panel-hidden");
    let mut app = started(&dir.0, SMALL);
    let lists = one::<HiddenLists>(&mut app);
    assert_eq!(display_of(&app, lists), Display::None, "none while Show everything is off");
    send(&mut app, UiCommand::ToggleShowAll);
    updates(&mut app, 3);
    assert_eq!(display_of(&app, lists), Display::Flex);
    let log = rect_of::<LogSection>(&mut app);
    let list = rect(&app, lists);
    assert!(list.max.y <= log.min.y + 1.0, "the lists are over the log");
    assert!(texts_under(&mut app, lists).iter().any(|t| t == "Hidden cards"));
    assert!(texts_under(&mut app, lists).iter().any(|t| t.starts_with("The AI's deck")), "AI, not Bot");
}

/// The cards an effect only shows me lie small under the question; the card whose effect resolves
/// is in the panel while no card is clicked.
#[test]
fn the_resolving_card_shows_when_none_is_clicked() {
    let dir = TempDir::new("panel-resolving");
    let mut app = layout_app_sized(&dir.0, SMALL);
    pickable(&mut app);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 3);
    put_at_rocks_reveal(&mut app);
    updates(&mut app, 3);
    let board = play(&app).session.board(false);
    let resolving = board.resolving.clone().expect("Rocks' effect resolves");
    let tray = board.tray.clone().expect("the revealed card is shown to me");
    assert!(play(&app).selected.is_none());
    let panel = one::<CardPanel>(&mut app);
    assert!(texts_under(&mut app, panel).contains(&resolving.name), "the resolving card is in the panel");
    let small = all::<BannerCard>(&mut app);
    assert_eq!(small.len(), tray.cards.len(), "the revealed cards lie small under the question");
    let question = one::<Banner>(&mut app);
    assert!(small.iter().all(|c| under(&app, *c, question)));
    // A click on a card replaces it in the panel.
    let uid = board.me.leader.uid.expect("a uid");
    send(&mut app, UiCommand::Select(uid));
    updates(&mut app, 3);
    assert_eq!(all::<CardPanel>(&mut app).len(), 1);
}

/// While a Character must make room, the question names the card being played.
#[test]
fn a_question_asks_for_room_by_name() {
    let dir = TempDir::new("panel-room");
    let mut app = started(&dir.0, SMALL);
    put_in_position(&mut app, |s| {
        s.turn(5, Seat::P0).field(Seat::P0, &[FILLER; 5]).hand(Seat::P0, &["OP17-046"]).don(Seat::P0, 10, 0, 0)
    });
    let play_it = play(&app).session.options().iter().find(|o| matches!(o.action, optcg_core::Action::Deploy(_))).expect("Play").index;
    let serial = serial(&app);
    send(&mut app, UiCommand::Choose { serial, index: play_it });
    updates(&mut app, 4);
    let name = play(&app).session.board(false).me.hand[0].name.clone();
    let question = one::<Banner>(&mut app);
    let words = texts_under(&mut app, question);
    assert!(words.iter().any(|w| w.contains("make room for") && w.contains(&name)), "{words:?}");
}
