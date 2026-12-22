//! The board: the tools menu, the table and the side panel side by side, drawn from `Play` whenever
//! it is dirty. The two panels start closed and push the table aside, never over it (ruling R57):
//! with both closed the table is the whole window.
//!
//! The table is a frame (ruling R55): the bot's mat over mine in the middle of its width with the
//! banner between them, and a margin on each side. The left margin holds the player labels and my
//! hand, level with the bottom of my mat; the right margin the bot's hand, level with the top of
//! its mat, and beside my mat the moves spot (ruling R72) over End turn. The cards of the moment that no window holds are small in
//! the banner (ruling R61). The tools button is at the top of the left margin and the Log button at
//! the top of the right one. Every box comes from
//! `optcg_play::Board`, so the tree holds only cards Zach may see. The bot's hand is backs, but
//! for the cards Zach knows, unless show-everything is on.
//!
//! Every option has one button, beside what it acts on (ruling R21): `Buttons` says where.
//!
//! The tree is spawned once per game. A redraw follows a move, a selection or a switch, and fills
//! only the table, the tools menu and Show everything's hidden lists again. The side panel and the
//! Log are spawned when they open and despawned when they close; the Log changes in place, and its
//! scroll area keeps its position. The reader that shows a card large is its own root (`reader`).

use std::collections::{HashMap, HashSet};

use bevy::asset::AssetLoadFailedEvent;
use bevy::ecs::system::SystemParam;
use bevy::input::mouse::MouseScrollPixelsPerLine;
use bevy::picking::{Pickable, PickingSystems};
use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::ui::{ComputedUiRenderTargetInfo, UiSystems};
use optcg_cards::CardIdx;
use optcg_core::Uid;
use optcg_play::board::{Board, SideBoard};

use crate::arrow::ArrowHead;
use crate::art::CardArt;
use crate::buttons::{Buttons, Picks};
use crate::card::{Click, HAND, fan_slot, fanned};
use crate::panel::{self, HiddenLists, Kept, LogSection, SidePanel};
use crate::popup::{LookCards, MomentCards};
use crate::style;
use crate::tools::{ConcedeArm, ToolsPanel};
use crate::{Play, SaveProblem, Screen, StartPlugin, Whose};

#[derive(Component)]
pub struct BoardRoot;

/// One card of the bot's hand, face down. It carries no uid and no card.
#[derive(Component)]
pub struct CardBack;

/// My hand, at the bottom of the left margin (ruling R49).
#[derive(Component)]
pub struct MyHand;

/// The table's left margin, beside the mats: the player labels and my hand (ruling R55).
#[derive(Component)]
pub struct LeftMargin;

/// The table's right margin, beside the mats: the bot's hand and End turn (rulings R55 and R61).
#[derive(Component)]
pub struct RightMargin;

/// The bot's hand, at the top of the right margin (rulings R48 and R55).
#[derive(Component)]
pub struct BotHand;

/// The part of the board a redraw fills again: the tools menu, the table (the pop-up window
/// included) and Show everything's hidden lists. The side panel's Log lasts from the time it opens
/// to the time it closes, so it keeps its scroll position and its state.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Slot {
    Tools,
    Table,
    Hidden,
}

/// Where a panel opens: the left edge or the right. A dock is empty, and takes no room, while its
/// panel is closed.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Dock {
    Left,
    Right,
}

/// The board's own systems: the redraw, the log, the reader, the flag dialog and emptying the
/// moves spot. They need no window, so the headless tests run them as they are.
pub struct BoardPlugin;

impl Plugin for BoardPlugin {
    fn build(&self, app: &mut App) {
        // The replay bar's slider. The window's own app has it from `DefaultPlugins`.
        if !app.is_plugin_added::<bevy::ui_widgets::SliderPlugin>() {
            app.add_plugins(bevy::ui_widgets::SliderPlugin);
        }
        app.add_plugins(crate::primary_button::PrimaryButtonPlugin)
            .add_systems(
            Update,
            (
                follow_table_scale,
                panel::remember_scroll::<MomentCards>,
                panel::remember_scroll::<LookCards>,
                // Before the redraw, which clears `Play.dirty`.
                crate::reader::sync_reader,
                rebuild_board,
                panel::sync_log,
                crate::flag::sync_dialog,
                crate::replay::sync_bar,
            )
                .chain()
                .after(crate::driver::drive)
                .run_if(resource_exists::<Play>),
        )
        .add_systems(
            PostUpdate,
            (
                crate::arrow::place_arrows,
                crate::popup::place_window,
                crate::replay::place_bar,
                crate::moves::fit_names,
                crate::card_grid::fit_labels,
            )
                .after(UiSystems::Layout),
        )
        .add_message::<PointerClick>()
        .add_systems(
            PreUpdate,
            (
                crate::moves::close_on_click_elsewhere,
                crate::reader::close_on_click,
            )
                .after(PickingSystems::Last)
                .before(crate::commands::apply_commands)
                .run_if(resource_exists::<Play>),
        )
        .init_resource::<MouseScrollPixelsPerLine>()
        .init_resource::<ConcedeArm>()
        .init_resource::<Kept<MomentCards>>()
        .init_resource::<Kept<LookCards>>()
        .init_resource::<crate::popup::WindowTop>()
        .init_resource::<crate::popup::WindowRight>()
        .init_resource::<TableScale>()
        .init_resource::<crate::replay::BarHeight>()
        .init_resource::<crate::don::LastDonClick>()
        .add_systems(Update, crate::tools::disarm_concede.before(rebuild_board))
        // The highlight needs no window: the headless tests see it as the window does.
        .add_systems(
            Update,
            (
                crate::buttons::paint_highlights,
                crate::don::paint_lit,
                crate::don::say_held,
            )
                .run_if(resource_exists::<Play>),
        )
        .add_systems(OnExit(Screen::Playing), close);
    }
}

/// Draws the start pages and the board. Needs a window.
pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((StartPlugin, BoardPlugin))
            .add_systems(Startup, (crate::art::load_art, crate::arrow::make_head))
            .add_systems(
                Update,
                (
                    crate::flag::keys,
                    crate::arrange::grab_cursor,
                    redraw_failed_pictures,
                )
                    .run_if(resource_exists::<Play>),
            )
            .add_systems(
                PostUpdate,
                (panel::follow_log, panel::hide_idle_scrollbars).after(UiSystems::Layout),
            );
    }
}

/// Takes the board, the reader and the flag dialog away on leaving the game.
fn close(
    mut commands: Commands,
    roots: Query<Entity, With<BoardRoot>>,
    dialogs: Query<Entity, With<crate::flag::FlagDialog>>,
    readers: Query<Entity, With<crate::reader::CardReader>>,
) {
    for root in roots.iter().chain(&dialogs).chain(&readers) {
        commands.entity(root).despawn();
    }
}

/// A picture that fails to load is drawn as a text box at the next redraw.
fn redraw_failed_pictures(
    mut failed: MessageReader<AssetLoadFailedEvent<Image>>,
    mut play: ResMut<Play>,
) {
    if failed.read().count() > 0 {
        play.dirty = true;
    }
}

/// The table's inner edge, in points.
const TABLE_EDGE: f32 = 3.0;
/// The room between a mat and the banner, in points.
const MATS_GAP: f32 = 4.0;
/// The tools menu's width and the side panel's, in points at 1280×800, grown by the row scale
/// (ruling R57).
pub const TOOLS_PANEL: f32 = 220.0;
pub const SIDE_PANEL: f32 = 280.0;
/// The banner strip's height between the mats, in points at 1280×800, grown by the row scale
/// (ruling R55): the step's words in two lines and one row of buttons.
pub(crate) const BANNER: f32 = 64.0;
/// A margin's least width, its inner edge and the room between its parts, in points at 1280×800
/// (ruling R55): two hand cards side by side with room around them, and five a row in my hand
/// each showing `LEAST_SHOWN` of its width.
pub(crate) const MARGIN_MIN: f32 = 180.0;
pub(crate) const MARGIN_EDGE: f32 = 3.0;
const MARGIN_GAP: f32 = 6.0;
/// The least of its width a card of my hand shows in one row, in points at 1280×800. Less, and my
/// hand takes two rows (ruling R49).
const LEAST_SHOWN: f32 = 24.0;
/// The room between the cards of a hand, in points at 1280×800.
const HAND_GAP: f32 = 5.0;

/// How much bigger the margins and the banner and the mats are drawn than at 1280×800. The margins
/// and the banner grow with the window's height, but no faster than its width, so they keep their
/// share of the table. The mats grow as far as the room between the least margins, in the table
/// that the open panels leave, allows (`mat::fits`).
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct TableScale {
    pub row: f32,
    pub mat: f32,
}

impl Default for TableScale {
    fn default() -> Self {
        TableScale { row: 1.0, mat: 1.0 }
    }
}

/// A panel's width in whole points at row scale `row`.
fn panel_width(base: f32, row: f32) -> f32 {
    (base * row).round()
}

/// Whether the side panel is open: with the Log, or with Show everything's lists.
fn side_open(play: &Play) -> bool {
    play.log_open || play.show_all
}

/// Follows the window's size and the open panels, and redraws the board when the table's scale
/// changes. The table is the window less the panels that are open.
fn follow_table_scale(
    roots: Query<&ComputedUiRenderTargetInfo, With<BoardRoot>>,
    mut scale: ResMut<TableScale>,
    mut play: ResMut<Play>,
) {
    let Some(size) = roots
        .iter()
        .map(ComputedUiRenderTargetInfo::logical_size)
        .find(|s| s.x > 0.0 && s.y > 0.0)
    else {
        return;
    };
    let row = (size.y / 800.0).min(size.x / 1280.0);
    let tools = if play.tools_open {
        panel_width(TOOLS_PANEL, row)
    } else {
        0.0
    };
    let side = if side_open(&play) {
        panel_width(SIDE_PANEL, row)
    } else {
        0.0
    };
    let table = size.x - tools - side - 2.0 * TABLE_EDGE;
    let room = Vec2::new(
        table - 2.0 * MARGIN_MIN * row,
        size.y - 2.0 * TABLE_EDGE - 2.0 * MATS_GAP - banner_height(row),
    );
    let now = TableScale {
        row,
        mat: crate::mat::fits(room),
    };
    if (now.row - scale.row).abs() > 0.001 || (now.mat - scale.mat).abs() > 0.001 {
        *scale = now;
        play.dirty = true;
    }
}

/// The banner's height in whole points at row scale `row`.
fn banner_height(row: f32) -> f32 {
    (BANNER * row).round()
}

/// What a redraw reads: the game, the pictures, each card's id and stripe color, the selected
/// card with its why-not lines, where each option's button goes, the cards selected for
/// a step that picks several, how far the window's cards are scrolled, and
/// the scales of the margins and the mats. It notes where it draws each card of the mats, for
/// the attack arrow.
pub(crate) struct Draw<'a> {
    pub play: &'a Play,
    pub board: &'a Board,
    pub popup_scroll: f32,
    /// Where the window's top was last laid, if it was.
    pub window_top: Option<f32>,
    /// Where the window's right edge was last laid in a replay, if it was.
    pub window_right: Option<f32>,
    pub row_scale: f32,
    pub mat_scale: f32,
    pub picks: Option<Picks>,
    /// The kinds of DON!! chosen for this step that the table doesn't show yet, one for each
    /// (the step says which, also in a replay).
    pub don_chosen: Vec<optcg_core::DonSpot>,
    /// In a replay, the cards the drawn window offered, which look as they did in play (outlined,
    /// the rest of the window faded) and are only read. Empty in play.
    pub offered: HashSet<Uid>,
    pub on_mats: HashMap<Uid, Entity>,
    arrow_head: Option<Handle<Image>>,
    art: Option<&'a mut CardArt>,
    faces: HashMap<CardIdx, (String, Color)>,
    /// The selected card, if the board draws it.
    pub selected: Option<Uid>,
    /// The card whose moves the spot shows: the selected card, once its box is drawn. A card drawn
    /// twice fills the spot once.
    pub spot: Option<Uid>,
    pub why: Option<&'a [String]>,
    pub buttons: Buttons,
    pub concede_armed: bool,
    /// The replay bar's height when it was last laid out, for the margin's spacer.
    pub bar_height: f32,
    /// Why the last save failed, while it did.
    pub save_problem: Option<&'a str>,
}

impl Draw<'_> {
    /// A length in a margin, the banner or the window: `n` points at 1280×800, grown by the
    /// row scale, to whole points.
    pub(crate) fn row(&self, n: f32) -> Val {
        px((n * self.row_scale).round())
    }

    /// A length on the mats: `n` points at 1280×800, grown by the mats' scale.
    pub(crate) fn mat(&self, n: f32) -> Val {
        px(crate::mat::length(n, self.mat_scale))
    }

    pub(crate) fn face(&mut self, card: CardIdx) -> (String, Color) {
        let play = self.play;
        self.faces
            .entry(card)
            .or_insert_with(|| {
                let detail = play.session.detail(card);
                let stripe = detail
                    .colors
                    .first()
                    .map_or(style::MUTED, |c| style::card_color(c));
                (detail.id, stripe)
            })
            .clone()
    }

    pub(crate) fn small_picture(&mut self, card: CardIdx) -> Option<Handle<Image>> {
        let (id, _) = self.face(card);
        self.art.as_deref_mut()?.small(&id)
    }

    pub(crate) fn don_icon(&mut self) -> Option<Handle<Image>> {
        self.art.as_deref_mut()?.don()
    }

    pub(crate) fn back(&mut self) -> Option<Handle<Image>> {
        self.art.as_deref_mut()?.back()
    }
}

/// The why-not lines of the selected card, asked for again only when the game, the selection
/// or the decision changes.
#[derive(Default)]
pub struct WhyCache {
    key: Option<(u64, bool, Uid, u64)>,
    lines: Vec<String>,
}

/// The board as it stands: its root, its slots, its docks and the parts of the panels.
#[derive(SystemParam)]
pub struct Tree<'w, 's> {
    roots: Query<'w, 's, Entity, With<BoardRoot>>,
    slots: Query<'w, 's, (Entity, &'static Slot)>,
    docks: Query<'w, 's, (Entity, &'static Dock)>,
    sides: Query<'w, 's, Entity, With<SidePanel>>,
    lists: Query<'w, 's, Entity, With<HiddenLists>>,
    logs: Query<'w, 's, Entity, With<LogSection>>,
    tools: Query<'w, 's, Entity, With<ToolsPanel>>,
}

/// What the board shows besides `Play`: why a save failed, whether Concede waits for its second
/// click, and the arrow head's picture.
#[derive(SystemParam)]
pub struct Extras<'w> {
    save_problem: Res<'w, SaveProblem>,
    concede: Option<Res<'w, ConcedeArm>>,
    arrow_head: Option<Res<'w, ArrowHead>>,
}

/// Where the lists that keep their scroll were, and the table's scale.
#[derive(SystemParam)]
pub struct KeptScrolls<'w> {
    moment: Res<'w, Kept<MomentCards>>,
    look: Res<'w, Kept<LookCards>>,
    scale: Res<'w, TableScale>,
    window_top: Res<'w, crate::popup::WindowTop>,
    window_right: Res<'w, crate::popup::WindowRight>,
    bar: Res<'w, crate::replay::BarHeight>,
}


/// When `Play.dirty`, opens or closes the panels as `Play` says, and draws the tools menu and the
/// table again from `Play`. The first time, it spawns the whole board around them.
pub fn rebuild_board(
    mut commands: Commands,
    mut play: ResMut<Play>,
    tree: Tree,
    mut art: Option<ResMut<CardArt>>,
    extras: Extras,
    kept: KeptScrolls,
    mut why: Local<WhyCache>,
) {
    let scale = &kept.scale;
    if !play.dirty && !tree.roots.is_empty() {
        return;
    }
    let board = play.session.board(play.show_all);
    // Only a card this board draws may be read about: a stale selection of a card that is hidden
    // now shows nothing.
    let selected = play.selected.filter(|&uid| board.find(uid).is_some());
    let why_lines = match selected {
        Some(uid) => {
            let key = (play.game_id(), play.show_all, uid, play.session.serial());
            if why.key != Some(key) {
                why.lines = play.session.why_not(uid, play.show_all);
                why.key = Some(key);
            }
            Some(why.lines.as_slice())
        }
        None => None,
    };
    let (docks, mut slots) = if tree.roots.is_empty() {
        spawn_board(&mut commands)
    } else {
        let dock = |which| {
            tree.docks
                .iter()
                .find(|(_, d)| **d == which)
                .map(|(e, _)| e)
                .expect("the board keeps its docks")
        };
        (
            Docks {
                left: dock(Dock::Left),
                right: dock(Dock::Right),
            },
            tree.slots.iter().map(|(e, s)| (e, *s)).collect(),
        )
    };
    sync_panels(&mut commands, &play, &tree, docks, scale.row, &mut slots);
    let mut d = Draw {
        play: &play,
        board: &board,
        popup_scroll: if play.trash.is_some() {
            kept.look.at(&play)
        } else {
            kept.moment.at(&play)
        },
        window_top: Some(kept.window_top.0).filter(|&t| t > 0.0),
        window_right: Some(kept.window_right.0).filter(|&r| r > 0.0),
        row_scale: scale.row,
        mat_scale: scale.mat,
        picks: picks(&play, &board).filter(|_| !play.replaying()),
        don_chosen: board.don_chosen.clone(),
        offered: if play.replaying() {
            offered(&board)
        } else {
            HashSet::new()
        },
        on_mats: HashMap::new(),
        arrow_head: extras.arrow_head.as_deref().map(|h| h.0.clone()),
        art: art.as_deref_mut(),
        faces: HashMap::new(),
        selected,
        spot: None,
        why: why_lines,
        buttons: Buttons::new(&board, play.session.options(), play.session.serial()),
        concede_armed: extras.concede.is_some_and(|c| c.armed()),
        bar_height: kept.bar.0,
        save_problem: extras.save_problem.0.as_deref(),
    };
    for (entity, slot) in slots {
        let mut e = commands.entity(entity);
        e.despawn_related::<Children>();
        match slot {
            Slot::Tools => e.with_children(|menu| crate::tools::fill(menu, &d)),
            Slot::Table => e.with_children(|col| table(col, &mut d)),
            Slot::Hidden => e.with_children(|h| {
                if let Some(hidden) = &d.board.hidden {
                    panel::hidden_cards(h, hidden);
                }
            }),
        };
    }
    play.dirty = false;
}

/// The two docks, where the panels open.
struct Docks {
    left: Entity,
    right: Entity,
}

/// The lasting tree: a dock for the tools menu, the table, and a dock for the side panel, side by
/// side. Returns the docks and the slots to fill.
fn spawn_board(commands: &mut Commands) -> (Docks, Vec<(Entity, Slot)>) {
    let dock = |which| {
        (
            which,
            Node {
                flex_shrink: 0.0,
                min_height: px(0),
                ..default()
            },
        )
    };
    let (mut left, mut right) = (Entity::PLACEHOLDER, Entity::PLACEHOLDER);
    let mut slots = Vec::new();
    commands
        .spawn((
            BoardRoot,
            // A root's automatic minimum size is its content's: wrapped text measured at its
            // narrowest is very tall. Without zero minimums the board outgrows the window.
            Node {
                width: percent(100),
                height: percent(100),
                min_width: px(0),
                min_height: px(0),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(style::BACKGROUND),
        ))
        .with_children(|root| {
            left = root.spawn(dock(Dock::Left)).id();
            // No scrolling: at 1280×800 the whole table fits, and the cards grow with the
            // window. The table takes what the open panels leave.
            let table = root
                .spawn((
                    Slot::Table,
                    Node {
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        min_width: px(0),
                        min_height: px(0),
                        padding: UiRect::all(px(TABLE_EDGE)),
                        ..default()
                    },
                ))
                .id();
            slots.push((table, Slot::Table));
            right = root.spawn(dock(Dock::Right)).id();
        });
    (Docks { left, right }, slots)
}

/// Opens or closes the panels as `Play` says, and sizes the open ones for the window. The tools
/// menu is spawned empty and filled with the other slots; the side panel holds the lists of hidden
/// cards, when Show everything is on, over the Log, when it is open, each spawned or despawned on
/// its own, so the Log keeps its scroll while the lists come and go.
fn sync_panels(
    commands: &mut Commands,
    play: &Play,
    tree: &Tree,
    docks: Docks,
    row: f32,
    slots: &mut Vec<(Entity, Slot)>,
) {
    let (tools_width, side_width) = (
        panel_width(TOOLS_PANEL, row),
        panel_width(SIDE_PANEL, row),
    );
    let width = |commands: &mut Commands, panel: Entity, width: f32| {
        commands
            .entity(panel)
            .entry::<Node>()
            .and_modify(move |mut node| node.width = px(width));
    };
    let gone = |slots: &mut Vec<(Entity, Slot)>, which: Slot| slots.retain(|&(_, s)| s != which);
    match (play.tools_open, tree.tools.single().ok()) {
        (true, None) => {
            let menu = commands
                .spawn((Slot::Tools, crate::tools::panel(tools_width)))
                .id();
            commands.entity(docks.left).add_child(menu);
            slots.push((menu, Slot::Tools));
        }
        (true, Some(menu)) => width(commands, menu, tools_width),
        (false, Some(menu)) => {
            commands.entity(menu).despawn();
            gone(slots, Slot::Tools);
        }
        (false, None) => {}
    }
    let panel = match (side_open(play), tree.sides.single().ok()) {
        (true, None) => {
            let panel = commands.spawn(panel::side_panel(side_width)).id();
            commands.entity(docks.right).add_child(panel);
            Some(panel)
        }
        (true, Some(panel)) => {
            width(commands, panel, side_width);
            Some(panel)
        }
        (false, Some(panel)) => {
            commands.entity(panel).despawn();
            gone(slots, Slot::Hidden);
            None
        }
        (false, None) => None,
    };
    let Some(panel) = panel else { return };
    match (play.show_all, tree.lists.single().ok()) {
        (true, None) => {
            let lists = commands
                .spawn((Slot::Hidden, panel::hidden_lists()))
                .id();
            commands.entity(panel).insert_children(0, &[lists]);
            slots.push((lists, Slot::Hidden));
        }
        (false, Some(lists)) => {
            commands.entity(lists).despawn();
            gone(slots, Slot::Hidden);
        }
        _ => {}
    }
    match (play.log_open, tree.logs.single().ok()) {
        (true, None) => {
            commands.entity(panel).with_children(panel::spawn_log_section);
        }
        (false, Some(log)) => commands.entity(log).despawn(),
        _ => {}
    }
}

/// The cards the window a replay draws offers (rulings R64, R65 and R67): those of a step that
/// picks several when I decide it, else those of the window's step, mine or the bot's.
fn offered(board: &Board) -> HashSet<Uid> {
    match (&board.many, crate::popup::shown(board)) {
        (Some(many), _) if board.my_decision => many.cards.iter().copied().collect(),
        (_, Some(window)) => window
            .take
            .iter()
            .flat_map(|take| take.offered.iter().copied())
            .collect(),
        _ => HashSet::new(),
    }
}

/// The selection of my step that picks cards, while I decide it (ruling R39): the cards selected
/// this decision, and those that can join them. A step that picks several is the board's `many`;
/// a step of the pop-up window that takes one card is the window's `take`.
fn picks(play: &Play, board: &Board) -> Option<Picks> {
    if !board.my_decision {
        return None;
    }
    let (cards, most, exact, many) = match (&board.many, crate::popup::shown(board)) {
        (Some(many), _) => (many.cards.clone(), many.most, many.exact, Some(many.clone())),
        (None, Some(window)) => {
            let take = window.take.as_ref()?;
            (take.offered.clone(), take.most, take.exact, None)
        }
        (None, None) => return None,
    };
    let selected: Vec<Uid> = play
        .picked()
        .into_iter()
        .filter(|u| cards.contains(u))
        .collect();
    let selectable = if many.is_none() && most == 1 {
        // A second card replaces the one selected.
        cards.iter().copied().filter(|u| !selected.contains(u)).collect()
    } else if selected.len() < most {
        cards
            .iter()
            .copied()
            .filter(|u| !selected.contains(u))
            .filter(|&u| {
                let mut with = selected.clone();
                with.push(u);
                play.session.picks_fit(&with)
            })
            .collect()
    } else {
        HashSet::new()
    };
    Some(Picks {
        cards,
        most,
        exact,
        many,
        selected,
        selectable,
    })
}

/// The table: the bot's mat over mine in the middle of its width, with the banner between them, a
/// margin on each side, and over them all the attack arrow and the pop-up window, when one is up.
/// The margins share what the mats leave equally, each at least `MARGIN_MIN` (ruling R55).
fn table(t: &mut ChildSpawnerCommands, d: &mut Draw) {
    let board = d.board;
    t.spawn((LeftMargin, margin(d))).with_children(|l| {
        // The regions share the height as the mats do, so a label stands beside its mat and my
        // hand at the foot of mine.
        l.spawn(region()).with_children(|r| {
            // The tools button, the turn and, after a failed save, "Not saved".
            crate::tools::header(r, d);
            label(r, Whose::Bots, d);
        });
        l.spawn(Node {
            height: px(banner_height(d.row_scale) + 2.0 * MATS_GAP),
            flex_shrink: 0.0,
            ..default()
        });
        l.spawn(region()).with_children(|r| {
            label(r, Whose::Mine, d);
            r.spawn(Node {
                flex_grow: 1.0,
                ..default()
            });
            my_hand(r, &board.me, d);
        });
    });
    t.spawn(Node {
        width: px(crate::mat::width(d.mat_scale)),
        flex_shrink: 0.0,
        min_height: px(0),
        flex_direction: FlexDirection::Column,
        row_gap: px(MATS_GAP),
        ..default()
    })
    .with_children(|mats| {
        crate::mat::mat(mats, &board.opp, Whose::Bots, d);
        crate::center::banner(mats, banner_height(d.row_scale), d);
        crate::mat::mat(mats, &board.me, Whose::Mine, d);
    });
    // Like the left margin, in the mats' own shares: the bot's hand beside its mat, and the spot
    // and End turn beside mine, so the spot's top is level with the top of my mat. No gaps of its
    // own, for the mats' gaps are the banner's.
    t.spawn((
        RightMargin,
        Node {
            row_gap: px(0),
            ..margin(d)
        },
    ))
    .with_children(|r| {
        r.spawn(region()).with_children(|r| bot_hand(r, &board.opp, d));
        r.spawn(Node {
            height: px(banner_height(d.row_scale) + 2.0 * MATS_GAP),
            flex_shrink: 0.0,
            ..default()
        });
        r.spawn(Node {
            row_gap: d.row(MARGIN_GAP),
            ..region()
        })
        .with_children(|r| {
            crate::moves::area(r, d);
            end_turn_place(r, d);
        });
        // In a replay, the replay bar lies over the foot of the margin, and this room is its own.
        if d.play.replaying() {
            r.spawn((
                crate::replay::BarSpacer,
                Node {
                    height: px(d.bar_height),
                    margin: UiRect::top(d.row(MARGIN_GAP)),
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
        }
    });
    crate::popup::window(t, d);
    let attack = board
        .battle
        .as_ref()
        .and_then(|b| Some((*d.on_mats.get(&b.attacker)?, *d.on_mats.get(&b.defender?)?)));
    if let Some(cards) = attack {
        let color = if board.my_turn {
            style::MINE
        } else {
            style::BOTS
        };
        crate::arrow::spawn(t, cards, color, d.arrow_head.clone());
    }
}

/// End turn's place, at the foot of the right margin: End turn while it is offered, else a hidden
/// button of its size, so the spot above it never moves. A hidden window's bar takes the place
/// instead, and a replay has neither.
fn end_turn_place(r: &mut ChildSpawnerCommands, d: &mut Draw) {
    if let Some(o) = d.buttons.end_turn.take() {
        r.spawn(Node {
            justify_content: JustifyContent::Center,
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|b| crate::buttons::end_turn_button(b, d.buttons.serial, &o));
    } else if !crate::popup::bar(r, d) && !d.play.replaying() {
        r.spawn(Node {
            justify_content: JustifyContent::Center,
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|b| {
            b.spawn((
                style::button("\u{a0}", style::Look::Plain),
                Visibility::Hidden,
                Pickable::IGNORE,
            ));
        });
    }
}

/// A margin: it takes half of what the mats leave, never less than `MARGIN_MIN`, and holds its
/// parts top to bottom.
fn margin(d: &Draw) -> Node {
    Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_width: d.row(MARGIN_MIN),
        min_height: px(0),
        flex_direction: FlexDirection::Column,
        row_gap: d.row(MARGIN_GAP),
        padding: UiRect::horizontal(d.row(MARGIN_EDGE)),
        ..default()
    }
}

/// The part of the left margin beside one mat: the two share its height as the mats do.
fn region() -> Node {
    Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_height: px(0),
        flex_direction: FlexDirection::Column,
        ..default()
    }
}

/// A player's label in the left margin: "You · Blackbeard" or "Bot · Buggy", the name cut with
/// "…" when it is wider than the margin, and under it "(picked at random)" for a deck Random picked
/// in the game started now.
#[derive(Component)]
pub struct PlayerLabel(pub Whose);

/// A player's label, in the player's color.
fn label(p: &mut ChildSpawnerCommands, whose: Whose, d: &Draw) {
    let (who, color, deck) = match whose {
        Whose::Mine => ("You", style::MINE, &d.play.setup.mine.name),
        Whose::Bots => ("Bot", style::BOTS, &d.play.setup.bots.name),
    };
    let line = format!("{who} \u{b7} {deck}");
    // A window lies over the margin's right part, and would cut the label to a stub at its edge.
    let visibility = if crate::popup::open(d.play, d.board).is_some() {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    let note = d.play.at_random.of(whose);
    p.spawn((
        PlayerLabel(whose),
        Node {
            flex_direction: FlexDirection::Column,
            flex_shrink: 0.0,
            ..default()
        },
        visibility,
    ))
    .with_children(|label| {
        label.spawn((
            style::text(line.clone(), style::HEADING, color),
            TextLayout::no_wrap(),
            crate::card_grid::Fitted::new(&line),
            Node {
                align_self: AlignSelf::FlexStart,
                flex_shrink: 0.0,
                ..default()
            },
        ));
        if note {
            label.spawn(style::text("(picked at random)", style::SMALL, style::MUTED));
        }
    });
}

/// A row of hand-size cards across a margin: side by side while they fit, then each
/// covering the right of the one before it, the last whole.
fn fan_row(d: &Draw) -> Node {
    Node {
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        column_gap: d.row(HAND_GAP),
        min_width: px(0),
        min_height: d.row(HAND.1),
        ..default()
    }
}

/// A card of the bot's hand that I know, drawn face up in place of one of its backs.
#[derive(Component)]
pub struct KnownCard;

/// How many cards the bot holds, in words: "1 card" or "N cards", and ", K known" when I know
/// some, which stays on one line.
fn count_words(n: usize, known: usize) -> String {
    let cards = if n == 1 {
        "1 card".to_owned()
    } else {
        format!("{n} cards")
    };
    match known {
        0 => cards,
        k => format!("{cards}, {k}\u{a0}known"),
    }
}

/// The bot's hand (rulings R48 and R55): how many cards it holds in big words, over one card per card at
/// hand size, so its counters can be weighed. With show-everything on they are its cards face up;
/// otherwise a back for each card I don't know, then the cards I know face up, tagged "Known".
fn bot_hand(l: &mut ChildSpawnerCommands, side: &SideBoard, d: &mut Draw) {
    let n = usize::from(side.hand_count);
    let known = if d.play.show_all { 0 } else { side.hand.len() };
    l.spawn((
        BotHand,
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(2),
            flex_shrink: 0.0,
            ..default()
        },
    ))
    .with_children(|h| {
        // The Log button is at the top right of the margin, beside the count.
        h.spawn(Node {
            align_items: AlignItems::FlexStart,
            column_gap: d.row(MARGIN_GAP),
            ..default()
        })
        .with_children(|top| {
            top.spawn(Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|count| {
                count.spawn(style::centered(
                    count_words(n, known),
                    style::TITLE,
                    style::TEXT,
                ));
            });
            top.spawn(panel::log_button(d.play.log_open));
        });
        h.spawn(fan_row(d)).with_children(|r| {
            if d.play.show_all {
                for (i, b) in side.hand.iter().enumerate() {
                    fanned(r, b, d, Click::Moves, None, i + 1 == n);
                }
                return;
            }
            let back = d.back();
            let unknown = n.saturating_sub(side.hand.len());
            let (w, h) = (d.row(HAND.0), d.row(HAND.1));
            for i in 0..unknown {
                r.spawn(fan_slot(w, h, i + 1 == n)).with_children(|slot| {
                    let mut e = slot.spawn((
                        CardBack,
                        Node {
                            width: w,
                            height: h,
                            flex_shrink: 0.0,
                            border_radius: BorderRadius::all(px(4)),
                            ..default()
                        },
                        BackgroundColor(style::CARD_BACK),
                    ));
                    if let Some(back) = &back {
                        e.insert(ImageNode::new(back.clone()));
                    }
                });
            }
            for (i, b) in side.hand.iter().enumerate() {
                let last = unknown + i + 1 == n;
                let e = fanned(r, b, d, Click::Moves, Some("Known"), last);
                r.commands().entity(e).insert(KnownCard);
            }
        });
    });
}

/// How many cards of my hand of `n` share a row: all of them while each shows at least
/// `LEAST_SHOWN` of its width, else half, in two rows.
fn per_row(n: usize) -> usize {
    let inner = MARGIN_MIN - 2.0 * MARGIN_EDGE;
    let shown = (inner - HAND.0) / (n.max(2) - 1) as f32;
    if shown >= LEAST_SHOWN {
        n
    } else {
        n.div_ceil(2)
    }
}

/// My hand at the bottom of the left margin (ruling R49), at hand size, in one row or two, the
/// first row holding the first cards.
fn my_hand(l: &mut ChildSpawnerCommands, side: &SideBoard, d: &mut Draw) {
    l.spawn((
        MyHand,
        Node {
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            row_gap: d.row(HAND_GAP),
            min_height: d.row(HAND.1),
            flex_shrink: 0.0,
            ..default()
        },
    ))
    .with_children(|h| {
        if side.hand.is_empty() {
            h.spawn(style::centered(
                "Your hand is empty.",
                style::SMALL,
                style::MUTED,
            ));
            return;
        }
        for row in side.hand.chunks(per_row(side.hand.len())) {
            h.spawn(fan_row(d)).with_children(|r| {
                for (i, b) in row.iter().enumerate() {
                    fanned(r, b, d, Click::Moves, None, i + 1 == row.len());
                }
            });
        }
    });
}
