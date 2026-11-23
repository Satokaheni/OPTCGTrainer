//! The trash viewer (rulings R46 and R53): a panel over the mats that holds every card of one
//! trash, oldest first, at hand size in rows that wrap, under its title and a Close button. It
//! covers the middle column of both mats, from the top of the bot's mat to the bottom of mine. The
//! outer columns with the Trash piles, the left column with both hands and the prompt, the top bar
//! and the right column stay in view and in reach. More cards than it holds scroll up and down
//! beside a scrollbar, and keep their place across redraws.
//!
//! A click on a Trash pile opens it, and a click on the other pile switches it. A click on the
//! same pile closes it, and so do Close, Escape once no menu is open, a new game and the game's
//! end. Both trashes are open information.

use bevy::prelude::*;
use bevy::ui_widgets::{Activate, ScrollArea, observe};

use crate::board_ui::Draw;
use crate::card::{Click, Size, card};
use crate::menu::Opens;
use crate::style::{self, Look};
use crate::{Play, UiCommand, Whose};

/// The trash viewer's panel, showing `Whose` trash.
#[derive(Component)]
pub struct TrashViewer(pub Whose);

/// The trash viewer's cards, which scroll up and down.
#[derive(Component)]
pub struct TrashList;

/// The room between the viewer's cards, in points at 1280×800.
const CARD_GAP: f32 = 6.0;

impl crate::panel::KeepsScroll for TrashList {
    type Key = (u64, Whose);

    fn key(play: &Play) -> Option<Self::Key> {
        play.trash.map(|w| (play.game_id(), w))
    }
}

/// The viewer for `whose` trash, laid over `mats`, the column that holds both mats, between their
/// outer columns.
pub(crate) fn viewer(mats: &mut ChildSpawnerCommands, whose: Whose, d: &mut Draw) {
    let board = d.board;
    let (title, trash) = match whose {
        Whose::Mine => ("Your trash", &board.me.trash),
        Whose::Bots => ("The bot's trash", &board.opp.trash),
    };
    let inset = px(crate::mat::outer_column(d.mat_scale));
    let gap = d.row(CARD_GAP);
    let scrolled = d.trash_scroll;
    mats.spawn((
        TrashViewer(whose),
        Node {
            position_type: PositionType::Absolute,
            left: inset,
            right: inset,
            top: px(0),
            bottom: px(0),
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            padding: UiRect::all(px(8)),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BackgroundColor(style::PANEL),
        Outline::new(px(1), px(0), style::BUTTON),
        // Over the mats and the attack arrow, under the card menus.
        GlobalZIndex(4),
    ))
    .with_children(|v| {
        v.spawn(Node {
            align_items: AlignItems::Center,
            column_gap: px(10),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|top| {
            top.spawn(style::text(
                format!("{title} ({}), oldest first", trash.len()),
                style::BODY,
                style::TEXT,
            ));
            top.spawn(Node {
                flex_grow: 1.0,
                ..default()
            });
            top.spawn((
                style::small_button("Close", Look::Plain),
                observe(|_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                    out.write(UiCommand::ShowTrash(None));
                }),
            ));
        });
        v.spawn(Node {
            flex_grow: 1.0,
            min_height: px(0),
            column_gap: px(4),
            ..default()
        })
        .with_children(|body| {
            let list = body
                .spawn((
                    TrashList,
                    ScrollArea,
                    ScrollPosition(Vec2::new(0.0, scrolled)),
                    Node {
                        flex_grow: 1.0,
                        min_height: px(0),
                        overflow: Overflow::scroll_y(),
                        flex_wrap: FlexWrap::Wrap,
                        align_content: AlignContent::FlexStart,
                        column_gap: gap,
                        row_gap: gap,
                        ..default()
                    },
                ))
                .with_children(|c| {
                    for b in trash {
                        card(c, b, Size::Hand, d, Click::Menu(Opens::Up));
                    }
                })
                .id();
            body.spawn(crate::panel::scrollbar(list));
        });
    });
}
