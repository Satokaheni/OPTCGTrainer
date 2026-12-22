//! The dropdowns of Play vs AI, by the pointer and the keys, at both window sizes.

mod common;
mod pages_fixture;

use bevy::prelude::*;
use bevy::ui_widgets::{Button, ScrollArea};
use common::*;
use optcg_app::{Dropdown, DropdownList, DropdownRow, Library, OpenDropdown, Screen, Whose, style};
use pages_fixture::*;

fn at_vs(size: UVec2, more: usize) -> Fixture {
    let mut fx = fixture(size, more);
    go(&mut fx.app, Screen::VsAi);
    fx
}

fn closed(app: &mut App, side: Whose) -> Entity {
    let mut q = app.world_mut().query::<(Entity, &Dropdown)>();
    q.iter(app.world()).find(|(_, d)| d.0 == side).map(|(e, _)| e).expect("a dropdown")
}

/// A click on the closed dropdown of `side`.
fn toggle(app: &mut App, side: Whose) {
    let e = closed(app, side);
    press(app, e);
}

fn list(app: &mut App, side: Whose) -> Option<Entity> {
    let mut q = app.world_mut().query::<(Entity, &DropdownList)>();
    q.iter(app.world()).find(|(_, d)| d.0 == side).map(|(e, _)| e)
}

fn open_side(app: &App) -> Option<Whose> {
    app.world().resource::<OpenDropdown>().0
}

/// What the closed dropdown shows.
fn label(app: &mut App, side: Whose) -> String {
    let e = closed(app, side);
    row_name(app, e)
}

/// The rows of an open list, in order: the row, its first words, and whether it can be chosen.
fn rows(app: &mut App, side: Whose) -> Vec<(Entity, String, bool)> {
    let mut q = app.world_mut().query::<(Entity, &DropdownRow)>();
    let mut found: Vec<(usize, Entity)> = q.iter(app.world()).filter(|(_, r)| r.side == side).map(|(e, r)| (r.entry, e)).collect();
    found.sort_by_key(|f| f.0);
    found
        .into_iter()
        .map(|(_, e)| (e, row_name(app, e), app.world().get::<Button>(e).is_some()))
        .collect()
}

fn area_of(app: &mut App, side: Whose) -> Entity {
    let list = list(app, side).expect("an open list");
    let mut q = app.world_mut().query_filtered::<Entity, With<ScrollArea>>();
    q.iter(app.world()).find(|&e| is_under(app, e, list)).expect("the list's scrolling part")
}

#[test]
fn a_click_opens_one_and_closes_the_other() {
    for size in [SMALL, LARGE] {
        let mut fx = at_vs(size, 0);
        let app = &mut fx.app;
        assert_eq!(open_side(app), None);
        assert!(list(app, Whose::Mine).is_none() && list(app, Whose::Bots).is_none(), "{size}: both closed");
        let mine = closed(app, Whose::Mine);
        press(app, mine);
        assert_eq!(open_side(app), Some(Whose::Mine), "{size}");
        assert!(list(app, Whose::Mine).is_some() && list(app, Whose::Bots).is_none());
        let bots = closed(app, Whose::Bots);
        press(app, bots);
        assert_eq!(open_side(app), Some(Whose::Bots), "{size}: the click on the other opens it");
        assert!(list(app, Whose::Mine).is_none(), "{size}: and closes the first");
        assert!(list(app, Whose::Bots).is_some());
        let bots = closed(app, Whose::Bots);
        press(app, bots);
        assert_eq!(open_side(app), None, "{size}: a click on the open one closes it");
        assert_eq!(count::<DropdownList>(app), 0);
    }
}

#[test]
fn a_click_elsewhere_or_esc_closes_it() {
    for size in [SMALL, LARGE] {
        let mut fx = at_vs(size, 0);
        let app = &mut fx.app;
        let mine = closed(app, Whose::Mine);
        press(app, mine);
        assert_eq!(open_side(app), Some(Whose::Mine));
        click_at(app, Vec2::new(size.x as f32 - 24.0, size.y as f32 - 24.0));
        updates(app, 3);
        assert_eq!(open_side(app), None, "{size}: a click on an empty place closes it");
        assert_eq!(screen(app), Screen::VsAi, "{size}: and stays on the page");

        let bots = closed(app, Whose::Bots);
        press(app, bots);
        assert_eq!(open_side(app), Some(Whose::Bots));
        key(app, bevy::input::keyboard::KeyCode::Escape);
        assert_eq!(open_side(app), None, "{size}: Esc closes it");
        assert_eq!(screen(app), Screen::VsAi, "{size}: Esc with a list open doesn't leave the page");
        key(app, bevy::input::keyboard::KeyCode::Escape);
        assert_eq!(screen(app), Screen::Start, "{size}: the next Esc does");
    }
}

fn refuse(app: &mut App, name: &str, why: &str) {
    let mut library = app.world_mut().resource_mut::<Library>();
    let deck = library.decks.iter_mut().find(|d| d.file.name == name && d.origin == optcg_play::decks::Origin::Mine).expect("a deck of mine");
    deck.refusal = Some(why.to_owned());
}

#[test]
fn arrows_move_enter_chooses() {
    use bevy::input::keyboard::KeyCode;
    for size in [SMALL, LARGE] {
        let mut fx = at_vs(size, 4);
        refuse(&mut fx.app, "Deck 01", "2 of 9 different cards can't be played yet");
        updates(&mut fx.app, 3);
        let app = &mut fx.app;
        toggle(app, Whose::Mine);
        let shown = rows(app, Whose::Mine);
        let names: Vec<&str> = shown.iter().map(|r| r.1.as_str()).collect();
        assert!(names.contains(&"Deck 01"), "the greyed deck is listed: {names:?}");
        let can: Vec<String> = shown.iter().filter(|r| r.2).map(|r| r.1.clone()).collect();
        assert!(!can.contains(&"Deck 01".to_owned()), "but is no stop: {can:?}");
        assert_eq!(can.last().map(String::as_str), Some("Random"));
        let start = can.iter().position(|n| n == "Blackbeard").expect("the list opens on the chosen deck");
        let after = |app: &mut App, side: Whose, downs: usize, ups: usize| {
            toggle(app, side);
            for _ in 0..downs {
                key(app, KeyCode::ArrowDown);
            }
            for _ in 0..ups {
                key(app, KeyCode::ArrowUp);
            }
            key(app, KeyCode::Enter);
            assert_eq!(open_side(app), None, "Enter closes the list");
            label(app, side)
        };
        key(app, KeyCode::Escape);
        assert_eq!(after(app, Whose::Mine, 0, 0), can[start], "{size}: Enter at once keeps the chosen deck");
        assert_eq!(after(app, Whose::Mine, 1, 0), can[start + 1], "{size}: one stop down");
        assert_eq!(after(app, Whose::Mine, 3, 0), can[start + 4], "{size}: three more, over the greyed deck");
        assert_eq!(after(app, Whose::Mine, 0, 2), can[start + 2], "{size}: two stops up");
        assert_eq!(after(app, Whose::Mine, 40, 0), "Random", "{size}: the last stop is Random: the keys don't wrap");
        assert_eq!(after(app, Whose::Mine, 0, 40), can[0], "{size}: the first stop is the first deck that can be played");
    }
}

#[test]
fn a_deck_that_cant_be_played_says_why_and_cant_be_chosen() {
    for size in [SMALL, LARGE] {
        let mut fx = at_vs(size, 0);
        let why = "2 of 9 different cards can't be played yet";
        refuse(&mut fx.app, "Blackbeard", why);
        updates(&mut fx.app, 3);
        let app = &mut fx.app;
        let before = label(app, Whose::Mine);
        toggle(app, Whose::Mine);
        let shown = rows(app, Whose::Mine);
        let (row, _, enabled) = shown.iter().find(|r| r.1 == "Blackbeard").expect("it is listed").clone();
        assert!(!enabled, "{size}: it is no button");
        assert!(words_under(app, row).contains(&why.to_owned()), "{size}: its reason is on its row");
        assert!(color_of(app, why).iter().all(|c| *c == style::WARNING), "{size}: in the warning color");
        let name = {
            let mut q = app.world_mut().query::<(Entity, &Text, &TextColor)>();
            let found: Vec<(Entity, Color)> = q.iter(app.world()).filter(|(_, t, _)| t.0 == "Blackbeard").map(|(e, _, c)| (e, c.0)).collect();
            found.into_iter().find(|(e, _)| is_under(app, *e, row)).expect("its name on its row").1
        };
        assert_eq!(name, style::MUTED, "{size}: and its name is grey");
        let at = reachable(app, row).expect("the mouse reaches the greyed row");
        click_at(app, at);
        updates(app, 3);
        assert_eq!(open_side(app), Some(Whose::Mine), "{size}: a click on it leaves the list open");
        key(app, bevy::input::keyboard::KeyCode::Escape);
        assert_eq!(label(app, Whose::Mine), before, "{size}: and nothing else is chosen in its place");
    }
}

#[test]
fn a_click_on_a_row_chooses_its_deck() {
    for size in [SMALL, LARGE] {
        let mut fx = at_vs(size, 0);
        let app = &mut fx.app;
        toggle(app, Whose::Bots);
        let row = rows(app, Whose::Bots).into_iter().find(|r| r.1 == "Buggy").expect("the AI's Buggy").0;
        let area = area_of(app, Whose::Bots);
        let (view, at) = (rect(app, area), rect(app, row));
        if at.max.y > view.max.y {
            app.world_mut().get_mut::<ScrollPosition>(area).expect("a position").y += at.max.y - view.max.y + 8.0;
            updates(app, 3);
        }
        press(app, row);
        assert_eq!(open_side(app), None, "{size}");
        assert_eq!(label(app, Whose::Bots), "Buggy", "{size}");
    }
}

#[test]
fn sixty_decks_stay_in_the_window() {
    for size in [SMALL, LARGE] {
        let mut fx = at_vs(size, 58);
        let app = &mut fx.app;
        assert_eq!(app.world().resource::<Library>().decks.iter().filter(|d| d.origin == optcg_play::decks::Origin::Mine).count(), 60);
        let window = Rect::from_corners(Vec2::ZERO, size.as_vec2());
        for side in [Whose::Mine, Whose::Bots] {
            toggle(app, side);
            updates(app, 12);
            let (button, list) = (closed(app, side), list(app, side).expect("open"));
            let (button, list_rect) = (rect(app, button), rect(app, list));
            assert!(
                list_rect.min.x >= window.min.x && list_rect.max.x <= window.max.x && list_rect.min.y >= window.min.y && list_rect.max.y <= window.max.y,
                "{size} {side:?}: the open list lies inside the window: {list_rect:?}"
            );
            assert!(list_rect.intersect(button).is_empty() || list_rect.intersect(button).size().y < 0.5, "{size} {side:?}: it doesn't cover its button: {list_rect:?} over {button:?}");
            let area = area_of(app, side);
            let node = app.world().get::<Node>(area).expect("a node");
            assert_eq!(node.overflow.y, bevy::ui::OverflowAxis::Scroll, "{size} {side:?}: it scrolls");
            let (view, content) = {
                let c = app.world().get::<ComputedNode>(area).expect("laid out");
                (c.size().y * c.inverse_scale_factor, c.content_size().y * c.inverse_scale_factor)
            };
            if side == Whose::Mine {
                assert!(content > view * 3.0, "{size} {side:?}: sixty decks overflow: {content} in {view}");
            }

            // The last row can be clicked: scroll to the end, then click it.
            app.world_mut().get_mut::<ScrollPosition>(area).expect("a position").y = content;
            updates(app, 3);
            let last = rows(app, side).pop().expect("rows");
            assert_eq!(last.1, "Random", "{size} {side:?}: the last row is Random");
            press(app, last.0);
            assert_eq!(open_side(app), None, "{size} {side:?}: its click chose it");
            assert_eq!(label(app, side), "Random");
        }
    }
}

#[test]
fn the_list_opens_with_the_chosen_deck_in_view() {
    use bevy::input::keyboard::KeyCode;
    for size in [SMALL, LARGE] {
        let mut fx = at_vs(size, 58);
        let app = &mut fx.app;
        toggle(app, Whose::Mine);
        for _ in 0..45 {
            key(app, KeyCode::ArrowDown);
        }
        key(app, KeyCode::Enter);
        let chosen = label(app, Whose::Mine);
        assert!(chosen.starts_with("Deck "), "{chosen}");
        toggle(app, Whose::Mine);
        updates(app, 8);
        let area = area_of(app, Whose::Mine);
        let area_rect = rect(app, area);
        let row = rows(app, Whose::Mine).into_iter().find(|r| r.1 == chosen).expect("the chosen deck's row").0;
        let row_rect = rect(app, row);
        assert!(
            row_rect.min.y >= area_rect.min.y - 0.5 && row_rect.max.y <= area_rect.max.y + 0.5,
            "{size}: {chosen} is in view: row {row_rect:?}, list {area_rect:?}"
        );
    }
}

#[test]
fn the_lists_never_hold_the_ais_training_decks_on_my_side() {
    let mut fx = at_vs(SMALL, 0);
    let app = &mut fx.app;
    toggle(app, Whose::Mine);
    let mine: Vec<String> = rows(app, Whose::Mine).into_iter().map(|r| r.1).collect();
    assert_eq!(mine, ["Blackbeard", "Buggy", "Random"]);
    toggle(app, Whose::Bots);
    let bots: Vec<String> = rows(app, Whose::Bots).into_iter().map(|r| r.1).collect();
    assert_eq!(bots, ["Buggy", "Rocks", "Random"], "the AI's two decks read plainly, then Random: none of mine, no Luffy or Robin");
    let words = texts(app);
    assert!(words.iter().all(|t| t != "Your decks" && t != "Yours"), "no heading, no tag: {words:?}");
}
