use std::path::PathBuf;

use bevy::app::AppExit;
use clap::Parser;
use optcg_app::{AppConfig, DeckShot, ShotSpec, Until, Whose};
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
    /// The seed the first game of Play vs AI gets, and the screenshot game's seed.
    #[arg(long, value_name = "N")]
    seed: Option<u64>,
    /// The sim's `Data` folder to copy the card pictures from. Only read, never written. Defaults
    /// to the app of the current set's sim version in ~/Downloads, else the newest app there.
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
    /// With --screenshot: opens the tools menu.
    #[arg(long, requires = "screenshot")]
    tools: bool,
    /// With --screenshot: opens the Log.
    #[arg(long, requires = "screenshot")]
    log: bool,
    /// With --screenshot: opens the reader on the card with this id, which must be on the board.
    #[arg(long, value_name = "CARD_ID", requires = "screenshot")]
    detail: Option<String>,
    /// With --screenshot: shoots the start page instead of a game.
    #[arg(long, requires = "screenshot")]
    start_screen: bool,
    /// With --screenshot: shoots the splash page, with every light lit.
    #[arg(long, requires = "screenshot")]
    splash: bool,
    /// With --splash: the share of the loading done (0 to 1), so that only some lights are lit.
    #[arg(long, value_name = "SHARE", requires = "splash")]
    splash_lit: Option<f32>,
    /// With --screenshot: shoots the Play vs AI page. --mine and --bots, --random-mine and
    /// --random-bots set its decks.
    #[arg(long, requires = "screenshot")]
    vs_ai: bool,
    /// With --screenshot: shoots the list of past games.
    #[arg(long, requires = "screenshot")]
    past_games: bool,
    /// With --vs-ai: opens the dropdown of this side ("mine" or "bot").
    #[arg(long, value_name = "SIDE", requires = "vs_ai", value_parser = ["mine", "bot"])]
    open_dropdown: Option<String>,
    /// With --screenshot: plays on to a decision of mine and selects my card with this id.
    #[arg(long, value_name = "CARD_ID", requires = "screenshot")]
    select: Option<String>,
    /// With --screenshot: plays on, after --moves, until I put N cards or more back in my deck
    /// (1 when N is left out).
    #[arg(long, value_name = "N", num_args = 0..=1, default_missing_value = "1", requires = "screenshot")]
    put_back: Option<usize>,
    /// With --screenshot: plays on, after --moves, until an effect asks me to choose cards.
    #[arg(long, requires = "screenshot")]
    effect_step: bool,
    /// With --screenshot: plays on, after --moves, until a window of this kind is up for me.
    #[arg(long, value_name = "KIND", value_parser = ["search", "put-back", "trigger", "trash-pick", "pick"], requires = "screenshot")]
    window: Option<String>,
    /// With --screenshot: plays on, after --moves, until I'm asked whether to use a Life card's
    /// [Trigger].
    #[arg(long, requires = "screenshot")]
    trigger: bool,
    /// With --screenshot: plays on, after --moves, until a card on my mat can be activated, and
    /// selects it.
    #[arg(long, requires = "screenshot")]
    activate: bool,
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
    /// With --screenshot: opens the trash look on this side's trash ("mine" when left out, or
    /// "bot").
    #[arg(long, value_name = "SIDE", num_args = 0..=1, default_missing_value = "mine", value_parser = ["mine", "bot"], requires = "screenshot")]
    trash: Option<String>,
    /// With --trash: scrolls the trash look to its end.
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
    /// With --screenshot: hides the pop-up window, so the shot shows its bar.
    #[arg(long, requires = "screenshot")]
    hide: bool,
    /// With --screenshot: opens this saved game's replay instead of a game. The file is only read.
    /// --show-all, --tools, --log, --hide and --size work as they do in play.
    #[arg(long, value_name = "FILE", requires = "screenshot")]
    replay: Option<PathBuf>,
    /// With --replay: goes to this move of the replay.
    #[arg(long, value_name = "N", default_value_t = 0, requires = "replay")]
    at: usize,
    /// With --screenshot: shoots the deck builder on the deck of this name (one of mine, or a
    /// training deck as a copy), or on a new deck with `new`, or on the list of decks with `decks`,
    /// instead of a game.
    #[arg(long, value_name = "NAME", requires = "screenshot")]
    deck_builder: Option<String>,
    /// With --deck-builder: pastes the deck list in this file into the deck.
    #[arg(long, value_name = "FILE", requires = "deck_builder")]
    deck_list: Option<PathBuf>,
    /// With --deck-builder: then pastes this list over it, which lists its lines that aren't
    /// cards and asks before it replaces the deck.
    #[arg(long, value_name = "FILE", requires = "deck_list")]
    deck_paste: Option<PathBuf>,
    /// With --deck-builder: types this in the search box.
    #[arg(long, value_name = "TEXT", requires = "deck_builder")]
    deck_search: Option<String>,
    /// With --deck-builder: changes the Leader to this card number once the deck is open.
    #[arg(long, value_name = "CARD", requires = "deck_builder")]
    deck_leader: Option<String>,
    /// With --deck-builder: shows the cards Standard bans.
    #[arg(long, requires = "deck_builder")]
    deck_show_banned: bool,
    /// With --deck-builder: shows the - and + on the cards of the deck.
    #[arg(long, requires = "deck_builder")]
    deck_hover: bool,
    /// With --deck-builder: opens the panel of a filter button.
    #[arg(long, value_name = "BUTTON", requires = "deck_builder", value_parser = ["color", "type", "cost", "counter", "keyword", "archetype", "set", "power", "more"])]
    deck_panel: Option<String>,
    /// With --deck-builder: asks this question: "delete" or "leave".
    #[arg(long, value_name = "QUESTION", requires = "deck_builder", value_parser = ["delete", "leave"])]
    deck_ask: Option<String>,
    /// With --screenshot: shoots a table built for the DON!! picks (pay, pay-left, opponent, held, cantrest,
    /// badge) instead of a played game. Needs a build with `--features positions`.
    #[arg(long, value_name = "NAME", requires = "screenshot")]
    position: Option<String>,
    /// With --screenshot: my deck is picked at random, from --seed, in place of --mine.
    #[arg(long, requires = "screenshot")]
    random_mine: bool,
    /// With --screenshot: the bot's deck is picked at random, from --seed, in place of --bots.
    #[arg(long, requires = "screenshot")]
    random_bots: bool,
    /// With --screenshot: my deck, by name in decks/ (rocks when left out).
    #[arg(long, value_name = "NAME", requires = "screenshot")]
    mine: Option<String>,
    /// With --screenshot: the AI's deck, by name in decks/ (buggy_user when left out).
    #[arg(long, value_name = "NAME", requires = "screenshot")]
    bots: Option<String>,
}

/// The side a flag names: "bot", or else mine.
fn side(name: Option<&str>) -> Whose {
    match name {
        Some("bot") => Whose::Bots,
        _ => Whose::Mine,
    }
}

/// A window size such as "1280x1000", at least 1000×800 (the board itself works from 1280×800).
fn window_size(s: &str) -> Result<(u32, u32), String> {
    let (w, h) = s.split_once('x').ok_or("write it as WIDTHxHEIGHT")?;
    let size = (
        w.parse().map_err(|e| format!("{w}: {e}"))?,
        h.parse().map_err(|e| format!("{h}: {e}"))?,
    );
    if size.0 < 1000 || size.1 < 800 {
        return Err("the window is at least 1000x800".to_owned());
    }
    Ok(size)
}

fn main() -> AppExit {
    let cli = Cli::parse();
    let root = cli.root.unwrap_or_else(|| repo_path(""));
    let art = optcg_app::art::default_sources_for(&root);
    let (art_from, art_updates) = match cli.art_from {
        Some(from) => (from, None),
        None => (art.app, art.updates),
    };
    optcg_app::run(AppConfig {
        root,
        resume: cli.resume,
        seed: cli.seed,
        shot: cli.screenshot.map(|path| ShotSpec {
            path,
            moves: cli.moves,
            show_all: cli.show_all,
            tools: cli.tools,
            log: cli.log,
            detail: cli.detail,
            start_screen: cli.start_screen,
            splash: cli.splash,
            splash_lit: cli.splash_lit,
            vs_ai: cli.vs_ai,
            past_games: cli.past_games,
            dropdown: cli.open_dropdown.as_deref().map(|s| side(Some(s))),
            picks: [cli.mine.clone(), cli.bots.clone()],
            select: cli.select,
            until: [
                (cli.effect_step, Until::EffectStep),
                (cli.trigger, Until::Trigger),
                (cli.activate, Until::Activate),
                (cli.bot_effect, Until::BotEffect),
                (cli.many_picks, Until::ManyPicks),
            ]
            .into_iter()
            .filter_map(|(on, until)| on.then_some(until))
            .chain(cli.window.as_deref().map(|kind| {
                use optcg_play::popup::PopUpKind as K;
                Until::Window(match kind {
                    "search" => K::Search,
                    "put-back" => K::PutBack,
                    "trigger" => K::Trigger,
                    "trash-pick" => K::TrashPick,
                    _ => K::Pick,
                })
            }))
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
            hide: cli.hide,
            decks: [cli.mine.unwrap_or_else(|| "rocks".to_owned()), cli.bots.unwrap_or_else(|| "buggy_user".to_owned())],
            random: [cli.random_mine, cli.random_bots],
            replay: cli.replay,
            position: cli.position,
            at: cli.at,
            deck: cli.deck_builder.map(|open| DeckShot {
                open,
                list: cli.deck_list,
                paste: cli.deck_paste,
                search: cli.deck_search.unwrap_or_default(),
                ask: cli.deck_ask,
                leader: cli.deck_leader,
                show_banned: cli.deck_show_banned,
                hover: cli.deck_hover,
                panel: cli.deck_panel.as_deref().and_then(|p| {
                    optcg_app::Group::ALL.into_iter().find(|g| g.label().eq_ignore_ascii_case(p))
                }),
            }),
        }),
        art_from,
        art_updates,
    })
}
