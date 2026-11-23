//! The arrow from the attacking card to the attacked card, from the moment an attack is declared
//! until the battle ends (ruling R36): a thick line in the attacker's side color with a head at
//! the target's end, a little see-through, above the mats and below the menus and the trash
//! viewer. It never takes a click. Only the arrow idea follows the sim, at Zach's request; the
//! look is our own.
//!
//! The redraw spawns it with the two card boxes it joins. Where they are is known only after
//! layout, so `place_arrows` lays it over them after each layout, and it follows them when the
//! window changes size.

use bevy::asset::RenderAssetUsages;
use bevy::picking::Pickable;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::ui::UiGlobalTransform;

use crate::style::tall;

/// The arrow from the card box `from` to the card box `to`.
#[derive(Component)]
pub struct AttackArrow {
    from: Entity,
    to: Entity,
}

/// The arrow head's picture: a white triangle pointing right, tinted by the arrow's color. Made
/// once, when there is a window to draw it.
#[derive(Resource, Clone)]
pub(crate) struct ArrowHead(pub Handle<Image>);

/// The line's thickness and the head's length and width, in points at the 800-point minimum.
const THICK: f32 = 9.0;
const HEAD: (f32, f32) = (28.0, 32.0);
/// How much of the cards under it shows through.
const ALPHA: f32 = 0.75;
/// How far into the attacked card the head's tip reaches: this share of its narrower half.
const INTO: f32 = 0.5;

/// The arrow from `from` to `to` in `color`, hidden until `place_arrows` lays it over them.
pub(crate) fn spawn(
    p: &mut ChildSpawnerCommands,
    (from, to): (Entity, Entity),
    color: Color,
    head: Option<Handle<Image>>,
) {
    let color = color.with_alpha(ALPHA);
    p.spawn((
        AttackArrow { from, to },
        Node {
            position_type: PositionType::Absolute,
            height: tall(HEAD.1),
            align_items: AlignItems::Center,
            ..default()
        },
        GlobalZIndex(2),
        Visibility::Hidden,
        Pickable::IGNORE,
    ))
    .with_children(|a| {
        a.spawn((
            Node {
                flex_grow: 1.0,
                height: tall(THICK),
                ..default()
            },
            BackgroundColor(color),
            Pickable::IGNORE,
        ));
        let mut tip = a.spawn((
            Node {
                width: tall(HEAD.0),
                height: tall(HEAD.1),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ));
        match head {
            Some(head) => tip.insert(ImageNode {
                color,
                ..ImageNode::new(head)
            }),
            None => tip.insert(BackgroundColor(color)),
        };
    });
}

/// A laid-out node's center and size, in points.
fn points(node: &ComputedNode, at: &UiGlobalTransform) -> (Vec2, Vec2) {
    let scale = node.inverse_scale_factor;
    (at.translation * scale, node.size() * scale)
}

/// Lays each arrow over its cards: from the middle of the attacking card to inside the attacked
/// one, turned to point at it. It changes the arrow only when it moved, so a still table lays
/// out once.
pub(crate) fn place_arrows(
    mut arrows: Query<(
        &AttackArrow,
        &ChildOf,
        &ComputedNode,
        &mut Node,
        &mut UiTransform,
        &mut Visibility,
    )>,
    boxes: Query<(&ComputedNode, &UiGlobalTransform), Without<AttackArrow>>,
) {
    for (arrow, parent, own, mut node, mut turn, mut shown) in &mut arrows {
        let (Ok(from), Ok(to), Ok(table)) = (
            boxes.get(arrow.from),
            boxes.get(arrow.to),
            boxes.get(parent.parent()),
        ) else {
            continue;
        };
        let (start, _) = points(from.0, from.1);
        let (target, size) = points(to.0, to.1);
        let (middle, table_size) = points(table.0, table.1);
        let Some(dir) = (target - start).try_normalize() else {
            continue;
        };
        let end = target - dir * size.min_element() / 2.0 * INTO;
        let length = (end - start).length();
        let height = own.size().y * own.inverse_scale_factor;
        let center = (start + end) / 2.0 - (middle - table_size / 2.0);
        let (left, top, width) = (
            px(center.x - length / 2.0),
            px(center.y - height / 2.0),
            px(length),
        );
        if (node.left, node.top, node.width) != (left, top, width) {
            (node.left, node.top, node.width) = (left, top, width);
        }
        let rotation = Rot2::radians(dir.y.atan2(dir.x));
        if turn.rotation != rotation {
            turn.rotation = rotation;
        }
        shown.set_if_neq(Visibility::Inherited);
    }
}

/// The head's picture side, in pixels, and how finely its edges are sampled.
const HEAD_PIXELS: u32 = 64;
const SAMPLES: u32 = 4;

/// Makes the arrow head's picture: a white triangle pointing right, its edges smoothed.
pub(crate) fn make_head(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let n = HEAD_PIXELS as f32;
    let mut data = Vec::with_capacity((HEAD_PIXELS * HEAD_PIXELS * 4) as usize);
    for y in 0..HEAD_PIXELS {
        for x in 0..HEAD_PIXELS {
            let mut covered = 0;
            for sy in 0..SAMPLES {
                for sx in 0..SAMPLES {
                    let px = (x as f32 + (sx as f32 + 0.5) / SAMPLES as f32) / n;
                    let py = (y as f32 + (sy as f32 + 0.5) / SAMPLES as f32) / n;
                    covered += u32::from((py - 0.5).abs() * 2.0 <= 1.0 - px);
                }
            }
            let alpha = (covered * 255 / (SAMPLES * SAMPLES)) as u8;
            data.extend([255, 255, 255, alpha]);
        }
    }
    let image = Image::new(
        Extent3d {
            width: HEAD_PIXELS,
            height: HEAD_PIXELS,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    commands.insert_resource(ArrowHead(images.add(image)));
}
