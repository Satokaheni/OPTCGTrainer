//! Both hands. Mine, at the foot of the left part, is always one row, and never reaches past the
//! left part. The cards overlap, each strip as wide as its chips need, and the outer ones lean a
//! little and sink. As the hand grows the cards get smaller, with their chips, down to
//! `LEAST_SCALE`; then the chips say the power in thousands ("4K"), which needs half the room, and
//! the cards shrink on to `COMPACT_SCALE` (only hands of 14 cards or more go below 0.7). Each card has its own strip of the row, so the mouse
//! reaches every card in turn; the card under it is drawn in front and straight (`raise_hovered`),
//! and that changes only how it is drawn, not where it can be hit.
//!
//! The AI's hand is at the top of the right part: its backs are smaller than my cards, with their
//! number over them, and a card I know lies face up at my cards' size, tagged "Known".

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use optcg_cards::CardKind;
use optcg_play::board::SideBoard;

use crate::board_ui::Draw;
use crate::card::{CHIP_PAD, CHIP_PAD_COMPACT, Click, Fanned, HAND, fanned, thousands};
use crate::style;

/// My hand, at the bottom of the left part.
#[derive(Component)]
pub struct MyHand;

/// The AI's hand, at the top of the right part.
#[derive(Component)]
pub struct BotHand;

/// One card of the AI's hand, face down. It carries no uid and no card.
#[derive(Component)]
pub struct CardBack;

/// A card of the AI's hand that I know, drawn face up in place of one of its backs.
#[derive(Component)]
pub struct KnownCard;

/// The smallest share of `HAND` a card is drawn at while its chips say the whole numbers, and the
/// smallest of all, with the chips in thousands.
pub(crate) const LEAST_SCALE: f32 = 0.8;
pub(crate) const COMPACT_SCALE: f32 = 0.6;
/// How much of its width a card of my hand covers of the one before it when there is room, in
/// points at 1280×800.
const OVERLAP: f32 = 10.0;
/// How far the outer cards of a full row lean, in degrees, and how far they sink, in points at
/// 1280×800.
pub(crate) const MAX_LEAN: f32 = 4.0;
const SINK: f32 = 3.0;
/// How far the card under the mouse rises, in points at 1280×800.
const RAISE: f32 = 10.0;
/// What the fan takes beside the cards at each end of a row, for the leaning corners, and under
/// them, for the sunken ones, in points at 1280×800.
pub(crate) const FAN_SIDE: f32 = 8.0;
pub(crate) const FAN_FOOT: f32 = 12.0;
/// The AI's backs: smaller than mine, in points at 1280×800.
const BACK: (f32, f32) = (46.0, 64.0);
/// How much of a back shows when many lie in a row, and of a known card, in points at 1280×800.
const BACK_LEAST: f32 = 8.0;
/// The least of its width a known card of the AI's hand shows, in points at 1280×800.
const LEAST_SHOWN: f32 = 24.0;
/// The width of a character of a chip's words, as a share of its font size.
const CHAR: f32 = 0.6;
/// The room a chip takes at its card's edge, in points.
const CHIP_EDGE: f32 = 2.0;

/// How my hand of `n` cards lies in its one row: each card's share of `HAND`'s size, its strip's
/// width, the row's width in points, and whether its chips say thousands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Row {
    pub scale: f32,
    pub card: f32,
    pub pitch: f32,
    pub width: f32,
    pub compact: bool,
}

/// The strip a chip of `chars` characters needs on a card drawn at share `scale`, in points.
pub(crate) fn chip_strip(chars: usize, scale: f32, compact: bool) -> f32 {
    let pad = ((if compact { CHIP_PAD_COMPACT } else { CHIP_PAD }) * scale).round();
    (chars as f32 * CHAR * crate::style::TINY * scale + 2.0 * pad + CHIP_EDGE).ceil()
}

/// The row of `n` cards in `room` points at row scale `row`, whose longest chip says `chars` =
/// (whole numbers, thousands) characters. The cards are as large as they can be with strips that
/// hold their chips: whole numbers down to `LEAST_SCALE`, else thousands down to `COMPACT_SCALE`.
/// A hand too big even for that takes the narrowest strips and may cut its chips a little.
pub(crate) fn row(n: usize, room: f32, row: f32, chars: (usize, usize)) -> Row {
    let n = n.max(1);
    let full = (HAND.0 * row).round();
    let gaps = (n - 1) as f32;
    let attempt = |scale: f32, compact: bool| -> Option<Row> {
        let card = (full * scale).round();
        if n == 1 {
            return Some(Row { scale, card, pitch: card, width: card, compact });
        }
        let need = chip_strip(if compact { chars.1 } else { chars.0 }, scale, compact);
        let natural = (card - (OVERLAP * row * scale).round()).max(need);
        let avail = ((room - card) / gaps).floor();
        (avail >= need).then(|| {
            let pitch = natural.min(avail);
            Row { scale, card, pitch, width: card + gaps * pitch, compact }
        })
    };
    let steps = |from: f32, to: f32| (0..=((from - to) * 50.0).round() as i32).map(move |i| from - i as f32 * 0.02);
    steps(1.0, LEAST_SCALE)
        .find_map(|s| attempt(s, false))
        .or_else(|| steps(1.0, COMPACT_SCALE).find_map(|s| attempt(s, true)))
        .unwrap_or_else(|| {
            let card = (full * COMPACT_SCALE).round();
            let pitch = ((room - card) / gaps).floor().max(1.0);
            Row { scale: COMPACT_SCALE, card, pitch, width: card + gaps * pitch, compact: true }
        })
}

/// The lean and sink of card `i` of a row of `n`, in degrees and points at 1280×800: none for the
/// middle one, `MAX_LEAN` and `SINK` for the outer ones of a row of five or more.
pub(crate) fn fan(i: usize, n: usize) -> (f32, f32) {
    if n < 2 {
        return (0.0, 0.0);
    }
    let middle = (n - 1) as f32 / 2.0;
    let t = (i as f32 - middle) / middle;
    let spread = ((n - 1) as f32 / 4.0).min(1.0);
    (t * MAX_LEAN * spread, t * t * SINK * spread)
}

/// A card of my hand: its strip, and how its picture lies in it when no card is raised.
#[derive(Component)]
pub(crate) struct HandStrip {
    pub card: Entity,
    pub lean: f32,
    pub sink: f32,
    pub scale: f32,
}

/// My hand at the bottom of the left part: hand-size cards in a fan of one row.
pub(crate) fn my_hand(l: &mut ChildSpawnerCommands, side: &SideBoard, d: &mut Draw) {
    let h = d.row(HAND.1);
    let room = d.left - 2.0 * (d.row_scale * FAN_SIDE).round();
    l.spawn(Node {
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::FlexEnd,
        align_items: AlignItems::Center,
        min_height: h,
        width: px(room),
        margin: UiRect::left(d.row(FAN_SIDE)),
        padding: UiRect::bottom(d.row(FAN_FOOT)),
        flex_shrink: 0.0,
        ..default()
    })
    .insert(MyHand)
    .with_children(|hand| {
        if side.hand.is_empty() {
            hand.spawn(style::centered("Your hand is empty.", style::SMALL, style::MUTED));
            return;
        }
        let n = side.hand.len();
        // The longest chip of the hand, in characters: the power of a Leader or Character, and
        // a counter with its plus.
        let longest = |words: &dyn Fn(i32) -> String| {
            side.hand
                .iter()
                .flat_map(|b| {
                    let fighter = matches!(b.kind, CardKind::Leader | CardKind::Character).then(|| words(b.power).len());
                    let counter = (b.counter > 0).then(|| 1 + words(b.counter).len());
                    fighter.into_iter().chain(counter)
                })
                .max()
                .unwrap_or(0)
        };
        let chars = (longest(&|p| p.to_string()), longest(&thousands));
        let layout = row(n, room, d.row_scale, chars);
        hand.spawn(Node {
            width: px(layout.width),
            align_items: AlignItems::FlexEnd,
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|r| {
            for (i, b) in side.hand.iter().enumerate() {
                let (lean, sink) = fan(i, n);
                let last = i + 1 == n;
                fanned(
                    r,
                    b,
                    d,
                    Click::Moves,
                    None,
                    Fanned {
                        slot: if last { layout.card } else { layout.pitch },
                        lean,
                        sink: (sink * d.row_scale * layout.scale).round(),
                        scale: layout.scale,
                        compact: layout.compact,
                    },
                );
            }
        });
    });
}

/// How many cards the AI holds, in words: "1 card" or "N cards", and ", K known" when I know some,
/// which stays on one line.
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

/// The room the AI's hand takes in the right part, in points at 1280×800: its count and a known
/// card at my cards' size.
pub(crate) const BOT_HAND_HEIGHT: f32 = 22.0 + HAND.1;

/// The AI's hand: how many cards it holds in words, over its cards in one row. With Show
/// everything on they are all face up; otherwise a back for each card I don't know, then the cards
/// I know face up, tagged "Known".
pub(crate) fn bot_hand(l: &mut ChildSpawnerCommands, side: &SideBoard, d: &mut Draw) {
    let n = usize::from(side.hand_count);
    let known = if d.play.show_all { 0 } else { side.hand.len() };
    let unknown = if d.play.show_all { 0 } else { n.saturating_sub(side.hand.len()) };
    let (back_w, back_h) = ((BACK.0 * d.row_scale).round(), (BACK.1 * d.row_scale).round());
    let card_w = (HAND.0 * d.row_scale).round();
    let room = d.right - 16.0 - 2.0 * (d.row_scale * FAN_SIDE).round();
    let faces = side.hand.len();
    // Backs and known cards share one row: each strip as wide as the room allows, never under
    // `BACK_LEAST` for a back or `LEAST_SHOWN` for a face.
    let (back_pitch, face_pitch) = bot_pitches(unknown, faces, back_w, card_w, room, d.row_scale);
    l.spawn((
        BotHand,
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(2),
            height: d.row(BOT_HAND_HEIGHT),
            flex_shrink: 0.0,
            ..default()
        },
    ))
    .with_children(|h| {
        h.spawn(Node {
            justify_content: JustifyContent::Center,
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|count| {
            count.spawn(style::centered(
                count_words(n, known),
                style::HEADING,
                style::TEXT,
            ));
        });
        h.spawn(Node {
            justify_content: JustifyContent::Center,
            align_items: AlignItems::FlexStart,
            flex_shrink: 0.0,
            min_height: d.row(HAND.1),
            ..default()
        })
        .with_children(|r| {
            let back = d.back();
            for i in 0..unknown {
                let last = i + 1 == unknown && faces == 0;
                r.spawn(Node {
                    width: px(if last { back_w } else { back_pitch }),
                    height: px(back_h),
                    flex_shrink: 0.0,
                    ..default()
                })
                .with_children(|slot| {
                    let mut e = slot.spawn((
                        CardBack,
                        Node {
                            width: px(back_w),
                            height: px(back_h),
                            flex_shrink: 0.0,
                            border_radius: BorderRadius::all(px(4)),
                            ..default()
                        },
                        BackgroundColor(style::CARD_BACK),
                        Outline::new(px(1), px(0), style::INK),
                    ));
                    if let Some(back) = &back {
                        e.insert(ImageNode::new(back.clone()));
                    }
                });
            }
            for (i, b) in side.hand.iter().enumerate() {
                let last = i + 1 == faces;
                let tag = if d.play.show_all { None } else { Some("Known") };
                let e = fanned(
                    r,
                    b,
                    d,
                    Click::Moves,
                    tag,
                    Fanned {
                        slot: if last { card_w } else { face_pitch },
                        lean: 0.0,
                        sink: 0.0,
                        scale: 1.0,
                        compact: false,
                    },
                );
                if !d.play.show_all {
                    r.commands().entity(e).insert(KnownCard);
                }
            }
        });
    });
}

/// The strips of the AI's backs and of its known cards, in points, so both fit `room` side by
/// side: as wide as a card minus a little where they fit, else narrower, down to the least.
fn bot_pitches(backs: usize, faces: usize, back_w: f32, face_w: f32, room: f32, row: f32) -> (f32, f32) {
    let (back_least, face_least) = ((BACK_LEAST * row).round(), (LEAST_SHOWN * row).round());
    let natural = ((back_w - 10.0 * row).round().max(back_least), (face_w - 10.0 * row).round().max(face_least));
    let width = |b: f32, f: f32| {
        let last = if faces > 0 { face_w } else { back_w };
        let strips = backs as f32 * b + faces.saturating_sub(1) as f32 * f;
        strips + if faces > 0 { last } else { last - b }
    };
    if backs + faces == 0 || width(natural.0, natural.1) <= room {
        return natural;
    }
    // Squeeze the backs first, then the faces.
    let squeezed = {
        let rest = room - if faces > 0 { face_w } else { back_w } - faces.saturating_sub(1) as f32 * natural.1;
        let b = if backs > 0 {
            if faces > 0 { rest / backs as f32 } else { (room - back_w) / (backs.max(2) - 1) as f32 }
        } else {
            natural.0
        };
        b.floor().clamp(4.0, natural.0)
    };
    if width(squeezed, natural.1) <= room {
        return (squeezed, natural.1);
    }
    let rest = room - face_w - backs as f32 * squeezed;
    let f = if faces > 1 { (rest / (faces - 1) as f32).floor().clamp(4.0, natural.1) } else { natural.1 };
    (squeezed, f)
}

/// Brings the card under the mouse in front and straight, and puts the others back in the fan.
/// Only how the picture lies changes: the strips stay where they were, so where a card can be hit
/// never depends on which one is raised.
pub(crate) fn raise_hovered(
    strips: Query<(Entity, &HandStrip, &Hovered, Option<&ZIndex>)>,
    mut cards: Query<&mut UiTransform>,
    mut commands: Commands,
) {
    for (strip, hand, hovered, z) in &strips {
        let up = hovered.get();
        let want = if up { 1 } else { 0 };
        if z.map(|z| z.0).unwrap_or(0) != want {
            commands.entity(strip).insert(ZIndex(want));
        }
        let Ok(mut at) = cards.get_mut(hand.card) else {
            continue;
        };
        let target = if up {
            UiTransform {
                translation: Val2::px(0.0, -(RAISE * hand.scale).round()),
                ..UiTransform::IDENTITY
            }
        } else {
            UiTransform {
                translation: Val2::px(0.0, hand.sink),
                rotation: Rot2::degrees(hand.lean),
                ..UiTransform::IDENTITY
            }
        };
        if *at != target {
            *at = target;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every hand is one row inside the left part. Strips hold the chips whole up to six cards, then
    /// the chips say thousands, and the cards shrink at most to `COMPACT_SCALE`.
    #[test]
    fn a_hand_is_one_row_inside_the_left_part() {
        for rs in [1.0f32, 1.25] {
            let room = ((230.0 - 2.0 * FAN_SIDE) * rs).round();
            for n in 1..=15 {
                let r = row(n, room, rs, (4, 2));
                assert!(r.scale >= COMPACT_SCALE && r.scale <= 1.0, "{n}: scale {}", r.scale);
                assert!(r.width <= room + 0.5, "{n} cards at {rs}: {} wide in {room}", r.width);
                if n > 1 {
                    let need = chip_strip(if r.compact { 2 } else { 4 }, r.scale, r.compact);
                    assert!(r.pitch >= need - 1.0, "{n} cards at {rs}: strips of {} for chips of {need}", r.pitch);
                    assert!(r.pitch <= r.card - (OVERLAP * rs * r.scale).round() + 0.5 || r.pitch == need, "{n}: they overlap");
                }
            }
            assert_eq!(row(5, room, rs, (4, 2)).scale.min(1.0), row(5, room, rs, (4, 2)).scale);
            assert!(!row(5, room, rs, (4, 2)).compact, "five cards say their numbers whole");
            assert!(row(10, room, rs, (4, 2)).compact, "ten cards say thousands");
            assert!(row(10, room, rs, (4, 2)).scale >= 0.8, "ten cards stay large");
            assert_eq!(row(1, room, rs, (4, 2)).scale, 1.0);
        }
    }

    /// The middle card of a row stands straight, the outer ones lean at most `MAX_LEAN` degrees
    /// and sink, the left ones one way and the right ones the other.
    #[test]
    fn the_fan_is_straight_in_the_middle() {
        for n in [1usize, 3, 5, 7] {
            let middle = fan(n / 2, n);
            assert_eq!(middle, (0.0, 0.0), "{n} cards: the middle one is straight");
        }
        for n in 2..=14 {
            for i in 0..n {
                let (lean, sink) = fan(i, n);
                assert!(lean.abs() <= MAX_LEAN + 0.001 && (0.0..=SINK + 0.001).contains(&sink));
            }
            assert!(fan(0, n).0 < 0.0 && fan(n - 1, n).0 > 0.0, "{n} cards lean outward");
        }
    }

    /// Twelve backs and three known cards still fit the AI's row in the right part.
    #[test]
    fn the_ais_hand_fits_its_row() {
        let room = 318.0 - 16.0 - 16.0;
        for (backs, faces) in [(14, 0), (12, 2), (0, 5), (9, 5), (1, 1), (0, 0)] {
            let (b, f) = bot_pitches(backs, faces, 46.0, 69.0, room, 1.0);
            let last = if faces > 0 { 69.0 } else { 46.0 };
            let used = backs as f32 * b + faces.saturating_sub(1) as f32 * f
                + if faces > 0 { last } else { last - b.min(last) };
            assert!(used <= room + 1.0 || backs + faces == 0, "{backs} backs and {faces} known: {used} of {room}");
        }
    }
}
