//! The two playmats (rulings R42 and R50, as amended by the navy table). Mine has three rows, from
//! the center out, and a Life column at the left that runs the first two:
//!
//! 1. the Characters, across the rest of the row beside Life;
//! 2. the Leader in the mat's middle, with the Stage and then the Deck to its right;
//! 3. the DON!! deck at the left under Life, the Cost area across the middle and the Trash at the
//!    right.
//!
//! The Life column is as wide as a Life card lying sideways. The Leader row runs the mat's full
//! width in two halves as wide as each other, so the Leader sits in the mat's middle whatever Life
//! takes. There is no column at the right. The bot's mat is the same mat turned half a turn, as if
//! across the table: Life at the right, every row running the other way, the DON!! row on top.
//!
//! Each mat is tinted by its side (blue mine, red the bot's) with an edge and a soft glow of the
//! same hue, on the table's dark navy.
//!
//! Every card on the mats is one size (rulings R43 and R51), `MAT` at 1280×800 grown by the mats'
//! own scale (`Draw::mat`), as large as two three-row mats fit the window's height and a full
//! Characters row fits beside the Life column. The mats grow to fill the height left over.
//!
//! The zones have no outline and no name (ruling R23): the cards lie on the plain mat, and an empty
//! zone shows nothing. The Deck, DON!! deck and Trash piles always show their counts.
//!
//! The Characters row and the Leader row keep a band on the side away from the center (ruling
//! R40): under my cards, over the bot's. The DON!! attached to the Characters, the Leader and the
//! Stage peek out into it. The Deck keeps the band too, so it lies level with the Leader.

use bevy::picking::Pickable;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};
use optcg_core::DonSpot;
use optcg_play::board::{CardBox, SideBoard};

use crate::board_ui::Draw;
use crate::card::{CardNode, Click, MAT, PEEK, Size, card};
use crate::don::{self, ChosenDon, CostWords, HeldDon};
use crate::frame::EmptyPlace;
use crate::style;
use crate::{Pointed, UiCommand, Whose};

/// The room between the DON!! cards of a cost area when they all fit, in points at 1280×800.
const COST_GAP: f32 = 4.0;
/// A mat's inner edge above and below its rows and beside its columns, the room between its rows
/// and its columns, and between the Characters, in points.
const MAT_EDGE: f32 = 1.0;
const MAT_SIDE: f32 = 6.0;
const ROW_GAP: f32 = 1.0;
const COLUMN_GAP: f32 = 6.0;
/// The mats' edge, in points.
const BORDER: f32 = 2.0;
/// How far the glow around a mat reaches, in points.
const GLOW: f32 = 8.0;
const CHARACTER_GAP: f32 = 5.0;
/// The most Characters on a mat.
const CHARACTERS: f32 = 5.0;

/// A zone of a mat.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Zone {
    pub whose: Whose,
    pub name: ZoneName,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoneName {
    Characters,
    Life,
    Leader,
    Stage,
    Deck,
    DonDeck,
    CostArea,
    Trash,
}

/// A mat's rows: the Characters, the Leader row and the DON!! row.
const ROWS: i16 = 3;
/// A mat's grid columns: Life's, and the rest.
const COLUMNS: i16 = 2;

impl ZoneName {
    /// The zone's first row, its column and how many rows it spans on my mat, row 1 nearest the
    /// center. Life runs the first two rows; the Characters have the rest of the first, and the
    /// DON!! deck lies under Life. The zones of the Leader row and of the Cost area's row share
    /// those rows' cells, so they aren't placed on the grid themselves.
    fn cell(self) -> (i16, i16, i16) {
        match self {
            ZoneName::Life => (1, 1, 2),
            ZoneName::Characters => (1, 2, 1),
            ZoneName::DonDeck => (3, 1, 1),
            ZoneName::Leader | ZoneName::Stage | ZoneName::Deck => (2, 1, 1),
            ZoneName::CostArea | ZoneName::Trash => (3, 2, 1),
        }
    }

    /// Whether the zone shares its row's cell, so it isn't placed on the grid itself.
    fn shares_a_cell(self) -> bool {
        matches!(
            self,
            ZoneName::Leader
                | ZoneName::Stage
                | ZoneName::Deck
                | ZoneName::CostArea
                | ZoneName::Trash
        )
    }

    /// Whether the zone keeps a band for the DON!! its cards carry. The Deck keeps one so that it
    /// lies level with the Leader beside it.
    fn has_band(self) -> bool {
        matches!(
            self,
            ZoneName::Characters | ZoneName::Leader | ZoneName::Stage | ZoneName::Deck
        )
    }
}

/// Where a zone's cell is on `whose` mat, as its first row, its column and the rows it spans: the
/// bot's mat is mine turned around.
fn cell(whose: Whose, name: ZoneName) -> (i16, i16, i16) {
    let (row, column, rows) = name.cell();
    match whose {
        Whose::Mine => (row, column, rows),
        Whose::Bots => (ROWS + 2 - row - rows, COLUMNS + 1 - column, rows),
    }
}

/// Along a row of `whose` mat, as I see it: left to right on mine, right to left on the bot's.
fn across(whose: Whose) -> FlexDirection {
    match whose {
        Whose::Mine => FlexDirection::Row,
        Whose::Bots => FlexDirection::RowReverse,
    }
}

/// Down the outer column of `whose` mat, toward its outer edge: down on mine, up on the bot's.
fn outward(whose: Whose) -> FlexDirection {
    match whose {
        Whose::Mine => FlexDirection::Column,
        Whose::Bots => FlexDirection::ColumnReverse,
    }
}

/// A length on the mats: `n` points at 1280×800, grown by the mats' `scale` and kept to whole
/// points, so that boxes of one size lie alike wherever layout places them.
pub(crate) fn length(n: f32, scale: f32) -> f32 {
    (n * scale).round()
}

/// The mats' scale for `room`, the width and height the two mats have: as large as a full
/// Characters row fits beside the Life column, five Characters lying sideways each in a square as
/// wide as a card is tall, and as two mats of three rows fit the height.
pub(crate) fn fits(room: Vec2) -> f32 {
    // Each length is kept to whole points (`length`), up to half a point more: that is kept spare.
    let spare = |lengths: f32| lengths / 2.0;
    let across = 2.0 * (MAT_SIDE + BORDER)
        + COLUMN_GAP
        + (CHARACTERS - 1.0) * CHARACTER_GAP
        + spare(CHARACTERS + 1.0);
    let widest = (room.x - across) / ((CHARACTERS + 1.0) * MAT.1);
    // Each mat: three rows of cards, two with a band.
    let down = 2.0 * (2.0 * (MAT_EDGE + BORDER) + 2.0 * ROW_GAP) + spare(2.0 * 5.0);
    let tallest = (room.y - down) / (2.0 * (3.0 * MAT.1 + 2.0 * PEEK));
    widest.min(tallest)
}

/// The width of a mat at `scale`: its edges, the Life column and the room beside it, and a full
/// Characters row of five squares as wide as a card is tall (`fits` sizes the mats to this).
pub(crate) fn width(scale: f32) -> f32 {
    2.0 * (MAT_SIDE + BORDER)
        + COLUMN_GAP
        + (CHARACTERS - 1.0) * CHARACTER_GAP
        + (CHARACTERS + 1.0) * length(MAT.1, scale)
}

/// One face-down or face-up card of a Life stack.
#[derive(Component)]
pub struct LifeCard {
    pub face_up: bool,
}

/// One DON!! card of a cost area. `held` says an effect holds it: it stays as it is in its
/// owner's next Refresh Phase.
#[derive(Component)]
pub struct CostDon {
    pub rested: bool,
    pub held: bool,
}

#[derive(Component)]
pub struct DeckPile;

#[derive(Component)]
pub struct DonDeckPile;

/// The trash zone, whose click opens the trash look, in the pop-up window.
#[derive(Component)]
pub struct TrashPile(pub Whose);

/// A playmat.
#[derive(Component)]
pub struct Mat(pub Whose);

pub(crate) fn mat(col: &mut ChildSpawnerCommands, side: &SideBoard, whose: Whose, d: &mut Draw) {
    let life: RepeatedGridTrack = GridTrack::px(length(MAT.1, d.mat_scale));
    let (tint, edge) = match whose {
        Whose::Mine => (style::MAT_MINE, style::MINE_EDGE),
        Whose::Bots => (style::MAT_BOTS, style::BOTS_EDGE),
    };
    col.spawn((
        Mat(whose),
        // It grows with the room the window leaves, and its rows, sized by their cards, share
        // what it grows by. Life's column is at the left on mine and at the right on the bot's.
        Node {
            display: Display::Grid,
            grid_template_columns: match whose {
                Whose::Mine => vec![life, GridTrack::flex(1.0)],
                Whose::Bots => vec![GridTrack::flex(1.0), life],
            },
            column_gap: px(COLUMN_GAP),
            row_gap: px(ROW_GAP),
            padding: UiRect::axes(px(MAT_SIDE), px(MAT_EDGE)),
            border: UiRect::all(px(BORDER)),
            border_radius: BorderRadius::all(px(10)),
            flex_grow: 1.0,
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(tint),
        BorderColor::all(edge),
        BoxShadow::new(edge.with_alpha(0.35), px(0), px(0), px(0), px(GLOW)),
    ))
    .with_children(|m| {
        zone(m, whose, ZoneName::Characters, d).with_children(|z| {
            z.spawn(characters_row(whose)).with_children(|row| {
                for b in &side.characters {
                    card(row, b, Size::Mat(whose), d, Click::Moves);
                }
                for _ in side.characters.len()..CHARACTERS as usize {
                    row.spawn(Node {
                        width: d.mat(MAT.1),
                        flex_shrink: 0.0,
                        justify_content: JustifyContent::Center,
                        ..default()
                    })
                    .with_children(|slot| empty_place(slot, ZoneName::Characters, d));
                }
            });
        });
        zone(m, whose, ZoneName::Life, d).with_children(|z| life_stack(z, side, whose, d));
        leader_row(m, side, whose, d);
        don_deck(m, side, whose, d);
        cost_row(m, side, whose, d);
    });
}

/// A shared cell's row, laid across `whose` mat: the Leader row runs the mat's full width, the
/// Cost area's row the room beside the DON!! deck.
fn shared(whose: Whose, name: ZoneName) -> Node {
    let (row, column, _) = cell(whose, name);
    let grid_column = if name == ZoneName::Leader {
        GridPlacement::start_span(1, COLUMNS as u16)
    } else {
        GridPlacement::start(column)
    };
    Node {
        grid_row: GridPlacement::start(row),
        grid_column,
        flex_direction: across(whose),
        column_gap: px(6),
        min_width: px(0),
        ..default()
    }
}

/// The Leader row's shared cell, turned around on the bot's mat: an empty half, where Life's
/// column reaches in, the Leader in the middle, and a half with the Stage and then the Deck. The
/// halves are as wide as each other, so the Leader is in the middle of the mat.
fn leader_row(
    m: &mut ChildSpawnerCommands,
    side: &SideBoard,
    whose: Whose,
    d: &mut Draw,
) {
    m.spawn((shared(whose, ZoneName::Leader), Pickable::IGNORE))
        .with_children(|r| {
            r.spawn((half(whose), Pickable::IGNORE));
            zone(r, whose, ZoneName::Leader, d).with_children(|z| {
                card(z, &side.leader, Size::Mat(whose), d, Click::Moves);
            });
            r.spawn((far_half(whose), Pickable::IGNORE)).with_children(|h| {
                zone(h, whose, ZoneName::Stage, d).with_children(|z| {
                    for b in &side.stage {
                        card(z, b, Size::Mat(whose), d, Click::Moves);
                    }
                    if side.stage.is_empty() {
                        empty_place(z, ZoneName::Stage, d);
                    }
                });
                zone(h, whose, ZoneName::Deck, d).with_children(|z| {
                    let back = d.back();
                    let n = side.deck_count;
                    pile(z, MAT, back, style::CARD_BACK, n, DeckPile, d.mat_scale);
                });
            });
        });
}

/// The DON!! deck, in Life's column under it (ruling R50).
fn don_deck(m: &mut ChildSpawnerCommands, side: &SideBoard, whose: Whose, d: &mut Draw) {
    zone(m, whose, ZoneName::DonDeck, d).with_children(|z| {
        let don = d.don_icon();
        pile(
            z,
            MAT,
            don,
            style::DON,
            side.don_deck,
            DonDeckPile,
            d.mat_scale,
        );
    });
}

/// The DON!! row's shared cell (ruling R50), turned around on the bot's mat: the Cost area across
/// the middle and the Trash at the far end.
fn cost_row(m: &mut ChildSpawnerCommands, side: &SideBoard, whose: Whose, d: &mut Draw) {
    m.spawn(shared(whose, ZoneName::CostArea))
        .with_children(|r| {
            cost_area(r, whose, side, d);
            let open = d.play.trash == Some(whose);
            zone(r, whose, ZoneName::Trash, d)
                .insert((
                    TrashPile(whose),
                    Button,
                    Outline::new(px(if open { 2.0 } else { 0.0 }), px(0), style::SELECTED),
                    observe(move |_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                        out.write(UiCommand::ShowTrash(Some(whose)));
                    }),
                ))
                .with_children(|z| trash(z, &side.trash, whose, d));
        });
}

/// The Characters row: the cards from the mat's inner side, then the empty places, so a place
/// keeps its slot whether or not a card lies there.
fn characters_row(whose: Whose) -> Node {
    Node {
        flex_grow: 1.0,
        flex_direction: across(whose),
        justify_content: JustifyContent::FlexStart,
        align_items: AlignItems::Center,
        column_gap: px(CHARACTER_GAP),
        ..default()
    }
}

/// The faint colors of an empty place: its dashes and its name.
const FAINT: Color = Color::srgba(0.70, 0.76, 0.95, 0.28);
const FAINT_TEXT: Color = Color::srgba(0.70, 0.76, 0.95, 0.45);
/// A dash's length and the room between dashes, and their thickness, in points.
const DASH: f32 = 6.0;
const DASH_GAP: f32 = 5.0;
const DASH_THICK: f32 = 1.5;

/// An empty place for a Character, the Stage or the Trash: a card-sized dashed outline with the
/// place's name in it. Only drawn where no card lies.
fn empty_place(p: &mut ChildSpawnerCommands, zone: ZoneName, d: &Draw) {
    let name = match zone {
        ZoneName::Characters => "Character",
        ZoneName::Stage => "Stage",
        ZoneName::Trash => "Trash",
        _ => return,
    };
    let (w, h) = (
        crate::mat::length(MAT.0, d.mat_scale),
        crate::mat::length(MAT.1, d.mat_scale),
    );
    p.spawn((
        EmptyPlace(zone),
        Node {
            width: px(w),
            height: px(h),
            flex_shrink: 0.0,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|e| {
        let dash = |left: f32, top: f32, width: f32, height: f32| {
            (
                Node {
                    position_type: PositionType::Absolute,
                    left: px(left),
                    top: px(top),
                    width: px(width),
                    height: px(height),
                    ..default()
                },
                BackgroundColor(FAINT),
                Pickable::IGNORE,
            )
        };
        let mut x = 0.0;
        while x < w {
            let len = DASH.min(w - x);
            e.spawn(dash(x, 0.0, len, DASH_THICK));
            e.spawn(dash(x, h - DASH_THICK, len, DASH_THICK));
            x += DASH + DASH_GAP;
        }
        let mut y = 0.0;
        while y < h {
            let len = DASH.min(h - y);
            e.spawn(dash(0.0, y, DASH_THICK, len));
            e.spawn(dash(w - DASH_THICK, y, DASH_THICK, len));
            y += DASH + DASH_GAP;
        }
        e.spawn((
            style::text(name, style::TINY, FAINT_TEXT),
            Pickable::IGNORE,
        ));
    });
}

/// One side of the Leader, as wide as the other, its zones from the Leader outward.
fn half(whose: Whose) -> Node {
    Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_width: px(0),
        flex_direction: across(whose),
        column_gap: px(6),
        ..default()
    }
}

/// The half of the Leader row beyond the Leader: its Stage next to the Leader and its Deck at the
/// mat's outer edge, in the column the Trash is in, one row up.
fn far_half(whose: Whose) -> Node {
    Node {
        justify_content: JustifyContent::SpaceBetween,
        ..half(whose)
    }
}

/// A zone's place on the mat and its band. Every zone but Life is at least a card tall, with its
/// band when its cards can carry DON!!.
fn zone_node(whose: Whose, name: ZoneName, scale: f32) -> Node {
    let (row, column, rows) = cell(whose, name);
    let peek = if name.has_band() { PEEK } else { 0.0 };
    let band = match whose {
        Whose::Mine => UiRect::bottom(px(length(peek, scale))),
        Whose::Bots => UiRect::top(px(length(peek, scale))),
    };
    // An empty Stage still holds its place, so the Deck stays where it is.
    let min_width = match name {
        ZoneName::Stage => px(length(MAT.0, scale)),
        _ => Val::Auto,
    };
    let min_height = match name {
        ZoneName::Life => Val::Auto,
        _ => px(length(MAT.1, scale) + length(peek, scale)),
    };
    let (grid_row, grid_column) = if name.shares_a_cell() {
        (GridPlacement::default(), GridPlacement::default())
    } else {
        (
            GridPlacement::start_span(row, rows as u16),
            GridPlacement::start(column),
        )
    };
    Node {
        grid_row,
        grid_column,
        column_gap: px(5),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        padding: band,
        min_width,
        min_height,
        ..default()
    }
}

fn zone<'a>(
    p: &'a mut ChildSpawnerCommands,
    whose: Whose,
    name: ZoneName,
    d: &Draw,
) -> EntityCommands<'a> {
    p.spawn((Zone { whose, name }, zone_node(whose, name, d.mat_scale)))
}

/// A count on a pile, in its corner.
fn count(p: &mut ChildSpawnerCommands, n: impl ToString) {
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: px(2),
            bottom: px(2),
            padding: UiRect::axes(px(4), px(0)),
            border_radius: BorderRadius::all(px(3)),
            ..default()
        },
        BackgroundColor(style::CHIP),
        Pickable::IGNORE,
        children![(
            style::text(n.to_string(), style::SMALL, style::TEXT),
            Pickable::IGNORE
        )],
    ));
}

/// A pile drawn as its top card, face down, with its count. An empty pile is its count alone.
fn pile(
    p: &mut ChildSpawnerCommands,
    (w, h): (f32, f32),
    picture: Option<Handle<Image>>,
    fallback: Color,
    n: u8,
    marker: impl Component,
    scale: f32,
) {
    let mut e = p.spawn((
        marker,
        Node {
            width: px(length(w, scale)),
            height: px(length(h, scale)),
            flex_shrink: 0.0,
            border_radius: BorderRadius::all(px(4)),
            ..default()
        },
    ));
    if n > 0 {
        match picture {
            Some(picture) => e.insert(ImageNode::new(picture)),
            None => e.insert(BackgroundColor(fallback)),
        };
    }
    e.with_children(|c| count(c, n));
}

/// The Cost area (rulings R44 and R50): one DON!! card per DON!! there, from the DON!! deck on, the
/// active ones upright and then the rested ones sideways, and its counts in words over the cards'
/// outer edge. When they don't all fit, each covers part of the one before it, and the last shows
/// whole.
fn cost_area(h: &mut ChildSpawnerCommands, whose: Whose, side: &SideBoard, d: &mut Draw) {
    let (active, rested) = (side.don_active, side.don_rested);
    let plain = format!("{active} active · {rested} rested");
    let scale = d.mat_scale;
    h.spawn((
        Zone {
            whose,
            name: ZoneName::CostArea,
        },
        Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            min_width: px(0),
            ..zone_node(whose, ZoneName::CostArea, scale)
        },
    ))
    .with_children(|z| {
        if active + rested == 0 {
            return;
        }
        z.spawn(Node {
            width: percent(100),
            min_width: px(0),
            height: px(length(MAT.1, scale)),
            flex_direction: across(whose),
            justify_content: JustifyContent::FlexStart,
            align_items: AlignItems::Center,
            column_gap: px(length(COST_GAP, scale)),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|row| {
            cost_don(row, whose, side, d);
            // The DON!! cards are all alike, so the words cover a strip of them at the mat's edge.
            let (top, bottom) = match whose {
                Whose::Mine => (Val::Auto, px(0)),
                Whose::Bots => (px(0), Val::Auto),
            };
            row.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    right: px(0),
                    top,
                    bottom,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_child((
                Node {
                    padding: UiRect::axes(px(5), px(0)),
                    border_radius: BorderRadius::all(px(3)),
                    ..default()
                },
                BackgroundColor(style::CHIP),
                Pickable::IGNORE,
                children![(
                    CostWords {
                        mine: whose == Whose::Mine,
                        plain: plain.clone(),
                    },
                    style::text(plain, style::SMALL, style::TEXT),
                    Pickable::IGNORE
                )],
            ));
        });
    });
}

/// The DON!! cards of a cost area, each in a slot that gives way when the row is full; the card
/// stays whole at the slot's start and the next card covers what reaches past it. The cards
/// are in four piles, each next to the one before it: active, active and held, rested, rested
/// and held (ruling R74). A pile the effect asking me to choose may take a DON!! from is lit, and a
/// click on any of its cards chooses one DON!! of it.
fn cost_don(row: &mut ChildSpawnerCommands, whose: Whose, side: &SideBoard, d: &mut Draw) {
    let icon = d.don_icon();
    let scale = d.mat_scale;
    let len = |n: f32| px(length(n, scale));
    let (w, h) = MAT;
    let (held_active, held_rested) = (
        side.don_held_active.min(side.don_active),
        side.don_held_rested.min(side.don_rested),
    );
    let piles = [
        (false, false, side.don_active - held_active),
        (false, true, held_active),
        (true, false, side.don_rested - held_rested),
        (true, true, held_rested),
    ];
    let n = usize::from(side.don_active) + usize::from(side.don_rested);
    let serial = d.buttons.serial;
    let live = !d.play.replaying();
    let mark = (length(h, scale) * 0.2).round();
    let mut i = 0;
    for (rested, held, count) in piles {
        let pick = side
            .don_picks
            .iter()
            .filter(|_| live)
            .find(|p| match p.spot {
                DonSpot::Active { held: on, .. } => !rested && on == held,
                DonSpot::Rested { held: on, .. } => rested && on == held,
                DonSpot::Given(_) => false,
            });
        let seat = if whose == Whose::Mine { d.play.session.me() } else { d.play.session.me().other() };
        let kind = if rested {
            DonSpot::Rested { seat, held }
        } else {
            DonSpot::Active { seat, held }
        };
        let chosen = u8::try_from(d.don_chosen.iter().filter(|c| **c == kind).count())
            .unwrap_or(u8::MAX)
            .min(count);
        for k in 0..count {
            i += 1;
            let is_chosen = k >= count - chosen;
            let width = len(if rested { h } else { w });
            row.spawn(Node {
                width,
                min_width: px(0),
                height: len(h),
                flex_shrink: if i == n { 0.0 } else { 1.0 },
                flex_direction: across(whose),
                ..default()
            })
            .with_children(|slot| {
                slot.spawn(Node {
                    width,
                    height: len(h),
                    flex_shrink: 0.0,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|at| {
                    let mut e = at.spawn((
                        CostDon { rested, held },
                        Node {
                            width: len(w),
                            height: len(h),
                            flex_shrink: 0.0,
                            border_radius: BorderRadius::all(px(3)),
                            ..default()
                        },
                        if is_chosen {
                            Outline::new(px(don::CHOSEN.0), px(0), don::CHOSEN.1)
                        } else {
                            Outline::new(px(1), px(0), style::INK)
                        },
                        if rested {
                            UiTransform::from_rotation(Rot2::degrees(90.0))
                        } else {
                            UiTransform::IDENTITY
                        },
                    ));
                    match &icon {
                        Some(icon) => e.insert(ImageNode::new(icon.clone())),
                        None => e.insert(BackgroundColor(style::DON)),
                    };
                    if let Some(pick) = pick.filter(|_| !is_chosen) {
                        e.insert(don::lit(serial, pick.index, pick.spot));
                    }
                    if is_chosen {
                        e.insert(ChosenDon);
                    }
                    if held {
                        e.insert((
                            HeldDon {
                                mine: whose == Whose::Mine,
                                rested,
                            },
                            Hovered::default(),
                        ));
                        // The corner that stays in the part of the card its neighbor leaves showing: the
                        // fan runs from the left on my mat and from the right on the bot's, and a
                        // card turned a quarter clockwise has its bottom left corner at the top left.
                        let (left, top) = match (whose, rested) {
                            (Whose::Mine, false) => (true, true),
                            (Whose::Mine, true) => (true, false),
                            (Whose::Bots, false) => (false, true),
                            (Whose::Bots, true) => (true, true),
                        };
                        e.with_children(|card| don::held_mark(card, mark, left, top));
                    }
                });
            });
        }
    }
}

/// The Life cards lying sideways up the outer column (ruling R45), each face-up one at the place
/// it lies in (`life_face_up_at`: turned or added cards can have face-down ones over them). The
/// top card, taken first, lies at the outer end and is drawn over the others, so it shows whole.
/// The stack runs from there toward the center, each card in a slot as tall as a card lying
/// sideways; when the column is full the slots give way, and each card covers part of the one
/// before it. The count is on the top card. No Life shows nothing.
fn life_stack(z: &mut ChildSpawnerCommands, side: &SideBoard, whose: Whose, d: &mut Draw) {
    let n = usize::from(side.life_count);
    if n == 0 {
        return;
    }
    let scale = d.mat_scale;
    let len = move |n: f32| px(length(n, scale));
    let (w, h) = MAT;
    let back = d.back();
    let stack_up = stack_face_up(n, &side.life_face_up_at);
    z.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(0),
            bottom: px(0),
            flex_direction: outward(whose),
            justify_content: JustifyContent::FlexEnd,
            align_items: AlignItems::Center,
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|stack| {
        for (i, &up) in stack_up.iter().enumerate() {
            let last = i + 1 == n;
            stack
                .spawn((
                    Node {
                        flex_basis: len(w),
                        min_height: px(0),
                        flex_shrink: if last { 0.0 } else { 1.0 },
                        flex_direction: outward(whose),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|slot| {
                    // A w×h card turned a quarter turn lies h wide and w tall around its own
                    // middle.
                    slot.spawn((
                        Node {
                            width: len(h),
                            height: len(w),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|footprint| {
                        let at = Node {
                            position_type: PositionType::Absolute,
                            left: len((h - w) / 2.0),
                            top: len((w - h) / 2.0),
                            width: len(w),
                            height: len(h),
                            border_radius: BorderRadius::all(px(4)),
                            overflow: Overflow::clip(),
                            ..default()
                        };
                        let turned = UiTransform::from_rotation(Rot2::degrees(90.0));
                        match up.and_then(|k| side.life_face_up.get(k)) {
                            Some(card) => face_up_life(footprint, card, at, turned, d),
                            None => {
                                let mut e = footprint.spawn((
                                    LifeCard { face_up: false },
                                    at,
                                    turned,
                                    BackgroundColor(style::CARD_BACK),
                                    Pickable::IGNORE,
                                ));
                                if let Some(back) = &back {
                                    e.insert(ImageNode::new(back.clone()));
                                }
                            }
                        }
                        if last {
                            count(footprint, n);
                        }
                    });
                });
        }
    });
}

/// For each slot of a stack of `n` Life cards, from the bottom card up, the index into the face-up
/// list that lies there, or `None` for a card that lies face down. `at` is the place of each face-up
/// card among the Life cards, counted from the top (0): a card turned up or added keeps its place,
/// with face-down cards over it or under it.
pub(crate) fn stack_face_up(n: usize, at: &[u8]) -> Vec<Option<usize>> {
    (0..n)
        .map(|i| {
            let place = u8::try_from(n - 1 - i).ok()?;
            at.iter().position(|&p| p == place)
        })
        .collect()
}

fn face_up_life(
    stack: &mut ChildSpawnerCommands,
    b: &CardBox,
    at: Node,
    turned: UiTransform,
    d: &mut Draw,
) {
    let pointed = Pointed {
        card: b.card,
        uid: b.uid,
    };
    let mut e = stack.spawn((
        LifeCard { face_up: true },
        CardNode {
            uid: b.uid,
            card: b.card,
        },
        // A face-up Life card can be looked at, not acted on: a click reads it (ruling R56), and so
        // does a right click.
        crate::card::read_on_right_click(pointed),
        Button,
        observe(move |_: On<Activate>, mut out: MessageWriter<UiCommand>| {
            out.write(UiCommand::Read(pointed));
        }),
        at,
        turned,
        BackgroundColor(style::CARD_FACE),
    ));
    if let Some(picture) = d.small_picture(b.card) {
        e.insert(ImageNode::new(picture));
    } else {
        e.with_child((
            style::text(b.name.clone(), style::TINY, style::TEXT),
            Pickable::IGNORE,
        ));
    }
}

/// The latest trash card, face up at mat size, with the count; an empty trash is its count
/// alone. A click on the zone opens the trash look.
fn trash(z: &mut ChildSpawnerCommands, trash: &[CardBox], whose: Whose, d: &mut Draw) {
    z.spawn(Node {
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|w| {
        match trash.last() {
            Some(top) => {
                card(w, top, Size::Mat(whose), d, Click::Through);
            }
            None => {
                empty_place(w, ZoneName::Trash, d);
            }
        }
        count(w, trash.len());
    });
}

#[cfg(test)]
mod life_places {
    use super::stack_face_up;

    /// Pudding turns up the top two cards and a card is then added on top: the face-up ones are the
    /// second and third from the top, and the first listed (the nearer to the top) lies higher.
    #[test]
    fn a_face_up_card_lies_where_it_was_turned_not_on_top() {
        // 5 cards, from the bottom: down, down, up (place 2), up (place 1), down (the top card).
        assert_eq!(stack_face_up(5, &[1, 2]), [None, None, Some(1), Some(0), None]);
        // With one flip and one card on top of it.
        assert_eq!(stack_face_up(4, &[1]), [None, None, Some(0), None]);
        // The top card face up, as before.
        assert_eq!(stack_face_up(3, &[0]), [None, None, Some(0)]);
        assert_eq!(stack_face_up(3, &[]), [None, None, None]);
    }
}
