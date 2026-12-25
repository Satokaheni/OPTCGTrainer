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
use optcg_core::testing::Scenario;
use optcg_play::decks::DeckFile;
use optcg_play::session::{First, GameSetup, Session, Waiting};

/// The games the layout and tree checks walk: each deck on each side.
pub const GAMES: [(&str, &str, u64); 2] = [("rocks", "buggy_user", 1), ("buggy_user", "rocks", 2)];

/// Leaders and a filler card for the positions built for one test.
pub const LEADERS: [&str; 2] = ["OP17-039", "OP09-042"];
pub const FILLER: &str = "OP17-045";
/// Mr. 3 (OP09-056), who looks at four cards: the biggest search the engine's decks show.
pub const SEARCHER: &str = "OP09-056";
/// Four {Cross Guild} cards, any of which Mr. 3 may add to my hand.
pub const CROSS_GUILD_TOP: [&str; 4] = ["ST25-002", "OP09-048", "ST25-005", "OP09-051"];
/// Four cards of no {Cross Guild} type: none of them can be taken.
pub const NOTHING_TO_TAKE: [&str; 4] = [FILLER; 4];

/// Replaces the game `app` has started with the position `build` sets up, at my Main Phase, and
/// draws it.
pub fn put_in_position(app: &mut App, build: impl FnOnce(Scenario) -> Scenario) {
    put_in_position_of(app, LEADERS, build);
}

/// `put_in_position` with Leaders of your choice.
pub fn put_in_position_of(
    app: &mut App,
    leaders: [&str; 2],
    build: impl FnOnce(Scenario) -> Scenario,
) {
    let db = app.world().resource::<Library>().db.clone();
    let scenario = Scenario::new(db, leaders)
        .deck(Seat::P0, &[FILLER; 10])
        .deck(Seat::P1, &[FILLER; 10]);
    play_mut(app).session = Session::around(build(scenario).build(), Seat::P0);
    play_mut(app).speed = BotSpeed::Step;
    play_mut(app).dirty = true;
    updates(app, 3);
}

/// A game where I just played Mr. 3 from a hand of `hand` more cards, and decide what to do with
/// the four cards he shows me, which are `top`.
pub fn mr3_search(app: &mut App, hand: usize, top: [&str; 4]) {
    const POOL: [&str; 10] = [
        "OP17-045", "OP17-052", "OP17-050", "OP08-051", "OP17-054", "OP17-046", "OP17-044",
        "OP17-049", "OP17-040", "OP17-048",
    ];
    let mut cards = vec![SEARCHER];
    cards.extend(POOL.iter().cycle().take(hand));
    let mut deck = top.to_vec();
    deck.extend([FILLER; 4]);
    put_in_position(app, |s| {
        s.hand(Seat::P0, &cards)
            .deck(Seat::P0, &deck)
            .don(Seat::P0, 10, 0, 0)
    });
    let idx = app
        .world()
        .resource::<Library>()
        .db
        .idx(SEARCHER)
        .expect("Mr. 3 is a card");
    let searcher = play(app)
        .session
        .board(false)
        .me
        .hand
        .iter()
        .find(|b| b.card == idx)
        .and_then(|b| b.uid)
        .expect("Mr. 3 in my hand");
    let options = play(app).session.options();
    let play_him = options
        .iter()
        .find(|o| o.card == Some(searcher) && o.label.starts_with("Play"))
        .unwrap_or_else(|| panic!("Mr. 3 can be played: {options:?}"));
    let (now, index) = (serial(app), play_him.index);
    send(app, UiCommand::Choose { serial: now, index });
    updates(app, 3);
    let board = play(app).session.board(false);
    assert!(
        board.my_decision && board.tray.as_ref().is_some_and(|t| t.cards.len() == 4),
        "Mr. 3 shows me four cards: {:?}, {:?}",
        board.tray,
        play(app).session.options()
    );
}

/// P-033 Monkey D. Luffy: "place this Character at the bottom of the owner's deck: draw 1",
/// usable rested or not, and one step to resolve. (OP16-056 Mr. 3 has a second step to resolve,
/// so a click on his button moves the game two moves on, not one.)
pub const ACT_CHARACTER: &str = "P-033";
/// EB01-030 Loguetown, a Stage with an [Activate: Main].
pub const ACT_STAGE: &str = "EB01-030";
/// OP17-044 Captain John: "rest this Character", so not while he is rested.
pub const ACT_BY_RESTING: &str = "OP17-044";
/// OP09-057, the {Cross Guild} Event: its [Main] is an `Action::Activate` that names a hand card.
pub const MAIN_EVENT: &str = "OP09-057";

/// A position at my Main Phase where the engine offers `Action::Activate` for my Leader (Buggy),
/// an active and a rested Luffy (the rested one still can), Loguetown and the Event in my hand,
/// and not for the rested Captain John. Fails with the options listed when it doesn't.
pub fn activate_position(app: &mut App) {
    put_in_position_of(app, ["OP09-042", "OP17-039"], |s| {
        s.field(Seat::P0, &[ACT_CHARACTER, ACT_STAGE])
            .rested_field(Seat::P0, &[ACT_CHARACTER, ACT_BY_RESTING])
            .hand(Seat::P0, &[MAIN_EVENT, CROSS_GUILD_TOP[1], ACT_CHARACTER, FILLER])
            .don(Seat::P0, 10, 0, 0)
    });
    let db = app.world().resource::<Library>().db.clone();
    let idx = |id: &str| db.idx(id).expect("a card in the database");
    let board = play(app).session.board(false);
    let luffy = idx(ACT_CHARACTER);
    let wanted: std::collections::BTreeSet<optcg_core::Uid> = std::iter::once(&board.me.leader)
        .chain(board.me.characters.iter().filter(|b| b.card == luffy))
        .chain(&board.me.stage)
        .chain(board.me.hand.iter().filter(|b| b.card == idx(MAIN_EVENT)))
        .filter_map(|b| b.uid)
        .collect();
    let options = play(app).session.options();
    let named: std::collections::BTreeSet<optcg_core::Uid> = options
        .iter()
        .filter(|o| matches!(o.action, optcg_core::Action::Activate { .. }))
        .filter_map(|o| o.card)
        .collect();
    assert_eq!(wanted.len(), 5, "the Leader, both Luffys, Loguetown and the Event are drawn");
    assert_eq!(
        named, wanted,
        "the engine's Activate options name exactly the Leader, both Luffys, Loguetown and the Event: {options:?}"
    );
}

/// A fresh folder under the system's temp folder, removed when the test ends.
pub struct TempDir(pub PathBuf);

impl TempDir {
    pub fn new(tag: &str) -> TempDir {
        // A count too: two tests that ask for one tag in one clock tick must not share a folder.
        static MADE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock is after 1970")
            .as_nanos();
        let count = MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("optcg-app-{tag}-{}-{nanos}-{count}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp folder");
        TempDir(dir)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The app on the card set 1.44a, whatever set is current: these tests count on its cards and their
/// official text.
pub fn app(playtests_dir: &Path) -> App {
    let mut library = Library::load(&repo_path("")).expect("the repo's card data and decks load");
    library.db = library.sets.named("1.44a").expect("the old set loads");
    // The four training decks only: a deck of mine in the project's own folder isn't a test's to count on.
    library.decks = optcg_play::decks::deck_choices(&repo_path("decks"), &library.db)
        .into_iter()
        .filter(|d| d.origin == optcg_play::decks::Origin::Training)
        .collect();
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
    session_at(app, "a put-back of mine", |s| {
        s.board(false).arrange.is_some_and(|a| a.cards.len() >= 3)
    })
}

/// A game at a search of mine whose tray holds both a card I can take and one I can't:
/// buggy_user (with Mr.3) for me against rocks, my picks random, the same game every run.
pub fn search_session(app: &App) -> Session {
    session_at(app, "a search with cards I can't take", |s| {
        s.board(false).tray.is_some_and(|t| {
            let named: Vec<bool> = t
                .cards
                .iter()
                .filter(|b| b.uid.is_some())
                .map(|b| b.actionable)
                .collect();
            named.contains(&true) && named.contains(&false)
        })
    })
}

/// The first game, by seed, that reaches a decision of mine where `at` holds: buggy_user for me
/// against rocks, my picks random.
fn session_at(app: &App, what: &str, at: impl Fn(&Session) -> bool) -> Session {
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
                    if at(&s) {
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
    panic!("no game of 200 reached {what}");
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

/// OP10-067 Senor Pink: "[On Play] DON!! −1: Add up to 1 purple Event with a cost of 5 or less
/// from your trash to your hand." A purple Event of cost 1 is the card he offers.
pub const PINK: &str = "OP10-067";
pub const PURPLE_EVENT: &str = "EB01-038";
pub const GREEN_EVENT: &str = "EB01-019";

/// A game where I just played Senor Pink with `trash` in my trash, and decide which Event he adds
/// to my hand: the pop-up window shows my whole trash.
pub fn pink_trash_pick(app: &mut App, trash: &[&str]) {
    put_in_position_of(app, ["OP09-042", "OP17-039"], |s| {
        s.hand(Seat::P0, &[PINK]).trash(Seat::P0, trash).don(Seat::P0, 10, 0, 0)
    });
    let pink = play(app)
        .session
        .board(false)
        .me
        .hand
        .iter()
        .find_map(|b| b.uid)
        .expect("Pink in my hand");
    let options = play(app).session.options();
    let deploy = options
        .iter()
        .find(|o| o.card == Some(pink) && o.label.starts_with("Play"))
        .unwrap_or_else(|| panic!("Pink can be played: {options:?}"));
    let (now, index) = (serial(app), deploy.index);
    send(app, UiCommand::Choose { serial: now, index });
    updates(app, 2);
    for _ in 0..6 {
        let board = play(app).session.board(false);
        if board
            .popup
            .as_ref()
            .is_some_and(|p| p.kind == optcg_play::popup::PopUpKind::TrashPick)
        {
            return;
        }
        let go = play(app)
            .session
            .options()
            .into_iter()
            .find(|o| {
                !matches!(
                    o.action,
                    optcg_core::Action::Button {
                        kind: optcg_core::actions::ButtonKind::Cancel,
                        ..
                    }
                )
            })
            .expect("an option");
        let now = serial(app);
        send(app, UiCommand::Choose { serial: now, index: go.index });
        updates(app, 2);
    }
    panic!("never reached the trash pick: {:?}", play(app).session.options());
}

/// The Life card the [Trigger] position asks about: Gravity Blade Raging Tiger, whose [Trigger]
/// has words.
pub const TRIGGER_LIFE: &str = "OP06-058";

/// A game where the bot's Leader hit mine and I am asked whether to use the [Trigger] of the top
/// Life card, `TRIGGER_LIFE`. It is built as the play crate's `trigger_tray_title_follows_the_trigger`
/// builds its position, with the seats swapped so that I (P0) am the one asked.
pub fn trigger_game(app: &App) -> optcg_core::Game {
    use optcg_core::actions::ButtonKind;
    use optcg_core::{Action, ZoneKind};
    let db = app.world().resource::<Library>().db.clone();
    let mut g = Scenario::new(db, LEADERS)
        .turn(3, Seat::P1)
        .field(Seat::P1, &[FILLER])
        .life(Seat::P0, &[TRIGGER_LIFE, FILLER])
        .deck(Seat::P0, &[FILLER; 8])
        .deck(Seat::P1, &[FILLER; 8])
        .build();
    let attacker = g.zone(Seat::P1, ZoneKind::Leader)[0].0;
    let leader = g.zone(Seat::P0, ZoneKind::Leader)[0].0;
    let button = |kind| Action::Button { kind, choice: -1 };
    for action in [
        Action::Attack(attacker),
        Action::Pick(leader),
        button(ButtonKind::NoBlocker),
        button(ButtonKind::ResolveAttack),
    ] {
        g.apply(&action)
            .unwrap_or_else(|e| panic!("{action:?} was refused: {e}"));
    }
    assert_eq!(g.decision().actor, Seat::P0, "I am asked about the Life card");
    g
}

/// `app` at the [Trigger] question of `trigger_game`, drawn.
pub fn put_at_trigger(app: &mut App) {
    let game = trigger_game(app);
    play_mut(app).session = Session::around(game, Seat::P0);
    play_mut(app).speed = BotSpeed::Step;
    play_mut(app).dirty = true;
    updates(app, 3);
}

/// The position of the play crate's `my_characters_put_at_the_bottom_show_on_the_put_back_row`: the
/// bot's effect puts two of my Characters at the bottom of my deck, and I order them. No search
/// came before it.
pub fn put_at_bottom_game(app: &App) -> optcg_core::Game {
    use optcg_core::testing::uid;
    use optcg_core::{Action, ZoneKind};
    let db = app.world().resource::<Library>().db.clone();
    let mut g = Scenario::new(db, ["OP09-042", "OP17-039"])
        .turn(4, Seat::P1)
        .hand(Seat::P1, &["OP06-058"])
        .field(Seat::P0, &["ST25-002", "ST25-001"])
        .deck(Seat::P0, &[FILLER; 8])
        .deck(Seat::P1, &[FILLER; 8])
        .don(Seat::P1, 10, 0, 0)
        .build();
    let blade = uid(&g, Seat::P1, ZoneKind::Hand, "OP06-058");
    let cabaji = uid(&g, Seat::P0, ZoneKind::Characters, "ST25-002");
    let alvida = uid(&g, Seat::P0, ZoneKind::Characters, "ST25-001");
    g.apply(&Action::Activate {
        card: blade,
        choice: 0,
    })
    .expect("Gravity Blade plays");
    g.apply(&Action::Pick(cabaji)).expect("the first card");
    g.apply(&Action::Pick(alvida)).expect("the second card");
    while let [only @ Action::Pick(u)] = g.decision().options[..]
        && u >= optcg_core::effects::ORDER_BASE
    {
        g.apply(&only).expect("the order step");
    }
    assert_eq!(g.decision().actor, Seat::P0, "the owner orders the two");
    g
}

/// `app` at Rocks.D.Xebec's reveal: my Leader attacks, and I am asked to "Confirm the reveal" of
/// the card on top of my deck, with a card in my hand to trash. It is the position of the play
/// crate's `a_reveal_opens_no_window`.
pub fn put_at_rocks_reveal(app: &mut App) {
    use optcg_core::Action;
    put_in_position(app, |s| {
        s.turn(3, Seat::P0)
            .hand(Seat::P0, &[FILLER])
            .deck(Seat::P0, &[FILLER; 8])
            .deck(Seat::P1, &[FILLER; 8])
            .don(Seat::P0, 10, 0, 0)
    });
    let board = play(app).session.board(false);
    let (mine, theirs) = (board.me.leader.uid, board.opp.leader.uid);
    let take = |app: &mut App, want: &dyn Fn(&optcg_play::options::OptionView) -> bool| {
        let options = play(app).session.options();
        let found = options
            .iter()
            .find(|o| want(o))
            .unwrap_or_else(|| panic!("an option I want in {options:?}"));
        let (now, index) = (serial(app), found.index);
        send(app, UiCommand::Choose { serial: now, index });
        updates(app, 2);
    };
    take(app, &|o| Some(o.action) == mine.map(Action::Attack));
    take(app, &|o| Some(o.action) == theirs.map(Action::Pick));
    for _ in 0..8 {
        let options = play(app).session.options();
        if options.iter().any(|o| o.label == "Confirm the reveal") {
            return;
        }
        let go = options
            .iter()
            .find(|o| o.label.starts_with("Trash "))
            .or_else(|| options.first())
            .expect("an option");
        let (now, index) = (serial(app), go.index);
        send(app, UiCommand::Choose { serial: now, index });
        updates(app, 2);
    }
    panic!("no reveal: {:?}", play(app).session.options());
}

/// The game `replayed` plays: Zach's deck is buggy_user against rocks, Zach first, from this seed
/// with these random picks, until it has this many moves. The seed is one where the bot opens a
/// window (Show everything shows it) and Zach's Mr. 3
/// opens a search window inside those moves (`to_my_search` finds it).
pub const REPLAY_SEED: u64 = 4;
pub const REPLAY_PICKS: u64 = 1;
pub const REPLAY_MOVES: u64 = 60;

/// A replay of a game of about `REPLAY_MOVES` moves, opened on its first move, in a logic app.
pub fn replayed(dir: &Path) -> App {
    replay_in(app(dir), |_| {})
}

/// Plays the game of `replayed` in `app`, lets `leave` change `Play` just before the game goes
/// back to the start screen, then opens the game's file as a replay. The bot plays fast.
pub fn replay_in(app: App, leave: impl FnOnce(&mut Play)) -> App {
    replay_watching(app, leave, |_| {})
}

/// `replay_in`, with `before_open` given the game's file after the game is back at the start
/// screen and before the replay opens.
pub fn replay_watching(
    mut app: App,
    leave: impl FnOnce(&mut Play),
    before_open: impl FnOnce(&Path),
) -> App {
    let setup = GameSetup {
        mine: deck(&app, "buggy_user"),
        bots: deck(&app, "rocks"),
        me: Seat::P0,
        first: First::Me,
        seed: REPLAY_SEED,
    };
    send(&mut app, UiCommand::Start(setup));
    app.update();
    play_mut(&mut app).speed = BotSpeed::Fast;
    let mut rng = Rng::new(REPLAY_PICKS);
    for _ in 0..20_000 {
        if serial(&app) >= REPLAY_MOVES || matches!(play(&app).session.waiting(), Waiting::Over(_)) {
            break;
        }
        update_choosing(&mut app, &mut rng);
    }
    // The speed the game ends at is the one the replay starts at.
    play_mut(&mut app).speed = BotSpeed::Normal;
    leave(&mut play_mut(&mut app));
    let dir = app.world().resource::<Library>().playtests_dir.clone();
    let file = files(&dir).pop().expect("the game's file");
    send(&mut app, UiCommand::BackToStart);
    app.update();
    app.update();
    before_open(&file);
    send(&mut app, UiCommand::OpenReplay(file));
    app.update();
    app.update();
    app
}

/// Lets picking see the board as a window would: it works out which nodes show, so the pointer
/// can be over them. (`BoardPlugin` brings the button widget: a left click on a button is `Activate`.)
pub fn pickable(app: &mut App) {
    app.init_asset::<bevy::mesh::Mesh>()
        .init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>()
        .add_plugins(bevy::camera::visibility::VisibilityPlugin);
}

/// The mouse does `action` at `at`, in points, as the window reports it; then the updates that
/// follow run.
pub fn mouse(app: &mut App, at: Vec2, action: bevy::picking::pointer::PointerAction) {
    use bevy::picking::pointer::{Location, PointerId, PointerInput};
    // The window's own size: a point past 1280×800 is in a bigger window.
    let size = app
        .world_mut()
        .query::<&bevy::camera::RenderTarget>()
        .iter(app.world())
        .find_map(|t| match t {
            bevy::camera::RenderTarget::None { size } => Some(*size),
            _ => None,
        })
        .unwrap_or(UVec2::new(1280, 800));
    let location = Location {
        target: bevy::camera::NormalizedRenderTarget::None {
            width: size.x,
            height: size.y,
        },
        position: at,
    };
    app.world_mut()
        .write_message(PointerInput::new(PointerId::Mouse, location, action));
    updates(app, 2);
}

/// What the mouse is over now.
pub fn under_mouse(app: &App) -> Vec<Entity> {
    use bevy::picking::pointer::PointerId;
    app.world()
        .resource::<bevy::picking::hover::HoverMap>()
        .get(&PointerId::Mouse)
        .map(|hits| hits.keys().copied().collect())
        .unwrap_or_default()
}

/// Moves the mouse to `at` and says whether it is over `target` or a node inside it.
pub fn reaches(app: &mut App, at: Vec2, target: Entity) -> bool {
    use bevy::picking::pointer::PointerAction;
    mouse(app, at, PointerAction::Move { delta: Vec2::ZERO });
    under_mouse(app)
        .into_iter()
        .any(|e| e == target || under(app, e, target))
}

/// A primary click at `at`, where the mouse already is.
pub fn click_at(app: &mut App, at: Vec2) {
    use bevy::picking::pointer::{PointerAction, PointerButton};
    mouse(app, at, PointerAction::Press(PointerButton::Primary));
    mouse(app, at, PointerAction::Release(PointerButton::Primary));
}

pub fn under(app: &App, entity: Entity, root: Entity) -> bool {
    let mut at = entity;
    while let Some(parent) = app.world().get::<ChildOf>(at) {
        at = parent.parent();
        if at == root {
            return true;
        }
    }
    false
}

/// The first move at which Zach's search window shows, with the app left there. Fails when the
/// replay never reaches one.
pub fn to_my_search(app: &mut App) -> usize {
    let found = (0..=play(app).replay.as_ref().expect("a replay").replay.fits()).find(|&k| {
        let session = play(app).replay.as_ref().expect("a replay").replay.at(k);
        session
            .board(false)
            .popup
            .is_some_and(|p| p.kind == optcg_play::popup::PopUpKind::Search && !p.cards.is_empty())
    });
    let k = found.expect("the replayed game reaches Zach's search window");
    send(app, UiCommand::ReplayTo(k));
    updates(app, 2);
    assert_eq!(serial(app), k as u64);
    k
}

/// The one entity with `C`.
pub fn one<C: Component>(app: &mut App) -> Entity {
    let mut q = app.world_mut().query_filtered::<Entity, With<C>>();
    let all: Vec<Entity> = q.iter(app.world()).collect();
    assert_eq!(all.len(), 1, "exactly one {}", std::any::type_name::<C>());
    all[0]
}

/// The rectangle of the one entity with `C`.
pub fn rect_of<C: Component>(app: &mut App) -> Rect {
    let e = one::<C>(app);
    rect(app, e)
}

/// Closes the replay `app` has open, writes a copy of its game's file in the same folder with the
/// first log line of move 41 changed, so the copy replays to move 40 only, and opens the copy.
pub fn open_short_copy(app: &mut App) {
    let moves = play(app).replay.as_ref().expect("a replay").replay.moves();
    assert!(moves > 41, "the game has more than 41 moves");
    let line = play(app).replay.as_ref().expect("a replay").replay.at(40).log().len();
    let dir = app.world().resource::<Library>().playtests_dir.clone();
    let file = files(&dir).pop().expect("the game's file");
    let mut playtest = optcg_play::playtest::Playtest::load(&file).expect("the game's file loads");
    playtest.log[line].push_str(" (changed)");
    let copy = dir.join("short-copy.json");
    std::fs::write(&copy, serde_json::to_string(&playtest).expect("the copy writes"))
        .expect("the copy is saved");
    send(app, UiCommand::BackToStart);
    updates(app, 3);
    send(app, UiCommand::OpenReplay(copy));
    updates(app, 5);
}
