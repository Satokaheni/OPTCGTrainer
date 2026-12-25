//! The tools: the **Tools** and **Concede** buttons at the foot of the right part, the turn chip
//! on the side whose turn it is, and the tools themselves, which open in the panel in place of the
//! log. The table doesn't move, and the question stays in view.

use std::time::Duration;

use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};
use optcg_play::session::Waiting;

use crate::board_ui::Draw;
use crate::style::{self, Look};
use crate::{Play, UiCommand};

/// The button at the foot of the right part that opens and closes Tools.
#[derive(Component)]
pub struct ToolsButton;

/// The tools, in the panel in place of the log while they are open.
#[derive(Component)]
pub struct ToolsPanel;

/// "Turn 7", under the label of the side whose turn it is.
#[derive(Component)]
pub struct TurnChip;

/// "Replay", at the top of the left part, while a replay is open.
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
            align_self: AlignSelf::FlexStart,
            ..default()
        },
        BackgroundColor(style::CHIP),
        children![style::text(text, style::SMALL, color)],
    )
}

/// "Turn 7", on the side whose turn it is.
pub(crate) fn turn_chip(p: &mut ChildSpawnerCommands, d: &Draw) {
    p.spawn((TurnChip, chip(format!("Turn {}", d.board.turn), style::TEXT)));
}

/// "Replay", at the top of the left part, while a replay is open.
pub(crate) fn replay_chip(p: &mut ChildSpawnerCommands) {
    p.spawn((ReplayChip, chip("Replay", style::TEXT)));
}

/// The Tools button and **Concede**, at the foot of the right part. Tools is chosen while it is
/// open. Concede asks twice: the first click turns it into "Concede? Click again". A replay has no
/// Concede, and neither has a finished game.
pub(crate) fn foot(p: &mut ChildSpawnerCommands, d: &Draw) {
    let play = d.play;
    p.spawn(Node {
        column_gap: d.row(6.0),
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|row| {
        row.spawn((
            ToolsButton,
            style::small_button("Tools", if play.tools_open { Look::Chosen } else { Look::Plain }),
            observe(|_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                out.write(UiCommand::ToggleTools);
            }),
        ));
        if play.replay.is_none() && !matches!(play.session.waiting(), Waiting::Over(_)) {
            if d.concede_armed {
                tool(row, "Concede? Click again", true, UiCommand::Concede);
            } else {
                row.spawn((
                    ConcedeButton,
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
    });
}

/// The Concede button, before its first click.
#[derive(Component)]
pub struct ConcedeButton;

/// The tools' own node, in place of the log while Tools are open. `fill` draws its contents.
pub(crate) fn panel() -> impl Bundle {
    (
        ToolsPanel,
        Node {
            flex_grow: 1.0,
            min_height: px(0),
            flex_direction: FlexDirection::Column,
            overflow: Overflow::clip(),
            padding: UiRect::all(px(8)),
            row_gap: px(6),
            ..default()
        },
        BackgroundColor(style::BACKGROUND),
    )
}

/// The tools, top to bottom: Show everything, the only-choice switch, the AI's speed, the log's
/// detail, Flag this moment, the game's seed to read, Back to start, then why the game is not
/// saved, when it isn't.
pub(crate) fn fill(menu: &mut ChildSpawnerCommands, d: &Draw) {
    let play = d.play;
    menu.spawn(style::text("Tools", style::HEADING, style::TEXT));
    // A replay has no Show everything here (its bar has the switch) and no only-choice switch:
    // nothing in it is played.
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
            None => format!("AI speed: {}", play.speed.label()),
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
    menu.spawn((
        SeedLine,
        style::text(format!("Seed: {}", play.setup.seed), style::SMALL, style::MUTED),
    ));
    tool(menu, "Back to start", false, UiCommand::BackToStart);
    if let Some(problem) = d.save_problem {
        menu.spawn(style::text(
            problem.to_owned(),
            style::SMALL,
            style::WARNING,
        ));
    }
}

/// The game's seed, in Tools, to read.
#[derive(Component)]
pub struct SeedLine;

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

