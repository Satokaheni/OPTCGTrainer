//! The test board: a window where Zach plays the random bot. `LogicPlugin` runs the game from
//! `UiCommand` messages and needs no window. The screens draw from `Play` and send commands.

mod arrange;
mod arrow;
pub mod art;
mod board_ui;
mod buttons;
mod card;
mod center;
mod choices;
mod commands;
mod driver;
mod flag;
mod mat;
mod menu;
mod panel;
mod shot;
mod start;
pub mod style;
mod topbar;
mod trash;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use bevy::asset::AssetPlugin;
use bevy::prelude::*;
use bevy::window::{WindowResizeConstraints, WindowResolution};
use bevy::winit::{UpdateMode, WinitSettings};
use optcg_cards::CardDb;
use optcg_play::decks::{DeckChoice, deck_choices};

pub use arrange::{PutBackButton, PutBackCard, reorder};
pub use arrow::AttackArrow;
pub use board_ui::{
    BoardPlugin, BoardRoot, BotHand, CardBack, KnownCard, LeftColumn, MyHand, UiPlugin,
    rebuild_board,
};
pub use buttons::{OptionButton, SendPicks};
pub use card::{AttachedDon, CardNode, Status, StatusBadge, TuckedDon};
pub use center::{CenterPrompt, PromptButtons, PromptLines, StepText};
pub use choices::ChoiceList;
pub use commands::{Play, Pointed, SaveProblem, Seeds, StartNotice, UiCommand, Whose};
pub use driver::BotSpeed;
pub use flag::{FlagDialog, keys};
pub use mat::{CostDon, DeckPile, DonDeckPile, LifeCard, Mat, TrashPile, Zone, ZoneName};
pub use menu::{CardMenu, DonGive, DonMinus, DonPicker, DonPlus};
pub use panel::{CardSection, LogLineNode, LogList, LogSection, sync_card, sync_log};
pub use start::StartPlugin;
pub use trash::{TrashList, TrashViewer};

pub struct AppConfig {
    /// The folder that holds `data/`, `decks/` and `engine/`.
    pub root: PathBuf,
    pub resume: Option<PathBuf>,
    pub seed: Option<u64>,
    pub shot: Option<ShotSpec>,
    /// The sim's `Data` folder, which the card pictures are copied from.
    pub art_from: PathBuf,
}

pub struct ShotSpec {
    pub path: PathBuf,
    pub moves: u32,
    pub show_all: bool,
    pub detail: Option<String>,
    /// Shoots the start screen instead of starting a game.
    pub start_screen: bool,
    /// Plays on to a decision of mine and opens the menu of my card with this id: on the table,
    /// in my hand or among the prompt's cards.
    pub select: Option<String>,
    /// Plays on, after `moves`, until all of these hold.
    pub until: Vec<Until>,
    /// Opens the trash viewer on this side's trash.
    pub trash: Option<Whose>,
    /// Scrolls the trash viewer to its end.
    pub scroll_trash: bool,
    /// The window's size in points.
    pub size: (u32, u32),
    /// Selects as many cards as a step that picks several takes (`Until::ManyPicks`).
    pub pick: bool,
    /// Drags the first card of a put-back past the middle of the second and holds it there.
    pub drag: bool,
    /// My deck and the bot's, by name in `decks/`.
    pub decks: [String; 2],
}

/// A position a screenshot plays on to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Until {
    /// I put this many cards or more back in my deck.
    PutBack(usize),
    /// An effect asks me to choose cards.
    EffectStep,
    /// I decide, and an effect shows me this many cards or more.
    Tray(usize),
    /// The bot decides while its effect resolves.
    BotEffect,
    /// My hand holds at least this many cards.
    Hand(usize),
    /// The bot's hand holds at least this many cards.
    BotHand(usize),
    /// I decide a step that picks several cards.
    ManyPicks,
    /// An attack is declared, by this side.
    Attack(Whose),
    /// My cost area holds at least this many DON!!, and my Leader and a Character of mine carry
    /// DON!!.
    Don(usize),
    /// A cost area, mine or the bot's, holds at least this many DON!!, some of them rested, and
    /// a Leader and a Character carry DON!!.
    CostDon(usize),
    /// This side's trash holds at least this many cards.
    Trash(Whose, usize),
}

#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Screen {
    #[default]
    Start,
    Playing,
}

#[derive(Resource)]
pub struct Library {
    pub db: Arc<CardDb>,
    pub decks: Vec<DeckChoice>,
    pub playtests_dir: PathBuf,
}

impl Library {
    /// The card data, the decks in `decks/` and the playtests folder `engine/playtests`, under
    /// `root`.
    pub fn load(root: &Path) -> Result<Library, String> {
        let db = CardDb::load(
            &root.join("data/cards_dump.jsonl"),
            &root.join("data/card_text.jsonl"),
        )
        .map_err(|e| e.to_string())?;
        Ok(Library {
            decks: deck_choices(&root.join("decks"), &db),
            db: Arc::new(db),
            playtests_dir: root.join("engine/playtests"),
        })
    }
}

/// Commands, the bot driver and autosave. No window, so tests can run it headless.
pub struct LogicPlugin;

impl Plugin for LogicPlugin {
    fn build(&self, app: &mut App) {
        commands::build(app);
        driver::build(app);
    }
}

/// The window. In screenshot mode it is 1280×800 points unless the shot says otherwise, and a
/// game's file goes to a temp folder, so the shot never shows up as an unfinished game.
pub fn run(mut config: AppConfig) -> AppExit {
    // One spelling of the root, so the art folder's file checks and the asset server agree.
    if let Ok(root) = config.root.canonicalize() {
        config.root = root;
    }
    let mut library = match Library::load(&config.root) {
        Ok(library) => library,
        Err(e) => {
            eprintln!("optcg-app: {e}");
            return AppExit::error();
        }
    };
    let shot_dir = config
        .shot
        .as_ref()
        .filter(|s| !s.start_screen)
        .map(|_| std::env::temp_dir().join(format!("optcg-shot-{}", std::process::id())));
    if let Some(dir) = &shot_dir {
        library.playtests_dir.clone_from(dir);
    }
    let art_dir = config.root.join("engine/card-art");
    let resolution: WindowResolution = match &config.shot {
        Some(shot) => shot.size.into(),
        None => (1600, 1000).into(),
    };
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Rust engine – test board".to_owned(),
                    resolution,
                    resizable: config.shot.is_none(),
                    resize_constraints: WindowResizeConstraints {
                        min_width: 1280.,
                        min_height: 800.,
                        ..default()
                    },
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin {
                file_path: art_dir.to_string_lossy().into_owned(),
                ..default()
            }),
    )
    .insert_resource(match config.shot {
        Some(_) => WinitSettings::game(),
        None => WinitSettings {
            focused_mode: UpdateMode::reactive(Duration::from_millis(50)),
            unfocused_mode: UpdateMode::reactive_low_power(Duration::from_millis(250)),
        },
    })
    .insert_resource(library)
    .insert_resource(Seeds { first: config.seed })
    .insert_resource(art::ArtPaths {
        from: config.art_from,
        to: art_dir,
    })
    .add_plugins((LogicPlugin, UiPlugin))
    .add_systems(Startup, |mut commands: Commands| {
        commands.spawn(Camera2d);
    });
    if let Some(spec) = config.shot {
        shot::build(&mut app, spec, config.seed.unwrap_or(1));
    }
    if let Some(file) = config.resume {
        app.world_mut().write_message(UiCommand::Continue(file));
    }
    let exit = app.run();
    if let Some(dir) = shot_dir {
        let _ = std::fs::remove_dir_all(dir);
    }
    exit
}
