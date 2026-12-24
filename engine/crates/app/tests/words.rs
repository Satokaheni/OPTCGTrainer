//! The words a player reads call the other player "the AI", never "the bot": on the board, in the
//! panel, in the log and in the result, also for a game saved before the change.

mod common;
mod pages_fixture;

use bevy::prelude::*;
use common::*;
use optcg_app::{BotSpeed, UiCommand};
use optcg_core::rng::Rng;
use optcg_play::session::First;
use pages_fixture::*;

fn bot_words(app: &mut App) -> Vec<String> {
    let mut q = app.world_mut().query::<&Text>();
    q.iter(app.world())
        .map(|t| t.0.clone())
        .filter(|t| t.split(|c: char| !c.is_alphanumeric()).any(|w| w.eq_ignore_ascii_case("bot") || w.eq_ignore_ascii_case("bots")))
        .collect()
}

#[test]
fn a_whole_game_says_ai_never_bot() {
    for seed in [1u64, 2, 3] {
        let mut fx = fixture(SMALL, 0);
        let made = setup(&fx.app, First::Bot, seed);
        send(&mut fx.app, UiCommand::Start(made));
        updates(&mut fx.app, 3);
        play_mut(&mut fx.app).speed = BotSpeed::Fast;
        play_mut(&mut fx.app).tools_open = true;
        let mut rng = Rng::new(seed);
        for step in 0..600 {
            update_choosing(&mut fx.app, &mut rng);
            if step % 4 == 0 {
                assert_eq!(bot_words(&mut fx.app), Vec::<String>::new(), "seed {seed}, step {step}");
            }
            if matches!(play(&fx.app).session.waiting(), optcg_play::session::Waiting::Over(_)) {
                break;
            }
        }
        send(&mut fx.app, UiCommand::Concede);
        updates(&mut fx.app, 3);
        assert_eq!(bot_words(&mut fx.app), Vec::<String>::new(), "seed {seed}: the result");
    }
}
