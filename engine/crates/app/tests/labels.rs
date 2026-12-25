//! A label on the playing page names the deck whose cards are on its side, in every way to start,
//! continue or replay a game: with my seat first or second, who goes first, decks picked at random,
//! Play again, a continued game, a replay and a game played on from a replay.

mod common;
mod pages_fixture;

use bevy::prelude::*;
use common::*;
use optcg_app::{AtRandom, Library, PlayerLabel, Screen, UiCommand, Whose};
use optcg_core::Seat;
use optcg_core::rng::Rng;
use optcg_play::session::{First, GameSetup};
use pages_fixture::*;

fn setup(app: &App, mine: &str, bots: &str, me: Seat, first: First, seed: u64) -> GameSetup {
    let deck = |name: &str| {
        let library = app.world().resource::<Library>();
        library.decks.iter().find(|d| d.file.name == name).unwrap_or_else(|| panic!("a deck {name}")).file.clone()
    };
    GameSetup { mine: deck(mine), bots: deck(bots), me, first, seed }
}

/// The deck name a label shows, without a "(picked at random)" note.
fn shown(app: &mut App, whose: Whose) -> String {
    let mut q = app.world_mut().query::<(Entity, &PlayerLabel)>();
    let label = q.iter(app.world()).find(|(_, l)| l.0 == whose).map(|(e, _)| e).expect("a label");
    let line = words_under(app, label).remove(0);
    line.split_once(" \u{b7} ").expect("who, then the deck").1.to_owned()
}

/// The Leader a deck file has.
fn leader_of(app: &App, shown_name: &str) -> Option<String> {
    let library = app.world().resource::<Library>();
    let shown = |d: &optcg_play::decks::DeckChoice| match d.origin {
        optcg_play::decks::Origin::Training => optcg_play::decks::readable_name(&d.file.name),
        _ => d.file.name.clone(),
    };
    let deck = library.decks.iter().find(|d| shown(d) == shown_name)?;
    deck.list.leader.clone()
}

/// Both labels name the deck whose Leader stands on their side of the table.
fn check(fx: &mut Fixture, way: &str) {
    let board = play(&fx.app).session.board(false);
    for (whose, side) in [(Whose::Mine, &board.me), (Whose::Bots, &board.opp)] {
        let on_table = play(&fx.app).session.detail(side.leader.card).id;
        let name = shown(&mut fx.app, whose);
        assert_eq!(leader_of(&fx.app, &name), Some(on_table.clone()), "{way}: {whose:?}'s label says {name}, its Leader is {on_table}");
    }
}

fn start(fx: &mut Fixture, setup: GameSetup, at_random: AtRandom) {
    send(&mut fx.app, UiCommand::StartWith(setup, at_random));
    updates(&mut fx.app, 3);
    assert_eq!(screen(&fx.app), Screen::Playing);
}

fn play_on(fx: &mut Fixture, moves: usize, seed: u64) {
    let mut rng = Rng::new(seed);
    for _ in 0..moves {
        update_choosing(&mut fx.app, &mut rng);
    }
}

#[test]
fn a_label_names_the_deck_on_its_side_in_every_way_to_start() {
    let mut fx = fixture(SMALL, 0);
    for (i, (mine, bots)) in [("Blackbeard", "buggy_user"), ("Buggy", "rocks"), ("rocks", "Buggy"), ("Blackbeard", "rocks")].into_iter().enumerate() {
        for me in [Seat::P0, Seat::P1] {
            for first in [First::Me, First::Bot, First::CoinFlip] {
                let seed = 10 + i as u64;
                let made = setup(&fx.app, mine, bots, me, first, seed);
                start(&mut fx, made, AtRandom { mine: false, bots: i % 2 == 0 });
                check(&mut fx, &format!("{mine} vs {bots}, {me:?}, {first:?}"));
                play_on(&mut fx, 12, seed);
                check(&mut fx, &format!("{mine} vs {bots}, {me:?}, {first:?}, after moves"));
                send(&mut fx.app, UiCommand::BackToStart);
                updates(&mut fx.app, 3);
            }
        }
    }
}

#[test]
fn a_label_names_the_deck_on_its_side_after_play_again_continue_and_replay() {
    let mut fx = fixture(SMALL, 0);
    for me in [Seat::P0, Seat::P1] {
        let made = setup(&fx.app, "Blackbeard", "rocks", me, First::Bot, 21);
        start(&mut fx, made, AtRandom::default());
        play_on(&mut fx, 20, 21);
        check(&mut fx, "the game");

        send(&mut fx.app, UiCommand::Rematch);
        updates(&mut fx.app, 3);
        check(&mut fx, &format!("Play again, {me:?}"));
        assert_eq!(play(&fx.app).setup.me, me);

        // The first game's file: the oldest.
        let first_game = files(&fx.play_dir).remove(0);
        send(&mut fx.app, UiCommand::BackToStart);
        updates(&mut fx.app, 3);
        send(&mut fx.app, UiCommand::Continue(first_game.clone()));
        updates(&mut fx.app, 3);
        check(&mut fx, &format!("a continued game, {me:?}"));

        send(&mut fx.app, UiCommand::BackToStart);
        updates(&mut fx.app, 3);
        send(&mut fx.app, UiCommand::OpenReplay(first_game));
        updates(&mut fx.app, 3);
        check(&mut fx, &format!("a replay at its start, {me:?}"));
        send(&mut fx.app, UiCommand::ReplayTo(9));
        updates(&mut fx.app, 4);
        check(&mut fx, &format!("a replay at move 9, {me:?}"));
        send(&mut fx.app, UiCommand::PlayFromHere);
        updates(&mut fx.app, 4);
        assert!(!play(&fx.app).replaying(), "the game plays on from the replay");
        check(&mut fx, &format!("a game played on from a replay, {me:?}"));
        send(&mut fx.app, UiCommand::BackToStart);
        updates(&mut fx.app, 3);
    }
}

/// A game around a table of its own, as the pictures use, names its Leaders when its decks have
/// no names, and never the setup that started the screen.
#[test]
fn a_label_never_comes_from_a_setup_the_game_no_longer_holds() {
    let mut fx = fixture(SMALL, 0);
    let made = setup(&fx.app, "Blackbeard", "rocks", Seat::P0, First::Me, 3);
    start(&mut fx, made, AtRandom::default());
    // The screen's setup says Blackbeard and rocks, but the game is another one.
    let other = setup(&fx.app, "Buggy", "Blackbeard", Seat::P0, First::Me, 4);
    let session = optcg_play::session::Session::start(fx.app.world().resource::<Library>().db.clone(), &other, 5).expect("a game");
    play_mut(&mut fx.app).session = session;
    play_mut(&mut fx.app).dirty = true;
    updates(&mut fx.app, 3);
    check(&mut fx, "a game replaced under an old setup");
}
