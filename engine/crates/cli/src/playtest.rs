use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use clap::{ArgGroup, Args as ClapArgs};
use optcg_cards::CardDb;
use optcg_core::Seat;
use optcg_play::board::{CardBox, SideBoard, build_board};
use optcg_play::cases::{check_case, load_cases, moment_at};
use optcg_play::playtest::Playtest;

use crate::EXIT_BUG;

const LOG_LINES: usize = 30;

#[derive(ClapArgs)]
#[command(group(ArgGroup::new("mode").required(true).args(["file", "check_cases"])))]
pub struct Args {
    /// A playtest file saved by the test board.
    #[arg(long)]
    file: Option<PathBuf>,
    /// The move to show: the number of moves made before it. Default: each flag's move, or the
    /// last move when there are no flags.
    #[arg(long, conflicts_with = "check_cases")]
    at: Option<usize>,
    /// Check every case in DIR (default: engine/playtests/cases). Exits 1 if any case fails.
    #[arg(long, value_name = "DIR", num_args = 0..=1)]
    check_cases: Option<Option<PathBuf>>,
}

pub fn run(root: &Path, set: Option<&str>, args: Args) -> Result<ExitCode, String> {
    match (args.check_cases, args.file) {
        (Some(dir), _) => {
            let dir = dir.unwrap_or_else(|| root.join("engine/playtests/cases"));
            Ok(check_cases(root, set, &dir))
        }
        (None, Some(file)) => show(root, set, &file, args.at).map(|()| ExitCode::SUCCESS),
        (None, None) => unreachable!("clap requires one of --file and --check-cases"),
    }
}

/// Each case plays on the card set its file was saved with, unless `--set` names one.
fn check_cases(root: &Path, set: Option<&str>, dir: &Path) -> ExitCode {
    let mut failed = 0;
    let mut total = 0;
    for (path, loaded) in load_cases(dir) {
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        );
        total += 1;
        let checked = loaded.and_then(|case| {
            let db = crate::load_db_for_saved(root, set, &case.playtest.saved.cards_version)?;
            check_case(db, &case).map(|()| case.about)
        });
        match checked {
            Ok(about) => println!("ok    {name}: {about}"),
            Err(message) => {
                failed += 1;
                println!("FAIL  {name}: {message}");
            }
        }
    }
    let cases = if total == 1 { "case" } else { "cases" };
    println!("{total} {cases}, {failed} failed");
    if failed > 0 {
        ExitCode::from(EXIT_BUG)
    } else {
        ExitCode::SUCCESS
    }
}

fn show(root: &Path, set: Option<&str>, file: &Path, at: Option<usize>) -> Result<(), String> {
    let playtest = Playtest::load(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let db = crate::load_db_for_saved(root, set, &playtest.saved.cards_version)?;
    let moves = playtest.saved.choices.len();
    let me = playtest.me;
    let seat_line =
        |seat: Seat, who: &str, deck: &str| format!("{who}: seat {}, deck {deck}", seat.index());
    println!("Playtest {}", file.display());
    println!("{}", seat_line(me, "You", &playtest.deck_names[0]));
    println!(
        "{}",
        seat_line(me.other(), "The bot", &playtest.deck_names[1])
    );
    println!(
        "Seat {} went first. Seed {}.",
        playtest.saved.first.index(),
        playtest.saved.seed
    );
    match &playtest.result {
        Some(result) => println!("Result: {result}"),
        None => println!("Result: not finished, {moves} moves so far"),
    }
    for (i, flag) in playtest.flags.iter().enumerate() {
        println!(
            "Flag {}: move {}, turn {}: {}",
            i + 1,
            flag.decision,
            flag.turn,
            flag.note
        );
    }

    let moments: Vec<(String, usize)> = match at {
        Some(n) => vec![(format!("Move {n}"), n)],
        None if playtest.flags.is_empty() => vec![(format!("Last move, move {moves}"), moves)],
        None => playtest
            .flags
            .iter()
            .enumerate()
            .map(|(i, f)| (format!("Flag {}, move {}", i + 1, f.decision), f.decision))
            .collect(),
    };
    for (title, n) in moments {
        println!();
        println!("== {title} ==");
        show_moment(&db, &playtest, n)?;
    }
    Ok(())
}

fn show_moment(db: &Arc<CardDb>, playtest: &Playtest, at: usize) -> Result<(), String> {
    let me = playtest.me;
    let moment = moment_at(Arc::clone(db), playtest, at)?;
    let game = &moment.game;
    let board = build_board(game, me, true);
    let decision = game.decision();
    if game.outcome().is_some() {
        println!(
            "Turn {}, phase {:?}: the game is over.",
            board.turn, decision.phase
        );
    } else {
        let actor = if decision.actor == me {
            "you decide"
        } else {
            "the bot decides"
        };
        println!("Turn {}, phase {:?}, {actor}.", board.turn, decision.phase);
    }
    println!("Options:");
    if decision.labels.is_empty() {
        println!("  (none)");
    }
    for (i, label) in decision.labels.iter().enumerate() {
        println!("  {i}. {label}");
    }

    println!("Both seats' zones, everything (debug), top card first:");
    let hidden = board
        .hidden
        .as_ref()
        .ok_or("the board has no hidden zones")?;
    print_side("You", &board.me, &hidden.my_life, &hidden.my_deck);
    print_side("The bot", &board.opp, &hidden.opp_life, &hidden.opp_deck);

    let first = moment.log.len().saturating_sub(LOG_LINES);
    println!(
        "Log, last {} of {} lines up to move {at}:",
        moment.log.len() - first,
        moment.log.len()
    );
    for line in &moment.log[first..] {
        println!("  {line}");
    }
    Ok(())
}

fn print_side(who: &str, side: &SideBoard, life: &[CardBox], deck: &[CardBox]) {
    println!("  {who}:");
    println!("    Leader: {}", card(&side.leader));
    zone("Characters", &side.characters);
    zone("Stage", &side.stage);
    zone("Hand", &side.hand);
    zone("Life", life);
    zone("Deck", deck);
    zone("Trash", &side.trash);
    println!(
        "    DON!!: {} active, {} rested, {} in the DON!! deck",
        side.don_active, side.don_rested, side.don_deck
    );
}

fn zone(name: &str, cards: &[CardBox]) {
    if cards.is_empty() {
        println!("    {name} (0)");
        return;
    }
    println!("    {name} ({}):", cards.len());
    for c in cards {
        println!("      {}", card(c));
    }
}

fn card(c: &CardBox) -> String {
    let mut text = format!("{} (cost {}, power {}", c.name, c.cost, c.power);
    if c.counter > 0 {
        text.push_str(&format!(", counter {}", c.counter));
    }
    if c.don > 0 {
        text.push_str(&format!(", {} DON!! attached", c.don));
    }
    text.push(')');
    for (on, word) in [
        (c.rested, "rested"),
        (c.sick && !c.rush, "can't attack yet"),
        (c.silenced, "effects off"),
    ] {
        if on {
            text.push_str(&format!(" [{word}]"));
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use optcg_cards::{CardIdx, CardKind};

    use super::*;

    fn just_played(rush: bool) -> CardBox {
        CardBox {
            uid: Some(1),
            card: CardIdx(0),
            name: "Robson".to_owned(),
            kind: CardKind::Character,
            cost: 3,
            power: 4000,
            counter: 0,
            don: 0,
            rested: false,
            sick: true,
            silenced: false,
            cant_attack: false,
            cant_rest: false,
            blocker: false,
            rush,
            actionable: false,
        }
    }

    /// A Character that was just played can't attack yet, unless it has [Rush].
    #[test]
    fn a_card_with_rush_is_not_called_unable_to_attack() {
        assert!(card(&just_played(false)).contains("[can't attack yet]"));
        assert!(!card(&just_played(true)).contains("can't attack yet"));
    }
}
