//! Choosing single DON!! cards on the board (ruling R74). An effect that returns, rests, sets
//! active or holds a DON!! names a kind of DON!! (`DonSpot`), never a card. The board lights every
//! kind it may choose now: a pile of the cost area, or the DON!! badge of a Leader or Character
//! that has some given. A click on a lit pile or badge plays that kind's option, one DON!! per
//! click. These options have no button: the click is the move. A click that follows another
//! within `DOUBLE_CLICK` is not played, since a DON!! once paid can't be taken back. A DON!! that
//! effects hold is a pile of its own with a mark, and one chosen for a step that rests, sets
//! active or holds is marked until the step ends (the step says which: `Board.don_chosen`).

use std::time::Duration;

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};
use optcg_core::DonSpot;

use crate::UiCommand;
use crate::style;

/// The time after a DON!! was played by a click in which another click on a DON!! does nothing,
/// so a double click pays one.
pub(crate) const DOUBLE_CLICK: Duration = Duration::from_millis(250);

/// When the last DON!! was played by a click, on the app's clock.
#[derive(Resource, Default)]
pub(crate) struct LastDonClick(pub Option<Duration>);

/// A DON!! of the cost area or a DON!! badge that takes a click now, and the kind it chooses.
/// Every card of a lit pile has one, and so does every part of a lit badge.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct DonTarget(pub DonSpot);

/// A DON!! card of a cost area chosen for the step I'm answering, which the table doesn't show
/// yet. It can't be chosen again.
#[derive(Component)]
pub struct ChosenDon;

/// A DON!! card of a cost area that an effect holds: it stays as it is in its owner's next Refresh
/// Phase. `rested` says which pile of the two it is in.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeldDon {
    pub mine: bool,
    pub rested: bool,
}

/// The words over a cost area's cards, and what they say with no card pointed at.
#[derive(Component)]
pub struct CostWords {
    pub mine: bool,
    pub plain: String,
}

/// What a held pile says when the pointer is on one of its cards.
pub(crate) fn held_words(rested: bool) -> &'static str {
    if rested {
        "Stays rested next turn"
    } else {
        "Stays active next turn"
    }
}

/// What a chosen DON!! looks like: the outline of a card chosen in a step that picks several.
pub(crate) const CHOSEN: (f32, Color) = (4.0, style::PICKED);

/// What a lit box or pile looks like.
const LIT: (f32, Color) = (2.0, style::ACTIONABLE);
/// The width of the outline of a lit box the pointer is on.
const POINTED: f32 = 3.0;

/// What makes `spot` take a click that plays option `index` of decision `serial`. A click within
/// `DOUBLE_CLICK` of the last one that played a DON!! plays nothing, and costs nothing.
pub(crate) fn lit(serial: u64, index: usize, spot: DonSpot) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        DonTarget(spot),
        Outline::new(px(LIT.0), px(0), LIT.1),
        observe(
            move |_: On<Activate>,
                  time: Res<Time>,
                  mut last: ResMut<LastDonClick>,
                  mut out: MessageWriter<UiCommand>| {
                let now = time.elapsed();
                if last.0.is_some_and(|at| now.saturating_sub(at) < DOUBLE_CLICK) {
                    return;
                }
                last.0 = Some(now);
                out.write(UiCommand::Choose { serial, index });
            },
        ),
    )
}

/// The mark of a held DON!!: a round chip with two bars, as on a pause button, in a corner of
/// the card, `left` or right and `top` or bottom of the card as it is before it is turned. It has
/// no letters, so it reads on a card lying sideways.
pub(crate) fn held_mark(card: &mut ChildSpawnerCommands, size: f32, left: bool, top: bool) {
    let bar = |height: f32| {
        (
            Node {
                width: px((size * 0.16).max(2.0)),
                height: px(height),
                ..default()
            },
            BackgroundColor(Color::WHITE),
            Pickable::IGNORE,
        )
    };
    card.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: if left { px(size * 0.2) } else { Val::Auto },
            right: if left { Val::Auto } else { px(size * 0.2) },
            top: if top { px(size * 0.2) } else { Val::Auto },
            bottom: if top { Val::Auto } else { px(size * 0.2) },
            width: px(size),
            height: px(size),
            column_gap: px((size * 0.14).max(1.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(percent(50)),
            ..default()
        },
        BackgroundColor(style::MINE_EDGE),
        Outline::new(px(1), px(0), style::INK),
        Pickable::IGNORE,
        children![bar(size * 0.5), bar(size * 0.5)],
    ));
}

/// Every lit box of a pile or badge the pointer is on gets a bright outline; the other lit boxes
/// keep theirs.
pub(crate) fn paint_lit(mut boxes: Query<(&DonTarget, &Hovered, &mut Outline)>) {
    let pointed: Vec<DonSpot> = boxes
        .iter()
        .filter(|(_, h, _)| h.get())
        .map(|(target, ..)| target.0)
        .collect();
    for (target, _, mut outline) in &mut boxes {
        let (width, color) = if pointed.contains(&target.0) {
            (POINTED, style::POINTED)
        } else {
            LIT
        };
        let want = Outline::new(px(width), px(0), color);
        if *outline != want {
            *outline = want;
        }
    }
}

/// A cost area's words say what a held pile means while the pointer is on one of its cards, and
/// their counts otherwise.
pub(crate) fn say_held(
    held: Query<(&HeldDon, &Hovered)>,
    mut words: Query<(&CostWords, &mut Text)>,
) {
    for (words, mut text) in &mut words {
        let pointed = held
            .iter()
            .filter(|(h, hovered)| h.mine == words.mine && hovered.get())
            .map(|(h, _)| h.rested)
            .min();
        let want = match pointed {
            Some(rested) => held_words(rested),
            None => words.plain.as_str(),
        };
        if text.0 != want {
            text.0 = want.to_owned();
        }
    }
}
