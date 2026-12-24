//! Real games whose decks hold wave 2's cards, which only a tested list made for the test lets
//! start: saved, continued, replayed and played from a move through a DON!! pick.

mod common;

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use common::*;
use optcg_app::{Library, UiCommand};
use optcg_cards::repo_path;
use optcg_core::{Action, Seat};
use optcg_play::decks::DeckFile;
use optcg_play::session::{First, GameSetup, Waiting};

const LEADER: &str = "OP09-042";
const DROP: &str = "ST26-003";
/// OP12-037, an Event: "rest up to a total of 2 of your opponent's Characters or DON!! cards".
const HODY: &str = "OP12-037";

/// A root with the repo's card data and a tested list that adds the cards the decks hold.
fn root(name: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new(name);
    let root = dir.0.join("root");
    std::fs::create_dir_all(root.join("engine/cards")).expect("a folder");
    std::fs::create_dir_all(root.join("engine/playtests")).expect("a folder");
    std::fs::create_dir_all(root.join("decks")).expect("a folder");
    std::os::unix::fs::symlink(repo_path("data"), root.join("data")).expect("a link");
    let mut tested = std::fs::read_to_string(repo_path("engine/cards/tested-1.46b.txt")).expect("the list");
    tested.push_str(&format!("\n{LEADER}\n{DROP}\n{HODY}\n"));
    std::fs::write(root.join("engine/cards/tested-1.46b.txt"), tested).expect("the list is written");
    (dir, root)
}

fn deck_of(name: &str, card: &str) -> DeckFile {
    DeckFile { name: name.to_owned(), text: format!("1x{LEADER}\n50x{card}\n") }
}

fn app_on(root: &Path, size: UVec2) -> App {
    let mut app = layout_app_sized(&root.join("engine/playtests"), size);
    app.insert_resource(Library::load(root).expect("the root loads"));
    pickable(&mut app);
    app
}

/// A game from `seed`, me second, played with simple moves (play a card, else keep, else end the
/// turn) until I choose a DON!!; the bot's picks on the way are kept in `seen`. The game's file
/// isn't written yet: the moves go straight to the session.
struct Reached {
    app: App,
    _dir: TempDir,
    seen: Vec<BotPick>,
}

/// One pick of the bot's: its cost area before and after, and the lines the log gained.
struct BotPick {
    before: (u8, u8, u8),
    after: (u8, u8, u8),
    lines: Vec<(optcg_play::log::LogKind, String)>,
}

fn reach(name: &str) -> Reached {
    reach_with(name, DROP, DROP, |os| os.iter().any(|o| matches!(o.action, Action::PickDon(_))))
}

/// `reach` with decks of `mine` and `bots`, stopping where one of my options is `stop`. The first seed that
/// reaches it: what a game does depends on every option the engine lists, and the seed is no part of the test.
fn reach_with(name: &str, mine: &str, bots: &str, stop: impl Fn(&[optcg_play::options::OptionView]) -> bool) -> Reached {
    for seed in 1..=12 {
        if let Some(reached) = try_reach(&format!("{name}-{seed}"), mine, bots, &stop, seed) {
            return reached;
        }
    }
    panic!("no game of 12 seeds reached the DON!! pick");
}

fn try_reach(
    name: &str,
    mine: &str,
    bots: &str,
    stop: &impl Fn(&[optcg_play::options::OptionView]) -> bool,
    seed: u64,
) -> Option<Reached> {
    let (dir, root) = root(name);
    let mut app = app_on(&root, UVec2::new(1280, 800));
    let setup = GameSetup { mine: deck_of("mine", mine), bots: deck_of("bots", bots), me: Seat::P0, first: First::Bot, seed };
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 3);
    assert!(app.world().get_resource::<optcg_app::Play>().is_some(), "the game starts: {:?}", app.world().resource::<optcg_app::StartNotice>().0);
    let mut seen = Vec::new();
    for _ in 0..600 {
        let reached = {
            let mut play = play_mut(&mut app);
            match play.session.waiting() {
                Waiting::Over(_) => return None,
                Waiting::Bot => {
                    let picks = play.session.game().decision().options.iter().any(|a| matches!(a, Action::PickDon(_)));
                    let cost = |p: &optcg_app::Play| {
                        let b = p.session.board(false);
                        (b.opp.don_active, b.opp.don_rested, b.opp.don_deck)
                    };
                    let (before, from) = (cost(&play), play.session.log().len());
                    play.session.bot_move();
                    if picks {
                        let lines = play.session.log()[from..].iter().map(|l| (l.kind, l.text.clone())).collect();
                        seen.push(BotPick { before, after: cost(&play), lines });
                    }
                    false
                }
                Waiting::Me => {
                    let options = play.session.options();
                    if stop(&options) {
                        play.dirty = true;
                        true
                    } else {
                        let pick = ["Play ", "Use Demon Aura", "Keep", "End turn", "Don't"]
                            .iter()
                            .find_map(|w| options.iter().find(|o| o.label.starts_with(w)))
                            .unwrap_or(&options[0]);
                        let (serial, index) = (play.session.serial(), pick.index);
                        play.session.choose(serial, index).expect("plays");
                        false
                    }
                }
            }
        };
        if reached {
            updates(&mut app, 3);
            return Some(Reached { app, _dir: dir, seen });
        }
    }
    None
}

fn words(app: &mut App) -> Option<String> {
    let mut q = app.world_mut().query_filtered::<&Text, With<optcg_app::StepText>>();
    q.iter(app.world()).next().map(|t| t.0.clone())
}

fn lit(app: &mut App) -> Vec<(Entity, optcg_core::DonSpot)> {
    let mut q = app.world_mut().query::<(Entity, &optcg_app::DonTarget)>();
    q.iter(app.world()).map(|(e, t)| (e, t.0)).collect()
}

fn offered(app: &App) -> std::collections::BTreeSet<String> {
    let b = play(app).session.board(false);
    b.me.don_picks.iter().chain(&b.opp.don_picks).map(|p| format!("{:?}", p.spot)).collect()
}

fn lit_spots(app: &mut App) -> std::collections::BTreeSet<String> {
    lit(app).into_iter().map(|(_, s)| format!("{s:?}")).collect()
}

fn point_on(app: &mut App, e: Entity) -> Vec2 {
    let r = rect(app, e);
    let (c, half) = (r.center(), r.width().max(r.height()) / 2.0);
    for iy in 0..16 {
        for ix in 0..16 {
            let at = c - Vec2::splat(half) + Vec2::splat(2.0 * half) * Vec2::new(ix as f32, iy as f32) / 15.0;
            if reaches(app, at, e) {
                return at;
            }
        }
    }
    panic!("no point of {r:?} reaches the box");
}

/// A real click on the last lit box of a kind that is in my cost area.
fn click_pile(app: &mut App, rested: bool) {
    let mut boxes: Vec<(Entity, Rect)> = lit(app)
        .into_iter()
        .filter(|(_, s)| matches!((s, rested), (optcg_core::DonSpot::Rested { seat: Seat::P0, .. }, true) | (optcg_core::DonSpot::Active { seat: Seat::P0, .. }, false)))
        .map(|(e, _)| (e, rect(app, e)))
        .collect();
    boxes.sort_by(|a, b| a.1.min.x.partial_cmp(&b.1.min.x).expect("placed"));
    let (e, _) = *boxes.last().expect("a lit pile");
    let at = point_on(app, e);
    click_at(app, at);
    updates(app, 3);
}

#[test]
fn the_bots_choice_of_don_is_in_the_log_and_on_its_table() {
    let r = reach("don-bot");
    assert!(r.seen.len() >= 2, "the bot chose DON!! twice on the way");
    let result = |text: &str| text.starts_with("Your opponent returned 1 ") && text.ends_with(" DON!! to their DON!! deck.");
    for pick in &r.seen {
        assert_eq!(pick.after.2, pick.before.2 + 1, "a DON!! went back to its DON!! deck: {:?} then {:?}", pick.before, pick.after);
        assert_eq!(pick.lines.len(), 1, "one line for a DON!! of a price, the result: {:?}", pick.lines);
        assert!(
            pick.lines.iter().all(|(kind, text)| *kind == optcg_play::log::LogKind::Event && result(text)),
            "Zach's log says it, without Show everything: {:?}",
            pick.lines
        );
    }
    let log: Vec<String> = optcg_play::log::visible_log(play(&r.app).session.log(), true).iter().map(|l| l.text.clone()).collect();
    assert!(log.iter().any(|l| result(l)), "{log:?}");
    assert!(
        !log.iter().any(|l| l.starts_with("Bot: Return")),
        "not even with Show everything does the bot's price have a line of its choice, and none says \"your\": {log:?}"
    );
}

#[test]
fn a_real_game_counts_the_picks_left_continues_replays_and_plays_from_here() {
    let mut r = reach("don-real");
    let app = &mut r.app;
    assert_eq!(lit_spots(app), offered(app), "what is lit is what the engine offers");
    assert!(words(app).expect("a step").ends_with("2\u{a0}left."), "{:?}", words(app));
    let serial = serial(app);
    click_pile(app, false);
    assert_eq!(play(app).session.serial(), serial + 1);
    assert!(words(app).expect("a step").ends_with("1\u{a0}left."), "{:?}", words(app));
    assert!(
        play(app).session.options().iter().all(|o| matches!(o.action, Action::PickDon(_))),
        "no way back after the first: {:?}",
        play(app).session.options()
    );
    // The file was saved with the move: a game continued from it is at the same decision.
    let dir = app.world().resource::<Library>().playtests_dir.clone();
    let file = files(&dir).pop().expect("the game's file");
    send(app, UiCommand::Continue(file.clone()));
    updates(app, 4);
    assert_eq!(play(app).session.serial(), serial + 1, "continued where it was");
    assert!(words(app).expect("a step").ends_with("1\u{a0}left."), "continued: {:?}", words(app));
    assert_eq!(lit_spots(app), offered(app));
    assert!(!lit(app).is_empty());
    let board = play(app).session.board(false);
    click_pile(app, board.me.don_active == 0);
    assert_eq!(play(app).session.serial(), serial + 2, "the second pick plays");
    assert!(lit(app).is_empty(), "the price is paid");

    // The same game as a replay: the choice is shown, nothing in it takes a click.
    let file = files(&dir).pop().expect("the game's file");
    send(app, UiCommand::BackToStart);
    updates(app, 3);
    send(app, UiCommand::OpenReplay(file));
    updates(app, 5);
    let fits = play(app).replay.as_ref().expect("a replay").replay.fits();
    let at = (0..=fits)
        .find(|&k| !play(app).replay.as_ref().expect("a replay").replay.at(k).board(false).me.don_picks.is_empty())
        .expect("the replay reaches the pick");
    send(app, UiCommand::ReplayTo(at));
    updates(app, 3);
    assert!(lit(app).is_empty(), "a replay lights nothing: nothing in it can be chosen");
    assert!(words(app).expect("a step").ends_with("2\u{a0}left."), "a replay says how many are left: {:?}", words(app));
    let deck_before = play(app).session.board(false).me.don_deck;
    send(app, UiCommand::ReplayTo(at + 1));
    updates(app, 3);
    assert_eq!(play(app).session.board(false).me.don_deck, deck_before + 1, "the replay goes through the pick");
    // Play from here, at the decision before the first pick.
    send(app, UiCommand::ReplayTo(at));
    updates(app, 3);
    send(app, UiCommand::PlayFromHere);
    updates(app, 5);
    assert!(play(app).replay.is_none(), "a game of its own");
    assert_eq!(lit_spots(app), offered(app));
    assert!(!lit(app).is_empty(), "the choice is there to make again");
    assert!(words(app).expect("a step").ends_with("2\u{a0}left."), "{:?}", words(app));
    let serial = play(app).session.serial();
    click_pile(app, false);
    assert_eq!(play(app).session.serial(), serial + 1);
}

fn outline_color(app: &mut App, uid: optcg_core::Uid) -> Color {
    let mut q = app.world_mut().query::<(&optcg_app::CardNode, &Outline)>();
    let found = q.iter(app.world()).find(|(c, _)| c.uid == Some(uid)).map(|(_, o)| o.color);
    found.expect("the card is drawn")
}

fn chosen_cards(app: &App) -> Vec<optcg_core::Uid> {
    play(app).session.board(false).cards_chosen
}

#[test]
fn a_chosen_character_stays_marked_after_continue_in_a_replay_and_from_here() {
    let mut r = reach_with("don-event", HODY, DROP, |os| {
        os.iter().any(|o| matches!(o.action, Action::Pick(_)) && o.label.starts_with("Rest "))
            && os.iter().any(|o| matches!(o.action, Action::PickDon(_)))
    });
    let app = &mut r.app;
    assert!(words(app).expect("a step").ends_with("2\u{a0}left."), "{:?}", words(app));
    let o = play(app).session.options().into_iter().find(|o| matches!(o.action, Action::Pick(_)) && o.label.starts_with("Rest ")).expect("a Character to rest");
    let uid = o.card.expect("it names a card");
    let now = serial(app);
    send(app, UiCommand::Choose { serial: now, index: o.index });
    updates(app, 3);
    assert_eq!(chosen_cards(app), [uid]);
    assert_eq!(outline_color(app, uid), optcg_app::style::PICKED, "marked when it is chosen");
    assert!(words(app).expect("a step").ends_with("1\u{a0}left."), "{:?}", words(app));

    // Continued from its file.
    let dir = app.world().resource::<Library>().playtests_dir.clone();
    let file = files(&dir).pop().expect("the game's file");
    send(app, UiCommand::Continue(file.clone()));
    updates(app, 4);
    assert_eq!(chosen_cards(app), [uid]);
    assert_eq!(outline_color(app, uid), optcg_app::style::PICKED, "marked after Continue");
    assert!(
        !play(app).session.options().iter().any(|o| o.card == Some(uid)),
        "and not offered again"
    );

    // Finish the step, then watch the game: the mark is there at the move after the pick.
    let o = play(app).session.options().into_iter().find(|o| o.label.starts_with("Done choosing")).expect("Done choosing");
    let now = serial(app);
    send(app, UiCommand::Choose { serial: now, index: o.index });
    updates(app, 3);
    assert!(chosen_cards(app).is_empty(), "the step is over");
    let file = files(&dir).pop().expect("the game's file");
    send(app, UiCommand::BackToStart);
    updates(app, 3);
    send(app, UiCommand::OpenReplay(file));
    updates(app, 5);
    let fits = play(app).replay.as_ref().expect("a replay").replay.fits();
    let at = (0..=fits)
        .find(|&k| !play(app).replay.as_ref().expect("a replay").replay.at(k).board(false).cards_chosen.is_empty())
        .expect("the replay reaches the chosen Character");
    send(app, UiCommand::ReplayTo(at));
    updates(app, 3);
    assert_eq!(outline_color(app, uid), optcg_app::style::PICKED, "marked in a replay");
    assert!(lit(app).is_empty());
    send(app, UiCommand::PlayFromHere);
    updates(app, 5);
    assert!(play(app).replay.is_none(), "a game of its own");
    assert_eq!(chosen_cards(app), [uid]);
    assert_eq!(outline_color(app, uid), optcg_app::style::PICKED, "marked after Play from here");
}

/// A DON!! that goes back with no choice writes the line of a price's result, as a later effect
/// will. Between two moves it is the last line of the first, not the start of the second: the
/// replay stops at the first, which the engine no longer writes it for, and a copy cut there
/// carries no mark of it.
#[test]
fn a_returned_don_without_a_choice_between_two_moves_is_not_a_move() {
    let r = reach("don-opens");
    let (dir, db) = {
        let library = r.app.world().resource::<Library>();
        (library.playtests_dir.clone(), library.sets.named("1.46b").expect("1.46b"))
    };
    let path = play(&r.app).session.save(&dir).expect("the game is saved");
    let saved = optcg_play::playtest::Playtest::load(&path).expect("the file loads");
    // The bot's first pick of a price opens a move, and today's file says so.
    let p = saved.log.iter().position(|l| l.starts_with("Your opponent returned 1 ")).expect("a bot pick");
    assert!(saved.opens.contains(&p), "the result line of a price opens its move: {:?}", saved.opens);
    let m = saved.opens.iter().filter(|&&i| i < p).count();
    // The same game as a version of the engine would write it: one more line, a DON!! returned
    // by an effect with no choice, at the end of the move before.
    let mut edited = saved.clone();
    edited.log.insert(p, "You returned 1 active DON!! to your DON!! deck.".to_owned());
    edited.opens = edited.opens.iter().map(|&i| if i >= p { i + 1 } else { i }).collect();
    let fits = optcg_play::replay::Replay::open(db.clone(), edited.clone()).expect("opens").fits();
    assert_eq!(fits, m - 1, "the move before it is the one that changed");
    // A file without marks (every game saved before) reads as before: by its words.
    let mut old = edited.clone();
    old.opens.clear();
    let fits_old = optcg_play::replay::Replay::open(db, old).expect("opens").fits();
    assert_eq!(fits_old, m, "by the words of the lines, the line looks like a move");

    // Play from here at the end of what fits: the copy keeps the lines and marks up to there.
    let file = dir.join("edited.json");
    std::fs::write(&file, serde_json::to_string(&edited).expect("serializes")).expect("written");
    let mut r = r;
    let app = &mut r.app;
    send(app, UiCommand::BackToStart);
    updates(app, 3);
    send(app, UiCommand::OpenReplay(file));
    updates(app, 5);
    assert_eq!(play(app).replay.as_ref().expect("a replay").replay.fits(), m - 1);
    send(app, UiCommand::ReplayTo(m - 1));
    updates(app, 3);
    send(app, UiCommand::PlayFromHere);
    updates(app, 5);
    assert!(play(app).replay.is_none(), "a game of its own");
    let copy = play(app).session.playtest();
    assert!(copy.opens.iter().all(|&i| i < copy.log.len()), "{:?} of {}", copy.opens, copy.log.len());
    assert!(!copy.log.iter().any(|l| l == "You returned 1 active DON!! to your DON!! deck."), "the extra line is cut");
    assert_eq!(copy.opens.len(), m - 1, "a mark for each move kept");
}
