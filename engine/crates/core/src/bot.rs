//! A bot that picks any offered option with equal chance. It stands for the weakest opponent:
//! look-ahead and smarter bots plug in with the same shape, a [`SeatView`] and the options.

use crate::actions::Action;
use crate::ids::Seat;
use crate::rng::Rng;
use crate::state::Game;
use crate::view::SeatView;

const BOT: [u64; 2] = [0xB07_0000_0000_0001, 0xB07_0000_0000_0002];
const FIRST: u64 = 0xF125_7000_0000_0001;

pub struct RandomBot {
    rng: Rng,
}

impl RandomBot {
    pub fn new(seed: u64) -> RandomBot {
        RandomBot {
            rng: Rng::new(seed),
        }
    }

    /// One bot per seat for a game with this seed. Their streams differ from the game's own
    /// shuffles (which use `Rng::new(seed)`) and from each other.
    pub fn pair(game_seed: u64) -> [RandomBot; 2] {
        [
            RandomBot::new(game_seed ^ BOT[0]),
            RandomBot::new(game_seed ^ BOT[1]),
        ]
    }

    /// The index into `options` to play. It takes the deciding seat's own view and nothing else,
    /// so a bot can't read a hidden card; a smarter bot reads `view`, this one doesn't need to.
    pub fn choose(&mut self, _view: &SeatView, options: &[Action]) -> usize {
        assert!(
            !options.is_empty(),
            "a bot was asked to choose from nothing"
        );
        self.rng.below(options.len() as u32) as usize
    }
}

/// Who goes first in a bot game with this seed, from a stream unrelated to the game's shuffles.
pub fn first_player(game_seed: u64) -> Seat {
    if Rng::new(game_seed ^ FIRST).below(2) == 0 {
        Seat::P0
    } else {
        Seat::P1
    }
}

/// Plays until the game ends or `cap` decisions were made in this call, appending the index of
/// each option played to `choices`. Returns whether the game ended. Each bot sees only the view
/// of the seat that decides.
///
/// Panics if a bot's pick is refused, which would be an engine bug: the options are the engine's own.
pub fn play_out(
    game: &mut Game,
    bots: &mut [RandomBot; 2],
    cap: usize,
    choices: &mut Vec<u32>,
) -> bool {
    for _ in 0..cap {
        if game.outcome().is_some() {
            return true;
        }
        let actor = game.decision().actor;
        let view = game.view(actor);
        let options = &game.decision().options;
        let pick = bots[actor.index()].choose(&view, options);
        let action = options[pick];
        game.apply(&action)
            .unwrap_or_else(|e| panic!("offered option {action:?} was refused: {e}"));
        choices.push(pick as u32);
    }
    game.outcome().is_some()
}
