use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::{Duration, Instant};

use clap::Args as ClapArgs;
use optcg_cards::CardDb;
use optcg_core::bot::{RandomBot, first_player, play_out};
use optcg_core::rng::Rng;
use optcg_cards::parse_deck;
use optcg_core::{Game, Seat, ZoneKind};

use crate::EXIT_BUG;

#[derive(ClapArgs)]
pub struct Args {
    /// Timed seconds per run, split evenly over the four measurements.
    #[arg(long, default_value_t = 10)]
    seconds: u64,
    /// Runs per measurement. The report gives the median and range.
    #[arg(long, default_value_t = 5)]
    runs: usize,
    /// Where `bench-<stamp>.md` goes. Defaults to `engine/reports`.
    #[arg(long)]
    out: Option<PathBuf>,
    /// A line for the top of the report, such as why the numbers are preliminary.
    #[arg(long)]
    note: Option<String>,
}

const POSITIONS: u64 = 64;
const POSITION_SEED_BASE: u64 = 9_000_000;
const BATCH: usize = 256;
const ROLLOUT_CAP: usize = 1500;
/// The bench's own stream for seat-copy seeds and rollout choices. It never sees a game's seed
/// or `Game::rng()`: a seat copy seeded from the real game's randomness can re-deal its real cards.
const OWN_STREAM: u64 = 0x0B5E_55ED_5EA7_C0B1;
const METRICS: [&str; 4] = ["steps/s", "full_copy/s", "seat_copy/s", "view/s"];

struct Run {
    rates: [f64; 4],
    ended: u64,
    capped: u64,
    refused: u64,
    load_before: String,
    load_after: String,
}

pub fn run(root: &Path, set: Option<&str>, args: Args) -> Result<ExitCode, String> {
    let db = crate::load_db(root, set)?;
    let decks = ["rocks", "buggy_user"].map(|name| {
        let path = root.join("decks").join(format!("{name}.txt"));
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        parse_deck(&text, &db).map_err(|e| format!("{name}: {e}"))
    });
    let [a, b] = decks;
    let decks = [a?, b?];

    let positions = mid_game_positions(&db, &decks)?;
    let checks = check_copies(&positions);
    let window = Duration::from_secs_f64(args.seconds as f64 / METRICS.len() as f64);
    let mut stream = Rng::new(OWN_STREAM);

    let mut runs = Vec::new();
    for n in 1..=args.runs {
        let load_before = uptime();
        let run = one_run(&positions, window, &mut stream, load_before);
        println!(
            "run {n}/{}: {}",
            args.runs,
            METRICS
                .iter()
                .zip(run.rates)
                .map(|(m, r)| format!("{m} {r:.0}"))
                .collect::<Vec<_>>()
                .join(", ")
        );
        runs.push(run);
    }

    let out_dir = args.out.unwrap_or_else(|| root.join("engine/reports"));
    fs::create_dir_all(&out_dir).map_err(|e| format!("{}: {e}", out_dir.display()))?;
    let stamp = command_output("date", &["+%Y-%m-%d-%H%M"]);
    let path = out_dir.join(format!("bench-{stamp}.md"));
    let report = render(&args.note, args.seconds, &positions, &checks, &runs);
    fs::write(&path, &report).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("{}", summary(&runs));
    println!("report: {}", path.display());
    let bad = runs.iter().any(|r| r.refused > 0 || r.capped > 0) || !checks.ok();
    Ok(if bad {
        ExitCode::from(EXIT_BUG)
    } else {
        ExitCode::SUCCESS
    })
}

/// Rocks vs Buggy positions from random games, one per game, taken the first time the turn
/// reaches 5 to 10 so that boards, hands and trashes are partly filled.
fn mid_game_positions(
    db: &std::sync::Arc<CardDb>,
    decks: &[optcg_cards::Deck; 2],
) -> Result<Vec<Game>, String> {
    let mut positions = Vec::new();
    let mut seed = POSITION_SEED_BASE;
    while (positions.len() as u64) < POSITIONS {
        let target_turn = 5 + (positions.len() as u32 % 6);
        let mut game = Game::new(db.clone(), decks.clone(), first_player(seed), seed)
            .map_err(|u| format!("the engine can't play the bench decks:\n{u}"))?;
        let mut bots = RandomBot::pair(seed);
        let mut scratch = Vec::new();
        while game.turn() < target_turn && game.outcome().is_none() && scratch.len() < ROLLOUT_CAP {
            play_out(&mut game, &mut bots, 1, &mut scratch);
        }
        if game.outcome().is_none() && game.turn() >= target_turn {
            positions.push(game);
        }
        seed += 1;
    }
    Ok(positions)
}

struct Checks {
    positions: usize,
    copies_equal_in_own_view: usize,
    seat_copies_that_redealt: usize,
    full_copies_equal: usize,
}

impl Checks {
    fn ok(&self) -> bool {
        let n = self.positions;
        self.copies_equal_in_own_view == 2 * n
            && self.full_copies_equal == n
            && self.seat_copies_that_redealt > 0
    }
}

/// Proves the copies being timed are real copies: a seat copy shows its own seat what the real
/// game shows, a full copy matches everywhere, and a seat copy does re-deal what its seat can't see.
fn check_copies(positions: &[Game]) -> Checks {
    let mut stream = Rng::new(OWN_STREAM ^ 1);
    let mut checks = Checks {
        positions: positions.len(),
        copies_equal_in_own_view: 0,
        seat_copies_that_redealt: 0,
        full_copies_equal: 0,
    };
    for pos in positions {
        let full = pos.full_copy();
        let same = Seat::BOTH.iter().all(|&s| full.view(s) == pos.view(s))
            && full.decision() == pos.decision()
            && full.rng() == pos.rng();
        checks.full_copies_equal += usize::from(same);
        let mut redealt = false;
        for seat in Seat::BOTH {
            let copy = pos.seat_copy(seat, stream.next_u64());
            checks.copies_equal_in_own_view += usize::from(copy.view(seat) == pos.view(seat));
            let other = seat.other();
            redealt |= [ZoneKind::Hand, ZoneKind::Deck, ZoneKind::Life]
                .iter()
                .any(|&z| copy.zone(other, z) != pos.zone(other, z));
        }
        checks.seat_copies_that_redealt += usize::from(redealt);
    }
    checks
}

fn one_run(positions: &[Game], window: Duration, stream: &mut Rng, load_before: String) -> Run {
    let n = positions.len();
    let (mut ended, mut capped, mut refused) = (0, 0, 0);
    let mut k = 0usize;
    let mut rollouts = Rng::new(stream.next_u64());
    let (steps, secs) = timed(window, || {
        let mut g = positions[k % n].full_copy();
        k += 1;
        let mut steps = 0;
        while g.outcome().is_none() && steps < ROLLOUT_CAP {
            let options = &g.decision().options;
            let action = options[rollouts.below(options.len() as u32) as usize];
            if g.apply(&action).is_err() {
                refused += 1;
            }
            steps += 1;
        }
        if g.outcome().is_some() {
            ended += 1
        } else {
            capped += 1
        }
        black_box(&g);
        steps as u64
    });
    let steps_rate = steps as f64 / secs;

    let batched = |work: &mut dyn FnMut(usize)| {
        let mut k = 0usize;
        let (done, secs) = timed(window, || {
            for _ in 0..BATCH {
                work(k);
                k += 1;
            }
            BATCH as u64
        });
        done as f64 / secs
    };
    let full = batched(&mut |k| {
        black_box(positions[k % n].full_copy());
    });
    let mut copy_seeds = Rng::new(stream.next_u64());
    let seat = batched(&mut |k| {
        let seat = Seat::BOTH[k % 2];
        black_box(positions[k % n].seat_copy(seat, copy_seeds.next_u64()));
    });
    let view = batched(&mut |k| {
        black_box(positions[k % n].view(Seat::BOTH[k % 2]));
    });
    Run {
        rates: [steps_rate, full, seat, view],
        ended,
        capped,
        refused,
        load_before,
        load_after: uptime(),
    }
}

fn timed(window: Duration, mut op: impl FnMut() -> u64) -> (u64, f64) {
    let start = Instant::now();
    let mut units = 0;
    while start.elapsed() < window {
        units += op();
    }
    (units, start.elapsed().as_secs_f64())
}

fn median(mut xs: Vec<f64>) -> f64 {
    xs.sort_by(f64::total_cmp);
    let n = xs.len();
    if n % 2 == 1 {
        xs[n / 2]
    } else {
        (xs[n / 2 - 1] + xs[n / 2]) / 2.0
    }
}

fn column(runs: &[Run], i: usize) -> Vec<f64> {
    runs.iter().map(|r| r.rates[i]).collect()
}

fn summary(runs: &[Run]) -> String {
    METRICS
        .iter()
        .enumerate()
        .map(|(i, m)| format!("{m} {:.0}", median(column(runs, i))))
        .collect::<Vec<_>>()
        .join(", ")
        + &format!(" (median of {} runs)", runs.len())
}

fn command_output(program: &str, args: &[&str]) -> String {
    Command::new(program)
        .args(args)
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_owned())
}

fn uptime() -> String {
    command_output("uptime", &[])
}

fn render(
    note: &Option<String>,
    seconds: u64,
    positions: &[Game],
    checks: &Checks,
    runs: &[Run],
) -> String {
    let cores = std::thread::available_parallelism().map_or(0, |n| n.get());
    let mean_turn =
        positions.iter().map(|p| f64::from(p.turn())).sum::<f64>() / positions.len() as f64;
    let mut out = String::new();
    out.push_str("# Engine speed\n\n");
    if let Some(note) = note {
        out.push_str(&format!("**{note}**\n\n"));
    }
    if cfg!(debug_assertions) {
        out.push_str("**DEBUG BUILD: these numbers mean nothing. Rerun with `--release`.**\n\n");
    }
    out.push_str(&format!(
        "{}, single-threaded, {} run(s) of {seconds} s each, {cores} cores on this machine.\n\n",
        if cfg!(debug_assertions) {
            "debug build"
        } else {
            "release build"
        },
        runs.len()
    ));
    out.push_str("| measurement | median | min | max |\n|---|---|---|---|\n");
    for (i, m) in METRICS.iter().enumerate() {
        let col = column(runs, i);
        let min = col.iter().copied().fold(f64::INFINITY, f64::min);
        let max = col.iter().copied().fold(0.0, f64::max);
        out.push_str(&format!(
            "| {m} | {:.0} | {min:.0} | {max:.0} |\n",
            median(col)
        ));
    }
    out.push_str("\n## What each number measures\n\n");
    out.push_str(&format!(
        "- **steps/s.** `apply` calls in random play from {} Rocks vs Buggy positions, each played to the end of its game (a 1,500-step cap). The choice is a uniform index from the bench's own random stream, with no view built. The time includes the one `full_copy` that starts each rollout.\n",
        positions.len()
    ));
    out.push_str("- **full_copy/s.** `Game::full_copy`, result dropped inside the timed loop.\n");
    out.push_str("- **seat_copy/s.** `Game::seat_copy` for alternating seats. Seeds come from the bench's own random stream, never the game's seed or `Game::rng()`.\n");
    out.push_str("- **view/s.** `Game::view`, what a bot builds before each choice. Not one of the three look-ahead numbers.\n");
    out.push_str(&format!(
        "\nPositions: the first time the turn reaches 5 to 10 (mean turn {mean_turn:.1}) in {} random Rocks vs Buggy games, one position per game.\n",
        positions.len()
    ));
    out.push_str("\n## Did the work happen\n\n");
    let n = checks.positions;
    out.push_str(&format!(
        "- `full_copy` equals its position (both views, decision and random state): {}/{n}.\n- `seat_copy` shows its own seat the same view as the real game: {}/{}.\n- `seat_copy` re-dealt the other seat's hidden zones: {}/{n} positions.\n",
        checks.full_copies_equal,
        checks.copies_equal_in_own_view,
        2 * n,
        checks.seat_copies_that_redealt,
    ));
    let (ended, capped, refused) = runs.iter().fold((0, 0, 0), |a, r| {
        (a.0 + r.ended, a.1 + r.capped, a.2 + r.refused)
    });
    out.push_str(&format!(
        "- Rollouts: {ended} reached game over, {capped} hit the 1,500-step cap, {refused} actions were refused.\n"
    ));
    out.push_str("\n## Machine load (`uptime`)\n\n");
    out.push_str(&format!(
        "- Before the first run: `{}`\n",
        runs[0].load_before
    ));
    out.push_str(&format!(
        "- After the last run: `{}`\n",
        runs[runs.len() - 1].load_after
    ));
    out.push_str("\n## Run by run\n\n| run | steps/s | full_copy/s | seat_copy/s | view/s | load after |\n|---|---|---|---|---|---|\n");
    for (i, r) in runs.iter().enumerate() {
        out.push_str(&format!(
            "| {} | {:.0} | {:.0} | {:.0} | {:.0} | `{}` |\n",
            i + 1,
            r.rates[0],
            r.rates[1],
            r.rates[2],
            r.rates[3],
            r.load_after
                .rsplit("load averages:")
                .next()
                .unwrap_or("")
                .trim()
        ));
    }
    out
}
