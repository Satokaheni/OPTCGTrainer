//! The test board: a window where Zach plays the random bot. `LogicPlugin` runs the game from
//! `UiCommand` messages and needs no window. The screens draw from `Play` and send commands.

mod arrange;
mod arrow;
pub mod art;
mod board_ui;
mod buttons;
mod card;
mod card_grid;
mod card_panel;
mod commands;
mod deck_edit;
mod deck_find;
mod deck_screen;
mod don;
mod driver;
mod dropdown;
mod flag;
mod frame;
mod hands;
mod home;
mod mat;
mod panel;
mod past_games;
mod picks;
mod popup;
mod question;
#[cfg(feature = "positions")]
mod positions;
mod printed_text;
mod primary_button;
mod reader;
mod replay;
mod shot;
mod splash;
pub mod style;
mod tools;
mod versus;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use bevy::asset::AssetPlugin;
use bevy::prelude::*;
use bevy::window::{WindowResizeConstraints, WindowResolution};
use bevy::winit::{UpdateMode, WinitSettings};
use optcg_cards::{CardDb, CardSets};
use optcg_play::decks::{DeckChoice, deck_choices};

pub use arrange::{PutBackButton, PutBackCard, reorder};
pub use arrow::AttackArrow;
pub use board_ui::{BoardPlugin, BoardRoot, PlayerLabel, TableScale, UiPlugin, rebuild_board};
pub use frame::{EmptyPlace, LeftPart, Mats, RightPart};
pub use hands::{BotHand, CardBack, KnownCard, MyHand};
pub use buttons::{EndTurnButton, OptionButton, SendPicks};
pub use card_grid::{
    CardGrid, DeckRowCard, EmptyNote, FullSize, GridCard, GridRow, GridView, LeaderCard, MarkedCard, Pending, RightDown, Ribbon, StepButton,
    Steppers, SteppersOn, ThumbCard, columns,
};
pub use deck_edit::{History, UNDO_STEPS, copy_limit, copies, misfit_copies, misfits};
pub use deck_find::{
    Catalog, Ctx, Filters, Group, Keyword, Sort, block_label, block_of, catalog, empty_note, is_card, leader_limit, leader_line, plain,
    works,
};
pub use deck_screen::{
    DeckCommand, DeckDialog, DeckDraft, DeckFolders, DeckPlugin, DeckReader, FilterButton, FilterPanel, FindBox, ListPad, Marked,
    MoreProblems, NameBox, NoWrites, ProblemBand, ProblemChip, SearchBox, Totals, problem_cards, totals, unplayable,
};
pub use printed_text::Printed;
pub use card::{
    AttachedDon, BANNER_CARD, CardNode, Faded, Filled, POPUP_CARD, Status, StatusBadge, TRIGGER_CARD, TuckedDon,
};
pub use question::{
    Banner, BannerCard, BannerScroll, DontPlayButton, NotSavedChip, PlayAnywayButton, PromptButtons, PromptLines, StepText, WarningText,
};
pub use commands::{AtRandom, Play, Pointed, SaveProblem, Seeds, StartNotice, UiCommand, Warned, Whose};
pub use don::{ChosenDon, CostWords, DonTarget, HeldDon};
pub use driver::BotSpeed;
pub use flag::{FlagDialog, keys};
pub use mat::{CostDon, DeckPile, DonDeckPile, LifeCard, Mat, TrashPile, Zone, ZoneName};
pub use card_panel::{CardPanel, DonGive, DonMinus, DonPicker, DonPlus, PanelName, PanelPicture};
pub use popup::{
    ConfirmButton, DontUseTrigger, FlowLine, HideButton, NoneButton, PopUpBar, PopUpCards, PopUpTitle, PopUpWindow,
    StepsLine, UseTrigger, WINDOW_INSET, Window,
};
pub use panel::{HiddenLists, LogLineNode, LogList, LogSection, sync_log};
pub use tools::{ConcedeButton, ReplayChip, SeedLine, ToolsButton, ToolsPanel, TurnChip};
pub use reader::CardReader;
pub use replay::{
    CloseReplayButton, MoveCounter, OlderRulesNote, PlayFromHereButton, ReplayBar, ReplaySlider,
    Replaying, Transport, TransportButton,
};
pub use dropdown::{Dropdown, DropdownList, DropdownRow, OpenDropdown};
pub use home::{HomeButton, HomeChoice};
pub use past_games::{PastCell, PastList};
pub use splash::{SplashLight, SplashPicture};
pub use versus::{LeaderReader, LeaderSlot, StartGameButton};

/// The start page, Play vs AI and Past games, with the keys and the look they share.
pub struct StartPlugin;

impl Plugin for StartPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((splash::SplashPlugin, home::HomePlugin, versus::VersusPlugin, past_games::PastGamesPlugin))
            .add_systems(Update, style::paint_buttons);
    }
}

pub struct AppConfig {
    /// The folder that holds `data/`, `decks/` and `engine/`.
    pub root: PathBuf,
    pub resume: Option<PathBuf>,
    pub seed: Option<u64>,
    pub shot: Option<ShotSpec>,
    /// The sim's `Data` folder, which the card pictures are copied from.
    pub art_from: PathBuf,
    /// The folder of pictures the sim fetched itself, which win over `art_from`'s.
    pub art_updates: Option<PathBuf>,
}

pub struct ShotSpec {
    pub path: PathBuf,
    pub moves: u32,
    pub show_all: bool,
    /// Opens the tools menu.
    pub tools: bool,
    /// Opens the Log.
    pub log: bool,
    pub detail: Option<String>,
    /// Shoots the start page instead of starting a game.
    pub start_screen: bool,
    /// Shoots the splash page.
    pub splash: bool,
    /// With `splash`: stops the load at this share (0 to 1), so the shot shows a part of the lights.
    pub splash_lit: Option<f32>,
    /// Shoots the Play vs AI page.
    pub vs_ai: bool,
    /// Shoots the Past games page.
    pub past_games: bool,
    /// With `vs_ai`: opens this side's dropdown.
    pub dropdown: Option<Whose>,
    /// With `vs_ai`: the deck each side is set to, by name, where a flag gave one: mine, then the AI's.
    pub picks: [Option<String>; 2],
    /// Plays on to a decision of mine and selects my card with this id, which fills the moves
    /// spot: on the table, in my hand or among the prompt's cards.
    pub select: Option<String>,
    /// Plays on, after `moves`, until all of these hold.
    pub until: Vec<Until>,
    /// Opens the trash look on this side's trash.
    pub trash: Option<Whose>,
    /// Scrolls the trash look to its end.
    pub scroll_trash: bool,
    /// The window's size in points.
    pub size: (u32, u32),
    /// Selects as many cards as a step that picks several takes (`Until::ManyPicks`).
    pub pick: bool,
    /// Drags the first card of a put-back past the middle of the second and holds it there.
    pub drag: bool,
    /// Hides the pop-up window of a moment into its bar.
    pub hide: bool,
    /// My deck and the bot's, by name in `decks/` (one of mine when both folders have the name).
    pub decks: [String; 2],
    /// Whether each of them is rather picked at random, from the shot's seed: mine, then the bot's.
    pub random: [bool; 2],
    /// Opens this saved game's replay instead of a game. The file is only read.
    pub replay: Option<PathBuf>,
    /// With `replay`: the move to go to.
    pub at: usize,
    /// Shoots the deck builder instead of a game.
    pub deck: Option<DeckShot>,
    /// A table built for the shot (`positions::NAMES`), in place of a game played to a move.
    /// Only a build with the `positions` feature has any.
    pub position: Option<String>,
}

impl ShotSpec {
    /// The shot is of one of the pages that need no game.
    pub(crate) fn on_a_page(&self) -> bool {
        self.start_screen || self.splash || self.vs_ai || self.past_games
    }
}

/// A screenshot of the deck builder: the deck it opens, and what is done there before the shot.
#[derive(Clone, Debug)]
pub struct DeckShot {
    /// The name of a deck of mine, or of a training deck (opened as a copy), or `new`, or `decks`
    /// for the list of decks.
    pub open: String,
    /// A deck list file whose text is pasted into the deck.
    pub list: Option<PathBuf>,
    /// A second list file, pasted over the first.
    pub paste: Option<PathBuf>,
    pub search: String,
    /// `delete` or `leave`: the question to ask.
    pub ask: Option<String>,
    /// The card number of a Leader to change to once the deck is open.
    pub leader: Option<String>,
    /// Shows the cards Standard bans.
    pub show_banned: bool,
    /// Shows the − and + on the cards of the deck.
    pub hover: bool,
    /// The filter button whose panel is open.
    pub panel: Option<Group>,
}

/// A position a screenshot plays on to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Until {
    /// I put this many cards or more back in my deck.
    PutBack(usize),
    /// An effect asks me to choose cards.
    EffectStep,
    /// A window of this kind is up for me to decide.
    Window(optcg_play::popup::PopUpKind),
    /// I am asked whether to use a Life card's [Trigger].
    Trigger,
    /// I decide, and a card on my mat can be activated.
    Activate,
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

/// The pages. `Start` is the page with three buttons, which the app opens on for now: nothing
/// here assumes that no page comes before it.
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Screen {
    /// The first page of the app (it opens on it; tests and shots start on `Start`).
    Splash,
    #[default]
    Start,
    VsAi,
    PastGames,
    Decks,
    Playing,
}

#[derive(Resource)]
pub struct Library {
    /// Every card set under `data/`. A saved game opens with the set it was played with.
    pub sets: CardSets,
    /// The current set's cards: new games, the deck list and the pictures use them.
    pub db: Arc<CardDb>,
    pub decks: Vec<DeckChoice>,
    pub playtests_dir: PathBuf,
    /// The folder that holds `data/`, `decks/` and `engine/`.
    pub root: PathBuf,
    printed: std::sync::OnceLock<Printed>,
}

impl Library {
    /// The printed words of the cards, read from `data/` the first time they are asked for: the playing page's
    /// cards carry no text of their own.
    pub fn printed(&self) -> &Printed {
        self.printed.get_or_init(|| Printed::load(&self.root))
    }

    /// The card sets, the decks in `decks/` and the playtests folder `engine/playtests`, under
    /// `root`. The current set loads on one thread and, on another, the set each saved game in
    /// the playtests folder needs, so a start page with old games doesn't wait for them one
    /// after the other.
    pub fn load(root: &Path) -> Result<Library, String> {
        let sets = CardSets::find(root);
        let playtests_dir = root.join("engine/playtests");
        let current = sets.current_name().ok_or_else(|| optcg_cards::LoadError::NoCurrentSet.to_string())?;
        let mut wanted = std::collections::BTreeSet::from([current]);
        for entry in std::fs::read_dir(&playtests_dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "json")
                && let Ok(playtest) = optcg_play::playtest::Playtest::load(&path)
                && let Some(name) = sets.name_for_saved(&playtest.saved.cards_version)
            {
                wanted.insert(name);
            }
        }
        sets.load_together(&wanted.into_iter().collect::<Vec<_>>());
        let db = sets.current().map_err(|e| e.to_string())?;
        Ok(Library {
            decks: deck_choices(&root.join("decks"), &db),
            sets,
            db,
            playtests_dir,
            root: root.to_owned(),
            printed: std::sync::OnceLock::new(),
        })
    }
}

/// The app opens on the splash page. A screenshot and a test start on `Start`, as they did.
struct FirstScreen(bool);

impl Plugin for FirstScreen {
    fn build(&self, app: &mut App) {
        if self.0 {
            app.insert_state(Screen::Splash);
        }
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
    // The copies of the AI's decks go into my list before the lists are read.
    let copies_failed = if config.shot.is_none() { home::seed_copies(&config.root) } else { None };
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
        .filter(|s| !s.on_a_page())
        .map(|_| std::env::temp_dir().join(format!("optcg-shot-{}", std::process::id())));
    if let Some(dir) = &shot_dir {
        library.playtests_dir.clone_from(dir);
    }
    let art_dir = config.root.join("engine/card-art");
    let resolution: WindowResolution = match &config.shot {
        Some(shot) => shot.size.into(),
        None => (1600, 1000).into(),
    };
    let shot_size = config.shot.as_ref().map(|s| s.size);
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(bevy::window::Window {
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
            })
            // `BoardPlugin` adds `PrimaryButtonPlugin` in its place.
            .disable::<bevy::ui_widgets::ButtonPlugin>(),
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
    .insert_resource(StartNotice(copies_failed))
    .insert_resource(art::ArtPaths {
        sources: art::ArtSources {
            app: config.art_from,
            updates: config.art_updates,
        },
        to: art_dir,
        pause: None,
    })
    .insert_resource(deck_screen::DeckFolders::for_root(config.root.clone()))
    .add_plugins(FirstScreen(config.shot.is_none()))
    .add_plugins((LogicPlugin, UiPlugin, deck_screen::DeckPlugin))
    .add_systems(
        Startup,
        move |mut commands: Commands, mut images: ResMut<Assets<Image>>| match shot_size {
            Some(size) => shot::camera(&mut commands, &mut images, size),
            None => {
                commands.spawn(Camera2d);
            }
        },
    );
    if let Some(spec) = config.shot {
        shot::build(&mut app, spec, config.seed.unwrap_or(1), shot_dir.clone());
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
