//! The board: the top bar, the table and the side panel, drawn from `Play` whenever it is dirty.
//! The table has two columns (ruling R47). The left one holds the bot's hand at the top, the
//! prompt with the cards I choose from in the middle, and my hand at the bottom; the other one the
//! bot's mat over mine. Every box comes from `optcg_play::Board`, so the tree holds only cards Zach
//! may see. The bot's hand is backs, but for the cards Zach knows, unless show-everything is on.
//!
//! Every option has one button, beside what it acts on (ruling R21): `Buttons` says where.
//!
//! The tree is spawned once per game. A redraw follows a move, a selection or a switch, never a
//! hover, and fills only the top bar and the table again. The Card section and the log change in
//! place, and their scroll areas keep their positions.

use std::collections::{HashMap, HashSet};

use bevy::asset::AssetLoadFailedEvent;
use bevy::ecs::system::SystemParam;
use bevy::input::mouse::MouseScrollPixelsPerLine;
use bevy::picking::PickingSystems;
use bevy::picking::events::PointerClick;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::{ComputedUiRenderTargetInfo, UiSystems};
use optcg_cards::CardIdx;
use optcg_core::Uid;
use optcg_play::board::{Board, SideBoard};

use crate::arrow::ArrowHead;
use crate::art::CardArt;
use crate::buttons::{Buttons, Picks};
use crate::card::{CardNode, Click, HAND, Status, fan_slot, fanned};
use crate::choices::ChoiceList;
use crate::menu::Opens;
use crate::panel::{self, CardSection, Kept};
use crate::style;
use crate::topbar::ConcedeArm;
use crate::trash::TrashList;
use crate::{Play, SaveProblem, Screen, StartPlugin, Whose};

#[derive(Component)]
pub struct BoardRoot;

/// One card of the bot's hand, face down. It carries no uid and no card.
#[derive(Component)]
pub struct CardBack;

/// My hand, at the bottom of the left column (ruling R49).
#[derive(Component)]
pub struct MyHand;

/// The table's left column: the bot's hand, the prompt and my hand (ruling R47).
#[derive(Component)]
pub struct LeftColumn;

/// The bot's hand, at the top of the left column (ruling R48).
#[derive(Component)]
pub struct BotHand;

/// The part of the board a redraw fills again. Everything else lasts from the first draw to
/// the end of the game, so it keeps its scroll position and its state.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Slot {
    TopBar,
    Table,
}

/// The board's own systems: the redraw, the log, the Card section, the flag dialog and closing
/// a card's menu. They need no window, so the headless tests run them as they are.
pub struct BoardPlugin;

impl Plugin for BoardPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                follow_table_scale,
                panel::remember_scroll::<TrashList>,
                panel::remember_scroll::<ChoiceList>,
                rebuild_board,
                panel::sync_log,
                panel::sync_card,
                crate::flag::sync_dialog,
            )
                .chain()
                .after(crate::driver::drive)
                .run_if(resource_exists::<Play>),
        )
        .add_systems(
            PostUpdate,
            crate::arrow::place_arrows.after(UiSystems::Layout),
        )
        .add_message::<PointerClick>()
        .add_systems(
            PreUpdate,
            (crate::menu::close_on_click_elsewhere, send_hover)
                .after(PickingSystems::Last)
                .before(crate::commands::apply_commands)
                .run_if(resource_exists::<Play>),
        )
        .init_resource::<MouseScrollPixelsPerLine>()
        .init_resource::<ConcedeArm>()
        .init_resource::<Kept<TrashList>>()
        .init_resource::<Kept<ChoiceList>>()
        .init_resource::<TableScale>()
        .add_systems(Update, crate::topbar::disarm_concede.before(rebuild_board));
    }
}

/// Draws the start screen and the board. Needs a window.
pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((StartPlugin, BoardPlugin))
            .add_systems(Startup, (crate::art::load_art, crate::arrow::make_head))
            .add_systems(
                Update,
                (
                    crate::flag::keys,
                    crate::buttons::paint_highlights,
                    crate::arrange::grab_cursor,
                    redraw_failed_pictures,
                )
                    .run_if(resource_exists::<Play>),
            )
            .add_systems(
                PostUpdate,
                (panel::follow_log, panel::hide_idle_scrollbars).after(UiSystems::Layout),
            )
            .add_systems(OnExit(Screen::Playing), close);
    }
}

fn close(
    mut commands: Commands,
    roots: Query<Entity, With<BoardRoot>>,
    dialogs: Query<Entity, With<crate::flag::FlagDialog>>,
) {
    for root in roots.iter().chain(&dialogs) {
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

/// The table's share of the window's width, in percent, and its inner edge, in points.
const TABLE_SHARE: f32 = 76.0;
const TABLE_EDGE: f32 = 3.0;
/// The room between the left column and the mats, and between the two mats, in points.
const COLUMN_GAP: f32 = 4.0;
const MATS_GAP: f32 = 4.0;
/// The top bar's height when its status line takes two lines, in points. The mats leave it room.
const TOP_BAR: f32 = 50.0;
/// The left column's width, its inner edge and the room between its parts, in points at 1280×800
/// (ruling R47): two hand cards side by side with room around them, and five a row in my hand
/// each showing `LEAST_SHOWN` of its width.
const LEFT: f32 = 176.0;
const LEFT_EDGE: f32 = 3.0;
const LEFT_GAP: f32 = 6.0;
/// The least of its width a card of my hand shows in one row, in points at 1280×800. Less, and my
/// hand takes two rows (ruling R49).
const LEAST_SHOWN: f32 = 24.0;
/// The room between the cards of a hand, in points at 1280×800.
const HAND_GAP: f32 = 5.0;

/// How much bigger the left column and the mats are drawn than at 1280×800. The left column grows
/// with the window's height, but no faster than its width, so it keeps its share of the table.
/// The mats grow as far as the room beside the left column and under the top bar allows
/// (`mat::fits`).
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

/// Follows the window's size, and redraws the board when the table's scale changes.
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
    let table = size.x * TABLE_SHARE / 100.0 - 2.0 * TABLE_EDGE;
    let room = Vec2::new(
        table - LEFT * row - COLUMN_GAP,
        size.y - TOP_BAR - 2.0 * TABLE_EDGE - MATS_GAP,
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

/// What a redraw reads: the game, the pictures, each card's id and stripe color, the card whose
/// menu is open with its why-not lines, where each option's button goes, the cards selected for
/// a step that picks several, how far the prompt's cards and the trash viewer are scrolled, and
/// the scales of the left column and the mats. It notes where it draws each card of the mats, for
/// the attack arrow.
pub(crate) struct Draw<'a> {
    pub play: &'a Play,
    pub board: &'a Board,
    pub choice_scroll: f32,
    pub trash_scroll: f32,
    pub row_scale: f32,
    pub mat_scale: f32,
    pub picks: Option<Picks>,
    pub on_mats: HashMap<Uid, Entity>,
    arrow_head: Option<Handle<Image>>,
    art: Option<&'a mut CardArt>,
    faces: HashMap<CardIdx, (String, Color)>,
    /// The card whose menu is open, if the board draws it.
    pub selected: Option<Uid>,
    /// The open menu is drawn already: a card drawn twice opens it once.
    pub menu_drawn: bool,
    pub why: Option<&'a [String]>,
    pub buttons: Buttons,
    pub concede_armed: bool,
}

impl Draw<'_> {
    /// A length in the left column or the trash viewer: `n` points at 1280×800, grown by the left
    /// column's scale, to whole points.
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

/// The board as it stands: its root, its slots and the Card section.
#[derive(SystemParam)]
pub struct Tree<'w, 's> {
    roots: Query<'w, 's, Entity, With<BoardRoot>>,
    slots: Query<'w, 's, (Entity, &'static Slot)>,
    sections: Query<'w, 's, &'static mut CardSection>,
}

/// What the top bar shows besides `Play`, and the arrow head's picture.
#[derive(SystemParam)]
pub struct BarState<'w> {
    save_problem: Res<'w, SaveProblem>,
    concede: Option<Res<'w, ConcedeArm>>,
    arrow_head: Option<Res<'w, ArrowHead>>,
}

/// When `Play.dirty`, draws the top bar and the table again from `Play`. The first time, it
/// spawns the whole board around them.
pub fn rebuild_board(
    mut commands: Commands,
    mut play: ResMut<Play>,
    mut tree: Tree,
    mut art: Option<ResMut<CardArt>>,
    bar: BarState,
    kept: (Res<Kept<ChoiceList>>, Res<Kept<TrashList>>, Res<TableScale>),
    mut why: Local<WhyCache>,
) {
    let (choice_scroll, trash_scroll, scale) = kept;
    if !play.dirty && !tree.roots.is_empty() {
        return;
    }
    let board = play.session.board(play.show_all);
    // Only a card this board draws may be read about: a stale selection or hover of a card
    // that is hidden now shows nothing.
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
    let selected_box = selected.and_then(|uid| Some((board.find(uid)?.card, uid)));
    let visible: HashSet<CardIdx> = board.boxes().map(|b| b.card).collect();
    let statuses: HashMap<Uid, Vec<Status>> = board
        .boxes()
        .filter_map(|b| Some((b.uid?, Status::of(b))))
        .filter(|(_, s)| !s.is_empty())
        .collect();
    for mut section in &mut tree.sections {
        section.selected = selected_box;
        section.visible.clone_from(&visible);
        section.statuses.clone_from(&statuses);
    }
    let slots: Vec<(Entity, Slot)> = if tree.roots.is_empty() {
        spawn_board(&mut commands, selected_box, visible)
    } else {
        tree.slots.iter().map(|(e, s)| (e, *s)).collect()
    };
    let mut d = Draw {
        play: &play,
        board: &board,
        choice_scroll: choice_scroll.at(&play),
        trash_scroll: trash_scroll.at(&play),
        row_scale: scale.row,
        mat_scale: scale.mat,
        picks: picks(&play, &board),
        on_mats: HashMap::new(),
        arrow_head: bar.arrow_head.as_deref().map(|h| h.0.clone()),
        art: art.as_deref_mut(),
        faces: HashMap::new(),
        selected,
        menu_drawn: false,
        why: why_lines,
        buttons: Buttons::new(&board, play.session.options(), play.session.serial()),
        concede_armed: bar.concede.is_some_and(|c| c.armed()),
    };
    for (entity, slot) in slots {
        let mut e = commands.entity(entity);
        e.despawn_related::<Children>();
        match slot {
            Slot::TopBar => {
                e.with_children(|b| crate::topbar::fill(b, &d, bar.save_problem.0.as_deref()))
            }
            Slot::Table => e.with_children(|col| table(col, &mut d)),
        };
    }
    play.dirty = false;
}

/// The lasting tree: the top bar, the table column and the panel. Returns the slots to fill.
fn spawn_board(
    commands: &mut Commands,
    selected: Option<(CardIdx, Uid)>,
    visible: HashSet<CardIdx>,
) -> Vec<(Entity, Slot)> {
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
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(style::BACKGROUND),
        ))
        .with_children(|root| {
            slots.push((
                root.spawn((Slot::TopBar, crate::topbar::bar())).id(),
                Slot::TopBar,
            ));
            root.spawn(Node {
                flex_grow: 1.0,
                min_height: px(0),
                ..default()
            })
            .with_children(|body| {
                // No scrolling: at 1280×800 the whole table fits, and the cards grow with the
                // window.
                let table = body
                    .spawn((
                        Slot::Table,
                        Node {
                            width: percent(TABLE_SHARE),
                            min_width: px(0),
                            min_height: px(0),
                            column_gap: px(COLUMN_GAP),
                            padding: UiRect::all(px(TABLE_EDGE)),
                            ..default()
                        },
                    ))
                    .id();
                slots.push((table, Slot::Table));
                body.spawn((
                    Node {
                        width: percent(100.0 - TABLE_SHARE),
                        min_height: px(0),
                        overflow: Overflow::clip(),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(px(8)),
                        row_gap: px(6),
                        ..default()
                    },
                    BackgroundColor(style::PANEL),
                ))
                .with_children(|p| panel::spawn_panel(p, selected, visible));
            });
        });
    slots
}

/// The selection of my step that picks several cards, while I decide it (ruling R39): the cards
/// selected this decision, and those that can join them.
fn picks(play: &Play, board: &Board) -> Option<Picks> {
    let many = board.many.clone().filter(|_| board.my_decision)?;
    let selected: Vec<Uid> = play
        .picked()
        .into_iter()
        .filter(|u| many.cards.contains(u))
        .collect();
    let selectable = if selected.len() < many.most {
        many.cards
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
        many,
        selected,
        selectable,
    })
}

/// The table: the left column with the bot's hand, the prompt and my hand, and beside it the bot's
/// mat over mine, with the trash viewer over them when it is open. The attack arrow lies over the
/// table.
fn table(t: &mut ChildSpawnerCommands, d: &mut Draw) {
    let board = d.board;
    t.spawn((
        LeftColumn,
        Node {
            width: d.row(LEFT),
            flex_shrink: 0.0,
            min_height: px(0),
            flex_direction: FlexDirection::Column,
            row_gap: d.row(LEFT_GAP),
            padding: UiRect::horizontal(d.row(LEFT_EDGE)),
            ..default()
        },
    ))
    .with_children(|l| {
        bot_hand(l, &board.opp, d);
        crate::center::center(l, d);
        my_hand(l, &board.me, d);
    });
    t.spawn(Node {
        flex_grow: 1.0,
        min_width: px(0),
        min_height: px(0),
        flex_direction: FlexDirection::Column,
        row_gap: px(MATS_GAP),
        ..default()
    })
    .with_children(|mats| {
        crate::mat::mat(mats, &board.opp, Whose::Bots, d);
        crate::mat::mat(mats, &board.me, Whose::Mine, d);
        if let Some(whose) = d.play.trash {
            crate::trash::viewer(mats, whose, d);
        }
    });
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

/// A row of hand-size cards across the left column: side by side while they fit, then each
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

/// The bot's hand (ruling R48): how many cards it holds in big words, over one card per card at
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
        h.spawn(style::centered(
            count_words(n, known),
            style::TITLE,
            style::TEXT,
        ));
        h.spawn(fan_row(d)).with_children(|r| {
            if d.play.show_all {
                for (i, b) in side.hand.iter().enumerate() {
                    fanned(r, b, d, Click::Menu(Opens::Down), None, i + 1 == n);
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
                let e = fanned(r, b, d, Click::Menu(Opens::Down), Some("Known"), last);
                r.commands().entity(e).insert(KnownCard);
            }
        });
    });
}

/// How many cards of my hand of `n` share a row: all of them while each shows at least
/// `LEAST_SHOWN` of its width, else half, in two rows.
fn per_row(n: usize) -> usize {
    let inner = LEFT - 2.0 * LEFT_EDGE;
    let shown = (inner - HAND.0) / (n.max(2) - 1) as f32;
    if shown >= LEAST_SHOWN {
        n
    } else {
        n.div_ceil(2)
    }
}

/// My hand at the bottom of the left column (ruling R49), at hand size, in one row or two, the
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
                    fanned(r, b, d, Click::Menu(Opens::Up), None, i + 1 == row.len());
                }
            });
        }
    });
}

/// Sends the card under the mouse when it changes to another card. Leaving a card sends
/// nothing, so the Card section keeps it while Zach reads.
fn send_hover(
    cards: Query<(&CardNode, &Hovered)>,
    mut last: Local<Option<crate::Pointed>>,
    mut out: MessageWriter<crate::UiCommand>,
) {
    let now = cards
        .iter()
        .find(|(_, h)| h.get())
        .map(|(c, _)| crate::Pointed {
            card: c.card,
            uid: c.uid,
        });
    if now != *last {
        *last = now;
        if now.is_some() {
            out.write(crate::UiCommand::Hover(now));
        }
    }
}
