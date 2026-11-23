//! A card box: the card's picture with chips for its live numbers, or a plain text box when
//! there is no picture. Each box sits in a slot that also holds its status symbols, in the middle
//! of the part that shows (ruling R38), the DON!! attached to it, tucked under it (ruling R40),
//! and the card's menu while it is open.

use bevy::picking::Pickable;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};
use optcg_cards::{CardIdx, CardKind};
use optcg_core::Uid;
use optcg_play::board::CardBox;

use crate::board_ui::Draw;
use crate::menu::{self, Opens};
use crate::style;
use crate::{Play, Pointed, UiCommand, Whose};

/// A card box. `uid` is `None` for a card the engine names no uid for (a trash card, a face-up
/// Life card, a known card of the bot's hand), so it can be looked at but not acted on.
#[derive(Component)]
pub struct CardNode {
    pub uid: Option<Uid>,
    pub card: CardIdx,
}

/// A box whose click opens its menu.
#[derive(Component)]
pub(crate) struct MenuCard;

/// A box's own outline, which the option highlight paints over and gives back.
#[derive(Component, Clone, Copy)]
pub(crate) struct BoxLook {
    pub width: f32,
    pub color: Color,
}

/// The DON!! attached to a card, tucked under it: on my mat they peek out below it, and on the
/// bot's, which faces me, above it. At most `MAX_TUCKED` are drawn; the chip on the card's edge
/// gives the count.
#[derive(Component)]
pub struct AttachedDon {
    pub count: u8,
}

/// One DON!! card tucked under a card.
#[derive(Component)]
pub struct TuckedDon;

/// A fact about a card that a symbol on it shows (ruling R26). Each has its own color and glyph,
/// from the fonts `style::FONT_FAMILIES` names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Status {
    CantAttack,
    Negated,
    Blocker,
}

impl Status {
    /// The facts the board gives a box, in symbol order.
    pub fn of(b: &CardBox) -> Vec<Status> {
        [
            (b.cant_attack, Status::CantAttack),
            (b.silenced, Status::Negated),
            (b.blocker, Status::Blocker),
        ]
        .into_iter()
        .filter_map(|(on, s)| on.then_some(s))
        .collect()
    }

    fn glyph(self) -> &'static str {
        match self {
            Status::CantAttack => "\u{d7}",
            Status::Negated => "\u{d8}",
            Status::Blocker => "B",
        }
    }

    fn color(self) -> Color {
        match self {
            Status::CantAttack => style::CANT_ATTACK,
            Status::Negated => style::NEGATED,
            Status::Blocker => style::BLOCKER,
        }
    }

    /// What the symbol means, as a menu and the Card section say it.
    pub(crate) fn words(self) -> &'static str {
        match self {
            Status::CantAttack => "Can't attack: an effect stops this card attacking.",
            Status::Negated => "Effects negated: this card's effects don't work.",
            Status::Blocker => "Blocker: this card can block an attack.",
        }
    }
}

/// The symbol of one status, drawn on a card.
#[derive(Component)]
pub struct StatusBadge(pub Status);

/// A status's round badge, `size` points across, its glyph of `glyph` points centered in it.
fn badge(status: Status, size: f32, glyph: f32) -> impl Bundle {
    (
        Node {
            width: px(size),
            height: px(size),
            flex_shrink: 0.0,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(percent(50)),
            ..default()
        },
        BackgroundColor(status.color()),
        Outline::new(px(1), px(0), style::INK),
        Pickable::IGNORE,
        children![(
            style::text(status.glyph(), glyph, Color::WHITE),
            Pickable::IGNORE
        )],
    )
}

/// A card's status symbols, side by side in the middle of its slot: the card's middle, or the
/// middle of the part of a fanned hand card that shows. They overflow a slot narrower than they
/// are, equally on both sides.
fn symbols(slot: &mut ChildSpawnerCommands, statuses: &[Status]) {
    slot.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(0),
            bottom: px(0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: px(2),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|row| {
        for &s in statuses {
            row.spawn((StatusBadge(s), badge(s, BADGE, style::HEADING)));
        }
    });
}

/// Each status of `b` with its badge and what it means, for a menu and the Card section.
pub(crate) fn status_lines(p: &mut ChildSpawnerCommands, statuses: &[Status]) {
    for &s in statuses {
        p.spawn(Node {
            column_gap: px(6),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|l| {
            l.spawn(badge(s, LEGEND_BADGE, style::SMALL));
            l.spawn(style::text(s.words(), style::SMALL, style::TEXT));
        });
    }
}

/// A status symbol's size on a card (ruling R38), and in the lines that say what each means, in
/// points. Text doesn't grow with the window, so neither do symbols.
const BADGE: f32 = 26.0;
const LEGEND_BADGE: f32 = 17.0;

/// Box sizes, in points at 1280×800. The mats grow by `Draw::mat`, the rest by `Draw::row`.
///
/// Every card on the mats (rulings R43 and R51): the Characters, the Leader, the Stage, the
/// cost-area DON!!, the Deck, the DON!! deck, the Trash's top card and the Life cards. The mats'
/// own scale makes them about 77×106 at 1280×800.
pub(crate) const MAT: (f32, f32) = (80.0, 110.0);
/// A card of either hand, of the prompt and of the trash viewer.
pub(crate) const HAND: (f32, f32) = (69.0, 95.0);
/// How far attached DON!! peek out from behind a card (ruling R40): at least 20 points at
/// 1280×800, where the mats' scale is a little under 1.
pub(crate) const PEEK: f32 = 21.0;
const TUCKED: (f32, f32) = (30.0, 42.0);
const MAX_TUCKED: u8 = 5;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Size {
    /// A card on `Whose` mat, with the DON!! attached to it.
    Mat(Whose),
    /// A card of either hand, of the prompt or of the trash viewer, with its counter.
    Hand,
}

impl Size {
    pub(crate) fn dims(self) -> (f32, f32) {
        match self {
            Size::Mat(_) => MAT,
            Size::Hand => HAND,
        }
    }

    /// A length of this size's box, in points: `n` points at 1280×800, grown by the mats' scale
    /// or the left column's, to whole points.
    fn points(self, n: f32, (row, mat): (f32, f32)) -> f32 {
        match self {
            Size::Mat(_) => crate::mat::length(n, mat),
            Size::Hand => (n * row).round(),
        }
    }
}

/// What a click on a box does.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Click {
    /// Opens the card's menu on the side `Opens` says. A box without a uid has none. In a step
    /// that picks several cards, a click on one of its cards selects or unselects it instead
    /// (ruling R39).
    Menu(Opens),
    /// Nothing of its own: the click goes to what holds the box (the trash pile), or the box is
    /// dragged (the put-back row).
    Through,
}

/// One card box in its slot. A rested Leader or Character is turned sideways in a square slot.
/// Returns the box's entity.
pub(crate) fn card(
    p: &mut ChildSpawnerCommands,
    b: &CardBox,
    size: Size,
    d: &mut Draw,
    click: Click,
) -> Entity {
    spawn_card(p, b, size, d, click, None, None)
}

/// `card`, with `tag` in words at its top left, before its own tags.
pub(crate) fn card_tagged(
    p: &mut ChildSpawnerCommands,
    b: &CardBox,
    size: Size,
    d: &mut Draw,
    click: Click,
    tag: Option<&str>,
) -> Entity {
    spawn_card(p, b, size, d, click, tag, None)
}

/// A hand-size card in a row whose cards overlap once it is full (`fan_slot`), with `tag` in
/// words at its top left. Returns the box's entity.
pub(crate) fn fanned(
    p: &mut ChildSpawnerCommands,
    b: &CardBox,
    d: &mut Draw,
    click: Click,
    tag: Option<&str>,
    last: bool,
) -> Entity {
    spawn_card(p, b, Size::Hand, d, click, tag, Some(last))
}

/// The slot of a card `width` by `height` in a row whose cards overlap once it is full: as wide as
/// the card until then, then narrower, the card keeping its size, so the next card covers its
/// right part. The last card's slot never gives way, so it shows whole.
pub(crate) fn fan_slot(width: Val, height: Val, last: bool) -> Node {
    Node {
        width,
        min_width: px(0),
        height,
        flex_shrink: if last { 0.0 } else { 1.0 },
        justify_content: JustifyContent::FlexStart,
        align_items: AlignItems::Center,
        ..default()
    }
}

/// A card of a step of mine that picks several (ruling R39): selected, or able to join the
/// cards selected, or neither.
#[derive(Clone, Copy, PartialEq)]
enum Pick {
    Selected,
    Selectable,
    Closed,
}

/// What a box's outline says: it is selected for a step that picks several, its menu is open, or
/// it has moves or can be selected; else nothing.
fn look(open: bool, pick: Option<Pick>, click: Click, actionable: bool) -> BoxLook {
    let (width, color) = match (pick, open) {
        (Some(Pick::Selected), _) => (4.0, style::PICKED),
        (Some(Pick::Selectable), _) => (2.0, style::ACTIONABLE),
        (Some(Pick::Closed), _) => (0.0, Color::NONE),
        (None, true) => (4.0, style::SELECTED),
        (None, false) if actionable && click != Click::Through => (2.0, style::ACTIONABLE),
        (None, false) => (0.0, Color::NONE),
    };
    BoxLook { width, color }
}

fn spawn_card(
    p: &mut ChildSpawnerCommands,
    b: &CardBox,
    size: Size,
    d: &mut Draw,
    click: Click,
    tag: Option<&str>,
    fan: Option<bool>,
) -> Entity {
    let (w, h) = size.dims();
    let scales = (d.row_scale, d.mat_scale);
    let points = move |n: f32| size.points(n, scales);
    let len = move |n: f32| px(points(n));
    let (_, stripe) = d.face(b.card);
    let picture = d.small_picture(b.card);
    // A card of a step that picks several is selected by a click, and can be when it fits with
    // the cards selected before it.
    let pick = match (click, b.uid, &d.picks) {
        (Click::Menu(_), Some(uid), Some(picks)) if picks.many.cards.contains(&uid) => {
            let state = if picks.selected.contains(&uid) {
                Pick::Selected
            } else if picks.selectable.contains(&uid) {
                Pick::Selectable
            } else {
                Pick::Closed
            };
            Some((uid, state))
        }
        _ => None,
    };
    let menu = match (click, b.uid, pick) {
        (Click::Menu(opens), Some(uid), None) => Some((opens, uid)),
        _ => None,
    };
    let open = menu.is_some() && b.uid == d.selected && !d.menu_drawn;
    let look = look(open, pick.map(|(_, state)| state), click, b.actionable);
    let turned = b.rested && matches!(b.kind, CardKind::Leader | CardKind::Character);
    let has_picture = picture.is_some();
    let dimmed = b.rested && !turned;
    let image = picture.map(|image| ImageNode {
        color: if dimmed { style::DIMMED } else { Color::WHITE },
        ..ImageNode::new(image)
    });
    let mat = match size {
        Size::Mat(whose) => Some(whose),
        _ => None,
    };
    let don = if mat.is_some() { b.don } else { 0 };
    let don_icon = if don > 0 { d.don_icon() } else { None };
    // The card's edges inside its slot: a turned card lies across the middle of a square slot.
    let (pw, ph) = (points(w), points(h));
    let edges = if turned {
        Edges {
            right: ph,
            top: (ph - pw) / 2.0,
            bottom: (ph + pw) / 2.0,
        }
    } else {
        Edges {
            right: pw,
            top: 0.0,
            bottom: ph,
        }
    };
    let up = mat == Some(Whose::Bots);
    let statuses = Status::of(b);
    let slot_node = match fan {
        Some(last) => fan_slot(len(w), len(h), last),
        None => Node {
            width: len(if turned { h } else { w }),
            height: len(h),
            flex_shrink: 0.0,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
    };
    let serial = d.buttons.serial;
    let mut entity = Entity::PLACEHOLDER;
    p.spawn(slot_node).with_children(|slot| {
        if don > 0 {
            tucked_don(slot, don, edges, up, don_icon, points);
        }
        let mut e = slot.spawn((
            CardNode {
                uid: b.uid,
                card: b.card,
            },
            look,
            Hovered::default(),
            Node {
                width: len(w),
                height: len(h),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                border_radius: BorderRadius::all(px(4)),
                overflow: Overflow::clip(),
                ..default()
            },
            Outline::new(px(look.width), px(1), look.color),
            BackgroundColor(style::CARD_FACE),
            if turned {
                UiTransform::from_rotation(Rot2::degrees(90.0))
            } else {
                UiTransform::IDENTITY
            },
        ));
        if let Some(image) = image {
            e.insert(image);
        }
        if let Some((uid, _)) = pick {
            e.insert((
                Button,
                observe(move |_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                    out.write(UiCommand::TogglePick { serial, uid });
                }),
            ));
        }
        if let Some((_, uid)) = menu {
            let card = b.card;
            e.insert((
                Button,
                MenuCard,
                // A click opens the card's menu, and a click on the card whose menu is open
                // closes it. The Card section keeps showing it then, as the pointer is on it.
                observe(
                    move |_: On<Activate>, play: Res<Play>, mut out: MessageWriter<UiCommand>| {
                        if play.selected == Some(uid) {
                            out.write(UiCommand::Deselect);
                            out.write(UiCommand::Hover(Some(Pointed {
                                card,
                                uid: Some(uid),
                            })));
                        } else {
                            out.write(UiCommand::Select(uid));
                        }
                    },
                ),
            ));
        }
        e.with_children(|e| {
            if !has_picture {
                plain_face(e, b, stripe);
            }
            if !turned {
                chips(e, b, size, tag);
            }
        });
        entity = e.id();
        if let (Some(_), Some(uid)) = (mat, b.uid) {
            d.on_mats.insert(uid, entity);
        }
        if !statuses.is_empty() {
            symbols(slot, &statuses);
        }
        if turned {
            // The chips sit on the slot, not on the turned card, so they stay upright.
            let inset = px((ph - pw) / 2.0);
            slot.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    right: px(0),
                    top: inset,
                    bottom: inset,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|over| chips(over, b, size, tag));
        }
        if don > 0 {
            // The count straddles the edge the DON!! peek out from.
            let edge = if up { edges.top } else { edges.bottom };
            slot.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    right: px(-4),
                    top: px(edge - points(DON_COUNT) / 2.0),
                    height: len(DON_COUNT),
                    padding: UiRect::axes(px(5), px(0)),
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(px(3)),
                    ..default()
                },
                BackgroundColor(style::DON),
                Outline::new(px(1), px(0), style::INK),
                Pickable::IGNORE,
                children![(
                    style::text(format!("×{don}"), style::SMALL, style::INK),
                    Pickable::IGNORE
                )],
            ));
        }
        if let Some((opens, uid)) = menu
            && open
        {
            d.menu_drawn = true;
            menu::spawn(slot, uid, opens, d);
        }
    });
    entity
}

/// The DON!! count chip's height, in points at the 800-point minimum.
const DON_COUNT: f32 = 18.0;

/// Where a card lies in its slot, in points: from the slot's left edge to `right`, and from `top`
/// to `bottom`.
#[derive(Clone, Copy)]
struct Edges {
    right: f32,
    top: f32,
    bottom: f32,
}

/// The DON!! attached to a card: DON!! cards behind it, fanned out from the middle of its bottom
/// edge, or its top edge when `up`, and peeking out `PEEK` past it. They are tinted amber with a
/// dark edge, so they stand out on the mat.
fn tucked_don(
    slot: &mut ChildSpawnerCommands,
    count: u8,
    edges: Edges,
    up: bool,
    icon: Option<Handle<Image>>,
    points: impl Fn(f32) -> f32,
) {
    let drawn = count.min(MAX_TUCKED);
    let width = edges.right;
    let (tucked, peek) = ((points(TUCKED.0), points(TUCKED.1)), points(PEEK));
    let step = if drawn > 1 {
        ((width - points(4.0) - tucked.0) / f32::from(drawn - 1)).min(tucked.0 + points(2.0))
    } else {
        0.0
    };
    let start = (width - tucked.0 - step * f32::from(drawn - 1)) / 2.0;
    let top = if up {
        edges.top - peek
    } else {
        edges.bottom + peek - tucked.1
    };
    slot.spawn((
        AttachedDon { count },
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(0),
            bottom: px(0),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|under| {
        for i in 0..drawn {
            let mut e = under.spawn((
                TuckedDon,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(start + f32::from(i) * step),
                    top: px(top),
                    width: px(tucked.0),
                    height: px(tucked.1),
                    border_radius: BorderRadius::all(px(2)),
                    ..default()
                },
                Outline::new(px(1), px(0), style::INK),
                BackgroundColor(style::DON),
                Pickable::IGNORE,
            ));
            if let Some(icon) = &icon {
                e.insert(ImageNode {
                    color: style::DON,
                    ..ImageNode::new(icon.clone())
                });
            }
        }
    });
}

/// The text box for a card with no picture: a stripe in its first color, the name and the cost.
fn plain_face(e: &mut ChildSpawnerCommands, b: &CardBox, stripe: Color) {
    e.spawn((
        Node {
            height: px(5),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(stripe),
        Pickable::IGNORE,
    ));
    e.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(3)),
            row_gap: px(1),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|t| {
        t.spawn((
            style::text(b.name.clone(), style::TINY, style::TEXT),
            Pickable::IGNORE,
        ));
        t.spawn((
            style::text(format!("Cost {}", b.cost), style::TINY, style::MUTED),
            Pickable::IGNORE,
        ));
    });
}

/// The chips over a box, clear of the status symbols in the middle: its tags at the top left; its
/// power at the bottom left, and over it, on a hand-size card, its counter in amber
/// ("+1000"), short enough for one line, so both stay clear of the symbols and show on a fanned
/// hand card. The counter only counts from the hand, so other boxes don't show it. A chip wraps
/// to the box's width.
fn chips(e: &mut ChildSpawnerCommands, b: &CardBox, size: Size, tag: Option<&str>) {
    let tags: Vec<&str> = tag
        .into_iter()
        .chain(b.sick.then_some("just played"))
        .collect();
    let counter = (size == Size::Hand && b.counter > 0).then(|| format!("+{}", b.counter));
    let fighter = matches!(b.kind, CardKind::Leader | CardKind::Character);
    let column = || {
        (
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                row_gap: px(2),
                max_width: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        )
    };
    e.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(0),
            bottom: px(0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::all(px(2)),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|o| {
        o.spawn(column()).with_children(|top| {
            for tag in &tags {
                chip(top, tag, style::TEXT);
            }
        });
        o.spawn(column()).with_children(|bottom| {
            if let Some(counter) = &counter {
                chip(bottom, counter, style::DON);
            }
            if fighter {
                chip(bottom, &b.power.to_string(), style::TEXT);
            }
        });
    });
}

fn chip(p: &mut ChildSpawnerCommands, text: &str, fg: Color) {
    p.spawn((
        Node {
            padding: UiRect::axes(px(3), px(0)),
            border_radius: BorderRadius::all(px(3)),
            max_width: percent(100),
            ..default()
        },
        BackgroundColor(style::CHIP),
        Pickable::IGNORE,
        children![(
            style::text(text.to_owned(), style::TINY, fg),
            Pickable::IGNORE
        )],
    ));
}
