//! The board: the playing page, drawn from `Play` whenever it is dirty. Three parts side by side
//! (`frame`): on the left the two labels, each beside its mat, and my hand at the foot; in the
//! middle the two mats, the AI's over mine; on the right the AI's hand, then the panel (the
//! question, the card I clicked, the log or Tools), **End turn**, and **Tools** and **Concede**.
//! The parts' widths come from the window alone, so nothing moves when a card is clicked or Tools
//! open.
//!
//! Every option has one button, beside what it acts on (ruling R21), or is a green card on the
//! table: `Buttons` says where. Every box comes from `optcg_play::Board`, so the tree holds only
//! cards I may see. The AI's hand is backs, but for the cards I know, unless Show everything is on.
//!
//! The tree is spawned once per game. A redraw follows a move, a selection or a switch, and fills
//! only the table and the parts of the right part. The log, Show everything's lists and Tools are
//! spawned once and switched on and off, so the log keeps its scroll. The reader that shows a card
//! large is its own root (`reader`).

use std::collections::{HashMap, HashSet};

use bevy::asset::AssetLoadFailedEvent;
use bevy::ecs::system::SystemParam;
use bevy::input::mouse::MouseScrollPixelsPerLine;
use bevy::picking::{Pickable, PickingSystems};
use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::ui::{ComputedUiRenderTargetInfo, UiSystems};
use optcg_cards::CardIdx;
use optcg_core::effects::ORDER_BASE;
use optcg_core::{Action, Phase, Uid};
use optcg_play::board::Board;

use crate::arrow::ArrowHead;
use crate::art::CardArt;
use crate::buttons::{Buttons, Picks};
use crate::frame::{self, LeftPart, MATS_GAP, Mats, RightPart, TABLE_EDGE};
use crate::panel::{self, HiddenLists, Kept, LogSection};
use crate::popup::{LookCards, MomentCards};
use crate::style;
use crate::tools::{ConcedeArm, ToolsPanel};
use crate::{Play, SaveProblem, Screen, StartPlugin, UiCommand, Whose};

#[derive(Component)]
pub struct BoardRoot;

/// The part of the board a redraw fills again: the table, and the parts of the right part.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Slot {
    /// The left part and the mats, with the pop-up window and the arrow over them.
    Table,
    /// The AI's hand, at the top of the right part.
    Hand,
    /// The question.
    Question,
    /// The clicked card.
    Card,
    /// Show everything's hidden lists, over the log.
    Hidden,
    /// Tools, in place of the log.
    Tools,
    /// End turn, Tools and Concede.
    Foot,
}

/// The board's own systems: the redraw, the log, the reader, the flag dialog and emptying the
/// card panel. They need no window, so the headless tests run them as they are.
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
                crate::replay::place_bar,
                crate::card_grid::fit_labels,
                panel::hide_idle_scrollbars,
            )
                .after(UiSystems::Layout),
        )
        .add_message::<PointerClick>()
        .add_systems(
            PreUpdate,
            (
                crate::card_panel::close_on_click_elsewhere,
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
        .init_resource::<TableScale>()
        .init_resource::<crate::replay::BarHeight>()
        .init_resource::<crate::don::LastDonClick>()
        .add_systems(Update, crate::tools::disarm_concede.before(rebuild_board))
        // The highlight needs no window: the headless tests see it as the window does.
        .add_systems(
            Update,
            (
                crate::buttons::paint_highlights,
                crate::hands::raise_hovered,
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
                panel::follow_log.after(UiSystems::Layout),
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

/// How much bigger the left and right parts are drawn than at 1280×800, how much bigger the mats
/// are, and the parts' widths, all from the window and the replay bar (`frame::widths`).
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct TableScale {
    pub row: f32,
    pub mat: f32,
    pub left: f32,
    pub right: f32,
}

impl Default for TableScale {
    fn default() -> Self {
        TableScale {
            row: 1.0,
            mat: 1.0,
            left: frame::LEFT,
            right: frame::RIGHT,
        }
    }
}

/// Follows the window's size and the replay bar, and redraws the board when the scale or a part's
/// width changes.
fn follow_table_scale(
    roots: Query<&ComputedUiRenderTargetInfo, With<BoardRoot>>,
    mut scale: ResMut<TableScale>,
    bar: Res<crate::replay::BarHeight>,
    mut play: ResMut<Play>,
) {
    let Some(size) = roots
        .iter()
        .map(ComputedUiRenderTargetInfo::logical_size)
        .find(|s| s.x > 0.0 && s.y > 0.0)
    else {
        return;
    };
    let bar = if play.replaying() { bar.0 } else { 0.0 };
    let w = frame::widths(size, bar);
    let now = TableScale {
        row: w.row,
        mat: w.scale,
        left: w.left,
        right: w.right,
    };
    if (now.row - scale.row).abs() > 0.001
        || (now.mat - scale.mat).abs() > 0.001
        || now.left != scale.left
        || now.right != scale.right
    {
        *scale = now;
        play.dirty = true;
    }
}

/// What a redraw reads: the game, the pictures, each card's id and stripe color, the selected
/// card with its why-not lines, where each option's button goes, the cards that can be attacked
/// and what a click on each does, the cards selected for a step that picks several, how far the
/// window's cards are scrolled, and the scales of the parts and the mats. It notes where it draws
/// each card of the mats, for the attack arrow.
pub(crate) struct Draw<'a> {
    pub play: &'a Play,
    pub board: &'a Board,
    pub popup_scroll: f32,
    pub row_scale: f32,
    pub mat_scale: f32,
    /// The left part's and the right part's widths, in points.
    pub left: f32,
    pub right: f32,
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
    /// The selected card, when it can attack: the cards it can attack are green, and a click on
    /// one sends the attack.
    pub attacker: Option<Uid>,
    /// The green cards of an attack and what a click on each sends: the attack of the selected
    /// card, or the pick of a target after an attack declared before. While any, no other card is
    /// green.
    pub strikes: HashMap<Uid, UiCommand>,
    pub why: Option<&'a [String]>,
    pub buttons: Buttons,
    pub concede_armed: bool,
    /// The replay bar's height when it was last laid out, for the spacers over the mats.
    pub bar_height: f32,
    /// Why the last save failed, while it did.
    pub save_problem: Option<&'a str>,
    /// The decks as the labels name them, mine and the AI's: read from the decks the game holds
    /// (`Session::deck_names`), never from the setup that started it.
    pub deck_names: [String; 2],
}

impl Draw<'_> {
    /// A length in the left or right part or the window: `n` points at 1280×800, grown by the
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

/// The board as it stands: its root, its slots and the switches of the right part.
#[derive(SystemParam)]
pub struct Tree<'w, 's> {
    roots: Query<'w, 's, Entity, With<BoardRoot>>,
    slots: Query<'w, 's, (Entity, &'static Slot)>,
    right: Query<'w, 's, Entity, With<RightPart>>,
    lists: Query<'w, 's, Entity, With<HiddenLists>>,
    logs: Query<'w, 's, Entity, With<LogSection>>,
    tools: Query<'w, 's, Entity, With<ToolsPanel>>,
}

/// What the board shows besides `Play`: why a save failed, whether Concede waits for its second
/// click, and the arrow head's picture.
#[derive(SystemParam)]
pub struct Extras<'w> {
    library: Res<'w, crate::Library>,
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
    bar: Res<'w, crate::replay::BarHeight>,
}

/// When `Play.dirty`, shows or hides the log, Tools and Show everything's lists as `Play` says, and
/// draws the table and the right part again from `Play`. The first time, it spawns the whole
/// board around them.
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
    let mut slots: Vec<(Entity, Slot)> = if tree.roots.is_empty() {
        spawn_board(&mut commands, scale.right)
    } else {
        tree.slots.iter().map(|(e, s)| (e, *s)).collect()
    };
    sync_right(&mut commands, &play, &tree, scale.right);
    let (attacker, strikes) = strikes(&play, &board, selected);
    let mut buttons = Buttons::new(&board, play.session.options(), play.session.serial());
    // A target of an attack I declared is picked by a click on its card, and has no button.
    for uid in strikes.keys() {
        if let Some(options) = buttons.moves.get_mut(uid) {
            options.retain(|o| !matches!(o.action, Action::Pick(_)));
        }
    }
    let mut d = Draw {
        play: &play,
        board: &board,
        popup_scroll: if play.trash.is_some() {
            kept.look.at(&play)
        } else {
            kept.moment.at(&play)
        },
        row_scale: scale.row,
        mat_scale: scale.mat,
        left: scale.left,
        right: scale.right,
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
        attacker,
        strikes,
        why: why_lines,
        buttons,
        concede_armed: extras.concede.is_some_and(|c| c.armed()),
        bar_height: kept.bar.0,
        save_problem: extras.save_problem.0.as_deref(),
        deck_names: crate::picks::deck_labels(&extras.library, &board, play.session.deck_names()),
    };
    // The table first: its cards take the options that are theirs (`d.buttons`), and the right
    // part draws what is left.
    slots.sort_by_key(|(_, s)| *s != Slot::Table);
    for (entity, slot) in slots {
        let mut e = commands.entity(entity);
        e.despawn_related::<Children>();
        match slot {
            Slot::Table => e.with_children(|t| table(t, &mut d)),
            Slot::Hand => e.with_children(|h| crate::hands::bot_hand(h, &board.opp, &mut d)),
            Slot::Question => e.with_children(|q| crate::question::question(q, &mut d)),
            Slot::Card => e.with_children(|c| crate::card_panel::panel(c, &mut d)),
            Slot::Hidden => e.with_children(|h| {
                if let Some(hidden) = &board.hidden {
                    panel::hidden_cards(h, hidden);
                }
            }),
            Slot::Tools => e.with_children(|menu| {
                if play.tools_open {
                    crate::tools::fill(menu, &d);
                }
            }),
            Slot::Foot => e.with_children(|f| foot(f, &mut d)),
        };
    }
    play.dirty = false;
}

/// The lasting tree: the table, which a redraw fills, and the right part, which holds the slots a
/// redraw fills and the log, which it keeps. Returns the slots to fill.
fn spawn_board(commands: &mut Commands, right: f32) -> Vec<(Entity, Slot)> {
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
            // No scrolling: at 1280×800 the whole table fits, and the cards grow with the
            // window.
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
            root.spawn((
                RightPart,
                Node {
                    width: px(right),
                    flex_shrink: 0.0,
                    min_height: px(0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(px(PART_EDGE)),
                    row_gap: px(PART_GAP),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(style::PANEL),
            ))
            .with_children(|r| {
                let column = |shrink: f32| Node {
                    flex_shrink: shrink,
                    min_height: px(0),
                    flex_direction: FlexDirection::Column,
                    ..default()
                };
                for slot in [Slot::Hand, Slot::Question, Slot::Card] {
                    let shrink = if slot == Slot::Card { 1.0 } else { 0.0 };
                    let e = r.spawn((slot, column(shrink))).id();
                    slots.push((e, slot));
                }
                r.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    min_height: px(0),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(PART_GAP),
                    ..default()
                })
                .with_children(|middle| {
                    let hidden = middle.spawn((Slot::Hidden, panel::hidden_lists())).id();
                    slots.push((hidden, Slot::Hidden));
                    panel::spawn_log_section(middle);
                    let tools = middle.spawn((Slot::Tools, crate::tools::panel())).id();
                    slots.push((tools, Slot::Tools));
                });
                let foot = r.spawn((Slot::Foot, column(0.0))).id();
                slots.push((foot, Slot::Foot));
            });
        });
    slots
}

/// The right part's inner edge and the room between its parts, in points.
const PART_EDGE: f32 = 8.0;
const PART_GAP: f32 = 6.0;

/// Sizes the right part for the window and switches the log, Tools and Show everything's lists
/// on and off as `Play` says: Tools take the log's place, the lists lie over it.
fn sync_right(commands: &mut Commands, play: &Play, tree: &Tree, right: f32) {
    let show = |commands: &mut Commands, e: Entity, on: bool| {
        let display = if on { Display::Flex } else { Display::None };
        commands
            .entity(e)
            .entry::<Node>()
            .and_modify(move |mut node| {
                if node.display != display {
                    node.display = display;
                }
            });
    };
    for part in &tree.right {
        commands.entity(part).entry::<Node>().and_modify(move |mut node| {
            if node.width != px(right) {
                node.width = px(right);
            }
        });
    }
    for log in &tree.logs {
        show(commands, log, !play.tools_open);
    }
    for menu in &tree.tools {
        show(commands, menu, play.tools_open);
    }
    for lists in &tree.lists {
        show(commands, lists, play.show_all);
    }
}

/// The green cards of an attack, and the selected card when it is the attacker. After I declared an
/// attack, which the old saved games can end on, the cards it can attack are the engine's own
/// picks and a click on one sends that pick. Nothing is green in a replay or while the AI decides.
fn strikes(play: &Play, board: &Board, selected: Option<Uid>) -> (Option<Uid>, HashMap<Uid, UiCommand>) {
    let mut found = HashMap::new();
    if play.replaying() || !board.my_decision {
        return (None, found);
    }
    let serial = play.session.serial();
    if board.phase == Phase::AttackTarget {
        for o in play.session.options() {
            if let Action::Pick(uid) = o.action
                && uid < ORDER_BASE
            {
                found.insert(uid, UiCommand::Choose { serial, index: o.index });
            }
        }
        return (None, found);
    }
    let Some(attacker) = selected else {
        return (None, found);
    };
    for target in play.session.attack_targets(attacker) {
        found.insert(
            target,
            UiCommand::Attack {
                serial,
                attacker,
                target,
            },
        );
    }
    let attacks = !found.is_empty();
    (attacks.then_some(attacker), found)
}

/// The table: the left part and the mats side by side, and over them the attack arrow and the
/// pop-up window, when one is up. The window covers the mats and my hand, never the right part.
fn table(t: &mut ChildSpawnerCommands, d: &mut Draw) {
    let board = d.board;
    let gap = Node {
        height: px(MATS_GAP),
        flex_shrink: 0.0,
        ..default()
    };
    t.spawn((
        LeftPart,
        Node {
            width: px(d.left),
            flex_shrink: 0.0,
            min_height: px(0),
            flex_direction: FlexDirection::Column,
            ..default()
        },
    ))
    .with_children(|l| {
        // The regions share the height as the mats do, so a label stands beside its mat and my
        // hand at the foot of mine. Over them, in a replay, the room of the replay bar.
        if d.play.replaying() {
            l.spawn((
                crate::replay::BarSpacer,
                Node {
                    height: px(frame::bar_room(d.bar_height)),
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
        }
        l.spawn(region()).with_children(|r| {
            if d.play.replaying() {
                crate::tools::replay_chip(r);
            }
            label(r, Whose::Bots, d);
        });
        l.spawn(gap);
        l.spawn(region()).with_children(|r| {
            label(r, Whose::Mine, d);
            r.spawn(Node {
                flex_grow: 1.0,
                ..default()
            });
            crate::hands::my_hand(r, &board.me, d);
        });
    });
    t.spawn(Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_width: px(0),
        min_height: px(0),
        justify_content: JustifyContent::Center,
        ..default()
    })
    .with_children(|c| {
        c.spawn((
            Mats,
            Node {
                width: px(crate::mat::width(d.mat_scale)),
                flex_shrink: 0.0,
                min_height: px(0),
                flex_direction: FlexDirection::Column,
                row_gap: px(MATS_GAP),
                ..default()
            },
        ))
        .with_children(|mats| {
            // In a replay, the replay bar lies over the top of this room, and the mats are
            // pushed down below it.
            if d.play.replaying() {
                mats.spawn((
                    crate::replay::BarSpacer,
                    Node {
                        height: px(frame::bar_room(d.bar_height) - MATS_GAP),
                        flex_shrink: 0.0,
                        ..default()
                    },
                ));
            }
            crate::mat::mat(mats, &board.opp, Whose::Bots, d);
            crate::mat::mat(mats, &board.me, Whose::Mine, d);
        });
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

/// The foot of the right part: End turn while it is offered, else a hidden button of its size so
/// what is over it never moves, or the bar of a hidden window; then **Tools** and **Concede**.
fn foot(f: &mut ChildSpawnerCommands, d: &mut Draw) {
    f.spawn(Node {
        flex_direction: FlexDirection::Column,
        row_gap: d.row(PART_GAP),
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|f| {
        end_turn_place(f, d);
        crate::tools::foot(f, d);
    });
}

/// End turn's place: End turn while it is offered, else a hidden button of its size, so the part
/// above it never moves. A hidden window's bar takes the place instead, and a replay has neither.
fn end_turn_place(r: &mut ChildSpawnerCommands, d: &mut Draw) {
    if let Some(o) = d.buttons.end_turn.take() {
        r.spawn(Node {
            justify_content: JustifyContent::Center,
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|b| crate::buttons::end_turn_button(b, d.buttons.serial, &o));
    } else if !crate::popup::bar(r, d) {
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

/// The part of the left part beside one mat: the two share its height as the mats do.
fn region() -> Node {
    Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_height: px(0),
        flex_direction: FlexDirection::Column,
        row_gap: px(4),
        ..default()
    }
}

/// A player's label in the left part: "You · Blackbeard" or "AI · Buggy", the name cut with "…"
/// when it is wider than the part, under it "(picked at random)" for a deck Random picked in the
/// game started now, and "Turn 7" on the side whose turn it is.
#[derive(Component)]
pub struct PlayerLabel(pub Whose);

/// A player's label, in the player's color.
fn label(p: &mut ChildSpawnerCommands, whose: Whose, d: &Draw) {
    let (who, color, deck) = match whose {
        Whose::Mine => ("You", style::MINE, &d.deck_names[0]),
        Whose::Bots => ("AI", style::BOTS, &d.deck_names[1]),
    };
    let line = format!("{who} \u{b7} {deck}");
    let note = d.play.at_random.of(whose);
    let turn = d.board.my_turn == (whose == Whose::Mine);
    p.spawn((
        PlayerLabel(whose),
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexStart,
            row_gap: px(2),
            flex_shrink: 0.0,
            max_width: percent(100),
            ..default()
        },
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
        if turn {
            crate::tools::turn_chip(label, d);
        }
    });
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

