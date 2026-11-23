//! Shared setup for the headless app tests: the real card data and decks, a temp playtests
//! folder, and 100 ms per update.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::time::Duration;

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use optcg_app::{BotSpeed, Library, LogicPlugin, Play, Screen, UiCommand};
use optcg_cards::repo_path;
use optcg_core::Seat;
use optcg_core::rng::Rng;
use optcg_play::decks::DeckFile;
use optcg_play::session::{First, GameSetup, Session, Waiting};

/// A fresh folder under the system's temp folder, removed when the test ends.
pub struct TempDir(pub PathBuf);

impl TempDir {
    pub fn new(tag: &str) -> TempDir {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock is after 1970")
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("optcg-app-{tag}-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp folder");
        TempDir(dir)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn app(playtests_dir: &Path) -> App {
    let mut library = Library::load(&repo_path("")).expect("the repo's card data and decks load");
    library.playtests_dir = playtests_dir.to_owned();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin, LogicPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .insert_resource(library);
    app
}

pub fn deck(app: &App, name: &str) -> DeckFile {
    app.world()
        .resource::<Library>()
        .decks
        .iter()
        .find(|d| d.file.name == name)
        .unwrap_or_else(|| panic!("deck {name} is in decks/"))
        .file
        .clone()
}

pub fn setup(app: &App, first: First, seed: u64) -> GameSetup {
    GameSetup {
        mine: deck(app, "rocks"),
        bots: deck(app, "buggy_user"),
        me: Seat::P0,
        first,
        seed,
    }
}

pub fn send(app: &mut App, command: UiCommand) {
    app.world_mut().write_message(command);
}

pub fn play(app: &App) -> &Play {
    app.world().resource::<Play>()
}

pub fn play_mut(app: &mut App) -> Mut<'_, Play> {
    app.world_mut().resource_mut::<Play>()
}

pub fn serial(app: &App) -> u64 {
    play(app).session.serial()
}

pub fn screen(app: &App) -> Screen {
    *app.world().resource::<State<Screen>>().get()
}

pub fn updates(app: &mut App, n: usize) {
    for _ in 0..n {
        app.update();
    }
}

pub fn files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .expect("playtests folder")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();
    files
}

/// Starts a game and sets the bot's speed. The game's first update has run.
pub fn started(dir: &Path, first: First, seed: u64, speed: BotSpeed) -> App {
    let mut app = app(dir);
    let setup = setup(&app, first, seed);
    send(&mut app, UiCommand::Start(setup));
    app.update();
    play_mut(&mut app).speed = speed;
    app
}

/// One update. When I decide, my move goes in first as a `Choose` command, picked from `rng`.
pub fn update_choosing(app: &mut App, rng: &mut Rng) {
    if play(app).session.waiting() == Waiting::Me {
        let n = u32::try_from(play(app).session.options().len()).expect("few options");
        let index = rng.below(n) as usize;
        let serial = serial(app);
        send(app, UiCommand::Choose { serial, index });
    }
    app.update();
}

/// A game at a put-back of mine of three cards or more: buggy_user (with Mr.3) for me against
/// rocks, my picks random. Searches seeds in order, so it is the same game every run.
pub fn put_back_session(app: &App) -> Session {
    let db = app.world().resource::<Library>().db.clone();
    for seed in 1..200 {
        let setup = GameSetup {
            mine: deck(app, "buggy_user"),
            bots: deck(app, "rocks"),
            me: Seat::P0,
            first: First::Me,
            seed,
        };
        let mut s = Session::start(db.clone(), &setup, 0).expect("the decks start");
        let mut rng = Rng::new(seed);
        for _ in 0..1_500 {
            match s.waiting() {
                Waiting::Me => {
                    if s.board(false).arrange.is_some_and(|a| a.cards.len() >= 3) {
                        return s;
                    }
                    let n = u32::try_from(s.options().len()).expect("few options");
                    let pick = rng.below(n) as usize;
                    s.choose(s.serial(), pick).expect("an offered option plays");
                }
                Waiting::Bot => {
                    s.bot_move();
                }
                Waiting::Over(_) => break,
            }
        }
    }
    panic!("no game of 200 reached a put-back of mine");
}

/// `app` with Bevy's own UI layout and the board drawn, as in a 1280×800 window at scale 1:
/// each node's `ComputedNode` and `UiGlobalTransform` hold its laid-out size and center after an
/// update. No window or GPU is needed.
pub fn layout_app(playtests_dir: &Path) -> App {
    layout_app_sized(playtests_dir, UVec2::new(1280, 800))
}

/// `layout_app` in a window of `size` points.
pub fn layout_app_sized(playtests_dir: &Path, size: UVec2) -> App {
    let mut app = app(playtests_dir);
    app.add_plugins((
        bevy::asset::AssetPlugin::default(),
        bevy::image::ImagePlugin::default(),
        bevy::text::TextPlugin,
        bevy::input::InputPlugin,
        bevy::window::WindowPlugin {
            primary_window: None,
            exit_condition: bevy::window::ExitCondition::DontExit,
            ..default()
        },
        bevy::picking::DefaultPickingPlugins,
        bevy::transform::TransformPlugin,
        bevy::ui::UiPlugin,
        optcg_app::BoardPlugin,
    ))
    .init_asset::<bevy::image::TextureAtlasLayout>();
    let mut camera = Camera::default();
    camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
        physical_size: size,
        scale_factor: 1.0,
    });
    app.world_mut().spawn((
        Camera2d,
        camera,
        bevy::camera::RenderTarget::None { size },
        bevy::ui::IsDefaultUiCamera,
    ));
    app
}

/// A node's laid-out rectangle, before any rotation, in points.
pub fn rect(app: &App, entity: Entity) -> Rect {
    let world = app.world();
    let node = world.get::<ComputedNode>(entity).expect("a laid-out node");
    let at = world
        .get::<bevy::ui::UiGlobalTransform>(entity)
        .expect("a placed node")
        .translation;
    Rect::from_center_size(at, node.size())
}
