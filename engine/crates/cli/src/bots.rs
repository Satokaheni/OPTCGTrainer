use std::collections::BTreeMap;
use std::fs;
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Mutex;
use std::time::Instant;

use clap::Args as ClapArgs;
use optcg_core::bot::{RandomBot, first_player, play_out};
use optcg_cards::parse_deck;
use optcg_core::save::SavedGame;
use optcg_core::{Game, Seat};

use crate::EXIT_BUG;

#[derive(ClapArgs)]
pub struct Args {
    #[arg(long)]
    games: u64,
    /// Game `i` uses seed `seed + i`, so one game reruns with `--games 1 --seed <its seed>`.
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// Two decks, seat 0 first: a name in `decks/` (`rocks`) or a path to a deck file.
    #[arg(long, value_delimiter = ',')]
    decks: Vec<String>,
    /// Write every game as `game-<seed>.json` here, for `optcg replay`.
    #[arg(long)]
    save_dir: Option<PathBuf>,
    /// A game still going after this many decisions counts as a hang.
    #[arg(long, default_value_t = 1500)]
    cap: usize,
}

pub fn deck_file(root: &Path, name: &str) -> PathBuf {
    let direct = Path::new(name);
    if direct.is_file() {
        return direct.to_owned();
    }
    root.join("decks")
        .join(format!("{}.txt", name.trim_end_matches(".txt")))
}

static PANIC_NOTE: Mutex<String> = Mutex::new(String::new());

pub fn run(root: &Path, set: Option<&str>, args: Args) -> Result<ExitCode, String> {
    let db = crate::load_db(root, set)?;
    let texts: Vec<String> = args
        .decks
        .iter()
        .map(|name| {
            let path = deck_file(root, name);
            fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
        })
        .collect::<Result<_, _>>()?;
    let texts: [String; 2] = texts
        .try_into()
        .map_err(|_| "--decks takes two decks".to_owned())?;
    let decks =
        [0, 1].map(|i| parse_deck(&texts[i], &db).map_err(|e| format!("{}: {e}", args.decks[i])));
    let [a, b] = decks;
    let decks = [a?, b?];
    if let Some(dir) = &args.save_dir {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }

    panic::set_hook(Box::new(|info| {
        *PANIC_NOTE.lock().unwrap_or_else(|e| e.into_inner()) = info.to_string();
    }));

    let mut wins = [0u64; 2];
    let mut first_wins = 0u64;
    let mut draws = 0u64;
    let mut reasons: BTreeMap<String, u64> = BTreeMap::new();
    let (mut decisions, mut longest, mut finished) = (0u64, (0usize, 0u64), 0u64);
    let mut hangs = Vec::new();
    let mut panics = Vec::new();
    let started = Instant::now();
    for i in 0..args.games {
        let seed = args.seed.wrapping_add(i);
        let first = first_player(seed);
        let mut game = Game::new(db.clone(), decks.clone(), first, seed)
            .map_err(|u| format!("the engine can't play this deck:\n{u}"))?;
        let mut bots = RandomBot::pair(seed);
        let mut choices = Vec::new();
        let result = panic::catch_unwind(AssertUnwindSafe(|| {
            play_out(&mut game, &mut bots, args.cap, &mut choices)
        }));
        decisions += choices.len() as u64;
        match result {
            Ok(true) => {
                finished += 1;
                if choices.len() > longest.0 {
                    longest = (choices.len(), seed);
                }
                let o = game.outcome().expect("a finished game has an outcome");
                *reasons.entry(format!("{:?}", o.reason)).or_default() += 1;
                match o.winner {
                    Some(w) => {
                        wins[w.index()] += 1;
                        first_wins += u64::from(w == first);
                    }
                    None => draws += 1,
                }
            }
            Ok(false) => hangs.push(seed),
            Err(_) => {
                let note = PANIC_NOTE.lock().unwrap_or_else(|e| e.into_inner()).clone();
                panics.push((seed, note));
            }
        }
        if let Some(dir) = &args.save_dir {
            let saved = SavedGame {
                choices,
                ..SavedGame::new(&db, texts.clone(), first, seed)
            };
            let path = dir.join(format!("game-{seed}.json"));
            let json = serde_json::to_string(&saved).expect("a saved game serialises");
            fs::write(&path, json).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    let _ = panic::take_hook();
    let secs = started.elapsed().as_secs_f64();

    let seat_label = |s: Seat| format!("seat {} ({})", s.index(), args.decks[s.index()]);
    println!(
        "{} games in {secs:.2} s: {:.0} games/s, {:.0} decisions/s",
        args.games,
        args.games as f64 / secs,
        decisions as f64 / secs
    );
    println!(
        "finished {finished}, hangs {} (over {} decisions), panics {}",
        hangs.len(),
        args.cap,
        panics.len()
    );
    if finished > 0 {
        println!(
            "wins: {} {}, {} {}, draws {draws}; the first player won {first_wins}",
            seat_label(Seat::P0),
            wins[0],
            seat_label(Seat::P1),
            wins[1]
        );
        println!("ended by {reasons:?}");
        println!(
            "average {:.0} decisions per game; longest {} (seed {})",
            decisions as f64 / args.games as f64,
            longest.0,
            longest.1
        );
    }
    for seed in hangs.iter().take(10) {
        println!("hang: seed {seed}");
    }
    for (seed, note) in panics.iter().take(10) {
        println!("panic: seed {seed}: {note}");
    }
    Ok(if hangs.is_empty() && panics.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(EXIT_BUG)
    })
}
