//! The prompt's cards (ruling R52), under its lines: the card resolving, mine or the bot's, then
//! while I decide either the cards the effect shows me (the tray) or my put-back. While the bot
//! decides, nothing of its effect shows but its card (ruling R31). They are hand size, two to a
//! row, and their clicks open menus as my hand's do. When the left column is short of room they
//! scroll up and down beside a scrollbar, the words over them and the buttons staying in view, and
//! they keep their place across redraws.

use bevy::prelude::*;
use bevy::ui_widgets::ScrollArea;
use optcg_play::session::Waiting;

use crate::Play;
use crate::board_ui::Draw;
use crate::card::{Click, HAND, Size, card, card_tagged};
use crate::menu::Opens;
use crate::panel::{KeepsScroll, scrollbar};
use crate::style;

/// The prompt's cards, which scroll up and down.
#[derive(Component)]
pub struct ChoiceList;

impl KeepsScroll for ChoiceList {
    type Key = (u64, u64);

    fn key(play: &Play) -> Option<Self::Key> {
        Some((play.game_id(), play.session.serial()))
    }
}

/// The room between the cards, and around them for their outlines, which the list would cut, in
/// points at 1280×800.
const CARD_GAP: f32 = 6.0;
const EDGE: f32 = 3.0;

/// The card resolving, then the tray or my put-back while I decide, with their words over them.
pub(crate) fn choices(p: &mut ChildSpawnerCommands, d: &mut Draw) {
    let board = d.board;
    if matches!(d.play.session.waiting(), Waiting::Over(_)) {
        return;
    }
    let tray = board.tray.as_ref().filter(|_| board.my_decision);
    let put_back = board.arrange.as_ref().filter(|_| board.my_decision);
    if board.resolving.is_none() && tray.is_none() && put_back.is_none() {
        return;
    }
    // The step line already says what the tray's cards are for.
    if let Some(tray) = tray.filter(|_| board.step.is_none()) {
        p.spawn(style::centered(
            tray.title.clone(),
            style::SMALL,
            style::TEXT,
        ));
    }
    if let Some(view) = put_back {
        crate::arrange::words(p, view, d);
    }
    let scrolled = d.choice_scroll;
    p.spawn(Node {
        align_self: AlignSelf::Center,
        flex_shrink: 1.0,
        min_height: d.row(HAND.1 + 2.0 * EDGE),
        column_gap: px(4),
        ..default()
    })
    .with_children(|row| {
        let list = row
            .spawn((
                ChoiceList,
                ScrollArea,
                ScrollPosition(Vec2::new(0.0, scrolled)),
                Node {
                    width: d.row(2.0 * HAND.0 + CARD_GAP + 2.0 * EDGE),
                    min_height: px(0),
                    flex_wrap: FlexWrap::Wrap,
                    align_content: AlignContent::FlexStart,
                    column_gap: d.row(CARD_GAP),
                    row_gap: d.row(CARD_GAP),
                    padding: UiRect::all(d.row(EDGE)),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
            ))
            .with_children(|c| {
                if let Some(b) = &board.resolving {
                    let opens = Click::Menu(Opens::Up);
                    card_tagged(c, b, Size::Hand, d, opens, Some("Resolving"));
                }
                for b in tray.iter().flat_map(|t| &t.cards) {
                    card(c, b, Size::Hand, d, Click::Menu(Opens::Up));
                }
                if let Some(view) = put_back {
                    crate::arrange::cards(c, view, d);
                }
            })
            .id();
        row.spawn(scrollbar(list));
    });
}
