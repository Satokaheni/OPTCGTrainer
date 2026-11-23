//! The top bar: the status line and the switches.

use std::time::Duration;

use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};
use optcg_play::session::Waiting;

use crate::board_ui::Draw;
use crate::style::{self, Look};
use crate::{Play, UiCommand};

fn switch(p: &mut ChildSpawnerCommands, label: impl Into<String>, on: bool, command: UiCommand) {
    p.spawn((
        style::small_button(label, if on { Look::Chosen } else { Look::Plain }),
        observe(move |_: On<Activate>, mut out: MessageWriter<UiCommand>| {
            out.write(command.clone());
        }),
    ));
}

/// The bar itself. Its contents are drawn by `fill`.
pub(crate) fn bar() -> impl Bundle {
    (
        // One row, so the table keeps its height: a long status line wraps in its own space.
        Node {
            align_items: AlignItems::Center,
            column_gap: px(8),
            padding: UiRect::axes(px(10), px(6)),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(style::TOP_BAR),
    )
}

/// The status line and the switches.
pub(crate) fn fill(bar: &mut ChildSpawnerCommands, d: &Draw, save_problem: Option<&str>) {
    let play = d.play;
    bar.spawn((
        Node {
            margin: UiRect::right(px(8)),
            flex_shrink: 1.0,
            min_width: px(0),
            ..default()
        },
        children![style::text(
            d.board.status.clone(),
            style::SMALL,
            style::TEXT
        )],
    ));
    switch(
        bar,
        "Show everything",
        play.show_all,
        UiCommand::ToggleShowAll,
    );
    switch(
        bar,
        "Play my only-choice moves",
        play.play_only_choices,
        UiCommand::TogglePlayOnlyChoices,
    );
    switch(
        bar,
        format!("Bot speed: {}", play.speed.label()),
        false,
        UiCommand::CycleSpeed,
    );
    bar.spawn(Node {
        column_gap: px(3),
        align_items: AlignItems::Center,
        ..default()
    })
    .with_children(|log| {
        log.spawn(style::text("Log:", style::SMALL, style::MUTED));
        for (name, simple) in [("Simple", true), ("Full", false)] {
            let here = play.simple_log == simple;
            log.spawn((
                style::small_button(name, if here { Look::Chosen } else { Look::Plain }),
                observe(move |_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                    if !here {
                        out.write(UiCommand::ToggleLogDetail);
                    }
                }),
            ));
        }
    });
    switch(bar, "Flag this moment", false, UiCommand::OpenFlag);
    if !matches!(play.session.waiting(), Waiting::Over(_)) {
        if d.concede_armed {
            switch(bar, "Concede? Click again", true, UiCommand::Concede);
        } else {
            bar.spawn((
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
    switch(bar, "New game", false, UiCommand::BackToStart);
    if let Some(problem) = save_problem {
        bar.spawn(style::text(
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
    let other = commands.read().any(|c| !matches!(c, UiCommand::Hover(_)));
    if let Some(at) = arm.at
        && (other || time.elapsed().saturating_sub(at) > CONCEDE_WINDOW)
    {
        arm.at = None;
        if let Some(mut play) = play {
            play.dirty = true;
        }
    }
}
