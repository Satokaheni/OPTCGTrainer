//! The two playmats (rulings R42 and R50). Mine has three rows, from the center out: the
//! Characters; the Leader in the middle with the Stage on its right; and the DON!! row, with the
//! DON!! deck at its left and the Cost area past it. An outer column on each side runs the mat's
//! full height: Life on the left, the Deck and the Trash on the right, the Deck nearer the center.
//! Both outer columns are as wide as a Life card lying sideways, so the Leader sits in the mat's
//! middle. The bot's mat is the same mat turned around, as if across the table.
//!
//! Every card on the mats is one size (rulings R43 and R51), `MAT` at 1280×800 grown by the mats'
//! own scale (`Draw::mat`), as large as two three-row mats fit the window's height and a full
//! Characters row fits between the outer columns. The mats grow to fill the height left over.
//!
//! The zones have no outline and no name (ruling R23): the cards lie on the plain mat, and an empty
//! zone shows nothing. The Deck, DON!! deck and Trash piles always show their counts.
//!
//! The Characters row and the Leader row keep a band on the side away from the center (ruling
//! R40): under my cards, over the bot's. The DON!! attached to the Characters, the Leader and the
//! Stage peek out into it.

use bevy::picking::Pickable;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};
use optcg_play::board::{CardBox, SideBoard};

use crate::board_ui::Draw;
use crate::card::{CardNode, Click, MAT, PEEK, Size, card};
use crate::menu::Opens;
use crate::style;
use crate::{UiCommand, Whose};

/// The room between the DON!! cards of a cost area when they all fit, in points at 1280×800.
const COST_GAP: f32 = 4.0;
/// A mat's inner edge above and below its rows and beside its columns, the room between its rows
/// and its columns, and between the Characters, in points.
const MAT_EDGE: f32 = 1.0;
const MAT_SIDE: f32 = 6.0;
const ROW_GAP: f32 = 1.0;
const COLUMN_GAP: f32 = 6.0;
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

impl ZoneName {
    /// The zone's first row, its column and how many rows it spans on my mat, row 1 nearest the
    /// center. Life runs all three rows and the Deck the first two. The Leader and the Stage share
    /// the middle cell of row 2, the DON!! deck and the Cost area that of row 3.
    fn cell(self) -> (i16, i16, i16) {
        match self {
            ZoneName::Characters => (1, 2, 1),
            ZoneName::Leader | ZoneName::Stage => (2, 2, 1),
            ZoneName::DonDeck | ZoneName::CostArea => (3, 2, 1),
            ZoneName::Life => (1, 1, ROWS),
            ZoneName::Deck => (1, 3, 2),
            ZoneName::Trash => (3, 3, 1),
        }
    }

    /// Whether the zone shares its cell, so it isn't placed on the grid itself.
    fn shares_a_cell(self) -> bool {
        matches!(
            self,
            ZoneName::Leader | ZoneName::Stage | ZoneName::DonDeck | ZoneName::CostArea
        )
    }

    /// Whether the zone keeps a band for the DON!! its cards carry.
    fn has_band(self) -> bool {
        matches!(
            self,
            ZoneName::Characters | ZoneName::Leader | ZoneName::Stage
        )
    }
}

/// Where a zone's cell is on `whose` mat, as its first row, its column and the rows it spans: the
/// bot's mat is mine turned around.
fn cell(whose: Whose, name: ZoneName) -> (i16, i16, i16) {
    let (row, column, rows) = name.cell();
    match whose {
        Whose::Mine => (row, column, rows),
        Whose::Bots => (ROWS + 2 - row - rows, 4 - column, rows),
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

/// How far a mat's middle column lies in from the mat's left and right edges, in points: past its
/// edge, an outer column and the room beside it. The trash viewer lies between, so both outer
/// columns stay in view.
pub(crate) fn outer_column(scale: f32) -> f32 {
    MAT_SIDE + length(MAT.1, scale) + COLUMN_GAP
}

/// The mats' scale for `room`, the width and height the two mats have: as large as a full
/// Characters row fits between a mat's outer columns, five Characters lying sideways each in a
/// square as wide as a card is tall, and as two mats of three rows fit the height.
pub(crate) fn fits(room: Vec2) -> f32 {
    // Each length is kept to whole points (`length`), up to half a point more: that is kept spare.
    let spare = |lengths: f32| lengths / 2.0;
    let across = 2.0 * (MAT_SIDE + COLUMN_GAP)
        + (CHARACTERS - 1.0) * CHARACTER_GAP
        + spare(CHARACTERS + 2.0);
    let widest = (room.x - across) / ((CHARACTERS + 2.0) * MAT.1);
    // Each mat: three rows of cards, two with a band.
    let down = 2.0 * (2.0 * MAT_EDGE + 2.0 * ROW_GAP) + spare(2.0 * 5.0);
    let tallest = (room.y - down) / (2.0 * (3.0 * MAT.1 + 2.0 * PEEK));
    widest.min(tallest)
}

/// One face-down or face-up card of a Life stack.
#[derive(Component)]
pub struct LifeCard {
    pub face_up: bool,
}

/// One DON!! card of a cost area.
#[derive(Component)]
pub struct CostDon {
    pub rested: bool,
}

#[derive(Component)]
pub struct DeckPile;

#[derive(Component)]
pub struct DonDeckPile;

/// The trash zone, whose click opens the trash viewer.
#[derive(Component)]
pub struct TrashPile(pub Whose);

/// A playmat.
#[derive(Component)]
pub struct Mat(pub Whose);

pub(crate) fn mat(col: &mut ChildSpawnerCommands, side: &SideBoard, whose: Whose, d: &mut Draw) {
    let opens = match whose {
        Whose::Mine => Opens::Up,
        Whose::Bots => Opens::Down,
    };
    let outer: RepeatedGridTrack = GridTrack::px(length(MAT.1, d.mat_scale));
    col.spawn((
        Mat(whose),
        // It grows with the room the window leaves, and its rows, sized by their cards, share
        // what it grows by.
        Node {
            display: Display::Grid,
            grid_template_columns: vec![outer.clone(), GridTrack::flex(1.0), outer],
            column_gap: px(COLUMN_GAP),
            row_gap: px(ROW_GAP),
            padding: UiRect::axes(px(MAT_SIDE), px(MAT_EDGE)),
            border_radius: BorderRadius::all(px(10)),
            flex_grow: 1.0,
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(match whose {
            Whose::Mine => style::MAT_MINE,
            Whose::Bots => style::MAT_BOTS,
        }),
    ))
    .with_children(|m| {
        zone(m, whose, ZoneName::Characters, d).with_children(|z| {
            z.spawn(centered()).with_children(|row| {
                for b in &side.characters {
                    card(row, b, Size::Mat(whose), d, Click::Menu(opens));
                }
            });
        });
        zone(m, whose, ZoneName::Life, d).with_children(|z| life(z, side, whose, d));
        leader_row(m, side, whose, opens, d);
        don_row(m, side, whose, d);
        zone(m, whose, ZoneName::Deck, d).with_children(|z| {
            let back = d.back();
            let n = side.deck_count;
            pile(z, MAT, back, style::CARD_BACK, n, DeckPile, d.mat_scale);
        });
        let open = d.play.trash == Some(whose);
        zone(m, whose, ZoneName::Trash, d)
            .insert((
                TrashPile(whose),
                Button,
                Outline::new(px(if open { 2.0 } else { 0.0 }), px(0), style::SELECTED),
                observe(move |_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                    out.write(UiCommand::ShowTrash((!open).then_some(whose)));
                }),
            ))
            .with_children(|z| trash(z, &side.trash, whose, d));
    });
}

/// A shared cell's row, laid across `whose` mat.
fn shared(whose: Whose, name: ZoneName) -> Node {
    let (row, column, _) = cell(whose, name);
    Node {
        grid_row: GridPlacement::start(row),
        grid_column: GridPlacement::start(column),
        flex_direction: across(whose),
        column_gap: px(6),
        min_width: px(0),
        ..default()
    }
}

/// The Leader row's shared cell, turned around on the bot's mat: an empty half, the Leader in the
/// middle, and the Stage's half. The halves are as wide as each other, so the Leader is in the
/// middle of the mat.
fn leader_row(
    m: &mut ChildSpawnerCommands,
    side: &SideBoard,
    whose: Whose,
    opens: Opens,
    d: &mut Draw,
) {
    m.spawn(shared(whose, ZoneName::Leader)).with_children(|r| {
        r.spawn(half(whose));
        zone(r, whose, ZoneName::Leader, d).with_children(|z| {
            card(z, &side.leader, Size::Mat(whose), d, Click::Menu(opens));
        });
        r.spawn(half(whose)).with_children(|h| {
            zone(h, whose, ZoneName::Stage, d).with_children(|z| {
                for b in &side.stage {
                    card(z, b, Size::Mat(whose), d, Click::Menu(opens));
                }
            });
        });
    });
}

/// The DON!! row's shared cell (ruling R50), turned around on the bot's mat: the DON!! deck at the
/// Life end, then the Cost area.
fn don_row(m: &mut ChildSpawnerCommands, side: &SideBoard, whose: Whose, d: &mut Draw) {
    m.spawn(shared(whose, ZoneName::CostArea))
        .with_children(|r| {
            zone(r, whose, ZoneName::DonDeck, d).with_children(|z| {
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
            cost_area(r, whose, side, d);
        });
}

/// The cards of a wide zone, centered in it.
fn centered() -> Node {
    Node {
        flex_grow: 1.0,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        column_gap: px(CHARACTER_GAP),
        ..default()
    }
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

/// A zone's place on the mat and its band. Every zone but Life is at least a card tall, with its
/// band when its cards can carry DON!!.
fn zone_node(whose: Whose, name: ZoneName, scale: f32) -> Node {
    let (row, column, rows) = cell(whose, name);
    let peek = if name.has_band() { PEEK } else { 0.0 };
    let band = match whose {
        Whose::Mine => UiRect::bottom(px(length(peek, scale))),
        Whose::Bots => UiRect::top(px(length(peek, scale))),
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
            cost_don(row, whose, active, rested, d);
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
                    style::text(
                        format!("{active} active · {rested} rested"),
                        style::SMALL,
                        style::TEXT,
                    ),
                    Pickable::IGNORE
                )],
            ));
        });
    });
}

/// The DON!! cards of a cost area, each in a slot that gives way when the row is full; the card
/// stays whole at the slot's start and the next card covers what reaches past it.
fn cost_don(row: &mut ChildSpawnerCommands, whose: Whose, active: u8, rested: u8, d: &mut Draw) {
    let icon = d.don_icon();
    let scale = d.mat_scale;
    let len = |n: f32| px(length(n, scale));
    let (w, h) = MAT;
    let n = usize::from(active) + usize::from(rested);
    let all = std::iter::repeat_n(false, usize::from(active))
        .chain(std::iter::repeat_n(true, usize::from(rested)));
    for (i, rested) in all.enumerate() {
        let width = len(if rested { h } else { w });
        row.spawn(Node {
            width,
            min_width: px(0),
            height: len(h),
            flex_shrink: if i + 1 == n { 0.0 } else { 1.0 },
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
                    CostDon { rested },
                    Node {
                        width: len(w),
                        height: len(h),
                        flex_shrink: 0.0,
                        border_radius: BorderRadius::all(px(3)),
                        ..default()
                    },
                    Outline::new(px(1), px(0), style::INK),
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
            });
        });
    }
}

/// The Life cards lying sideways up the outer column (ruling R45), the face-up ones on top. The
/// top card, taken first, lies at the outer end and is drawn over the others, so it shows whole.
/// The stack runs from there toward the center, each card in a slot as tall as a card lying
/// sideways; when the column is full the slots give way, and each card covers part of the one
/// before it. The count is on the top card. No Life shows nothing.
fn life(z: &mut ChildSpawnerCommands, side: &SideBoard, whose: Whose, d: &mut Draw) {
    let n = usize::from(side.life_count);
    if n == 0 {
        return;
    }
    let scale = d.mat_scale;
    let len = move |n: f32| px(length(n, scale));
    let (w, h) = MAT;
    let face_up = side.life_face_up.len().min(n);
    let back = d.back();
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
        for i in 0..n {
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
                        match i.checked_sub(n - face_up) {
                            Some(up) => {
                                face_up_life(footprint, &side.life_face_up[up], at, turned, d)
                            }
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

fn face_up_life(
    stack: &mut ChildSpawnerCommands,
    b: &CardBox,
    at: Node,
    turned: UiTransform,
    d: &mut Draw,
) {
    let mut e = stack.spawn((
        LifeCard { face_up: true },
        CardNode {
            uid: b.uid,
            card: b.card,
        },
        Hovered::default(),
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
/// alone. A click on the zone opens the trash viewer.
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
                w.spawn(Node {
                    width: d.mat(MAT.0),
                    height: d.mat(MAT.1),
                    ..default()
                });
            }
        }
        count(w, trash.len());
    });
}
