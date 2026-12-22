//! The start page, Play vs AI and Past games without a window, laid out by Bevy's own UI layout.
//! The app has the four training decks, Blackbeard and Buggy as decks of mine, and as many more
//! decks of mine as a test asks for. Buttons are found by their labels; a click is a pointer
//! pressed and let go at a place on the screen, as the mouse does it.

#![allow(dead_code)]

use std::path::PathBuf;

use bevy::input::keyboard::{Key, KeyCode, KeyboardInput};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};
use crate::common::*;
use optcg_app::{DeckFolders, DeckPlugin, ListPad, Library, Screen, Seeds, StartPlugin};

pub const BLACKBEARD: &str = "1xOP09-081\n4xOP09-089\n4xOP09-095\n4xOP11-083\n2xOP17-095\n4xEB05-046\n4xOP09-086\n\
4xOP18-080\n1xPRB02-015\n1xOP09-084\n4xOP10-082\n3xST27-003\n3xOP09-093\n4xOP09-096\n1xOP09-097\n3xOP09-098\n\
4xOP09-099\n";
pub const BUGGY: &str = "1xOP09-042\n4xOP09-056\n4xOP18-047\n4xOP16-056\n4xST25-002\n4xST25-004\n4xST25-005\n4xOP09-048\n\
2xOP16-051\n4xST25-003\n4xEB05-021\n4xOP09-051\n2xOP18-059\n4xOP09-057\n2xOP06-058\n";

pub const SMALL: UVec2 = UVec2::new(1280, 800);
pub const LARGE: UVec2 = UVec2::new(1600, 1000);

pub struct Fixture {
    pub app: App,
    pub root: PathBuf,
    pub play_dir: PathBuf,
    _dirs: [TempDir; 2],
}

/// The pages laid out in a window of `size`, with `more` decks of mine besides Blackbeard and Buggy
/// (copies of Blackbeard, named "Deck 00" and on). The start page shows, and the pointer can reach it.
pub fn fixture(size: UVec2, more: usize) -> Fixture {
    let play = TempDir::new("pages-play");
    let root = TempDir::new("pages-root");
    let decks = root.0.join("decks");
    std::fs::create_dir_all(decks.join("mine")).expect("decks folder");
    for entry in std::fs::read_dir(optcg_cards::repo_path("decks")).expect("the training decks") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "txt") {
            std::fs::copy(&path, decks.join(path.file_name().expect("a name"))).expect("copied");
        }
    }
    std::fs::write(decks.join("mine/Blackbeard.txt"), BLACKBEARD).expect("a deck of mine");
    std::fs::write(decks.join("mine/Buggy.txt"), BUGGY).expect("a deck of mine");
    for i in 0..more {
        std::fs::write(decks.join(format!("mine/Deck {i:02}.txt")), BLACKBEARD).expect("a deck of mine");
    }
    let mut app = layout_app_sized(&play.0, size);
    {
        let mut library = app.world_mut().resource_mut::<Library>();
        library.db = library.sets.current().expect("the current set loads");
        library.decks = optcg_play::decks::deck_choices(&decks, &library.db);
    }
    app.add_plugins((bevy::ui_widgets::TextInputPlugin, bevy::input_focus::InputDispatchPlugin));
    app.world_mut().spawn((bevy::window::Window::default(), bevy::window::PrimaryWindow));
    app.insert_resource(DeckFolders { root: root.0.clone(), sim: None })
        .insert_resource(ListPad::default())
        .insert_resource(bevy::input_focus::InputFocus::default())
        .insert_resource(Seeds { first: Some(1) });
    app.add_plugins((StartPlugin, DeckPlugin));
    pickable(&mut app);
    updates(&mut app, 4);
    let (root_path, play_dir) = (root.0.clone(), play.0.clone());
    Fixture { app, root: root_path, play_dir, _dirs: [play, root] }
}

/// The page `to`, as a button on the page before it would lead there.
pub fn go(app: &mut App, to: Screen) {
    app.world_mut().resource_mut::<NextState<Screen>>().set(to);
    updates(app, 4);
    assert_eq!(screen(app), to);
}

pub fn texts(app: &mut App) -> Vec<String> {
    let mut query = app.world_mut().query::<&Text>();
    query.iter(app.world()).map(|t| t.0.clone()).collect()
}

/// The texts under `entity`, in the order they are drawn.
pub fn words_under(app: &App, entity: Entity) -> Vec<String> {
    let world = app.world();
    let mut out = Vec::new();
    let mut stack = vec![entity];
    while let Some(e) = stack.pop() {
        if let Some(text) = world.get::<Text>(e) {
            out.push(text.0.clone());
        }
        if let Some(children) = world.get::<Children>(e) {
            stack.extend(children.iter().rev());
        }
    }
    out
}

pub fn is_under(app: &App, mut entity: Entity, ancestor: Entity) -> bool {
    loop {
        if entity == ancestor {
            return true;
        }
        match app.world().get::<ChildOf>(entity) {
            Some(parent) => entity = parent.parent(),
            None => return false,
        }
    }
}

/// The button whose label is `label`.
pub fn button(app: &mut App, label: &str) -> Option<Entity> {
    let mut buttons = app.world_mut().query_filtered::<(Entity, &Children), With<Button>>();
    let buttons: Vec<(Entity, Vec<Entity>)> = buttons.iter(app.world()).map(|(e, c)| (e, c.to_vec())).collect();
    buttons.into_iter().find_map(|(entity, children)| {
        children.iter().any(|&c| app.world().get::<Text>(c).is_some_and(|t| t.0 == label)).then_some(entity)
    })
}

/// Triggers `Activate` on the button, as the button widget does after a click.
pub fn click(app: &mut App, label: &str) {
    let entity = button(app, label).unwrap_or_else(|| panic!("a `{label}` button; the texts are {:?}", texts(app)));
    app.world_mut().trigger(Activate { entity });
    updates(app, 3);
}

/// A point of `target` that the mouse reaches, looked for over its whole rectangle, the middle first.
pub fn reachable(app: &mut App, target: Entity) -> Option<Vec2> {
    let r = rect(app, target);
    let (c, half) = (r.center(), r.half_size());
    if reaches(app, c, target) {
        return Some(c);
    }
    (-9..=9)
        .flat_map(|y| (-9..=9).map(move |x| Vec2::new(x as f32, y as f32) / 9.5))
        .map(|f| c + half * f)
        .find(|&at| reaches(app, at, target))
}

/// Clicks `target` with the mouse, at a place of it the mouse reaches. Fails when none is.
pub fn press(app: &mut App, target: Entity) {
    let at = reachable(app, target).unwrap_or_else(|| panic!("the mouse reaches {:?}", rect(app, target)));
    click_at(app, at);
    updates(app, 3);
}

/// Clicks the button with this label with the mouse.
pub fn press_button(app: &mut App, label: &str) {
    let entity = button(app, label).unwrap_or_else(|| panic!("a `{label}` button; the texts are {:?}", texts(app)));
    press(app, entity);
}

/// A key pressed and let go, as the window reports it.
pub fn key(app: &mut App, code: KeyCode) {
    for state in [bevy::input::ButtonState::Pressed, bevy::input::ButtonState::Released] {
        app.world_mut().write_message(KeyboardInput {
            key_code: code,
            logical_key: Key::Escape,
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        updates(app, 3);
    }
}

pub fn color_of(app: &mut App, words: &str) -> Vec<Color> {
    let mut q = app.world_mut().query::<(&Text, &TextColor)>();
    q.iter(app.world()).filter(|(t, _)| t.0 == words).map(|(_, c)| c.0).collect()
}

pub fn count<C: Component>(app: &mut App) -> usize {
    app.world_mut().query_filtered::<(), With<C>>().iter(app.world()).count()
}

pub fn inside(window: UVec2, r: Rect) -> bool {
    r.min.x >= -0.5 && r.min.y >= -0.5 && r.max.x <= window.x as f32 + 0.5 && r.max.y <= window.y as f32 + 0.5
}

/// The name a dropdown row shows: its first words, not those of the card's plain face (a card
/// number and a name over two lines) or the card back's question mark.
pub fn row_name(app: &App, row: Entity) -> String {
    words_under(app, row).into_iter().find(|w| !w.contains('\n') && w != "?").expect("a name on the row")
}
