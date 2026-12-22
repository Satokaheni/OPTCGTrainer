//! The tools: the button at the top left of the table that opens the tools menu, the turn chip and
//! the "Not saved" chip beside it, and the menu itself, which slides in at the window's left edge
//! and pushes the table aside (ruling R57).

use std::time::Duration;

use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};
use optcg_play::session::Waiting;

use crate::board_ui::Draw;
use crate::style::{self, Look};
use crate::{Play, UiCommand};

/// The button at the top left of the left margin that opens and closes the tools menu.
#[derive(Component)]
pub struct ToolsButton;

/// The tools menu, at the window's left edge while it is open.
#[derive(Component)]
pub struct ToolsPanel;

/// The "Not saved" chip beside the turn chip, while the last save failed.
#[derive(Component)]
pub struct NotSavedChip;

/// "Turn 3 · Your turn", beside the tools button.
#[derive(Component)]
pub struct TurnChip;

/// "Replay", beside the turn chip, while a replay is open.
#[derive(Component)]
pub struct ReplayChip;

/// A tool: a full-width button that sends `command`.
fn tool(p: &mut ChildSpawnerCommands, label: impl Into<String>, on: bool, command: UiCommand) {
    p.spawn((
        style::small_button(label, if on { Look::Chosen } else { Look::Plain }),
        observe(move |_: On<Activate>, mut out: MessageWriter<UiCommand>| {
            out.write(command.clone());
        }),
    ));
}

/// A small rounded label on the dark chip color.
fn chip(text: impl Into<String>, color: Color) -> impl Bundle {
    (
        Node {
            padding: UiRect::axes(px(8), px(3)),
            border_radius: BorderRadius::all(px(10)),
            ..default()
        },
        BackgroundColor(style::CHIP),
        children![style::text(text, style::SMALL, color)],
    )
}

/// "Turn 3 · Your turn": the turn part of the status line.
fn turn_words(d: &Draw) -> String {
    format!(
        "Turn {} · {}",
        d.board.turn,
        if d.board.my_turn {
            "Your turn"
        } else {
            "The bot's turn"
        }
    )
}

/// The tools button at the top of the left margin, with the turn chip beside it, and the "Not
/// saved" chip when the last save failed. The row wraps in a narrow margin.
pub(crate) fn header(p: &mut ChildSpawnerCommands, d: &Draw) {
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        align_items: AlignItems::Center,
        column_gap: d.row(6.0),
        row_gap: d.row(4.0),
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|h| {
        h.spawn((
            ToolsButton,
            style::small_button(
                "Tools",
                if d.play.tools_open {
                    Look::Chosen
                } else {
                    Look::Plain
                },
            ),
            observe(|_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                out.write(UiCommand::ToggleTools);
            }),
        ));
        h.spawn((TurnChip, chip(turn_words(d), style::TEXT)));
        if d.play.replaying() {
            h.spawn((ReplayChip, chip("Replay", style::TEXT)));
        }
        if d.save_problem.is_some() {
            h.spawn((NotSavedChip, chip("Not saved", style::WARNING)));
        }
    });
}

/// The menu's own node, `width` points wide. `fill` draws its contents.
pub(crate) fn panel(width: f32) -> impl Bundle {
    (
        ToolsPanel,
        Node {
            width: px(width),
            flex_shrink: 0.0,
            min_height: px(0),
            flex_direction: FlexDirection::Column,
            overflow: Overflow::clip(),
            padding: UiRect::all(px(10)),
            row_gap: px(6),
            ..default()
        },
        BackgroundColor(style::PANEL),
    )
}

/// The tools, top to bottom, then why the game is not saved, when it isn't.
pub(crate) fn fill(menu: &mut ChildSpawnerCommands, d: &Draw) {
    let play = d.play;
    menu.spawn(style::text("Tools", style::HEADING, style::TEXT));
    // A replay has no Show everything here (its bar has the switch), no only-choice switch and
    // no Concede: nothing in it is played.
    let replay = play.replay.as_ref();
    if replay.is_none() {
        tool(
            menu,
            "Show everything",
            play.show_all,
            UiCommand::ToggleShowAll,
        );
        tool(
            menu,
            "Play my only-choice moves",
            play.play_only_choices,
            UiCommand::TogglePlayOnlyChoices,
        );
    }
    tool(
        menu,
        match replay {
            Some(replay) => format!("Replay speed: {}", replay.speed.label()),
            None => format!("Bot speed: {}", play.speed.label()),
        },
        false,
        UiCommand::CycleSpeed,
    );
    tool(
        menu,
        format!("Log: {}", if play.simple_log { "Simple" } else { "Full" }),
        false,
        UiCommand::ToggleLogDetail,
    );
    tool(menu, "Flag this moment", false, UiCommand::OpenFlag);
    if replay.is_none() && !matches!(play.session.waiting(), Waiting::Over(_)) {
        if d.concede_armed {
            tool(menu, "Concede? Click again", true, UiCommand::Concede);
        } else {
            menu.spawn((
                style::small_button("Concede", Look::Plain),
                observe(
                    |_: On<Activate>,
                     time: Res<Time<Real>>,
                     mut arm: ResMut<ConcedeArm>,
                     mut play: ResMut<Play>| {
                        arm.at = Some(time.elapsed());
                        play.dirty = true;
                    },
                ),
            ));
        }
    }
    tool(menu, "New game", false, UiCommand::BackToStart);
    if let Some(problem) = d.save_problem {
        menu.spawn(style::text(
            problem.to_owned(),
            style::SMALL,
            style::WARNING,
        ));
    }
}

/// How long `Concede? Click again` waits for the second click.
const CONCEDE_WINDOW: Duration = Duration::from_secs(3);

/// The first click on Concede, waiting for the second.
#[derive(Resource, Default)]
pub struct ConcedeArm {
    at: Option<Duration>,
}

impl ConcedeArm {
    pub fn armed(&self) -> bool {
        self.at.is_some()
    }
}

/// Concede goes back to one click after 3 s, or after any other command, a new game or
/// `Back to start` included.
pub(crate) fn disarm_concede(
    time: Res<Time<Real>>,
    mut arm: ResMut<ConcedeArm>,
    mut commands: MessageReader<UiCommand>,
    play: Option<ResMut<Play>>,
) {
    let other = commands.read().count() > 0;
    if let Some(at) = arm.at
        && (other || time.elapsed().saturating_sub(at) > CONCEDE_WINDOW)
    {
        arm.at = None;
        if let Some(mut play) = play {
            play.dirty = true;
        }
    }
}

