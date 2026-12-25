//! Past games: the saved games listed with their flags and what can be replayed, and the way back.

mod common;
mod pages_fixture;

use std::path::Path;

use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, ScrollArea};
use common::*;
use optcg_app::{CloseReplayButton, Library, PastCell, PastList, Screen, UiCommand, style};
use pages_fixture::*;

/// A saved game of about 60 moves, as the board writes it, for tests to change and write again.
fn game_json() -> serde_json::Value {
    let scratch = TempDir::new("past-source");
    let source = replayed(&scratch.0);
    let file = files(&scratch.0).pop().expect("the game's file");
    drop(source);
    serde_json::from_str(&std::fs::read_to_string(file).expect("file")).expect("json")
}

fn write_game(dir: &Path, name: &str, json: &serde_json::Value) -> std::path::PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, json.to_string()).expect("the game is written");
    path
}

fn moves_of(json: &serde_json::Value) -> usize {
    json["saved"]["choices"].as_array().expect("choices").len()
}

/// A page of Past games, its playtests folder holding what `put` writes into it.
fn at_past(size: UVec2, put: impl FnOnce(&Path)) -> Fixture {
    let mut fx = fixture(size, 0);
    put(&fx.play_dir);
    go(&mut fx.app, Screen::PastGames);
    fx
}

/// The columns of a row of Past games: the date, the decks, the result, the moves, the flags and
/// where a copy came from, how far it replays, and the Replay button.
const DATE: usize = 0;
const DECKS: usize = 1;
const RESULT: usize = 2;
const MOVES: usize = 3;
const EXTRAS: usize = 4;
const WARNING: usize = 5;
const BUTTON: usize = 6;

/// One row of Past games: what each of its seven cells says (empty when it says nothing), and the
/// cells themselves, for where they lie.
struct Row {
    cells: Vec<String>,
    nodes: Vec<Entity>,
    replay_button: bool,
}

impl Row {
    /// Whether the row is a single line of words that spans the table.
    fn is_one_line(&self) -> bool {
        self.cells.len() == 1
    }
}

fn rows(app: &mut App) -> Vec<Row> {
    let mut q = app.world_mut().query::<(Entity, &PastCell)>();
    let mut found: Vec<(usize, usize, Entity)> = q.iter(app.world()).map(|(e, c)| (c.row, c.column, e)).collect();
    found.sort_by_key(|f| (f.0, f.1));
    let mut rows: Vec<Row> = Vec::new();
    for (row, _, cell) in found {
        if rows.len() <= row {
            rows.push(Row { cells: Vec::new(), nodes: Vec::new(), replay_button: false });
        }
        if app.world().get::<Button>(cell).is_some() {
            assert_eq!(words_under(app, cell), ["Replay"]);
            rows[row].replay_button = true;
        }
        let words = words_under(app, cell).join(" ");
        rows[row].cells.push(words);
        rows[row].nodes.push(cell);
    }
    rows
}

/// Checks that a row's date reads like "Sun 6 Dec 2026, 05:37". Which day and hour it is depends
/// on the time zone.
fn the_date(date: &str) {
    let parts: Vec<&str> = date.split([' ', ',', ':']).filter(|p| !p.is_empty()).collect();
    assert_eq!(parts.len(), 6, "{date}");
    assert!(parts[0].len() == 3 && parts[0].chars().all(char::is_alphabetic), "{date}");
    assert!(parts[1].parse::<u32>().is_ok_and(|d| (1..=31).contains(&d)), "{date}");
    assert!(parts[2].len() == 3 && parts[2].chars().all(char::is_alphabetic), "{date}");
    assert!(parts[3].parse::<u32>().is_ok_and(|y| y > 2000), "{date}");
    assert!(parts[4].len() == 2 && parts[4].parse::<u32>().is_ok_and(|h| h < 24), "{date}");
    assert!(parts[5].len() == 2 && parts[5].parse::<u32>().is_ok_and(|m| m < 60), "{date}");
}

#[test]
fn past_games_lists_each_game() {
    let base = game_json();
    let moves = moves_of(&base);
    let mut open = base.clone();
    open["started_unix"] = 3_000_000_003u64.into();
    open["result"] = serde_json::Value::Null;
    let mut copy = base.clone();
    copy["started_unix"] = 3_000_000_002u64.into();
    copy["result"] = serde_json::Value::Null;
    copy["flags"] = serde_json::json!([{"decision": 12, "turn": 2, "note": "odd"}]);
    copy["copied_from"] = serde_json::json!({"file": "old.json", "at": 12, "flag": true});
    let mut done = base.clone();
    done["started_unix"] = 3_000_000_001u64.into();
    done["result"] = "Player 1 won on turn 6".into();
    for size in [SMALL, LARGE] {
        let mut fx = at_past(size, |dir| {
            for (name, json) in [("a.json", &open), ("b.json", &copy), ("c.json", &done)] {
                write_game(dir, name, json);
            }
            std::fs::write(dir.join("bad.json"), "not json").expect("written");
            std::fs::write(dir.join("notes.txt"), "not a game").expect("written");
        });
        let app = &mut fx.app;
        let shown = rows(app);
        assert_eq!(shown.len(), 4, "{size}: a row for each .json file");
        let moves_said = format!("{moves} moves");
        for row in &shown[..3] {
            the_date(&row.cells[DATE]);
            assert_eq!(row.cells.len(), 7, "{size}");
            assert_eq!(row.cells[DECKS], "Buggy vs Rocks", "{size}: the names the page shows");
            assert_eq!(row.cells[MOVES], moves_said);
            assert!(row.replay_button, "a game that loads has a button");
        }
        assert_eq!(shown[0].cells[WARNING], "", "a game that replays whole has no warning");
        assert_eq!((shown[0].cells[RESULT].as_str(), shown[0].cells[EXTRAS].as_str()), ("Unfinished", ""));
        assert_eq!(shown[1].cells[EXTRAS], "1 flag · Flag copy of old.json at move 12");
        assert_eq!(shown[2].cells[RESULT], "Player 1 won on turn 6");
        assert!(shown[3].is_one_line());
        assert!(shown[3].cells[0].starts_with("bad.json: can't be read: "), "{}", shown[3].cells[0]);
        assert!(!shown[3].cells[0].contains("playtest file"), "the reason is said once: {}", shown[3].cells[0]);
        assert!(!shown[3].replay_button, "a file that won't load has no button");
        assert!(texts(app).contains(&"Past games".to_owned()), "the heading");
        assert!(texts(app).iter().all(|t| t != "No games yet."));
    }
}

#[test]
fn a_result_says_ai_and_a_single_move_is_not_moves() {
    let base = game_json();
    let mut won = base.clone();
    won["started_unix"] = 3_000_000_003u64.into();
    won["result"] = "You won: the bot's Life ran out.".into();
    let mut conceded = base.clone();
    conceded["started_unix"] = 3_000_000_002u64.into();
    conceded["result"] = "You won: the bot conceded.".into();
    let mut one = base.clone();
    one["started_unix"] = 3_000_000_001u64.into();
    one["saved"]["choices"].as_array_mut().expect("choices").truncate(1);
    let mut fx = at_past(SMALL, |dir| {
        for (name, json) in [("a.json", &won), ("b.json", &conceded), ("c.json", &one)] {
            write_game(dir, name, json);
        }
    });
    let shown = rows(&mut fx.app);
    assert_eq!(shown[0].cells[RESULT], "You won: the AI's Life ran out.");
    assert_eq!(shown[1].cells[RESULT], "You won: the AI conceded.");
    assert_eq!(shown[2].cells[MOVES], "1 move");
    let all = texts(&mut fx.app);
    assert!(all.iter().all(|t| !t.to_lowercase().contains("bot")), "no bot on the page: {all:?}");
    let on_disk = std::fs::read_to_string(fx.play_dir.join("a.json")).expect("the file");
    assert!(on_disk.contains("the bot's Life ran out"), "the saved file is not changed");
}

#[test]
fn rows_are_a_table() {
    let base = game_json();
    let mut whole = base.clone();
    whole["started_unix"] = 3_000_000_004u64.into();
    whole["result"] = serde_json::Value::Null;
    let mut short = base.clone();
    short["started_unix"] = 3_000_000_003u64.into();
    short["result"] = serde_json::Value::Null;
    short["flags"] = serde_json::json!([{"decision": 2, "turn": 1, "note": "a"}, {"decision": 3, "turn": 1, "note": "b"}]);
    short["copied_from"] = serde_json::json!({"file": "old.json", "at": 7, "flag": false});
    let line = short["log"].as_array().expect("log").len() / 2;
    let changed = format!("{} (changed)", short["log"][line].as_str().expect("line"));
    short["log"][line] = changed.into();
    let mut shorter = short.clone();
    shorter["started_unix"] = 3_000_000_002u64.into();
    shorter["copied_from"] = serde_json::Value::Null;
    shorter["flags"] = serde_json::json!([]);
    shorter["result"] = "You lost: you conceded.".into();
    shorter["log"][2] = format!("{} (changed)", shorter["log"][2].as_str().expect("line")).into();
    for size in [SMALL, LARGE] {
        let mut fx = at_past(size, |dir| {
            for (name, json) in [("a.json", &whole), ("b.json", &short), ("c.json", &shorter)] {
                write_game(dir, name, json);
            }
        });
        let app = &mut fx.app;
        let shown = rows(app);
        assert_eq!(shown.len(), 3);
        assert!(shown[1].cells[WARNING].starts_with("replays to move"), "{:?}", shown[1].cells);
        assert!(shown[2].cells[WARNING].starts_with("replays to move"), "{:?}", shown[2].cells);
        assert_eq!(shown[0].cells[WARNING], "");
        for column in [DATE, DECKS, RESULT, MOVES, EXTRAS, WARNING, BUTTON] {
            let xs: Vec<f32> = shown.iter().map(|r| rect(app, r.nodes[column]).min.x).collect();
            assert!(xs.iter().all(|x| (x - xs[0]).abs() < 0.5), "{size}: column {column} starts at one x: {xs:?}");
        }
        let (warning, button) = (rect(app, shown[1].nodes[WARNING]), rect(app, shown[1].nodes[BUTTON]));
        assert!(warning.max.x <= button.min.x + 0.5, "{size}: the warning has its own column before the button");
        assert!(shown.iter().all(|r| r.replay_button));
        let window = size.x as f32;
        assert!(button.max.x <= window, "{size}: the table fits the window");
    }
}

#[test]
fn a_played_on_copy_and_two_flags_read_plainly() {
    let mut json = game_json();
    json["result"] = serde_json::Value::Null;
    json["flags"] = serde_json::json!([
        {"decision": 2, "turn": 1, "note": "a"},
        {"decision": 3, "turn": 1, "note": "b"}
    ]);
    json["copied_from"] = serde_json::json!({"file": "old.json", "at": 7, "flag": false});
    let mut fx = at_past(SMALL, |dir| {
        write_game(dir, "a.json", &json);
    });
    let shown = rows(&mut fx.app);
    assert_eq!(shown[0].cells[EXTRAS], "2 flags · Played on from old.json at move 7");
}

#[test]
fn past_games_say_what_cant_be_replayed() {
    let base = game_json();
    let mut wont_deal = base.clone();
    wont_deal["started_unix"] = 3_000_000_002u64.into();
    wont_deal["saved"]["decks"][1] = "not a deck".into();
    let mut short = base.clone();
    short["started_unix"] = 3_000_000_001u64.into();
    let line = short["log"].as_array().expect("log").len() / 2;
    let changed = format!("{} (changed)", short["log"][line].as_str().expect("line"));
    short["log"][line] = changed.into();
    let mut path = std::path::PathBuf::new();
    let mut fx = at_past(SMALL, |dir| {
        write_game(dir, "a.json", &wont_deal);
        path = write_game(dir, "b.json", &short);
    });
    let app = &mut fx.app;
    let shown = rows(app);
    the_date(&shown[0].cells[DATE]);
    assert!(shown[0].cells[WARNING].starts_with("can't be replayed: the deck of seat 1: "), "{:?}", shown[0].cells);
    assert!(!shown[0].replay_button, "a game that won't deal has no button");
    let reaches = optcg_play::replay::past_game(&path, &app.world().resource::<Library>().db).read.expect("reads").fits.expect("deals");
    assert!(reaches < moves_of(&short), "the changed line stops the replay early");
    assert_eq!(shown[1].cells[WARNING], format!("replays to move {reaches}"));
    assert!(shown[1].replay_button);
    assert_eq!(color_of(app, &format!("replays to move {reaches}")), [style::WARNING], "in the warning color");
}

#[test]
fn replay_opens_from_past_games() {
    for size in [SMALL, LARGE] {
        let mut fx = at_past(size, |dir| {
            write_game(dir, "a.json", &game_json());
        });
        let app = &mut fx.app;
        press_button(app, "Replay");
        assert_eq!(screen(app), Screen::Playing, "{size}");
        assert!(play(app).replaying());
        assert_eq!(play(app).replay.as_ref().expect("a replay").at, 0);
    }
}

#[test]
fn a_changed_file_is_checked_again() {
    let whole = game_json();
    let mut short = whole.clone();
    short["saved"]["choices"].as_array_mut().expect("choices").truncate(30);
    let mut fx = at_past(SMALL, |dir| {
        write_game(dir, "a.json", &short);
    });
    let app = &mut fx.app;
    assert_eq!(rows(app)[0].cells[MOVES], "30 moves");

    press_button(app, "Replay");
    assert!(play(app).replaying());
    write_game(&fx.play_dir, "a.json", &whole);
    send(app, UiCommand::CloseReplay);
    updates(app, 3);
    assert_eq!(screen(app), Screen::PastGames, "a closed replay leads back to the list");
    assert_eq!(rows(app)[0].cells[MOVES], format!("{} moves", moves_of(&whole)));
}

#[test]
fn back_and_esc_lead_to_play_vs_ai() {
    for size in [SMALL, LARGE] {
        for by_key in [false, true] {
            let mut fx = at_past(size, |dir| {
                write_game(dir, "a.json", &game_json());
            });
            let app = &mut fx.app;
            if by_key {
                key(app, KeyCode::Escape);
            } else {
                press_button(app, "Back");
            }
            assert_eq!(screen(app), Screen::VsAi, "{size}");
        }
    }
}

#[test]
fn no_games_says_so() {
    let mut fx = at_past(SMALL, |_| {});
    assert!(texts(&mut fx.app).contains(&"No games yet.".to_owned()));
    assert_eq!(count::<PastList>(&mut fx.app), 0);
    press_button(&mut fx.app, "Back");
    assert_eq!(screen(&fx.app), Screen::VsAi);
}

#[test]
fn a_closed_replay_leads_back_to_the_list_where_it_was() {
    for size in [SMALL, LARGE] {
        let base = game_json();
        let mut fx = at_past(size, |dir| {
            for i in 0..40u64 {
                let mut json = base.clone();
                json["started_unix"] = (3_000_000_000 + i).into();
                write_game(dir, &format!("g{i:02}.json"), &json);
            }
        });
        let app = &mut fx.app;
        let area = {
            let mut q = app.world_mut().query_filtered::<Entity, With<ScrollArea>>();
            q.iter(app.world()).next().expect("the list scrolls")
        };
        let (view, content) = {
            let c = app.world().get::<ComputedNode>(area).expect("laid out");
            (c.size().y, c.content_size().y)
        };
        assert!(content > view * 1.5, "{size}: forty games overflow the page: {content} in {view}");
        app.world_mut().get_mut::<ScrollPosition>(area).expect("a position").y = 300.0;
        updates(app, 4);
        let view_rect = rect(app, area);
        let mut q = app.world_mut().query_filtered::<(Entity, &Children), With<Button>>();
        let found: Vec<(Entity, Vec<Entity>)> = q.iter(app.world()).map(|(e, c)| (e, c.to_vec())).collect();
        let replay = found
            .into_iter()
            .find(|(e, children)| {
                let r = rect(app, *e);
                children.iter().any(|&c| app.world().get::<Text>(c).is_some_and(|t| t.0 == "Replay")) && r.min.y > view_rect.min.y + 20.0 && r.max.y < view_rect.max.y - 20.0
            })
            .expect("a Replay button in view")
            .0;
        press(app, replay);
        assert_eq!(screen(app), Screen::Playing, "{size}");
        let close = {
            let mut q = app.world_mut().query_filtered::<Entity, With<CloseReplayButton>>();
            q.iter(app.world()).next().expect("the replay's Close")
        };
        app.world_mut().trigger(Activate { entity: close });
        updates(app, 5);
        assert_eq!(screen(app), Screen::PastGames, "{size}: Close leads back to the list");
        let area = {
            let mut q = app.world_mut().query_filtered::<Entity, With<ScrollArea>>();
            q.iter(app.world()).next().expect("the list scrolls")
        };
        let at = app.world().get::<ScrollPosition>(area).expect("a position").y;
        assert!((at - 300.0).abs() < 1.0, "{size}: the list is where it was: {at}");

        // From Play vs AI, a visit starts at the top again.
        go(app, Screen::VsAi);
        press_button(app, "Past games");
        assert_eq!(screen(app), Screen::PastGames);
        let area = {
            let mut q = app.world_mut().query_filtered::<Entity, With<ScrollArea>>();
            q.iter(app.world()).next().expect("the list scrolls")
        };
        assert!(app.world().get::<ScrollPosition>(area).expect("a position").y < 1.0, "{size}");
    }
}
