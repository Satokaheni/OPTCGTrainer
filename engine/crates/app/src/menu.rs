//! A card's menu (ruling R21): opened by a click on the card, right beside it and drawn above
//! everything else. It holds the buttons of the options that name the card, with a count picker
//! for "Give 1 DON!!" (ruling R27), then what the symbols on the card mean, then the card's
//! why-not lines. The open menu is the selected card's: a second click on the card, a click
//! elsewhere or Esc closes it.

use bevy::picking::events::PointerClick;
use bevy::picking::hover::Hovered;
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::ui::OverrideClip;
use bevy::ui_widgets::{Activate, Button, observe};
use optcg_core::{Action, Uid};

use crate::board_ui::Draw;
use crate::buttons::{OptionCard, option_button};
use crate::card::{MenuCard, Status, status_lines};
use crate::style::{self, Look};
use crate::{Play, UiCommand};

/// The open menu of the card `uid`.
#[derive(Component)]
pub struct CardMenu {
    pub uid: Uid,
}

/// The DON!! count picker in a card's menu, in place of its "Give 1 DON!!" button: − and +
/// around the count, then one button that gives that many.
#[derive(Component)]
pub struct DonPicker {
    pub target: Uid,
    pub count: u8,
    pub max: u8,
}

/// The picker's − button.
#[derive(Component)]
pub struct DonMinus;

/// The picker's + button.
#[derive(Component)]
pub struct DonPlus;

/// The picker's "Give N DON!!" button: the one button of the "Give 1 DON!!" option `index`.
#[derive(Component)]
pub struct DonGive {
    pub serial: u64,
    pub index: usize,
}

/// Which way a card's menu opens: away from the screen's top or bottom edge.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Opens {
    Up,
    Down,
}

/// The menu of `uid`, in the card's slot: the options that name it, with the DON!! picker for
/// "Give 1 DON!!"; then what each symbol on the card means; then its why-not lines.
pub(crate) fn spawn(slot: &mut ChildSpawnerCommands, uid: Uid, opens: Opens, d: &mut Draw) {
    let options = d.buttons.menu.remove(&uid).unwrap_or_default();
    let serial = d.buttons.serial;
    let why = d.why.unwrap_or_default();
    let statuses = d.board.find(uid).map(Status::of).unwrap_or_default();
    let max = d.board.me.don_active;
    let (top, bottom) = match opens {
        Opens::Up => (Val::Auto, percent(100)),
        Opens::Down => (percent(100), Val::Auto),
    };
    slot.spawn((
        CardMenu { uid },
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top,
            bottom,
            margin: UiRect::vertical(px(4)),
            min_width: px(170),
            max_width: px(300),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexStart,
            row_gap: px(4),
            padding: UiRect::all(px(6)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BorderColor::all(style::SELECTED),
        BackgroundColor(style::MENU),
        GlobalZIndex(5),
        // A card in a list that scrolls sideways doesn't cut its menu.
        OverrideClip,
    ))
    .with_children(|m| {
        for o in &options {
            match o.action {
                Action::AttachDon(target) => don_picker(m, serial, o.index, target, max),
                _ => option_button(m, serial, o),
            }
        }
        status_lines(m, &statuses);
        for line in why {
            m.spawn(style::text(line.clone(), style::SMALL, style::MUTED));
        }
        if options.is_empty() && why.is_empty() {
            m.spawn(style::text(
                "Nothing to do with this card now.",
                style::SMALL,
                style::MUTED,
            ));
        }
    });
}

/// The picker's count.
#[derive(Component)]
struct CountText;

/// The words on the picker's button.
#[derive(Component)]
struct GiveText;

fn give_words(count: u8) -> String {
    format!("Give {count} DON!!")
}

/// The DON!! count picker for "Give 1 DON!!" option `index` on `target`: from 1 to `max`, my
/// active DON!!, starting at 1. − and + change it in place, without a redraw.
fn don_picker(m: &mut ChildSpawnerCommands, serial: u64, index: usize, target: Uid, max: u8) {
    m.spawn((
        DonPicker {
            target,
            count: 1,
            max,
        },
        Node {
            column_gap: px(4),
            align_items: AlignItems::Center,
            ..default()
        },
    ))
    .with_children(|p| {
        p.spawn((
            DonMinus,
            style::small_button("\u{2212}", Look::Plain),
            observe(change_count),
        ));
        p.spawn((
            CountText,
            style::text("1", style::BODY, style::TEXT),
            Node {
                min_width: px(18),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ));
        p.spawn((
            DonPlus,
            style::small_button("+", Look::Plain),
            observe(change_count),
        ));
        p.spawn((
            DonGive { serial, index },
            OptionCard(Some(target)),
            Button,
            Hovered::default(),
            Look::Plain,
            Node {
                padding: UiRect::axes(px(8), px(4)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(4)),
                ..default()
            },
            BorderColor::all(style::MUTED),
            BackgroundColor(style::BUTTON),
            observe(
                move |activate: On<Activate>,
                      parents: Query<&ChildOf>,
                      pickers: Query<&DonPicker>,
                      mut out: MessageWriter<UiCommand>| {
                    let picker = parents
                        .get(activate.entity)
                        .and_then(|p| pickers.get(p.parent()));
                    if let Ok(picker) = picker {
                        out.write(UiCommand::GiveDon {
                            serial,
                            target,
                            count: picker.count,
                        });
                    }
                },
            ),
        ))
        .with_child((
            GiveText,
            style::text(give_words(1), style::SMALL, style::TEXT),
        ));
    });
}

/// Moves the picker's count one down for −, one up for +, within 1 and its most, and shows it.
fn change_count(
    activate: On<Activate>,
    minus: Query<(), With<DonMinus>>,
    parents: Query<&ChildOf>,
    mut pickers: Query<&mut DonPicker>,
    children: Query<&Children>,
    mut texts: Query<(&mut Text, Has<CountText>, Has<GiveText>)>,
) {
    let delta: i16 = if minus.contains(activate.entity) {
        -1
    } else {
        1
    };
    let Ok(at) = parents.get(activate.entity).map(ChildOf::parent) else {
        return;
    };
    let Ok(mut picker) = pickers.get_mut(at) else {
        return;
    };
    let count = (i16::from(picker.count) + delta).clamp(1, i16::from(picker.max.max(1))) as u8;
    picker.count = count;
    for e in children.iter_descendants(at) {
        match texts.get_mut(e) {
            Ok((mut text, true, _)) => text.0 = count.to_string(),
            Ok((mut text, _, true)) => text.0 = give_words(count),
            _ => {}
        }
    }
}

/// A card that opens a menu, or the open menu: a click there is not a click elsewhere.
type MenuOrItsCard = Or<(With<MenuCard>, With<CardMenu>)>;

/// A click outside every card that opens a menu, and outside the open menu, closes the menu.
pub(crate) fn close_on_click_elsewhere(
    mut clicks: MessageReader<PointerClick>,
    parents: Query<&ChildOf>,
    inside: Query<(), MenuOrItsCard>,
    play: Res<Play>,
    mut out: MessageWriter<UiCommand>,
) {
    let mut close = false;
    for click in clicks.read() {
        if click.button == PointerButton::Primary
            && !std::iter::once(click.entity)
                .chain(parents.iter_ancestors(click.entity))
                .any(|e| inside.contains(e))
        {
            close = true;
        }
    }
    if close && play.selected.is_some() {
        out.write(UiCommand::Deselect);
    }
}
