//! The start screen without a window. Its buttons are found by their labels and clicked by
//! triggering `Activate` on them, as the button widget does.

mod common;

use std::path::Path;

use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};
use common::*;
use optcg_app::{BotSpeed, Library, Screen, Seeds, StartNotice, StartPlugin, UiCommand};
use optcg_core::Seat;
use optcg_play::decks::{DeckChoice, DeckFile};
use optcg_play::session::First;

/// The app with the start screen, before its first update.
fn start_app(dir: &Path, seed: u64) -> App {
    let mut app = app(dir);
    app.add_plugins(StartPlugin)
        .insert_resource(Seeds { first: Some(seed) });
    app
}

fn texts(app: &mut App) -> Vec<String> {
    let mut query = app.world_mut().query::<&Text>();
    query.iter(app.world()).map(|t| t.0.clone()).collect()
}

fn button(app: &mut App, label: &str) -> Option<Entity> {
    let mut buttons = app
        .world_mut()
        .query_filtered::<(Entity, &Children), With<Button>>();
    let buttons: Vec<(Entity, Vec<Entity>)> = buttons
        .iter(app.world())
        .map(|(e, children)| (e, children.to_vec()))
        .collect();
    buttons.into_iter().find_map(|(entity, children)| {
        children
            .iter()
            .any(|&c| app.world().get::<Text>(c).is_some_and(|t| t.0 == label))
            .then_some(entity)
    })
}

fn click(app: &mut App, label: &str) {
    let entity = button(app, label).unwrap_or_else(|| panic!("a `{label}` button"));
    app.world_mut().trigger(Activate { entity });
    app.update();
}

#[test]
fn start_screen_starts_the_chosen_game() {
    let dir = TempDir::new("start-screen");
    let mut app = start_app(&dir.0, 42);
    app.update();
    assert!(
        texts(&mut app).contains(&"Seed: 42".to_owned()),
        "the seed is shown"
    );
    click(&mut app, "Player 2");
    click(&mut app, "The bot");
    click(&mut app, "Start");
    app.update();
    assert_eq!(screen(&app), Screen::Playing);
    let setup = play(&app).setup.clone();
    assert_eq!(
        (setup.mine.name.as_str(), setup.bots.name.as_str()),
        ("rocks", "buggy_user")
    );
    assert_eq!(
        (setup.me, setup.first, setup.seed),
        (Seat::P1, First::Bot, 42)
    );
    assert_eq!(play(&app).session.me(), Seat::P1);

    send(&mut app, UiCommand::Rematch);
    app.update();
    assert_ne!(
        play(&app).setup.seed,
        42,
        "the configured seed is used once"
    );
}

#[test]
fn start_screen_defaults_and_refused_decks() {
    let dir = TempDir::new("defaults");
    let mut app = start_app(&dir.0, 1);
    let refused = DeckChoice {
        file: DeckFile {
            name: "a_refused_deck".to_owned(),
            text: String::new(),
        },
        refusal: Some("2 of 9 different cards can't be played yet".to_owned()),
    };
    app.world_mut()
        .resource_mut::<Library>()
        .decks
        .insert(0, refused.clone());
    app.update();
    let shown = texts(&mut app);
    assert!(
        button(&mut app, "a_refused_deck").is_none(),
        "a refused deck can't be picked"
    );
    assert_eq!(
        shown.iter().filter(|t| *t == "a_refused_deck").count(),
        2,
        "listed for both sides"
    );
    assert!(
        shown.contains(&refused.refusal.clone().expect("refusal")),
        "its refusal is shown"
    );
    click(&mut app, "Start");
    app.update();
    let setup = play(&app).setup.clone();
    assert_eq!(
        (setup.mine.name.as_str(), setup.bots.name.as_str()),
        ("rocks", "buggy_user")
    );
    assert_eq!((setup.me, setup.first), (Seat::P0, First::CoinFlip));
}

#[test]
fn a_failed_continue_shows_its_reason() {
    let dir = TempDir::new("bad-continue");
    let mut playing = started(&dir.0, First::Bot, 5, BotSpeed::Step);
    send(&mut playing, UiCommand::NextBotMove);
    playing.update();
    let file = files(&dir.0)[0].clone();
    let mut json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&file).expect("file")).expect("json");
    json["saved"]["engine_version"] = "0.0.0-old".into();
    std::fs::write(&file, json.to_string()).expect("write");

    let mut app = start_app(&dir.0, 1);
    app.update();
    let name = file
        .file_name()
        .expect("name")
        .to_string_lossy()
        .into_owned();
    click(&mut app, &format!("Continue unfinished game ({name})"));
    app.update();
    assert_eq!(screen(&app), Screen::Start);
    let notice = app
        .world()
        .resource::<StartNotice>()
        .0
        .clone()
        .expect("a reason");
    assert!(notice.starts_with("This game can't continue: "), "{notice}");
    assert!(
        texts(&mut app).contains(&notice),
        "the start screen shows it"
    );
}
