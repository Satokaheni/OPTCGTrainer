//! The bot's moves, and my lone options when the app plays them, each after its wait. A card
//! choice of mine with nothing to choose (ruling R28) and a block with no Blocker to block with
//! (ruling R37) are played at once, whatever the switch says.

use std::time::Duration;

use bevy::prelude::*;
use optcg_play::session::Waiting;

use crate::commands::Effect;
use crate::{Library, Play, SaveProblem};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BotSpeed {
    /// The bot waits for `NextBotMove`.
    Step,
    Slow,
    #[default]
    Normal,
    Fast,
}

impl BotSpeed {
    /// How long each bot decision waits, `None` at `Step`. Every decision waits the same time,
    /// one with a single option too: its option count depends on the bot's hidden cards.
    pub fn delay(self) -> Option<Duration> {
        match self {
            BotSpeed::Step => None,
            BotSpeed::Slow => Some(Duration::from_millis(1500)),
            BotSpeed::Normal => Some(Duration::from_millis(600)),
            BotSpeed::Fast => Some(Duration::from_millis(150)),
        }
    }

    pub fn next(self) -> BotSpeed {
        match self {
            BotSpeed::Step => BotSpeed::Slow,
            BotSpeed::Slow => BotSpeed::Normal,
            BotSpeed::Normal => BotSpeed::Fast,
            BotSpeed::Fast => BotSpeed::Step,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            BotSpeed::Step => "Step",
            BotSpeed::Slow => "Slow",
            BotSpeed::Normal => "Normal",
            BotSpeed::Fast => "Fast",
        }
    }
}

const MY_ONLY_CHOICE_DELAY: Duration = Duration::from_millis(300);

/// The decision being waited on (its serial) and when it began. Reset for each new game.
#[derive(Resource, Default)]
pub(crate) struct Wait(Option<(u64, Duration)>);

pub(crate) fn build(app: &mut App) {
    app.init_resource::<Wait>()
        .add_systems(Update, drive.run_if(resource_exists::<Play>));
}

/// Waits while the flag dialog is open, so the flag lands on the moment Zach saw.
pub(crate) fn drive(
    time: Res<Time<Real>>,
    mut play: ResMut<Play>,
    library: Res<Library>,
    mut wait: ResMut<Wait>,
    mut save_problem: ResMut<SaveProblem>,
) {
    if play.flag_open {
        return;
    }
    let now = time.elapsed();
    let serial = play.session.serial();
    let began = match wait.0 {
        Some((waiting_on, began)) if waiting_on == serial => began,
        _ => now,
    };
    wait.0 = Some((serial, began));
    let waiting = play.session.waiting();
    let delay = match waiting {
        Waiting::Bot => play.speed.delay(),
        Waiting::Me if play.session.at_once().is_some() => Some(Duration::ZERO),
        Waiting::Me if play.play_only_choices && play.session.only_choice() => {
            Some(MY_ONLY_CHOICE_DELAY)
        }
        Waiting::Me | Waiting::Over(_) => None,
    };
    if delay.is_none_or(|delay| now - began < delay) {
        return;
    }
    let moved = match waiting {
        Waiting::Bot => play.session.bot_move(),
        _ => play.session.play_at_once() || play.session.choose_only(),
    };
    if moved {
        play.commit(Effect::Moved, &library.playtests_dir, &mut save_problem);
        wait.0 = Some((play.session.serial(), now));
    }
}
