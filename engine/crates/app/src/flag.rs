//! The flag dialog: an optional note on what looks wrong, saved with the moment it was opened.

use bevy::input_focus::AutoFocus;
use bevy::prelude::*;
use bevy::text::{EditableText, TextCursorStyle};
use bevy::ui_widgets::{Activate, TextInput, observe};

use crate::style::{self, Look};
use crate::{Play, UiCommand};

#[derive(Component)]
pub struct FlagDialog;

#[derive(Component)]
pub struct FlagNote;

fn note(notes: &Query<&EditableText, With<FlagNote>>) -> String {
    notes
        .iter()
        .next()
        .map_or_else(String::new, |n| n.value().to_string().trim().to_owned())
}

/// Opens or closes the dialog with `Play.flag_open`. It is its own root, so a redraw of the
/// board never clears what Zach typed.
pub(crate) fn sync_dialog(
    mut commands: Commands,
    play: Res<Play>,
    dialogs: Query<Entity, With<FlagDialog>>,
) {
    match (play.flag_open, dialogs.is_empty()) {
        (true, true) => spawn(&mut commands),
        (false, false) => {
            for dialog in &dialogs {
                commands.entity(dialog).despawn();
            }
        }
        _ => {}
    }
}

fn spawn(commands: &mut Commands) {
    commands
        .spawn((
            FlagDialog,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(style::BARRIER),
            GlobalZIndex(10),
        ))
        .with_children(|barrier| {
            barrier
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(12),
                        padding: UiRect::all(px(20)),
                        width: px(520),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(8)),
                        ..default()
                    },
                    BorderColor::all(style::MUTED),
                    BackgroundColor(style::PANEL),
                ))
                .with_children(|d| {
                    d.spawn(style::text("Flag this moment", style::HEADING, style::TEXT));
                    d.spawn(style::text(
                        "What looks wrong? (optional)",
                        style::BODY,
                        style::MUTED,
                    ));
                    d.spawn((
                        FlagNote,
                        TextInput,
                        EditableText {
                            allow_newlines: false,
                            ..default()
                        },
                        TextLayout::no_wrap(),
                        style::font(style::BODY),
                        TextColor(style::TEXT),
                        TextCursorStyle::default(),
                        AutoFocus,
                        Node {
                            width: percent(100),
                            padding: UiRect::all(px(6)),
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::all(px(4)),
                            ..default()
                        },
                        BorderColor::all(style::MUTED),
                        BackgroundColor(style::BACKGROUND),
                    ));
                    d.spawn(style::text(
                        "Enter saves, Esc cancels.",
                        style::SMALL,
                        style::MUTED,
                    ));
                    d.spawn(Node {
                        column_gap: px(10),
                        ..default()
                    })
                    .with_children(|r| {
                        r.spawn((
                            style::button("Save flag", Look::Chosen),
                            observe(
                                |_: On<Activate>,
                                 notes: Query<&EditableText, With<FlagNote>>,
                                 mut out: MessageWriter<UiCommand>| {
                                    out.write(UiCommand::SaveFlag(note(&notes)));
                                },
                            ),
                        ));
                        r.spawn((
                            style::button("Cancel", Look::Plain),
                            observe(|_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                                out.write(UiCommand::CloseFlag);
                            }),
                        ));
                    });
                });
        });
}

/// With the flag dialog open, Enter saves the flag and Esc closes the dialog. Otherwise Esc closes
/// the open card menu, or else the trash viewer.
pub fn keys(
    keys: Res<ButtonInput<KeyCode>>,
    play: Res<Play>,
    notes: Query<&EditableText, With<FlagNote>>,
    mut out: MessageWriter<UiCommand>,
) {
    let esc = keys.just_pressed(KeyCode::Escape);
    if play.flag_open {
        if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter) {
            out.write(UiCommand::SaveFlag(note(&notes)));
        } else if esc {
            out.write(UiCommand::CloseFlag);
        }
    } else if esc && play.selected.is_some() {
        out.write(UiCommand::Deselect);
    } else if esc && play.trash.is_some() {
        out.write(UiCommand::ShowTrash(None));
    }
}
