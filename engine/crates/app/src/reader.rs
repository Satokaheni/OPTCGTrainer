//! Reading a card large (ruling R56): a click on a card with no moves, or **Read card** in the
//! moves spot, opens the card over the whole window, picture beside its name, text, numbers, what
//! its symbols mean and, for a card with a uid, why-not lines. It may cover the table: it is a quick
//! look. A click anywhere on it or Esc closes it, and so does the card going from the board
//! (Show everything turned off, or a move taking it away). A card back never opens it.
//!
//! The reader is its own root, over the table and under the flag dialog, so a redraw of the
//! board doesn't touch it and the flag dialog can still open over it. It is drawn again when `Play`
//! is dirty and its card, the decision, Show everything or the window's scale changed.

use bevy::picking::events::PointerClick;
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use optcg_cards::CardIdx;
use optcg_core::Uid;
use optcg_play::detail::CardDetail;

use crate::art::CardArt;
use crate::board_ui::TableScale;
use crate::card::{Status, status_lines};
use crate::style;
use crate::{Play, Pointed, UiCommand};

/// The open reader: the backdrop over the whole window, showing `card`, and its `uid` when it has
/// one.
#[derive(Component)]
pub struct CardReader {
    pub card: CardIdx,
    pub uid: Option<Uid>,
}

/// The card's picture, in points at 1280×800, grown by the row scale.
pub const READ_CARD: (f32, f32) = (300.0, 419.0);

/// The text beside the picture: its width in points at 1280×800, and the room around it and
/// between the two.
const TEXT_WIDTH: f32 = 380.0;
const GAP: f32 = 16.0;

/// What the reader was drawn from. A redraw that changes none of it leaves the reader alone.
#[derive(Component, PartialEq)]
pub(crate) struct ReaderState {
    card: Pointed,
    game: u64,
    serial: u64,
    show_all: bool,
    row: f32,
}

fn line(p: &mut ChildSpawnerCommands, text: impl Into<String>, color: Color) {
    p.spawn(style::text(text, style::SMALL, color));
}

/// Opens, changes or closes the reader with `Play.reading`, when `Play` is dirty. It runs before
/// the board's redraw, which clears the flag. A card the board doesn't draw is never read.
pub(crate) fn sync_reader(
    mut commands: Commands,
    play: Res<Play>,
    scale: Res<TableScale>,
    mut art: Option<ResMut<CardArt>>,
    readers: Query<(Entity, &ReaderState)>,
) {
    if !play.dirty {
        return;
    }
    let board = play.session.board(play.show_all);
    let want = play.reading.filter(|p| p.drawn_in(&board)).map(|card| ReaderState {
        card,
        game: play.game_id(),
        serial: play.session.serial(),
        show_all: play.show_all,
        row: scale.row,
    });
    if let Some((_, drawn)) = readers.iter().next()
        && Some(drawn) == want.as_ref()
    {
        return;
    }
    for (reader, _) in &readers {
        commands.entity(reader).despawn();
    }
    let Some(drawn) = want else { return };
    let detail = play.session.detail(drawn.card.card);
    let picture = art.as_deref_mut().and_then(|a| a.full(&detail.id));
    let statuses = drawn
        .card
        .uid
        .and_then(|uid| board.find(uid))
        .map(Status::of)
        .unwrap_or_default();
    let why = drawn
        .card
        .uid
        .map(|uid| play.session.why_not(uid, play.show_all))
        .unwrap_or_default();
    let row = scale.row;
    let size = Vec2::new((READ_CARD.0 * row).round(), (READ_CARD.1 * row).round());
    commands
        .spawn((
            CardReader {
                card: drawn.card.card,
                uid: drawn.card.uid,
            },
            drawn,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: px((GAP * row).round()),
                ..default()
            },
            BackgroundColor(style::BARRIER),
            // Over the table and the window's bar (4), under the flag dialog (10).
            GlobalZIndex(6),
        ))
        .with_children(|r| {
            match picture {
                Some(picture) => {
                    r.spawn((
                        ImageNode::new(picture),
                        Node {
                            width: px(size.x),
                            height: px(size.y),
                            flex_shrink: 0.0,
                            border_radius: BorderRadius::all(px(12.0 * row)),
                            ..default()
                        },
                    ));
                }
                None => plain_face(r, &detail, size),
            }
            r.spawn((
                Node {
                    width: px((TEXT_WIDTH * row).round()),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4),
                    padding: UiRect::all(px(14)),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BackgroundColor(style::PANEL),
            ))
            .with_children(|t| card_contents(t, &detail, &statuses, &why));
        });
}

/// The face of a card with no picture: its color's stripe, the name and the cost.
fn plain_face(r: &mut ChildSpawnerCommands, detail: &CardDetail, size: Vec2) {
    let stripe = detail
        .colors
        .first()
        .map_or(style::MUTED, |c| style::card_color(c));
    r.spawn((
        Node {
            width: px(size.x),
            height: px(size.y),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Column,
            border_radius: BorderRadius::all(px(12)),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(style::CARD_FACE),
    ))
    .with_children(|f| {
        f.spawn((
            Node {
                height: px(18),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(stripe),
        ));
        f.spawn(Node {
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(10)),
            row_gap: px(4),
            ..default()
        })
        .with_children(|t| {
            t.spawn(style::text(detail.name.clone(), style::HEADING, style::TEXT));
            line(t, format!("Cost {}", detail.cost), style::MUTED);
        });
    });
}

/// What the reader says of a card: name, kind and id, the numbers, colors and types, what each
/// symbol on the card means, its effect and [Trigger], then why it can't do what it can't.
fn card_contents(
    t: &mut ChildSpawnerCommands,
    detail: &CardDetail,
    statuses: &[Status],
    why: &[String],
) {
    t.spawn(style::text(detail.name.clone(), style::HEADING, style::TEXT));
    line(t, format!("{} · {}", detail.kind, detail.id), style::MUTED);
    let mut numbers = vec![format!("Cost {}", detail.cost)];
    if detail.power > 0 {
        numbers.push(format!("Power {}", detail.power));
    }
    if detail.counter > 0 {
        numbers.push(format!("Counter +{}", detail.counter));
    }
    line(t, numbers.join(" · "), style::TEXT);
    line(t, detail.colors.join(" / "), style::MUTED);
    if !detail.types.is_empty() {
        line(t, detail.types.join(" / "), style::MUTED);
    }
    status_lines(t, statuses);
    if !detail.effect.is_empty() {
        line(t, detail.effect.clone(), style::TEXT);
    }
    if !detail.trigger.is_empty() {
        line(t, detail.trigger.clone(), style::TEXT);
    }
    for why in why {
        line(t, why.clone(), style::MUTED);
    }
}

/// A click anywhere on the reader closes it. The reader covers the window, so no click reaches
/// the table under it.
pub(crate) fn close_on_click(
    mut clicks: MessageReader<PointerClick>,
    parents: Query<&ChildOf>,
    readers: Query<(), With<CardReader>>,
    play: Res<Play>,
    mut out: MessageWriter<UiCommand>,
) {
    if play.reading.is_none() {
        return;
    }
    let inside = |e: Entity| {
        std::iter::once(e)
            .chain(parents.iter_ancestors(e))
            .any(|e| readers.contains(e))
    };
    if clicks
        .read()
        .any(|c| c.button == PointerButton::Primary && inside(c.entity))
    {
        out.write(UiCommand::CloseReader);
    }
}
