use std::path::PathBuf;

use bevy::app::AppExit;
use clap::Parser;
use optcg_app::{AppConfig, ShotSpec, Until, Whose};
use optcg_cards::repo_path;

#[derive(Parser)]
#[command(
    name = "optcg-app",
    about = "Play the random bot on the Rust engine's test board"
)]
struct Cli {
    /// The folder that holds `data/`, `decks/` and `engine/`. Defaults to the one this was built in.
    #[arg(long)]
    root: Option<PathBuf>,
    /// Continue this playtest file.
    #[arg(long, value_name = "FILE")]
    resume: Option<PathBuf>,
    /// The seed the start screen offers first, and the screenshot game's seed.
    #[arg(long, value_name = "N")]
    seed: Option<u64>,
    /// The sim's `Data` folder to copy the card pictures from. Only read, never written.
    #[arg(long, value_name = "DIR")]
    art_from: Option<PathBuf>,
    /// Plays a test game of rocks against buggy_user, saves a 1280×800 PNG here and exits.
    #[arg(long, value_name = "PATH")]
    screenshot: Option<PathBuf>,
    /// With --screenshot: the moves played before the shot.
    #[arg(long, value_name = "N", default_value_t = 0, requires = "screenshot")]
    moves: u32,
    /// With --screenshot: turns show-everything on.
    #[arg(long, requires = "screenshot")]
    show_all: bool,
    /// With --screenshot: the card shown in the Card section, by id.
    #[arg(long, value_name = "CARD_ID", requires = "screenshot")]
    detail: Option<String>,
    /// With --screenshot: shoots the start screen instead of a game.
    #[arg(long, requires = "screenshot")]
    start_screen: bool,
    /// With --screenshot: plays on to a decision of mine and opens the menu of my card with
    /// this id.
    #[arg(long, value_name = "CARD_ID", requires = "screenshot")]
    select: Option<String>,
    /// With --screenshot: plays on, after --moves, until I put N cards or more back in my deck
    /// (1 when N is left out).
    #[arg(long, value_name = "N", num_args = 0..=1, default_missing_value = "1", requires = "screenshot")]
    put_back: Option<usize>,
    /// With --screenshot: plays on, after --moves, until an effect asks me to choose cards.
    #[arg(long, requires = "screenshot")]
    effect_step: bool,
    /// With --screenshot: plays on, after --moves, until I decide and an effect shows me N cards
    /// or more (1 when N is left out).
    #[arg(long, value_name = "N", num_args = 0..=1, default_missing_value = "1", requires = "screenshot")]
    tray: Option<usize>,
    /// With --screenshot: plays on, after --moves, until the bot decides while its effect
    /// resolves.
    #[arg(long, requires = "screenshot")]
    bot_effect: bool,
    /// With --screenshot: plays on, after --moves, until my hand holds at least N cards.
    #[arg(long, value_name = "N", requires = "screenshot")]
    hand: Option<usize>,
    /// With --screenshot: plays on, after --moves, until the bot's hand holds at least N cards.
    #[arg(long, value_name = "N", requires = "screenshot")]
    bot_hand: Option<usize>,
    /// With --screenshot: opens the trash viewer on this side's trash ("mine" when left out, or
    /// "bot").
    #[arg(long, value_name = "SIDE", num_args = 0..=1, default_missing_value = "mine", value_parser = ["mine", "bot"], requires = "screenshot")]
    trash: Option<String>,
    /// With --trash: scrolls the trash viewer to its end.
    #[arg(long, requires = "trash")]
    scroll_trash: bool,
    /// With --screenshot: plays on, after --moves, until the trash --trash opens (mine without
    /// it) holds N cards or more.
    #[arg(long, value_name = "N", requires = "screenshot")]
    trash_cards: Option<usize>,
    /// With --screenshot: plays on, after --moves, until I decide a step that picks several
    /// cards, and selects as many as it takes.
    #[arg(long, requires = "screenshot")]
    many_picks: bool,
    /// With --screenshot: plays on, after --moves, until an attack by this side ("mine" or
    /// "bot") is declared.
    #[arg(long, value_name = "SIDE", requires = "screenshot", value_parser = ["mine", "bot"])]
    attack: Option<String>,
    /// With --screenshot: plays on, after --moves, until my cost area holds N DON!! or more and
    /// my Leader and a Character of mine carry DON!!.
    #[arg(long, value_name = "N", requires = "screenshot")]
    don: Option<usize>,
    /// With --screenshot: plays on, after --moves, until a cost area, mine or the bot's, holds
    /// N DON!! or more, some of them rested, and a Leader and a Character carry DON!!.
    #[arg(long, value_name = "N", requires = "screenshot")]
    cost_don: Option<usize>,
    /// With --screenshot: the window's size in points, such as 1280x1000.
    #[arg(long, value_name = "WxH", default_value = "1280x800", value_parser = window_size, requires = "screenshot")]
    size: (u32, u32),
    /// With --screenshot and --put-back: drags the first card past the middle of the second and
    /// holds it there.
    #[arg(long, requires = "put_back")]
    drag: bool,
    /// With --screenshot: my deck, by name in decks/.
    #[arg(
        long,
        value_name = "NAME",
        default_value = "rocks",
        requires = "screenshot"
    )]
    mine: String,
    /// With --screenshot: the bot's deck, by name in decks/.
    #[arg(
        long,
        value_name = "NAME",
        default_value = "buggy_user",
        requires = "screenshot"
    )]
    bots: String,
}

/// The side a flag names: "bot", or else mine.
fn side(name: Option<&str>) -> Whose {
    match name {
        Some("bot") => Whose::Bots,
        _ => Whose::Mine,
    }
}

/// A window size such as "1280x1000", at least 1280×800.
fn window_size(s: &str) -> Result<(u32, u32), String> {
    let (w, h) = s.split_once('x').ok_or("write it as WIDTHxHEIGHT")?;
    let size = (
        w.parse().map_err(|e| format!("{w}: {e}"))?,
        h.parse().map_err(|e| format!("{h}: {e}"))?,
    );
    if size.0 < 1280 || size.1 < 800 {
        return Err("the window is at least 1280x800".to_owned());
    }
    Ok(size)
}

fn main() -> AppExit {
    let cli = Cli::parse();
    let art_from = cli.art_from.unwrap_or_else(|| {
        PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
            .join("Downloads/1.45a_Mac/OPTCGSim.app/Contents/Resources/Data")
    });
    optcg_app::run(AppConfig {
        root: cli.root.unwrap_or_else(|| repo_path("")),
        resume: cli.resume,
        seed: cli.seed,
        shot: cli.screenshot.map(|path| ShotSpec {
            path,
            moves: cli.moves,
            show_all: cli.show_all,
            detail: cli.detail,
            start_screen: cli.start_screen,
            select: cli.select,
            until: [
                (cli.effect_step, Until::EffectStep),
                (cli.bot_effect, Until::BotEffect),
                (cli.many_picks, Until::ManyPicks),
            ]
            .into_iter()
            .filter_map(|(on, until)| on.then_some(until))
            .chain(cli.put_back.map(Until::PutBack))
            .chain(cli.tray.map(Until::Tray))
            .chain(cli.hand.map(Until::Hand))
            .chain(cli.bot_hand.map(Until::BotHand))
            .chain(cli.don.map(Until::Don))
            .chain(cli.cost_don.map(Until::CostDon))
            .chain(
                cli.trash_cards
                    .map(|n| Until::Trash(side(cli.trash.as_deref()), n)),
            )
            .chain(cli.attack.map(|s| Until::Attack(side(Some(&s)))))
            .collect(),
            trash: cli.trash.map(|s| side(Some(&s))),
            scroll_trash: cli.scroll_trash,
            size: cli.size,
            pick: cli.many_picks,
            drag: cli.drag,
            decks: [cli.mine, cli.bots],
        }),
        art_from,
    })
}
