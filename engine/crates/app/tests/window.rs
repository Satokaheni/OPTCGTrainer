//! Choosing, searching and putting back happen in a window over the board: as big as its cards need,
//! centered over the middle of the mats, with the left part (the labels and my hand) and the right
//! part in view around it.

mod common;

use bevy::prelude::*;
use common::*;
use optcg_app::{CardNode, LeftPart, Mats, MyHand, PlayerLabel, PopUpWindow, RightPart, UiCommand, Whose};
use optcg_play::session::First;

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

fn install(app: &mut App, session: optcg_play::session::Session) {
    play_mut(app).session = session;
    play_mut(app).dirty = true;
    updates(app, 4);
}

type Make = fn(&mut App);

fn kinds() -> Vec<(&'static str, Make)> {
    vec![
        ("a search of the deck", |app| mr3_search(app, 3, CROSS_GUILD_TOP)),
        ("a put-back", |app| {
            let s = put_back_session(app);
            install(app, s);
        }),
        ("a choice from the trash", |app| pink_trash_pick(app, &[PURPLE_EVENT, GREEN_EVENT])),
        ("looking through a trash", |app| {
            put_in_position(app, |s| s.trash(optcg_core::Seat::P0, &[PURPLE_EVENT, GREEN_EVENT, PINK]));
            send(app, UiCommand::ShowTrash(Some(Whose::Mine)));
            updates(app, 3);
        }),
        ("a [Trigger]", put_at_trigger),
    ]
}

/// What each window is: over the middle of the mats, inside the table, not over my hand or the
/// labels, smaller than the mats, with every card of its cards inside it.
#[test]
fn a_window_is_a_small_panel_over_the_middle_of_the_board() {
    let dir = TempDir::new("window-middle");
    for size in [SMALL, LARGE] {
        for (what, make) in kinds() {
            let mut app = started(&dir.0, size);
            make(&mut app);
            let window = one::<PopUpWindow>(&mut app);
            let w = rect(&app, window);
            let mats = rect_of::<Mats>(&mut app);
            let left = rect_of::<LeftPart>(&mut app);
            let right = rect_of::<RightPart>(&mut app);
            assert!(w.min.x >= left.max.x - 0.5 && w.max.x <= right.min.x + 0.5, "{size} {what}: beside the parts {left:?} {right:?}, not over them: {w:?}");
            assert!(w.min.y >= 0.0 && w.max.y <= size.y as f32, "{size} {what}: in the window");
            assert!((w.center().x - mats.center().x).abs() <= 2.0, "{size} {what}: centered across the mats: {w:?} {mats:?}");
            assert!((w.center().y - mats.center().y).abs() <= 2.0, "{size} {what}: centered down the mats: {w:?} {mats:?}");
            assert!(w.width() < mats.width() + 1.0 && w.height() < mats.height(), "{size} {what}: smaller than the mats");
            let hand = rect_of::<MyHand>(&mut app);
            assert!(w.intersect(hand).is_empty(), "{size} {what}: my hand stays in view: {w:?} {hand:?}");
            let mut q = app.world_mut().query::<(Entity, &PlayerLabel)>();
            let labels: Vec<Entity> = q.iter(app.world()).map(|(e, _)| e).collect();
            for label in labels {
                assert!(w.intersect(rect(&app, label)).is_empty(), "{size} {what}: a label stays in view");
                assert_ne!(app.world().get::<Visibility>(label), Some(&Visibility::Hidden), "{size} {what}: a label shows");
            }
            let mut cards = app.world_mut().query::<(Entity, &CardNode)>();
            let inside: Vec<Entity> = cards.iter(app.world()).map(|(e, _)| e).filter(|&e| under(&app, e, window)).collect();
            assert!(!inside.is_empty(), "{size} {what}: the window holds cards");
            for card in inside {
                let r = rect(&app, card);
                assert!(r.min.x >= w.min.x - 0.5 && r.max.x <= w.max.x + 0.5 && r.min.y >= w.min.y - 0.5 && r.max.y <= w.max.y + 0.5, "{size} {what}: a card {r:?} inside {w:?}");
            }
        }
    }
}

/// A window of few cards is much smaller than one of many: it takes what its cards need, not the
/// table. Four cards take less than half of the mats' area at 1280×800.
#[test]
fn a_window_is_as_big_as_its_cards_need() {
    let dir = TempDir::new("window-size");
    let mut app = started(&dir.0, SMALL);
    mr3_search(&mut app, 3, CROSS_GUILD_TOP);
    let window = one::<PopUpWindow>(&mut app);
    let w = rect(&app, window);
    let mats = rect_of::<Mats>(&mut app);
    assert!(w.width() * w.height() < 0.5 * mats.width() * mats.height(), "four cards: {w:?} in {mats:?}");

    let mut two = started(&dir.0, SMALL);
    let s = put_back_session(&two);
    install(&mut two, s);
    let window = one::<PopUpWindow>(&mut two);
    let narrow = rect(&two, window);
    assert!(narrow.width() < w.width() || narrow.height() < w.height(), "fewer cards, a smaller window: {narrow:?} against {w:?}");
}

/// The board and my hand take clicks around the window: a card of my hand is reached beside it.
#[test]
fn the_board_stays_reachable_around_the_window() {
    let dir = TempDir::new("window-reach");
    let mut app = started(&dir.0, SMALL);
    mr3_search(&mut app, 3, CROSS_GUILD_TOP);
    let window = one::<PopUpWindow>(&mut app);
    let w = rect(&app, window);
    let hand = one::<MyHand>(&mut app);
    let mut q = app.world_mut().query::<(Entity, &CardNode, &ChildOf)>();
    let strip = q.iter(app.world()).find(|(e, n, _)| n.uid.is_some() && under(&app, *e, hand)).map(|(_, _, p)| p.parent()).expect("a card of my hand");
    let at = rect(&app, strip).center();
    assert!(!w.contains(at));
    assert!(reaches(&mut app, at, strip), "the pointer reaches my hand beside the window");
}

fn question_words(app: &mut App) -> String {
    let banner = one::<optcg_app::Banner>(app);
    let mut q = app.world_mut().query::<(Entity, &Text)>();
    q.iter(app.world()).filter(|(e, _)| under(app, *e, banner)).map(|(_, t)| t.0.clone()).collect::<Vec<_>>().join(" | ")
}

/// While a window is up, the question says what the effect asks, as the window does: which effect,
/// where the cards go and what to press, not only whose turn it is.
#[test]
fn the_question_says_what_the_effect_asks() {
    let dir = TempDir::new("window-question");
    let mut app = started(&dir.0, SMALL);
    mr3_search(&mut app, 3, CROSS_GUILD_TOP);
    let said = question_words(&mut app);
    assert!(said.contains("step 2 of 3: add up to 1"), "a search says its step: {said}");
    assert!(!said.contains("You decide"), "no bare status: {said}");

    let mut app = started(&dir.0, SMALL);
    let s = put_back_session(&app);
    install(&mut app, s);
    let said = question_words(&mut app);
    assert!(said.contains("Drag the") && said.contains("into the order you want"), "a put-back: {said}");
    assert!(said.contains("Put on"), "a put-back names its button: {said}");

    let mut app = started(&dir.0, SMALL);
    put_at_trigger(&mut app);
    let said = question_words(&mut app);
    assert!(said.contains("[Trigger]"), "a [Trigger]: {said}");
}
