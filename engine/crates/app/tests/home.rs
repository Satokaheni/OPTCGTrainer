//! The start page: three large buttons in the middle of the window, and one line when a deck has
//! unsaved work. Clicks are the mouse's, at a place on the screen.

mod common;
mod pages_fixture;

use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use common::*;
use optcg_app::{HomeButton, HomeChoice, Screen, StartNotice};
use pages_fixture::*;

/// The three buttons left to right, with their choice and the rectangle each lies in.
fn tiles(app: &mut App) -> Vec<(HomeChoice, Entity, Rect)> {
    let mut query = app.world_mut().query::<(Entity, &HomeButton)>();
    let found: Vec<(Entity, HomeChoice)> = query.iter(app.world()).map(|(e, b)| (e, b.0)).collect();
    let mut all: Vec<(HomeChoice, Entity, Rect)> = found.into_iter().map(|(e, c)| (c, e, rect(app, e))).collect();
    all.sort_by(|a, b| a.2.min.x.total_cmp(&b.2.min.x));
    all
}

#[test]
fn three_equal_buttons_in_the_middle() {
    for size in [SMALL, LARGE] {
        let mut fx = fixture(size, 0);
        let all = tiles(&mut fx.app);
        let order: Vec<HomeChoice> = all.iter().map(|t| t.0).collect();
        assert_eq!(order, [HomeChoice::DeckBuilder, HomeChoice::Play, HomeChoice::VsAi], "{size}");
        let first = all[0].2;
        for (_, _, r) in &all {
            assert_eq!(r.size(), first.size(), "{size}: one size");
            assert!((r.min.y - first.min.y).abs() < 0.5, "{size}: one top");
        }
        let middle = (all[0].2.min.x + all[2].2.max.x) / 2.0;
        assert!((middle - size.x as f32 / 2.0).abs() <= 1.0, "{size}: the row's middle is the window's: {middle}");
        let (top, bottom) = (first.min.y, first.max.y);
        assert!(top > 0.0 && bottom < size.y as f32, "{size}: inside the window");
        let names: Vec<String> = all.iter().map(|t| words_under(&fx.app, t.1)[0].clone()).collect();
        assert_eq!(names, ["Deck Builder", "Play", "Play vs AI"], "{size}");
        assert!(first.width() >= 280.0, "{size}: large: {first:?}");
    }
}

#[test]
fn play_is_grey_and_does_nothing() {
    for size in [SMALL, LARGE] {
        let mut fx = fixture(size, 0);
        let app = &mut fx.app;
        let play = tiles(app)[1].1;
        let words = words_under(app, play);
        assert!(words.contains(&"Coming later".to_owned()), "{words:?}");
        assert!(color_of(app, "Play").iter().all(|c| *c == optcg_app::style::MUTED), "its name is grey");
        assert!(app.world().get::<bevy::ui_widgets::Button>(play).is_none(), "it is no button");
        let at = rect(app, play).center();
        click_at(app, at);
        updates(app, 4);
        assert_eq!(screen(app), Screen::Start, "{size}: a click leaves the page where it is");
        assert_eq!(texts(app).iter().filter(|t| t.as_str() == "Coming later").count(), 1);
    }
}

#[test]
fn the_other_two_lead_to_their_pages() {
    for size in [SMALL, LARGE] {
        let mut fx = fixture(size, 0);
        let app = &mut fx.app;
        for (which, page) in [(0, Screen::Decks), (2, Screen::VsAi)] {
            for by_key in [false, true] {
                let tile = tiles(app)[which].1;
                press(app, tile);
                assert_eq!(screen(app), page, "{size}");
                if by_key {
                    key(app, KeyCode::Escape);
                } else {
                    press_button(app, "Back");
                }
                assert_eq!(screen(app), Screen::Start, "{size}: Back{} leads back here", if by_key { " by Esc" } else { "" });
            }
        }
    }
}

#[test]
fn esc_on_the_start_page_goes_nowhere() {
    let mut fx = fixture(SMALL, 0);
    key(&mut fx.app, KeyCode::Escape);
    assert_eq!(screen(&fx.app), Screen::Start);
}

#[test]
fn nothing_else_is_on_the_page() {
    for size in [SMALL, LARGE] {
        let mut fx = fixture(size, 0);
        let mut shown = texts(&mut fx.app);
        shown.sort();
        let mut want: Vec<String> = [
            "Deck Builder",
            "Build a new deck or edit one.",
            "Play",
            "Against other people.",
            "Coming later",
            "Play vs AI",
            "Play a game against the AI.",
        ]
        .map(String::from)
        .into();
        want.sort();
        assert_eq!(shown, want, "{size}");
    }
}

#[test]
fn unsaved_work_is_one_line() {
    let bytes = {
        let mut fx = fixture(SMALL, 0);
        let app = &mut fx.app;
        go(app, Screen::Decks);
        optcg_app_new_deck_with_work(app);
        std::fs::read(unsaved_files(&fx.root).first().expect("the unsaved file")).expect("readable")
    };
    for size in [SMALL, LARGE] {
        let mut fx = fixture(size, 0);
        assert!(texts(&mut fx.app).iter().all(|t| !t.contains("unsaved")), "no line without work");
        assert!(button(&mut fx.app, "Open it").is_none());
        let dir = fx.root.join("decks/mine/.unsaved");
        std::fs::create_dir_all(&dir).expect("the folder");
        std::fs::write(dir.join("4242-1700000000000-1"), &bytes).expect("left by an earlier run");
        go(&mut fx.app, Screen::Decks);
        go(&mut fx.app, Screen::Start);
        let line = texts(&mut fx.app);
        assert!(line.contains(&"1 deck has unsaved work".to_owned()), "{line:?}");
        press_button(&mut fx.app, "Open it");
        assert_eq!(screen(&fx.app), Screen::Decks, "{size}: it goes to the deck builder");
        assert_eq!(app_draft(&fx.app).name, "New deck", "{size}: with the work open");
        assert!(!app_draft(&fx.app).saved, "{size}: still unsaved work");
    }
}

#[test]
fn a_failed_start_shows_on_the_page_it_was_given_on() {
    let mut fx = fixture(SMALL, 0);
    let app = &mut fx.app;
    send(app, optcg_app::UiCommand::Continue(std::path::Path::new("no-such-game.json").to_owned()));
    updates(app, 4);
    let why = app.world().resource::<StartNotice>().0.clone().expect("a reason");
    assert_eq!(screen(app), Screen::Start);
    assert!(texts(app).contains(&why), "the page shows it: {:?}", texts(app));
}

fn app_draft(app: &App) -> optcg_app::DeckDraft {
    app.world().resource::<optcg_app::DeckDraft>().clone()
}

fn unsaved_files(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut found: Vec<std::path::PathBuf> = std::fs::read_dir(root.join("decks/mine/.unsaved"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_none_or(|e| e != "lock"))
        .collect();
    found.sort();
    found
}

/// A new deck with a Leader, which the builder keeps in an unsaved file.
fn optcg_app_new_deck_with_work(app: &mut App) {
    press_button(app, "New deck");
    let leader = app.world().resource::<optcg_app::Library>().db.idx("OP09-042").expect("a Leader");
    app.world_mut().write_message(optcg_app::DeckCommand::SetLeader(leader));
    updates(app, 4);
}
