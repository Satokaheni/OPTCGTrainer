//! The put-back (ruling R22), drawn in the pop-up window (ruling R60): the cards I'm putting back
//! in a deck, large, read left to right and then the next row. Zach drags a card among them; as the
//! pointer passes the middle of another card, along a row or into the next, the dragged card takes
//! its place and the others shift over, and letting go keeps the order shown (ruling R35). One
//! button sends the whole order. The first card goes nearest the top of the deck, the last lowest.
//! The pointer over a card is an open hand, closed while it drags.

use bevy::picking::Pickable;
use bevy::picking::events::{
    PointerClick, PointerDrag, PointerDragEnd, PointerDragStart, PointerPress,
};
use bevy::picking::hover::Hovered;
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;
use bevy::ui_widgets::{Activate, observe};
use bevy::window::{CursorIcon, PrimaryWindow, SystemCursorIcon};
use optcg_core::Uid;
use optcg_play::board::ArrangeView;

use crate::board_ui::Draw;
use crate::card::{Click, Size, card};
use crate::style::{self, Look};
use crate::{Play, Pointed, UiCommand};

/// A card of the put-back row.
#[derive(Component)]
pub struct PutBackCard(pub Uid);

/// The button that sends the row's order.
#[derive(Component)]
pub struct PutBackButton;

/// A put-back card being dragged, and where the pointer holds it, from its middle, in points.
#[derive(Component)]
pub(crate) struct Dragging {
    grab: Vec2,
}

/// How far the pointer moves from where it pressed a put-back card, in points, before the press
/// is a drag and not a click.
const DRAG_SLOP: f32 = 4.0;

/// A put-back card that was dragged since it was last pressed, so the click that ends the drag
/// doesn't read it. A drag with any button marks it; only the left one moves the card.
#[derive(Component)]
pub(crate) struct Dragged;

/// `order` with `dragged` moved to where `onto` is: just after it when moved right, just before
/// it when moved left. An order without both stays as it is.
pub fn reorder(order: &[Uid], dragged: Uid, onto: Uid) -> Vec<Uid> {
    let mut out = order.to_vec();
    let at = |uid| order.iter().position(|&u| u == uid);
    if let (Some(from), Some(to)) = (at(dragged), at(onto)) {
        let card = out.remove(from);
        out.insert(to, card);
    }
    out
}

/// The put-back's words under its cards, which say where its cards go.
pub(crate) fn words(p: &mut ChildSpawnerCommands, view: &ArrangeView, replaying: bool) {
    let (title, how) = if view.to_bottom {
        (
            "To the bottom of your deck",
            "Drag to reorder. The last card goes to the very bottom.",
        )
    } else {
        (
            "On top of your deck",
            "Drag to reorder. The first card goes on top.",
        )
    };
    p.spawn(style::centered(title, style::SMALL, style::TEXT));
    // A replay's row can't be dragged.
    if !replaying {
        p.spawn(style::centered(how, style::TINY, style::MUTED));
    }
}

/// The button that sends the order shown, for the window's row of buttons.
pub(crate) fn send_button(row: &mut ChildSpawnerCommands, view: &ArrangeView, d: &Draw) {
    let order = d.play.put_back_order(view);
    let serial = d.play.session.serial();
    let send = if view.to_bottom {
        "Put on bottom"
    } else {
        "Put on top"
    };
    row.spawn((
        PutBackButton,
        style::small_button(send, Look::Chosen),
        observe(move |_: On<Activate>, mut out: MessageWriter<UiCommand>| {
            out.write(UiCommand::Arrange {
                serial,
                order: order.clone(),
            });
        }),
    ));
}

/// The put-back's cards in the order shown, at the window's card size.
pub(crate) fn cards(c: &mut ChildSpawnerCommands, view: &ArrangeView, d: &mut Draw) {
    let serial = d.play.session.serial();
    if d.play.replaying() {
        // The row as the engine has it, read only: no drag, no button.
        for b in &view.cards {
            card(c, b, Size::PopUp, d, Click::Read);
        }
        return;
    }
    for uid in &d.play.put_back_order(view) {
        if let Some(b) = view.cards.iter().find(|b| b.uid == Some(*uid)) {
            let entity = card(c, b, Size::PopUp, d, Click::Through);
            let pointed = Pointed {
                card: b.card,
                uid: b.uid,
            };
            draggable(c.commands().entity(entity), *uid, serial, pointed);
        }
    }
}

/// A put-back card follows the pointer while dragged, and the row reorders under it. It doesn't
/// block the pointer, so the cards under a dragged one stay pointed at.
fn draggable(mut e: EntityCommands, uid: Uid, serial: u64, pointed: Pointed) {
    e.insert((
        PutBackCard(uid),
        Pickable {
            should_block_lower: false,
            is_hoverable: true,
        },
    ))
    // A click that isn't the end of a drag reads the card (ruling R56). Bevy sends a click when
    // a drag is let go over the card it began on, so a press clears the mark a drag leaves.
    .observe(|press: On<PointerPress>, mut commands: Commands| {
        commands.entity(press.event_target()).remove::<Dragged>();
    })
    .observe(
        move |click: On<PointerClick>,
              dragged: Query<(), With<Dragged>>,
              mut out: MessageWriter<UiCommand>| {
            if click.button == PointerButton::Primary && !dragged.contains(click.event_target()) {
                out.write(UiCommand::Read(pointed));
            }
        },
    )
    .observe(
        |start: On<PointerDragStart>,
         placed: Query<(&ComputedNode, &UiGlobalTransform)>,
         mut commands: Commands| {
            if start.button != PointerButton::Primary {
                return;
            }
            let card = start.event_target();
            let grab = placed.get(card).map_or(Vec2::ZERO, |(node, at)| {
                at.translation * node.inverse_scale_factor - start.pointer.position
            });
            commands
                .entity(card)
                .insert((GlobalZIndex(8), Dragging { grab }));
        },
    )
    .observe(follow)
    .observe(
        move |end: On<PointerDragEnd>,
              mut moved: Query<&mut UiTransform>,
              slots: Slots,
              play: Res<Play>,
              mut out: MessageWriter<UiCommand>,
              mut commands: Commands| {
            if end.button != PointerButton::Primary {
                return;
            }
            let card = end.event_target();
            if let Ok(mut transform) = moved.get_mut(card) {
                transform.translation = Val2::ZERO;
            }
            commands.entity(card).remove::<(GlobalZIndex, Dragging)>();
            // The order shown now: the dragged card's place, as the place of the card that was
            // there in the order the row was drawn in.
            let Some(at) = slots.place(card) else {
                return;
            };
            let drawn = play
                .session
                .board(false)
                .arrange
                .map(|view| play.put_back_order(&view));
            if let Some(&onto) = drawn.as_ref().and_then(|order| order.get(at))
                && onto != uid
            {
                out.write(UiCommand::DropPutBack {
                    serial,
                    dragged: uid,
                    onto,
                });
            }
        },
    );
}

/// The put-back row's card slots, as drawn now.
#[derive(bevy::ecs::system::SystemParam)]
struct Slots<'w, 's> {
    parents: Query<'w, 's, &'static ChildOf>,
    children: Query<'w, 's, &'static Children>,
    cards: Query<'w, 's, (), With<PutBackCard>>,
    placed: Query<'w, 's, (&'static ComputedNode, &'static UiGlobalTransform)>,
}

impl Slots<'_, '_> {
    /// The slot that holds `card`, and the row that holds the slot.
    fn of(&self, card: Entity) -> Option<(Entity, Entity)> {
        let slot = self.parents.get(card).ok()?.parent();
        let row = self.parents.get(slot).ok()?.parent();
        Some((slot, row))
    }

    /// The children of `row` that hold a put-back card, in the order shown now.
    fn in_row(&self, row: Entity) -> Vec<Entity> {
        self.children
            .get(row)
            .map(|c| {
                c.iter()
                    .filter(|&slot| {
                        self.children
                            .get(slot)
                            .is_ok_and(|inside| inside.iter().any(|e| self.cards.contains(e)))
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Where `card` is among the put-back cards, from the first.
    fn place(&self, card: Entity) -> Option<usize> {
        let (slot, row) = self.of(card)?;
        self.in_row(row).iter().position(|&s| s == slot)
    }

    /// A laid-out node's middle and size, in points.
    fn placed(&self, entity: Entity) -> Option<(Vec2, Vec2)> {
        let (node, at) = self.placed.get(entity).ok()?;
        let scale = node.inverse_scale_factor;
        Some((at.translation * scale, node.size() * scale))
    }

    fn middle(&self, entity: Entity) -> Option<Vec2> {
        self.placed(entity).map(|(middle, _)| middle)
    }

    /// Whether the slot `s` comes before `pointer` in reading order: its row is above the
    /// pointer, or the pointer is in its row and past its middle.
    fn before(&self, s: Entity, pointer: Vec2) -> bool {
        self.placed(s).is_some_and(|(middle, size)| {
            let half = size.y / 2.0;
            pointer.y >= middle.y + half || (pointer.y > middle.y - half && middle.x < pointer.x)
        })
    }
}

/// The dragged card follows the pointer. Once the pointer is past the middle of another card, in
/// its row or a row after it, the card's slot moves to that card's place, and the cards between
/// shift over.
fn follow(
    drag: On<PointerDrag>,
    mut held: Query<(&Dragging, &mut UiTransform)>,
    slots: Slots,
    mut commands: Commands,
) {
    let card = drag.event_target();
    // Bevy starts a drag on the first move of the pointer, so a press that slips a point is a
    // click. Past `DRAG_SLOP` it is a drag, and its click doesn't read the card, whichever button
    // it was.
    if drag.distance.length() >= DRAG_SLOP {
        commands.entity(card).insert(Dragged);
    }
    if drag.button != PointerButton::Primary {
        return;
    }
    let Ok((dragging, mut transform)) = held.get_mut(card) else {
        return;
    };
    let Some((slot, row)) = slots.of(card) else {
        return;
    };
    let pointer = drag.pointer.position;
    let all = slots.in_row(row);
    let others: Vec<Entity> = all.iter().copied().filter(|&s| s != slot).collect();
    let passed = others.iter().filter(|&&s| slots.before(s, pointer)).count();
    let moves = all.iter().position(|&s| s == slot) != Some(passed);
    // The cards are all one size, so the slot lands where the one in its new place is now.
    let lands = if moves { all[passed] } else { slot };
    if let Some(middle) = slots.middle(lands) {
        let to = pointer + dragging.grab - middle;
        transform.translation = Val2::px(to.x, to.y);
    }
    if !moves {
        return;
    }
    let Ok(children) = slots.children.get(row) else {
        return;
    };
    let without: Vec<Entity> = children.iter().filter(|&c| c != slot).collect();
    if let Some(first) = others
        .first()
        .and_then(|f| without.iter().position(|c| c == f))
    {
        commands.entity(row).insert_child(first + passed, slot);
    }
}

/// The pointer over a put-back card is an open hand, and a closed one while it drags a card: the
/// cards move by dragging, and a click reads the card.
pub(crate) fn grab_cursor(
    cards: Query<(&Hovered, Has<Dragging>), With<PutBackCard>>,
    windows: Query<(Entity, Option<&CursorIcon>), With<PrimaryWindow>>,
    mut commands: Commands,
) {
    let want = if cards.iter().any(|(_, dragging)| dragging) {
        CursorIcon::from(SystemCursorIcon::Grabbing)
    } else if cards.iter().any(|(hovered, _)| hovered.get()) {
        CursorIcon::from(SystemCursorIcon::Grab)
    } else {
        CursorIcon::default()
    };
    for (window, now) in &windows {
        if now != Some(&want) {
            commands.entity(window).insert(want.clone());
        }
    }
}
