//! Play vs AI: the two sides, who goes first, Start game, and Continue, at both window sizes.
//! Clicks are the mouse's, at a place on the screen, except the deck builder's own buttons.

mod common;
mod pages_fixture;

use bevy::picking::pointer::{PointerAction, PointerButton};
use bevy::prelude::*;
use bevy::ui_widgets::{Button, ScrollArea};
use common::*;
use optcg_app::{
    AtRandom, BotSpeed, DeckCommand, DropdownRow, LeaderCard, LeaderReader, LeaderSlot, Library, Pending, PlayerLabel, Screen,
    Seeds, StartGameButton, UiCommand, Whose, style,
};
use optcg_core::Seat;
use optcg_play::decks::Origin;
use optcg_play::playtest::Playtest;
use optcg_play::session::First;
use pages_fixture::*;

fn at_vs(size: UVec2, more: usize) -> Fixture {
    let mut fx = fixture(size, more);
    go(&mut fx.app, Screen::VsAi);
    fx
}

fn closed(app: &mut App, side: Whose) -> Entity {
    let mut q = app.world_mut().query::<(Entity, &optcg_app::Dropdown)>();
    q.iter(app.world()).find(|(_, d)| d.0 == side).map(|(e, _)| e).expect("a dropdown")
}

/// What the closed dropdown of `side` shows: the deck's name, "Random", or "Pick a deck".
fn label(app: &mut App, side: Whose) -> String {
    let e = closed(app, side);
    row_name(app, e)
}

fn slot(app: &mut App, side: Whose) -> Entity {
    let mut q = app.world_mut().query::<(Entity, &LeaderSlot)>();
    q.iter(app.world()).find(|(_, s)| s.0 == side).map(|(e, _)| e).expect("a Leader slot")
}

/// Opens `side`'s list, scrolls the row named `name` into view and clicks it.
fn choose(app: &mut App, side: Whose, name: &str) {
    let dropdown = closed(app, side);
    press(app, dropdown);
    // The list settles on the chosen deck for a few frames after it opens.
    updates(app, 12);
    let mut q = app.world_mut().query::<(Entity, &DropdownRow)>();
    let mut rows: Vec<(usize, Entity)> = q.iter(app.world()).filter(|(_, r)| r.side == side).map(|(e, r)| (r.entry, e)).collect();
    rows.sort_by_key(|r| r.0);
    let row = rows
        .iter()
        .map(|r| r.1)
        .find(|&e| row_name(app, e) == name)
        .unwrap_or_else(|| panic!("a row named {name} in {side:?}'s list"));
    let mut areas = app.world_mut().query_filtered::<Entity, With<ScrollArea>>();
    let area = areas.iter(app.world()).find(|&a| is_under(app, row, a)).expect("the list's scrolling part");
    let (view, at) = (rect(app, area), rect(app, row));
    if at.min.y < view.min.y || at.max.y > view.max.y {
        let mut position = app.world_mut().get_mut::<ScrollPosition>(area).expect("a position");
        position.y += at.min.y - view.min.y - 8.0;
        updates(app, 3);
    }
    press(app, row);
}

fn text_entity(app: &mut App, words: &str) -> Entity {
    let mut q = app.world_mut().query::<(Entity, &Text)>();
    q.iter(app.world()).find(|(_, t)| t.0 == words).map(|(e, _)| e).unwrap_or_else(|| panic!("a text {words}"))
}

fn middle_of(app: &mut App, entity: Entity) -> f32 {
    rect(app, entity).center().x
}

#[test]
fn both_sides_mirror_each_other() {
    for size in [SMALL, LARGE] {
        let mut fx = at_vs(size, 0);
        let app = &mut fx.app;
        let window = size.x as f32 / 2.0;
        let slots = [Whose::Mine, Whose::Bots].map(|side| slot(app, side));
        let dropdowns = [Whose::Mine, Whose::Bots].map(|side| closed(app, side));
        for pair in [slots, dropdowns] {
            let (left, right) = (rect(app, pair[0]), rect(app, pair[1]));
            assert_eq!(left.size(), right.size(), "{size}: one size");
            assert!((left.min.y - right.min.y).abs() < 0.5, "{size}: one top");
            assert!(((left.center().x - window) + (right.center().x - window)).abs() <= 1.0, "{size}: equally far from the middle: {left:?} {right:?}");
            assert!(left.center().x < window && right.center().x > window);
        }
        let (picture, dropdown) = (rect(app, slots[0]), rect(app, dropdowns[0]));
        assert!(picture.max.y <= dropdown.min.y, "{size}: the picture is above its dropdown");
        assert!(picture.height() >= 200.0, "{size}: the picture is large: {picture:?}");
        assert!((picture.center().x - dropdown.center().x).abs() <= 1.0, "{size}: and over it");
    }
}

#[test]
fn everything_centers_on_one_line() {
    for size in [SMALL, LARGE] {
        let mut fx = at_vs(size, 0);
        let app = &mut fx.app;
        let window = size.x as f32 / 2.0;
        for words in ["vs", "Who goes first"] {
            let e = text_entity(app, words);
            assert!((middle_of(app, e) - window).abs() <= 1.0, "{size}: {words}");
        }
        for words in ["Coin flip", "Start game"] {
            let e = button(app, words).unwrap_or_else(|| panic!("{words}"));
            assert!((middle_of(app, e) - window).abs() <= 1.0, "{size}: {words}");
        }
        let (you, coin, ai) = ["You", "Coin flip", "AI"].map(|w| button(app, w).unwrap_or_else(|| panic!("{w}"))).into();
        let x = |app: &App, e| rect(app, e).center().x;
        assert!(x(app, you) < x(app, coin) && x(app, coin) < x(app, ai), "{size}: You, Coin flip, AI in this order");
        let looks: Vec<style::Look> = [you, coin, ai].map(|e| *app.world().get::<style::Look>(e).expect("a look")).into();
        assert_eq!(looks, [style::Look::Plain, style::Look::Chosen, style::Look::Plain], "{size}: Coin flip is chosen at first");
        press(app, ai);
        let ai = button(app, "AI").expect("AI");
        assert_eq!(*app.world().get::<style::Look>(ai).expect("a look"), style::Look::Chosen, "{size}: a click chooses another");
        let coin = button(app, "Coin flip").expect("Coin flip");
        assert_eq!(*app.world().get::<style::Look>(coin).expect("a look"), style::Look::Plain);
    }
}

/// The card number a Leader slot shows, while its picture is still to come.
fn leader_shown(app: &mut App, side: Whose) -> Option<String> {
    let slot = slot(app, side);
    let mut q = app.world_mut().query::<(Entity, &Pending)>();
    let found: Vec<(Entity, String)> = q.iter(app.world()).map(|(e, p)| (e, p.0.clone())).collect();
    found.into_iter().find(|(e, _)| is_under(app, *e, slot)).map(|(_, id)| id)
}

fn leader_of(app: &App, name: &str, origin: Origin) -> String {
    let library = app.world().resource::<Library>();
    let deck = library.decks.iter().find(|d| d.file.name == name && d.origin == origin).expect("a deck");
    deck.list.leader.clone().expect("a Leader")
}

#[test]
fn the_pictures_follow_the_choice() {
    for size in [SMALL, LARGE] {
        let mut fx = at_vs(size, 0);
        let app = &mut fx.app;
        assert_eq!(leader_shown(app, Whose::Mine), Some(leader_of(app, "Blackbeard", Origin::Mine)), "{size}");
        assert_eq!(leader_shown(app, Whose::Bots), Some(leader_of(app, "rocks", Origin::Training)), "{size}");
        let mine_slot = slot(app, Whose::Mine);
        let normal = rect(app, mine_slot);
        choose(app, Whose::Mine, "Buggy");
        assert_eq!(leader_shown(app, Whose::Mine), Some(leader_of(app, "Buggy", Origin::Mine)), "{size}: another deck shows its Leader");
        choose(app, Whose::Bots, "Buggy");
        assert_eq!(leader_shown(app, Whose::Bots), Some(leader_of(app, "buggy_user", Origin::Training)), "{size}");

        choose(app, Whose::Mine, "Random");
        let s = slot(app, Whose::Mine);
        assert_eq!(leader_shown(app, Whose::Mine), None, "{size}: Random shows no Leader");
        assert!(words_under(app, s).contains(&"?".to_owned()), "{size}: but a card back with a question mark");
        assert_eq!(rect(app, s).size(), normal.size(), "{size}: of the same size");
        assert_eq!(count::<LeaderCard>(app), 1, "{size}: the AI's Leader is still there");

        // A right click on a Leader reads it large; a click or Esc closes it.
        let card = {
            let mut q = app.world_mut().query_filtered::<Entity, With<LeaderCard>>();
            q.iter(app.world()).next().expect("a Leader card")
        };
        let at = reachable(app, card).expect("the mouse reaches the Leader");
        mouse(app, at, PointerAction::Press(PointerButton::Secondary));
        mouse(app, at, PointerAction::Release(PointerButton::Secondary));
        updates(app, 3);
        assert_eq!(count::<LeaderReader>(app), 1, "{size}: a right click opens the reader");
        key(app, bevy::input::keyboard::KeyCode::Escape);
        assert_eq!(count::<LeaderReader>(app), 0, "{size}: Esc closes it");
        assert_eq!(screen(app), Screen::VsAi, "{size}: and doesn't leave the page");
        mouse(app, at, PointerAction::Press(PointerButton::Secondary));
        mouse(app, at, PointerAction::Release(PointerButton::Secondary));
        updates(app, 3);
        assert_eq!(count::<LeaderReader>(app), 1);
        let reader = {
            let mut q = app.world_mut().query_filtered::<Entity, With<LeaderReader>>();
            q.iter(app.world()).next().expect("the reader")
        };
        press(app, reader);
        assert_eq!(count::<LeaderReader>(app), 0, "{size}: a click closes it");
    }
}

#[test]
fn the_leader_pictures_are_the_full_size_art_and_large() {
    for (size, least) in [(SMALL, 190.0), (LARGE, 230.0)] {
        let mut fx = fixture(size, 0);
        // Only the full picture of each Leader is in the art folder: a small one would be missing.
        let art = TempDir::new("pages-art");
        for (set, id) in [("OP09", "OP09-081"), ("OP17", "OP17-039")] {
            std::fs::create_dir_all(art.0.join(set)).expect("a folder");
            std::fs::write(art.0.join(set).join(format!("{id}.jpg")), b"not a picture").expect("a file");
        }
        let server = fx.app.world().resource::<AssetServer>().clone();
        fx.app.insert_resource(optcg_app::art::CardArt::new(
            art.0.clone(),
            optcg_app::art::ArtSources { app: art.0.join("no-sim"), updates: None },
            server,
        ));
        go(&mut fx.app, Screen::VsAi);
        let app = &mut fx.app;
        for (side, id) in [(Whose::Mine, "OP09-081"), (Whose::Bots, "OP17-039")] {
            let slot = slot(app, side);
            let mut q = app.world_mut().query::<(Entity, &ImageNode)>();
            let pictures: Vec<(Entity, String)> = q
                .iter(app.world())
                .map(|(e, i)| (e, i.image.path().map(|p| p.to_string()).unwrap_or_default()))
                .collect();
            let (e, path) = pictures.into_iter().find(|(e, _)| is_under(app, *e, slot)).unwrap_or_else(|| panic!("{size} {side:?}: a picture"));
            assert!(path.ends_with(&format!("{id}.jpg")) && !path.contains("_small"), "{size}: the full-size picture, not the small one: {path}");
            assert!(rect(app, e).width() >= least, "{size}: drawn at least {least} wide: {:?}", rect(app, e));
        }
        assert_eq!(count::<Pending>(app), 0, "{size}: no picture is waited for");
    }
}

#[test]
fn who_goes_first_is_one_compact_group_under_vs() {
    for size in [SMALL, LARGE] {
        let mut fx = at_vs(size, 0);
        let app = &mut fx.app;
        let [you, coin, ai] = ["You", "Coin flip", "AI"].map(|w| button(app, w).unwrap_or_else(|| panic!("{w}")));
        let (you, coin, ai) = (rect(app, you), rect(app, coin), rect(app, ai));
        assert!((coin.min.x - you.max.x - 12.0).abs() <= 1.0 && (ai.min.x - coin.max.x - 12.0).abs() <= 1.0, "{size}: gaps of about 12: {you:?} {coin:?} {ai:?}");
        assert_eq!(you.size(), coin.size(), "{size}: one width");
        assert_eq!(coin.size(), ai.size());
        let group = ai.max.x - you.min.x;
        assert!(group < 360.0, "{size}: the group is compact: {group}");
        let middle = (you.min.x + ai.max.x) / 2.0;
        assert!((middle - size.x as f32 / 2.0).abs() <= 1.0, "{size}: the group's middle is the window's");
        let vs = text_entity(app, "vs");
        assert!((rect(app, vs).center().x - coin.center().x).abs() <= 1.0, "{size}: Coin flip is under vs");
    }
}

fn setup_of_decks(app: &App, mine: &str, bots: &str) -> optcg_play::session::GameSetup {
    let deck = |name: &str| {
        app.world().resource::<Library>().decks.iter().find(|d| d.file.name == name).unwrap_or_else(|| panic!("a deck named {name}")).file.clone()
    };
    optcg_play::session::GameSetup { mine: deck(mine), bots: deck(bots), me: Seat::P0, first: First::Me, seed: 7 }
}

fn saved_file(fx: &Fixture) -> (std::path::PathBuf, String, Playtest) {
    saved_file_in(&fx.play_dir)
}

fn saved_file_in(dir: &std::path::Path) -> (std::path::PathBuf, String, Playtest) {
    let mut found = files(dir);
    found.sort();
    let file = found.pop().expect("the game's file");
    let text = std::fs::read_to_string(&file).expect("readable");
    let playtest = Playtest::load(&file).expect("a saved game");
    (file, text, playtest)
}

#[test]
fn start_game_starts_what_is_shown() {
    for (button_name, first) in [("You", First::Me), ("Coin flip", First::CoinFlip), ("AI", First::Bot)] {
        for size in [SMALL, LARGE] {
            let mut fx = at_vs(size, 0);
            let app = &mut fx.app;
            press_button(app, button_name);
            press_button(app, "Start game");
            assert_eq!(screen(app), Screen::Playing, "{size} {button_name}");
            let setup = play(app).setup.clone();
            assert_eq!((setup.mine.name.as_str(), setup.bots.name.as_str()), ("Blackbeard", "rocks"), "{size}: the two decks that were shown");
            assert_eq!((setup.me, setup.first, setup.seed), (Seat::P0, first, 1), "{size} {button_name}: I am P0");
            assert_eq!(play(app).session.me(), Seat::P0);
            assert_eq!(play(app).at_random, AtRandom::default());
            let (_, _, saved) = saved_file(&fx);
            assert_eq!(saved.deck_names, ["Blackbeard".to_owned(), "rocks".to_owned()], "{size}: the file names the real decks");
        }
    }
}

/// Opens the deck builder's list and the deck `name` in it, as a click on the page's button does.
fn open_in_builder(app: &mut App, name: &str) {
    go(app, Screen::Decks);
    click(app, name);
    updates(app, 2);
}

/// Back to the start page from the deck builder, then to Play vs AI.
fn back_to_vs(app: &mut App) {
    app.world_mut().write_message(DeckCommand::Close);
    updates(app, 3);
    click(app, "Back");
    updates(app, 4);
    assert_eq!(screen(app), Screen::Start);
    go(app, Screen::VsAi);
}

fn delete_in_builder(app: &mut App, name: &str) {
    open_in_builder(app, name);
    click(app, "Delete");
    click(app, "Delete deck");
    updates(app, 2);
    click(app, "Back");
    updates(app, 4);
    assert_eq!(screen(app), Screen::Start);
    go(app, Screen::VsAi);
}

#[test]
fn start_is_grey_with_its_reason() {
    for size in [SMALL, LARGE] {
        let mut fx = at_vs(size, 0);
        let app = &mut fx.app;
        assert_eq!(label(app, Whose::Mine), "Blackbeard");
        delete_in_builder(app, "Blackbeard");
        let why = "Blackbeard isn't there any more. Pick a deck.";
        assert!(texts(app).iter().filter(|t| *t == why).count() >= 2, "{size}: the side says it, and Start game too: {:?}", texts(app));
        assert_eq!(label(app, Whose::Mine), "Pick a deck", "{size}: no other deck is chosen in its place");
        assert_eq!(label(app, Whose::Bots), "Rocks", "{size}: the other side keeps its pick");
        assert!(button(app, "Start game").is_none(), "{size}: Start game can't be pressed");
        assert!(color_of(app, "Start game").iter().all(|c| *c == style::MUTED), "{size}: and is grey");
        assert!(color_of(app, why).iter().all(|c| *c == style::WARNING));
        choose(app, Whose::Mine, "Buggy");
        assert!(texts(app).iter().all(|t| t != why), "{size}: a pick takes the line away");
        assert!(button(app, "Start game").is_some());
    }
}

#[test]
fn with_no_deck_of_mine_the_left_side_says_so_and_builds_one() {
    for size in [SMALL, LARGE] {
        let mut fx = fixture(size, 0);
        for entry in std::fs::read_dir(fx.root.join("decks/mine")).expect("my decks").flatten() {
            if entry.path().extension().is_some_and(|e| e == "txt") {
                std::fs::remove_file(entry.path()).expect("removed");
            }
        }
        go(&mut fx.app, Screen::Decks);
        go(&mut fx.app, Screen::VsAi);
        let app = &mut fx.app;
        let words = texts(app);
        assert!(words.iter().filter(|t| *t == "You have no deck yet.").count() >= 2, "{size}: the side and Start game say so: {words:?}");
        assert!(button(app, "Start game").is_none(), "{size}: Start game is grey");
        assert!(color_of(app, "Start game").iter().all(|c| *c == style::MUTED));
        assert_eq!(label(app, Whose::Bots), "Rocks", "{size}: the AI side is as ever");
        assert_eq!(count::<StartGameButton>(app), 0);
        press_button(app, "Build a deck");
        assert_eq!(screen(app), Screen::Decks, "{size}: Build a deck leads to the deck builder");
    }
}

/// Starts a game of `mine` against `bots` from the command a start sends, lets the AI move once so
/// that the game is saved, and leaves for the start page.
fn leave_a_game(app: &mut App, setup: optcg_play::session::GameSetup) -> std::path::PathBuf {
    send(app, UiCommand::Start(setup));
    updates(app, 3);
    play_mut(app).speed = BotSpeed::Step;
    send(app, UiCommand::NextBotMove);
    updates(app, 3);
    let dir = app.world().resource::<Library>().playtests_dir.clone();
    let file = files(&dir).pop().expect("the game's file");
    send(app, UiCommand::BackToStart);
    updates(app, 3);
    file
}

#[test]
fn continue_names_the_game() {
    for size in [SMALL, LARGE] {
        let mut fx = at_vs(size, 0);
        let app = &mut fx.app;
        assert!(texts(app).iter().all(|t| !t.starts_with("Continue")), "{size}: no unfinished game, no button");
        go(app, Screen::Start);
        let mut setup = setup_of_decks(app, "Blackbeard", "rocks");
        setup.first = First::Bot;
        leave_a_game(app, setup);
        go(app, Screen::VsAi);
        press_button(app, "Continue: Blackbeard vs Rocks");
        assert_eq!(screen(app), Screen::Playing, "{size}");
        assert_eq!((play(app).setup.mine.name.as_str(), play(app).setup.bots.name.as_str()), ("Blackbeard", "rocks"));

        // A game of the other seat continues as it was, and the newest unfinished one is named.
        let first = leave_a_game_over(app);
        let mut other = setup_of_decks(app, "Buggy", "rocks");
        other.me = Seat::P1;
        other.first = First::Bot;
        leave_a_game(app, other);
        let mut json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&first).expect("file")).expect("json");
        json["started_unix"] = 5.into();
        std::fs::write(&first, json.to_string()).expect("older");
        go(app, Screen::VsAi);
        assert!(button(app, "Continue: Blackbeard vs Rocks").is_none(), "{size}: the older game isn't named");
        press_button(app, "Continue: Buggy vs Rocks");
        assert_eq!(screen(app), Screen::Playing, "{size}");
        assert_eq!(play(app).session.me(), Seat::P1, "{size}: a game of the other seat opens as it was");

        // A finished game is not offered.
        send(app, UiCommand::Concede);
        updates(app, 3);
        send(app, UiCommand::Concede);
        updates(app, 3);
        send(app, UiCommand::BackToStart);
        updates(app, 3);
        go(app, Screen::VsAi);
        let words = texts(app);
        assert!(words.iter().all(|t| !t.starts_with("Continue: Buggy")), "{size}: {words:?}");
    }
}

/// The file of the game on screen, which is left to the start page and made older than any other.
fn leave_a_game_over(app: &mut App) -> std::path::PathBuf {
    let dir = app.world().resource::<Library>().playtests_dir.clone();
    let file = files(&dir).pop().expect("the game's file");
    send(app, UiCommand::BackToStart);
    updates(app, 3);
    file
}

#[test]
fn the_page_opens_with_the_last_games_decks() {
    let mut fx = fixture(SMALL, 0);
    let app = &mut fx.app;
    let setup = setup_of_decks(app, "Buggy", "buggy_user");
    leave_a_game(app, setup);
    go(app, Screen::VsAi);
    assert_eq!(label(app, Whose::Mine), "Buggy", "the newest game's two decks");
    assert_eq!(label(app, Whose::Bots), "Buggy", "the training deck, by its readable name");
}

#[test]
fn nothing_scrolls_or_is_cut() {
    let mut fx = at_vs(SMALL, 1);
    // My Buggy is deleted in the builder, and the AI's Rocks file goes from its folder: each side says so.
    std::fs::remove_file(fx.root.join("decks/rocks.txt")).expect("the AI's deck file");
    let app = &mut fx.app;
    choose(app, Whose::Mine, "Buggy");
    go(app, Screen::Decks);
    click(app, "Buggy");
    updates(app, 2);
    click(app, "Delete");
    click(app, "Delete deck");
    updates(app, 2);
    click(app, "Back");
    updates(app, 4);
    go(app, Screen::VsAi);
    let words = texts(app);
    assert!(words.iter().any(|t| t == "Buggy isn't there any more. Pick a deck."), "{words:?}");
    assert!(words.iter().any(|t| t == "Rocks isn't there any more. Pick a deck."), "{words:?}");
    let window = Rect::from_corners(Vec2::ZERO, SMALL.as_vec2());
    let mut q = app.world_mut().query_filtered::<Entity, With<Text>>();
    let all: Vec<Entity> = q.iter(app.world()).collect();
    for e in all {
        let r = rect(app, e);
        assert!(r.min.x >= window.min.x && r.max.x <= window.max.x && r.min.y >= window.min.y && r.max.y <= window.max.y, "cut off: {r:?} {:?}", app.world().get::<Text>(e));
    }
    let mut scrolling = app.world_mut().query_filtered::<(), With<ScrollArea>>();
    assert_eq!(scrolling.iter(app.world()).count(), 0, "nothing on the page scrolls");
    let mut nodes = app.world_mut().query::<&ComputedNode>();
    for computed in nodes.iter(app.world()) {
        if computed.size().y >= 790.0 {
            assert!(computed.content_size().y <= computed.size().y + 1.0, "the page's content fits the window");
        }
    }
}

#[test]
fn a_failed_continue_shows_its_reason() {
    let mut fx = fixture(SMALL, 0);
    let app = &mut fx.app;
    let setup = setup_of_decks(app, "Blackbeard", "rocks");
    let file = leave_a_game(app, setup);
    let mut json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).expect("file")).expect("json");
    json["saved"]["engine_version"] = "0.0.0-old".into();
    std::fs::write(&file, json.to_string()).expect("write");
    go(app, Screen::VsAi);
    press_button(app, "Continue: Blackbeard vs Rocks");
    assert_eq!(screen(app), Screen::VsAi);
    let notice = app.world().resource::<optcg_app::StartNotice>().0.clone().expect("a reason");
    assert!(notice.starts_with("This game can't continue: "), "{notice}");
    assert!(texts(app).contains(&notice), "the page shows it");
}

// ---- Random ----------------------------------------------------------------------------------------

fn refused(name: &str) -> optcg_play::decks::DeckChoice {
    optcg_play::decks::DeckChoice {
        file: optcg_play::decks::DeckFile { name: name.to_owned(), text: String::new() },
        origin: Origin::Mine,
        list: optcg_cards::DeckList::default(),
        refusal: Some("2 of 9 different cards can't be played yet".to_owned()),
    }
}

/// Both sides on Random, and the game each seed starts: the names of its two decks.
fn random_games(seeds: impl Iterator<Item = u64>) -> Vec<(u64, String, String)> {
    let mut fx = fixture(SMALL, 0);
    {
        let mut library = fx.app.world_mut().resource_mut::<Library>();
        library.decks.insert(0, refused("refused_one"));
        library.decks.insert(1, refused("refused_two"));
    }
    go(&mut fx.app, Screen::VsAi);
    let app = &mut fx.app;
    choose(app, Whose::Mine, "Random");
    choose(app, Whose::Bots, "Random");
    let mut games = Vec::new();
    for seed in seeds {
        go(app, Screen::Start);
        app.insert_resource(Seeds { first: Some(seed) });
        go(app, Screen::VsAi);
        assert_eq!(label(app, Whose::Mine), "Random", "the pick stays Random from one visit to the next");
        press_button(app, "Start game");
        assert_eq!(screen(app), Screen::Playing);
        let setup = &play(app).setup;
        assert_eq!(setup.seed, seed);
        assert_eq!(play(app).at_random, AtRandom { mine: true, bots: true });
        games.push((seed, setup.mine.name.clone(), setup.bots.name.clone()));
        send(app, UiCommand::BackToStart);
        updates(app, 3);
    }
    games
}

#[test]
fn random_picks_a_playable_deck() {
    let first = random_games(1..=24);
    let again = random_games(1..=24);
    assert_eq!(first, again, "a seed picks the same decks twice");
    let mut pairs = std::collections::BTreeSet::new();
    for (_, mine, bots) in &first {
        for name in [mine, bots] {
            assert!(!name.starts_with("refused"), "a deck that can't be played was picked: {name}");
        }
        assert!(["Blackbeard", "Buggy"].contains(&mine.as_str()), "Random on my side draws from my decks: {mine}");
        pairs.insert((mine.clone(), bots.clone()));
    }
    let mines: std::collections::BTreeSet<&String> = pairs.iter().map(|p| &p.0).collect();
    let bots: std::collections::BTreeSet<&String> = pairs.iter().map(|p| &p.1).collect();
    assert!(mines.len() >= 2 && bots.len() >= 2, "Random picks different decks for different seeds: {pairs:?}");
    assert!(pairs.iter().any(|p| p.0 != p.1), "the sides don't always pick the same: {pairs:?}");
}

#[test]
fn every_game_gets_a_new_seed() {
    let mut fx = fixture(SMALL, 0);
    fx.app.insert_resource(Seeds { first: Some(42) });
    go(&mut fx.app, Screen::VsAi);
    let app = &mut fx.app;
    press_button(app, "Start game");
    assert_eq!(play(app).setup.seed, 42, "the --seed is used once");
    send(app, UiCommand::Rematch);
    updates(app, 3);
    assert_ne!(play(app).setup.seed, 42, "Play again takes a new one");
    send(app, UiCommand::BackToStart);
    updates(app, 3);
    go(app, Screen::VsAi);
    press_button(app, "Start game");
    assert_ne!(play(app).setup.seed, 42, "so does the next visit");
    let words = texts(app);
    assert!(words.iter().all(|t| !t.contains("Seed")), "{words:?}");
}

#[test]
fn with_no_playable_deck_random_is_grey() {
    let mut fx = fixture(SMALL, 0);
    for deck in &mut fx.app.world_mut().resource_mut::<Library>().decks {
        deck.refusal = Some("nothing can be played".to_owned());
    }
    go(&mut fx.app, Screen::VsAi);
    let app = &mut fx.app;
    for side in [Whose::Bots, Whose::Mine] {
        let dropdown = closed(app, side);
        press(app, dropdown);
        let mut q = app.world_mut().query::<(Entity, &DropdownRow)>();
        let random = q
            .iter(app.world())
            .filter(|(_, r)| r.side == side)
            .map(|(e, _)| e)
            .find(|&e| row_name(app, e) == "Random")
            .expect("Random is listed");
        assert!(app.world().get::<Button>(random).is_none(), "{side:?}: Random is no button");
        assert!(color_of(app, "Random").iter().all(|c| *c == style::MUTED), "grey");
    }
    assert!(button(app, "Start game").is_none());
}

// ---- what a game says of its decks -----------------------------------------------------------------

/// What each player's label in the left margin says, one text per line.
/// The label's words: who and the deck, and a note of random. The turn chip under it is not one.
fn label_words(app: &mut App, whose: Whose) -> Vec<String> {
    let mut q = app.world_mut().query::<(Entity, &PlayerLabel)>();
    let label = q.iter(app.world()).find(|(_, l)| l.0 == whose).map(|(e, _)| e).expect("a label");
    words_under(app, label).into_iter().filter(|w| !w.starts_with("Turn ")).collect()
}

/// How the page names a training deck of a saved game: "buggy_user" is "Buggy".
fn shown(file_name: &str) -> String {
    optcg_play::decks::readable_name(file_name)
}

fn both_labels(app: &mut App) -> [String; 2] {
    [label_words(app, Whose::Mine).join(" "), label_words(app, Whose::Bots).join(" ")]
}

fn names_in(app: &App) -> [String; 2] {
    let setup = &play(app).setup;
    [setup.mine.name.clone(), setup.bots.name.clone()]
}

/// One of Zach's decks against Buggy, or against whichever Random picks, started from the page.
fn start_from_the_page(fx: &mut Fixture, random: bool) {
    go(&mut fx.app, Screen::VsAi);
    choose(&mut fx.app, Whose::Mine, "Blackbeard");
    choose(&mut fx.app, Whose::Bots, if random { "Random" } else { "Buggy" });
    press_button(&mut fx.app, "Start game");
    updates(&mut fx.app, 3);
    assert_eq!(screen(&fx.app), Screen::Playing);
}

fn deck_cards(text: &str) -> (Option<String>, Vec<(String, u8)>) {
    let list = optcg_cards::DeckList::read(text).0;
    let mut cards = list.cards.clone();
    cards.sort();
    (list.leader, cards)
}

#[test]
fn the_game_names_both_decks() {
    let mut fx = fixture(SMALL, 0);
    let setup = setup_of_decks(&fx.app, "Blackbeard", "buggy_user");
    send(&mut fx.app, UiCommand::StartWith(setup.clone(), AtRandom { mine: false, bots: true }));
    updates(&mut fx.app, 3);
    assert_eq!(screen(&fx.app), Screen::Playing);
    assert_eq!(label_words(&mut fx.app, Whose::Mine).join(" "), "You · Blackbeard");
    assert_eq!(label_words(&mut fx.app, Whose::Bots).join(" "), "AI · Buggy (picked at random)");
    send(&mut fx.app, UiCommand::BackToStart);
    updates(&mut fx.app, 3);
    send(&mut fx.app, UiCommand::Start(setup));
    updates(&mut fx.app, 3);
    assert_eq!(label_words(&mut fx.app, Whose::Bots).join(" "), "AI · Buggy", "a game of picked decks says nothing");
}

#[test]
fn the_started_game_shows_its_decks_and_saves_the_real_ones() {
    for random in [false, true] {
        let mut fx = fixture(SMALL, 0);
        start_from_the_page(&mut fx, random);
        let [mine, bots] = names_in(&fx.app);
        assert_eq!(mine, "Blackbeard");
        let at_random = AtRandom { mine: false, bots: random };
        assert_eq!(play(&fx.app).at_random, at_random);
        if random {
            assert_ne!(bots, "Random");
            let library = fx.app.world().resource::<Library>();
            assert!(library.decks.iter().any(|d| d.file.name == bots && d.refusal.is_none()), "{bots} can be played");
        } else {
            assert_eq!(bots, "buggy_user", "the AI's Buggy is the training deck");
        }
        let note = if random { " (picked at random)" } else { "" };
        assert_eq!(both_labels(&mut fx.app), [format!("You · {}", shown(&mine)), format!("AI · {}{note}", shown(&bots))]);

        let (_, text, playtest) = saved_file(&fx);
        assert_eq!(playtest.deck_names, [mine.clone(), bots.clone()], "the file names the real decks");
        assert!(!text.to_lowercase().contains("picked at random"), "the file has no word of it");
        let decks = fx.app.world().resource::<Library>().decks.clone();
        for (seat, name) in [(Seat::P0, &mine), (Seat::P1, &bots)] {
            let deck = decks.iter().find(|d| &d.file.name == name).expect("the deck");
            assert_eq!(
                deck_cards(&playtest.saved.decks[seat.index()]),
                deck_cards(&deck.list.copy_text()),
                "the file holds the real deck's cards"
            );
        }
    }
}

#[test]
fn continue_and_replay_show_the_names_from_the_file() {
    for random in [false, true] {
        let mut fx = fixture(SMALL, 0);
        start_from_the_page(&mut fx, random);
        let names = names_in(&fx.app);
        let labels = [format!("You · {}", shown(&names[0])), format!("AI · {}", shown(&names[1]))];
        play_mut(&mut fx.app).speed = BotSpeed::Step;
        send(&mut fx.app, UiCommand::NextBotMove);
        updates(&mut fx.app, 3);

        send(&mut fx.app, UiCommand::BackToStart);
        updates(&mut fx.app, 3);
        go(&mut fx.app, Screen::VsAi);
        let continuing = texts(&mut fx.app).into_iter().find(|t| t.starts_with("Continue: ")).expect("a Continue button");
        press_button(&mut fx.app, &continuing);
        updates(&mut fx.app, 3);
        assert_eq!(screen(&fx.app), Screen::Playing);
        assert_eq!(names_in(&fx.app), names, "a continued game has the file's names");
        assert_eq!(play(&fx.app).at_random, AtRandom::default());
        assert_eq!(both_labels(&mut fx.app), labels, "and no word of random");

        send(&mut fx.app, UiCommand::BackToStart);
        updates(&mut fx.app, 3);
        go(&mut fx.app, Screen::VsAi);
        press_button(&mut fx.app, "Past games");
        assert_eq!(screen(&fx.app), Screen::PastGames);
        press_button(&mut fx.app, "Replay");
        updates(&mut fx.app, 3);
        assert!(play(&fx.app).replaying());
        assert_eq!(both_labels(&mut fx.app), labels, "a replay has the file's names");

        send(&mut fx.app, UiCommand::ReplayTo(1));
        updates(&mut fx.app, 3);
        send(&mut fx.app, UiCommand::PlayFromHere);
        updates(&mut fx.app, 3);
        assert!(!play(&fx.app).replaying(), "Play from here plays on");
        assert_eq!(names_in(&fx.app), names);
        assert_eq!(both_labels(&mut fx.app), labels, "Play from here has the file's names");
    }
}

#[test]
fn play_again_keeps_the_decks_also_when_they_were_picked_at_random() {
    for random in [false, true] {
        let mut fx = fixture(SMALL, 0);
        start_from_the_page(&mut fx, random);
        let names = names_in(&fx.app);
        let (first_file, _, _) = saved_file(&fx);
        let seed = play(&fx.app).setup.seed;
        send(&mut fx.app, UiCommand::Concede);
        updates(&mut fx.app, 3);
        click(&mut fx.app, "Play again");
        updates(&mut fx.app, 3);
        assert_eq!(names_in(&fx.app), names, "the same decks");
        assert_ne!(play(&fx.app).setup.seed, seed, "a new seed");
        let note = if random { " (picked at random)" } else { "" };
        assert_eq!(
            both_labels(&mut fx.app),
            [format!("You · {}", shown(&names[0])), format!("AI · {}{note}", shown(&names[1]))],
            "the labels still tell where the decks came from"
        );
        let (file, text, playtest) = saved_file(&fx);
        assert_ne!(file, first_file, "the game has a file of its own");
        assert_eq!(playtest.deck_names, names);
        assert!(!text.to_lowercase().contains("picked at random"));
    }
}

// ---- the decks that were saved, deleted or renamed in the deck builder -----------------------------

/// The names of every row in `side`'s open list.
fn listed(app: &mut App, side: Whose) -> Vec<String> {
    let dropdown = closed(app, side);
    press(app, dropdown);
    let mut q = app.world_mut().query::<(Entity, &DropdownRow)>();
    let mut rows: Vec<(usize, Entity)> = q.iter(app.world()).filter(|(_, r)| r.side == side).map(|(e, r)| (r.entry, e)).collect();
    rows.sort_by_key(|r| r.0);
    let names = rows.into_iter().map(|(_, e)| row_name(app, e)).collect();
    key(app, bevy::input::keyboard::KeyCode::Escape);
    names
}

#[test]
fn a_deck_saved_in_the_builder_is_here_at_once() {
    let mut fx = fixture(SMALL, 0);
    let root = fx.root.clone();
    let app = &mut fx.app;
    go(app, Screen::VsAi);
    go(app, Screen::Start);
    press_button(app, "Deck Builder");
    assert_eq!(screen(app), Screen::Decks);
    click(app, "New deck");
    app.world_mut().write_message(DeckCommand::PasteText(BLACKBEARD.to_owned()));
    updates(app, 3);
    click(app, "Save");
    back_to_vs(app);
    let names = listed(app, Whose::Mine);
    assert!(names.contains(&"New deck".to_owned()), "{names:?}");
    let (saved, random) = (names.iter().position(|n| n == "New deck").expect("it"), names.iter().position(|n| n == "Random").expect("Random"));
    assert!(saved < random, "decks of mine come before Random: {names:?}");
    assert!(!listed(app, Whose::Bots).contains(&"New deck".to_owned()), "the AI doesn't offer it");
    choose(app, Whose::Mine, "New deck");
    press_button(app, "Start game");
    assert_eq!(play(app).setup.mine.name, "New deck", "the saved deck plays");

    send(app, UiCommand::BackToStart);
    updates(app, 3);
    let list = optcg_cards::DeckList::read(BLACKBEARD).0;
    optcg_play::decks::save_deck(&root, "Gone", &list, false).expect("saved");
    go(app, Screen::Decks);
    click(app, "Gone");
    click(app, "Delete");
    click(app, "Delete deck");
    click(app, "Back");
    updates(app, 4);
    go(app, Screen::VsAi);
    let names = listed(app, Whose::Mine);
    assert!(!names.contains(&"Gone".to_owned()), "a deleted deck is gone at once: {names:?}");
    assert!(names.contains(&"New deck".to_owned()), "and the others stay");
    assert!(button(app, "Start game").is_some(), "the picks that were on it still play");
}

#[test]
fn two_decks_with_one_name_each_play_their_own() {
    let mut fx = fixture(SMALL, 0);
    std::fs::write(fx.root.join("decks/mine/rocks.txt"), BLACKBEARD).expect("a deck of mine named like a training deck");
    go(&mut fx.app, Screen::Decks);
    go(&mut fx.app, Screen::VsAi);
    let app = &mut fx.app;
    assert!(listed(app, Whose::Mine).contains(&"rocks".to_owned()), "mine is on my side");
    assert!(listed(app, Whose::Bots).contains(&"Rocks".to_owned()), "the training deck on the AI's, by its readable name");
    choose(app, Whose::Mine, "rocks");
    choose(app, Whose::Bots, "Rocks");
    press_button(app, "Start game");
    let setup = play(app).setup.clone();
    assert_eq!(setup.mine, deck_of(app, "rocks", Origin::Mine).file, "my rocks plays its own file");
    assert_eq!(setup.bots, deck_of(app, "rocks", Origin::Training).file, "the AI's its own");
}

#[test]
fn a_chosen_deck_that_can_no_longer_be_played_says_why_it_cant() {
    let mut fx = at_vs(SMALL, 0);
    let app = &mut fx.app;
    open_in_builder(app, "Blackbeard");
    app.world_mut().write_message(DeckCommand::ClearLeader);
    updates(app, 3);
    click(app, "Save");
    updates(app, 2);
    back_to_vs(app);
    let words = texts(app);
    assert!(words.iter().any(|t| t.starts_with("Blackbeard can't be played any more (") && t.ends_with("Pick a deck.")), "{words:?}");
    assert_eq!(label(app, Whose::Mine), "Pick a deck");
    assert!(button(app, "Start game").is_none());
}

#[test]
fn a_rename_in_the_builder_takes_the_pick_along() {
    for to in ["Edward", "blackbeard"] {
        let mut fx = at_vs(SMALL, 0);
        let app = &mut fx.app;
        open_in_builder(app, "Blackbeard");
        let mut q = app.world_mut().query_filtered::<&mut bevy::text::EditableText, With<optcg_app::NameBox>>();
        q.single_mut(app.world_mut()).expect("the name box").editor_mut().set_text(to);
        updates(app, 3);
        click(app, "Save");
        updates(app, 2);
        back_to_vs(app);
        assert_eq!(label(app, Whose::Mine), to, "the pick followed the deck to its new name: {:?}", texts(app));
        assert!(texts(app).iter().all(|t| !t.contains("isn't there")), "{:?}", texts(app));
        assert!(button(app, "Start game").is_some());
    }
}

// ---- two decks with one name ---------------------------------------------------------------------

/// The deck of `name` in `origin`.
fn deck_of(app: &App, name: &str, origin: Origin) -> optcg_play::decks::DeckChoice {
    let library = app.world().resource::<Library>();
    library.decks.iter().find(|d| d.file.name == name && d.origin == origin).expect("a deck").clone()
}

#[test]
fn the_ai_plays_only_its_own_decks_and_each_starts_with_exactly_its_file() {
    for size in [SMALL, LARGE] {
        let mut fx = at_vs(size, 0);
        let play_dir = fx.play_dir.clone();
        let app = &mut fx.app;
        let names = listed(app, Whose::Bots);
        assert_eq!(names, ["Buggy", "Rocks", "Random"], "{size}: Buggy and Rocks, then Random: none of mine, no Luffy or Robin, no heading");
        let words = texts(app);
        assert!(words.iter().all(|t| t != "Your decks" && t != "Yours"), "{size}: {words:?}");
        for (shown, file) in [("Buggy", "buggy_user"), ("Rocks", "rocks")] {
            go(app, Screen::Start);
            go(app, Screen::VsAi);
            choose(app, Whose::Bots, shown);
            assert_eq!(label(app, Whose::Bots), shown);
            press_button(app, "Start game");
            let own = deck_of(app, file, Origin::Training);
            assert_eq!(play(app).setup.bots, own.file, "{size}: the game starts with exactly that deck");
            let (_, _, saved) = saved_file_in(&play_dir);
            assert_eq!(deck_cards(&saved.saved.decks[1]), deck_cards(&own.list.copy_text()), "{size}: and the saved file holds its cards");
            assert_eq!(saved.deck_names[1], file);
            send(app, UiCommand::BackToStart);
            updates(app, 3);
        }
    }
}

#[test]
fn the_ais_pick_stays_on_its_deck_through_the_builder_when_my_deck_has_its_name() {
    let mut fx = fixture(SMALL, 0);
    std::fs::write(fx.root.join("decks/mine/rocks.txt"), BLACKBEARD).expect("a deck of mine named like a training deck");
    go(&mut fx.app, Screen::Decks);
    go(&mut fx.app, Screen::VsAi);
    let app = &mut fx.app;
    choose(app, Whose::Bots, "Rocks");
    go(app, Screen::Decks);
    go(app, Screen::VsAi);
    assert_eq!(label(app, Whose::Bots), "Rocks");
    press_button(app, "Start game");
    assert_eq!(play(app).setup.bots, deck_of(app, "rocks", Origin::Training).file, "the training deck, not mine of the same name");
}

// ---- what the pages keep of a failure, a flag's copy, the newest game and Random -------------------------

#[test]
fn a_failure_on_play_vs_ai_stays_there() {
    let mut fx = fixture(SMALL, 0);
    let app = &mut fx.app;
    let setup = setup_of_decks(app, "Blackbeard", "rocks");
    let file = leave_a_game(app, setup);
    let mut json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).expect("file")).expect("json");
    json["saved"]["engine_version"] = "0.0.0-old".into();
    std::fs::write(&file, json.to_string()).expect("write");
    go(app, Screen::VsAi);
    press_button(app, "Continue: Blackbeard vs Rocks");
    let notice = app.world().resource::<optcg_app::StartNotice>().0.clone().expect("a reason");
    assert!(texts(app).contains(&notice));
    press_button(app, "Back");
    assert_eq!(screen(app), Screen::Start);
    assert!(!texts(app).contains(&notice), "the start page doesn't show Play vs AI's failure");
    // The same for a replay that fails on Past games.
    go(app, Screen::VsAi);
    press_button(app, "Past games");
    send(app, UiCommand::OpenReplay(std::path::Path::new("no-such-game.json").to_owned()));
    updates(app, 3);
    let notice = app.world().resource::<optcg_app::StartNotice>().0.clone().expect("a reason");
    assert!(texts(app).contains(&notice), "Past games shows it");
    press_button(app, "Back");
    assert!(!texts(app).contains(&notice), "Play vs AI doesn't");
    press_button(app, "Back");
    assert!(!texts(app).contains(&notice), "nor the start page");
}

/// The file of an unfinished game of `mine` against `bots`, as `leave_a_game` leaves it, started at `at`.
fn game_started_at(app: &mut App, mine: &str, bots: &str, at: u64) -> std::path::PathBuf {
    let setup = setup_of_decks(app, mine, bots);
    let file = leave_a_game(app, setup);
    let mut json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).expect("file")).expect("json");
    json["started_unix"] = at.into();
    std::fs::write(&file, json.to_string()).expect("write");
    file
}

#[test]
fn continue_never_offers_a_flags_copy() {
    let mut fx = fixture(SMALL, 0);
    let app = &mut fx.app;
    game_started_at(app, "Blackbeard", "rocks", 1_000_000_000);
    let copy = game_started_at(app, "Buggy", "rocks", 2_000_000_000);
    let mut json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&copy).expect("file")).expect("json");
    json["copied_from"] = serde_json::json!({"file": "old.json", "at": 3, "flag": true});
    std::fs::write(&copy, json.to_string()).expect("write");
    go(app, Screen::VsAi);
    let words = texts(app);
    assert!(words.contains(&"Continue: Blackbeard vs Rocks".to_owned()), "the older game, which isn't a copy: {words:?}");
    assert!(words.iter().all(|t| t != "Continue: Buggy vs Rocks"), "{words:?}");
}

#[test]
fn the_page_opens_with_the_newest_games_decks_not_the_oldest() {
    let mut fx = fixture(SMALL, 0);
    let app = &mut fx.app;
    game_started_at(app, "Blackbeard", "rocks", 5);
    game_started_at(app, "Buggy", "buggy_user", 2_000_000_000);
    go(app, Screen::VsAi);
    assert_eq!(label(app, Whose::Mine), "Buggy", "the newest game's deck of mine");
    assert_eq!(label(app, Whose::Bots), "Buggy", "and the AI's");
}

#[test]
fn random_is_dropped_when_nothing_can_be_played_any_more() {
    let mut fx = at_vs(SMALL, 0);
    let app = &mut fx.app;
    choose(app, Whose::Mine, "Random");
    for name in ["Blackbeard", "Buggy"] {
        go(app, Screen::Decks);
        click(app, name);
        updates(app, 2);
        app.world_mut().write_message(DeckCommand::ClearLeader);
        updates(app, 3);
        click(app, "Save");
        updates(app, 2);
        app.world_mut().write_message(DeckCommand::Close);
        updates(app, 3);
        app.world_mut().write_message(DeckCommand::Close);
        updates(app, 3);
    }
    go(app, Screen::VsAi);
    assert_eq!(label(app, Whose::Mine), "Pick a deck", "Random is not kept");
    let words = texts(app);
    assert!(words.iter().any(|t| t.starts_with("No deck can be played any more.")), "{words:?}");
    assert!(button(app, "Start game").is_none());
    assert!(
        words.iter().filter(|t| t.contains("Pick a deck.")).count() >= 2,
        "Start game says why too: {words:?}"
    );
}

#[test]
fn an_old_game_with_luffy_as_the_ais_deck_still_opens_continues_and_replays() {
    let mut fx = fixture(SMALL, 0);
    let app = &mut fx.app;
    let file = game_started_at(app, "Blackbeard", "rocks", 1_500_000_000);
    // The game was played against a deck the AI's list no longer offers.
    let mut json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).expect("file")).expect("json");
    json["deck_names"][1] = "luffy_rg".into();
    std::fs::write(&file, json.to_string()).expect("write");
    go(app, Screen::VsAi);
    assert_eq!(label(app, Whose::Bots), "Rocks", "the page opens with a deck of the AI's list");
    press_button(app, "Continue: Blackbeard vs Luffy");
    assert_eq!(screen(app), Screen::Playing, "Continue opens it");
    send(app, UiCommand::BackToStart);
    updates(app, 3);
    go(app, Screen::VsAi);
    press_button(app, "Past games");
    let words = texts(app);
    assert!(words.contains(&"Blackbeard vs Luffy".to_owned()), "{words:?}");
    press_button(app, "Replay");
    assert!(play(app).replaying(), "Replay opens it");
}
