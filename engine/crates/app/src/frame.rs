//! The playing page's frame: three parts side by side. The left one holds the two labels and my
//! hand, the middle one the two mats, the right one the AI's hand, the panel and the buttons that
//! belong to no card. Their widths come from the window alone (`widths`), so a redraw never moves
//! them.

use bevy::prelude::*;

use crate::mat::{self, ZoneName};

/// The left part's and the right part's widths at 1280×800, grown by the row scale.
pub(crate) const LEFT: f32 = 230.0;
pub(crate) const RIGHT: f32 = 318.0;
/// The least they shrink to, in a window too narrow for the mats, before the cards shrink.
pub(crate) const LEFT_LEAST: f32 = 180.0;
pub(crate) const RIGHT_LEAST: f32 = 280.0;
/// The table's inner edge and the room between the two mats, in points.
pub(crate) const TABLE_EDGE: f32 = 3.0;
pub(crate) const MATS_GAP: f32 = 4.0;

/// The three parts' widths for a window, and the scales that follow from them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Widths {
    pub left: f32,
    pub right: f32,
    /// What the middle part has: the window less the other two and the table's edges.
    pub mats: f32,
    /// The mats' scale, as `mat::fits` gives it for the room the middle part has.
    pub scale: f32,
    /// How much bigger the left and right parts are drawn than at 1280×800: the window's height
    /// over 800, but no more than its width over 1280.
    pub row: f32,
}

/// The row scale of a window.
pub(crate) fn row_scale(window: Vec2) -> f32 {
    (window.y / 800.0).min(window.x / 1280.0)
}

/// The parts' widths in a window of `window` points, with `bar` points of replay bar over the
/// mats (0 outside a replay). The left and right parts have their base widths. Only when the
/// mats can't have the width their cards need, the right part gives up to its least, then the left
/// part up to its least, before the cards shrink.
pub(crate) fn widths(window: Vec2, bar: f32) -> Widths {
    let row = row_scale(window);
    let whole = |n: f32| (n * row).round();
    let (mut left, mut right) = (whole(LEFT), whole(RIGHT));
    let (least_left, least_right) = (whole(LEFT_LEAST), whole(RIGHT_LEAST));
    let down = window.y - 2.0 * TABLE_EDGE - MATS_GAP - bar_room(bar);
    // The scale the height alone allows, and the width the mats then need.
    let tallest = mat::fits(Vec2::new(f32::MAX / 4.0, down));
    let need = mat::width(tallest);
    let spare = window.x - 2.0 * TABLE_EDGE - need;
    let cut = left + right - spare;
    if cut > 0.0 {
        let from_right = cut.min(right - least_right).max(0.0);
        right -= from_right;
        let from_left = (cut - from_right).min(left - least_left).max(0.0);
        left -= from_left;
    }
    let mats = window.x - left - right - 2.0 * TABLE_EDGE;
    Widths {
        left,
        right,
        mats,
        scale: mat::fits(Vec2::new(mats, down)),
        row,
    }
}

/// The room a replay bar takes above the mats: its height and one gap, or none.
pub(crate) fn bar_room(bar: f32) -> f32 {
    if bar > 0.0 { bar + MATS_GAP } else { 0.0 }
}

/// The left part: the labels beside their mats and my hand.
#[derive(Component)]
pub struct LeftPart;

/// The middle part: the two mats, the AI's over mine.
#[derive(Component)]
pub struct Mats;

/// The right part: the AI's hand, the panel and the buttons.
#[derive(Component)]
pub struct RightPart;

/// The faint outline and name of an empty place on a mat: a Character, the Stage or the Trash.
#[derive(Component)]
pub struct EmptyPlace(pub ZoneName);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::MAT;

    /// The mats' scale of the frame before this one, with both side panels closed: two margins of
    /// at least 180 points, a banner 64 points tall and 8 points between it and the mats.
    fn today(window: Vec2) -> f32 {
        let row = row_scale(window);
        let table = window.x - 2.0 * 3.0;
        let room = Vec2::new(
            table - 2.0 * 180.0 * row,
            window.y - 2.0 * 3.0 - 2.0 * 4.0 - (64.0 * row).round(),
        );
        mat::fits(room)
    }

    fn card(scale: f32) -> Vec2 {
        Vec2::new(mat::length(MAT.0, scale), mat::length(MAT.1, scale))
    }

    /// In every window of 4:3 or wider from 1280×800 to 2560×1440, the mats' cards are at least as
    /// large as they are today, and at 1280×800 at least 82×113, where today's are 75×104.
    #[test]
    fn cards_are_at_least_as_large_as_today() {
        let mut checked = 0;
        for w in (1280..=2560).step_by(80) {
            for h in (800..=1440).step_by(80) {
                if w * 3 < h * 4 {
                    continue;
                }
                let window = Vec2::new(w as f32, h as f32);
                let (new, old) = (card(widths(window, 0.0).scale), card(today(window)));
                assert!(
                    new.x >= old.x && new.y >= old.y,
                    "{w}×{h}: the cards are {new} and were {old}"
                );
                checked += 1;
            }
        }
        assert!(checked > 40, "{checked} windows");
        assert_eq!(card(today(Vec2::new(1280.0, 800.0))), Vec2::new(75.0, 104.0));
        let new = card(widths(Vec2::new(1280.0, 800.0), 0.0).scale);
        assert!(new.x >= 82.0 && new.y >= 113.0, "1280×800: {new}");
    }

    /// The three parts fill the window: the mats have what the left and the right part leave, and
    /// the right part keeps at least its least width.
    #[test]
    fn the_parts_fill_the_window() {
        for window in [
            Vec2::new(1280.0, 800.0),
            Vec2::new(1600.0, 1000.0),
            Vec2::new(1280.0, 960.0),
            Vec2::new(1000.0, 1000.0),
        ] {
            let w = widths(window, 0.0);
            assert_eq!(w.left + w.right + w.mats + 2.0 * TABLE_EDGE, window.x);
            let row = w.row;
            assert!(w.left >= (LEFT_LEAST * row).round() && w.right >= (RIGHT_LEAST * row).round());
        }
        let w = widths(Vec2::new(1280.0, 800.0), 0.0);
        assert_eq!((w.left, w.right), (230.0, 318.0));
    }

    /// A replay bar takes room from the mats, never from the labels or the right part.
    #[test]
    fn a_replay_bar_pushes_the_cards_down_not_the_parts_aside() {
        let window = Vec2::new(1280.0, 800.0);
        let (without, with) = (widths(window, 0.0), widths(window, 60.0));
        assert!(with.scale < without.scale);
        assert_eq!((with.left, with.right), (without.left, without.right));
    }
}
