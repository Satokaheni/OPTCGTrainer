//! A card box: the card's picture with chips for its live numbers, or a plain text box when
//! there is no picture. Each box sits in a slot that also holds its status symbols, in the middle
//! of the part that shows (ruling R38), and the DON!! attached to it, tucked under it (ruling
//! R40). A selected card is outlined, and its moves are in the moves spot (ruling R72).

use bevy::picking::Pickable;
use bevy::picking::events::PointerClick;
use bevy::picking::hover::Hovered;
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};
use optcg_cards::{CardIdx, CardKind};
use optcg_core::{DonSpot, Uid};
use optcg_play::board::CardBox;

use crate::board_ui::Draw;
use crate::style;
use crate::{Play, Pointed, UiCommand, Whose};

/// A card box. `uid` is `None` for a card the engine names no uid for (a trash card, a face-up
/// Life card, a known card of the bot's hand), so it can be looked at but not acted on.
#[derive(Component)]
pub struct CardNode {
    pub uid: Option<Uid>,
    pub card: CardIdx,
}

/// A box whose click selects it and fills the moves spot: a card with moves.
#[derive(Component)]
pub(crate) struct SpotCard;

/// A card an effect offers me that I can't take now, faded under a veil that also covers its
/// status symbols (ruling R54).
#[derive(Component)]
pub struct Faded;

/// The veil over a card selected in the pop-up window: `style::PICKED` at 30%, over the picture, so
/// the card reads as filled in and not only outlined (ruling R59).
#[derive(Component)]
pub struct Filled;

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
    /// An effect stops the card being rested, so it can't attack or block either.
    CantRest,
    Negated,
    Blocker,
}

impl Status {
    /// The facts the board gives a box, in symbol order.
    pub fn of(b: &CardBox) -> Vec<Status> {
        [
            (b.cant_attack, Status::CantAttack),
            (b.cant_rest, Status::CantRest),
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
            Status::CantRest => "R",
            Status::Negated => "\u{d8}",
            Status::Blocker => "B",
        }
    }

    fn color(self) -> Color {
        match self {
            Status::CantAttack => style::CANT_ATTACK,
            Status::CantRest => style::CANT_REST,
            Status::Negated => style::NEGATED,
            Status::Blocker => style::BLOCKER,
        }
    }

    /// What the symbol means, as the moves spot and the reader say it.
    pub(crate) fn words(self) -> &'static str {
        match self {
            Status::CantAttack => "Can't attack: an effect stops this card attacking.",
            Status::CantRest => "Can't be rested: an effect stops this card being rested, so it can't attack or block and no effect can rest it.",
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

/// Each status of `b` with its badge and what it means, for the moves spot and the reader.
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
/// A card of either hand and of a card's source in the window.
pub(crate) const HAND: (f32, f32) = (69.0, 95.0);
/// A card of the pop-up window (ruling R59), in points at 1280×800, grown by the row scale: five to
/// a row in the window at 1280×800 with both panels open.
pub const POPUP_CARD: (f32, f32) = (120.0, 168.0);
/// The Life card of a [Trigger] question (ruling R60), in points at 1280×800, grown by the row
/// scale: large enough to read, since the card is the whole decision.
pub const TRIGGER_CARD: (f32, f32) = (230.0, 320.0);
/// A card in the banner (ruling R61), in points at 1280×800, grown by the row scale.
pub const BANNER_CARD: (f32, f32) = (40.0, 56.0);
/// How far attached DON!! peek out from behind a card (ruling R40): at least 20 points at
/// 1280×800, where the mats' scale is a little under 1.
pub(crate) const PEEK: f32 = 21.0;
const TUCKED: (f32, f32) = (30.0, 42.0);
const MAX_TUCKED: u8 = 5;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Size {
    /// A card on `Whose` mat, with the DON!! attached to it.
    Mat(Whose),
    /// A card of either hand, with its counter.
    Hand,
    /// A card of the pop-up window.
    PopUp,
    /// A small card in the banner (ruling R61).
    Banner,
    /// The Life card of a [Trigger] question, alone in the window.
    Trigger,
}

impl Size {
    pub(crate) fn dims(self) -> (f32, f32) {
        match self {
            Size::Mat(_) => MAT,
            Size::Hand => HAND,
            Size::PopUp => POPUP_CARD,
            Size::Banner => BANNER_CARD,
            Size::Trigger => TRIGGER_CARD,
        }
    }

    /// A length of this size's box, in points: `n` points at 1280×800, grown by the mats' scale
    /// or the margins', to whole points.
    fn points(self, n: f32, (row, mat): (f32, f32)) -> f32 {
        match self {
            Size::Mat(_) => crate::mat::length(n, mat),
            Size::Hand | Size::PopUp | Size::Banner | Size::Trigger => (n * row).round(),
        }
    }
}

/// What a click on a box does.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Click {
    /// A card with moves (`has_moves`) is selected, and its moves fill the spot. Any other card,
    /// one without a uid included, opens the reader (ruling R56). In a step that picks several
    /// cards, a click on one of its cards selects or unselects it instead (ruling R39), unless it
    /// can't join the selection, and then it opens the reader. A right click on any card opens
    /// the reader.
    Moves,
    /// A card of the pop-up window (ruling R59): a click selects an offered card and unselects a
    /// selected one, and one I can't take is faded (ruling R54) and opens the reader. It never has
    /// a spot.
    Select,
    /// A click opens the reader, never the spot: the window's source card.
    Read,
    /// Nothing of its own: the click goes to what holds the box (the trash pile), or the box is
    /// dragged (the put-back row).
    Through,
}

impl Click {
    /// Whether a click on the box does anything: selects the card or opens the reader.
    fn acts(self) -> bool {
        !matches!(self, Click::Through)
    }
}

/// Whether a click on `b` has moves to offer: one of my options names it, it is a card of the
/// step that picks several, selected or not, or it has an effect I can ask about again, or have
/// asked to be (ruling R73). Such a card is selected, and fills the spot; any other
/// opens the reader.
pub(crate) fn has_moves(b: &CardBox, d: &Draw) -> bool {
    b.actionable
        || matches!((b.uid, &d.picks), (Some(uid), Some(picks)) if picks.cards.contains(&uid))
        || b.uid.is_some_and(|uid| {
            d.play.session.can_ask_again(uid) || d.play.session.asks_again(uid)
        })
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

/// A right click on the box it is on opens the reader on `card`. Only boxes that show a face get
/// it: a back, a face-down Life card and a deck pile are never read. The click that ends a right
/// drag of a put-back card reads nothing.
pub(crate) fn read_on_right_click(card: Pointed) -> impl Bundle {
    observe(
        move |click: On<PointerClick>,
              dragged: Query<(), With<crate::arrange::Dragged>>,
              mut out: MessageWriter<UiCommand>| {
            if click.button == PointerButton::Secondary && !dragged.contains(click.event_target()) {
                out.write(UiCommand::Read(card));
            }
        },
    )
}

/// A card of a step of mine that picks several (ruling R39): selected, or able to join the
/// cards selected, or neither.
#[derive(Clone, Copy, PartialEq)]
enum Pick {
    Selected,
    Selectable,
    Closed,
}

/// What a box's outline says: it is chosen for the step and waits for it to end, it is selected for
/// a step that picks several, its moves are in the spot, or it has moves or can be selected; else
/// nothing.
fn look(open: bool, pick: Option<Pick>, click: Click, actionable: bool, chosen: bool) -> BoxLook {
    let (width, color) = match (pick, open) {
        // Chosen for the step I'm answering, which does it when it ends (ruling R74).
        _ if chosen => (4.0, style::PICKED),
        (Some(Pick::Selected), _) => (4.0, style::PICKED),
        (Some(Pick::Selectable), _) => (2.0, style::ACTIONABLE),
        (Some(Pick::Closed), _) => (0.0, Color::NONE),
        (None, true) => (4.0, style::SELECTED),
        (None, false) if actionable && matches!(click, Click::Moves) => (2.0, style::ACTIONABLE),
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
    // Nothing in a replay is played: every card, a window's too, only opens the reader. What
    // the card looks like (`shown`) is kept apart from what a click does (`click`).
    let shown = click;
    let replaying = d.play.replaying();
    let click = if replaying && click != Click::Through {
        Click::Read
    } else {
        click
    };
    let scales = (d.row_scale, d.mat_scale);
    let points = move |n: f32| size.points(n, scales);
    let len = move |n: f32| px(points(n));
    let (_, stripe) = d.face(b.card);
    let picture = d.small_picture(b.card);
    // A card of a step that picks several, or of the window, is selected by a click, and can be
    // when it fits with the cards selected before it. A Read card is only read.
    // In a replay only the window's cards take the look, from `offered`, and none is selected.
    let pick = match (shown, b.uid, &d.picks) {
        (Click::Select, Some(uid), _) if replaying => {
            d.offered.contains(&uid).then_some((uid, Pick::Selectable))
        }
        _ if replaying => None,
        (Click::Moves | Click::Select, Some(uid), Some(picks)) if picks.cards.contains(&uid) => {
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
    // Only a card with moves fills the spot; a card I can't take opens the reader like any other.
    let moves = has_moves(b, d);
    let selects = match (click, b.uid, pick) {
        (Click::Moves, Some(uid), None) if moves => Some(uid),
        _ => None,
    };
    let faded = shown == Click::Select
        && b.uid.is_some()
        && !matches!(pick, Some((_, Pick::Selected | Pick::Selectable)));
    let filled = matches!(pick, Some((_, Pick::Selected))) && shown == Click::Select;
    let open = selects.is_some() && b.uid == d.selected && d.spot.is_none();
    let chosen = b.uid.is_some_and(|uid| d.board.cards_chosen.contains(&uid));
    let look = look(open, pick.map(|(_, state)| state), click, b.actionable, chosen);
    // A small card in the banner stays upright, dimmed when rested, so its slot keeps its width.
    let turned = b.rested
        && matches!(b.kind, CardKind::Leader | CardKind::Character)
        && size != Size::Banner;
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
    // An effect that may take a DON!! given to this card lights the DON!!'s badge, and not the
    // card.
    let given = b
        .uid
        .filter(|_| don > 0 && !replaying)
        .and_then(|uid| {
            [&d.board.me, &d.board.opp]
                .into_iter()
                .flat_map(|side| &side.don_picks)
                .find(|p| p.spot == DonSpot::Given(uid))
        })
        .map(|p| (d.buttons.serial, p.index, p.spot));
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
    // A small card in the banner is only read: no symbols or chips crowd it.
    let small = size == Size::Banner;
    let statuses = if small { Vec::new() } else { Status::of(b) };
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
            tucked_don(slot, don, edges, up, don_icon, given, points);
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
        // A right click reads any card that shows its face, whatever a left click does.
        e.insert(read_on_right_click(Pointed {
            card: b.card,
            uid: b.uid,
        }));
        // A card that is selected or can be selected toggles on a click; a closed one reads.
        let toggles =
            !replaying && matches!(pick, Some((_, Pick::Selected | Pick::Selectable)));
        if let (Some((uid, _)), true) = (pick, toggles) {
            e.insert((
                Button,
                observe(move |_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                    out.write(UiCommand::TogglePick { serial, uid });
                }),
            ));
        }
        match selects {
            // A click on a card with moves selects it, and a click on the selected card empties
            // the spot.
            Some(uid) => {
                e.insert((
                    Button,
                    SpotCard,
                    observe(
                        move |_: On<Activate>,
                              play: Res<Play>,
                              mut out: MessageWriter<UiCommand>| {
                            out.write(if play.selected == Some(uid) {
                                UiCommand::Deselect
                            } else {
                                UiCommand::Select(uid)
                            });
                        },
                    ),
                ));
            }
            // Any other card, with no uid or no moves or closed to the selection, opens large.
            // A back is never here.
            _ if !toggles && click.acts() => {
                let pointed = Pointed {
                    card: b.card,
                    uid: b.uid,
                };
                e.insert((
                    Button,
                    observe(move |_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                        out.write(UiCommand::Read(pointed));
                    }),
                ));
            }
            _ => {}
        }
        if faded {
            e.insert(Faded);
        }
        e.with_children(|e| {
            if !has_picture {
                plain_face(e, b, stripe);
            }
            if !turned && !small {
                chips(e, b, size, tag);
            }
            if filled {
                e.spawn((
                    Filled,
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0),
                        right: px(0),
                        top: px(0),
                        bottom: px(0),
                        ..default()
                    },
                    BackgroundColor(style::PICKED.with_alpha(0.3)),
                    Pickable::IGNORE,
                ));
            }
        });
        entity = e.id();
        if let (Some(_), Some(uid)) = (mat, b.uid) {
            d.on_mats.insert(uid, entity);
        }
        if !statuses.is_empty() {
            symbols(slot, &statuses);
        }
        if faded {
            // Over the box and its symbols alike. A faded card is never turned, so its slot is
            // its own size.
            slot.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    right: px(0),
                    top: px(0),
                    bottom: px(0),
                    border_radius: BorderRadius::all(px(4)),
                    ..default()
                },
                BackgroundColor(style::FADE),
                Pickable::IGNORE,
            ));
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
            let mut count = slot.spawn((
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
            if let Some((serial, index, spot)) = given {
                count.insert((Pickable::default(), crate::don::lit(serial, index, spot)));
            }
        }
        if open {
            d.spot = selects;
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
    lit: Option<(u64, usize, DonSpot)>,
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
            if let Some((serial, index, spot)) = lit {
                e.insert((Pickable::default(), crate::don::lit(serial, index, spot)));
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
/// power at the bottom left, and over it, on a hand-size card, its counter in amber ("+1000"), short enough for one line, so both
/// stay clear of the symbols and show on a fanned hand card. The counter only counts from the
/// hand, so other boxes don't show it. A chip wraps to the box's width.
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
