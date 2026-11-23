use std::fmt::Write;
use std::fs;
use std::sync::Arc;

use optcg_cards::repo_path;

use optcg_cards::testing::real_db;
use optcg_cards::{CardDb, load_deck};
use optcg_core::bot::{RandomBot, play_out};
use optcg_core::save::{ReplayError, SavedGame};
use optcg_core::{Game, Seat, ZoneKind};

fn deck_texts() -> [String; 2] {
    let read = |f: &str| fs::read_to_string(repo_path(f)).expect("deck file reads");
    [read("decks/rocks.txt"), read("decks/buggy_user.txt")]
}

fn seat_of(seed: u64) -> Seat {
    if seed.is_multiple_of(2) {
        Seat::P0
    } else {
        Seat::P1
    }
}

/// Plays a bot game built straight from `Game::new`, not from the record, and returns the record
/// of it with the live game.
fn played(db: &Arc<CardDb>, seed: u64) -> (SavedGame, Game) {
    let first = seat_of(seed);
    let decks = ["decks/rocks.txt", "decks/buggy_user.txt"]
        .map(|f| load_deck(&repo_path(f), db).expect("deck loads"));
    let mut game = Game::new(db.clone(), decks, first, seed).expect("Rocks and Buggy play");
    let mut saved = SavedGame::new(db, deck_texts(), first, seed);
    assert!(play_out(
        &mut game,
        &mut RandomBot::pair(seed),
        1500,
        &mut saved.choices
    ));
    (saved, game)
}

/// Everything a game holds that its public API shows, hidden cards included.
fn snapshot(g: &Game) -> String {
    let mut out = String::new();
    for seat in Seat::BOTH {
        for z in ZoneKind::ALL {
            for (uid, card) in g.zone(seat, z) {
                writeln!(out, "{seat:?} {z:?} {uid} {card:?} {:?}", g.card(uid)).unwrap();
            }
        }
        writeln!(
            out,
            "{seat:?} don {:?} view {:?}",
            g.don(seat),
            g.view(seat)
        )
        .unwrap();
    }
    writeln!(
        out,
        "turn {} {:?} {:?} {:?} {:?} rng {:?}",
        g.turn(),
        g.turn_player(),
        g.phase(),
        g.outcome(),
        g.decision(),
        g.rng()
    )
    .unwrap();
    out
}

#[test]
fn saved_game_replays_identically() {
    let db = real_db();
    for seed in [1, 2, 3, 40, 41] {
        let (saved, live) = played(&db, seed);
        assert!(live.outcome().is_some());
        let again = saved.replay(db.clone()).expect("the record replays");
        assert_eq!(snapshot(&live), snapshot(&again), "seed {seed}");
    }
}

#[test]
fn saved_game_survives_json() {
    let db = real_db();
    let (saved, live) = played(&db, 8);
    let json = serde_json::to_string(&saved).expect("serialises");
    let back: SavedGame = serde_json::from_str(&json).expect("parses");
    assert_eq!(back, saved);
    assert_eq!(
        snapshot(&back.replay(db).expect("replays")),
        snapshot(&live)
    );
}

#[test]
fn replay_keeps_deck_order_life_and_draw_order() {
    let db = real_db();
    let decks = ["decks/rocks.txt", "decks/buggy_user.txt"]
        .map(|f| load_deck(&repo_path(f), &db).expect("deck loads"));
    let mut saved = SavedGame::new(&db, deck_texts(), Seat::P1, 77);
    let mut dealt = Game::new(db.clone(), decks, Seat::P1, 77).expect("plays");
    let zones = [ZoneKind::Deck, ZoneKind::Hand, ZoneKind::Life];
    let start = saved.replay(db.clone()).expect("an empty record starts");
    for seat in Seat::BOTH {
        for z in zones {
            assert_eq!(start.zone(seat, z), dealt.zone(seat, z), "{seat:?} {z:?}");
        }
    }
    play_out(&mut dealt, &mut RandomBot::pair(77), 60, &mut saved.choices);
    assert_eq!(saved.choices.len(), 60);
    let again = saved.replay(db.clone()).expect("replays");
    for seat in Seat::BOTH {
        for z in zones {
            assert_eq!(dealt.zone(seat, z), again.zone(seat, z), "{seat:?} {z:?}");
        }
    }
}

#[test]
fn replay_refuses_other_cards_version() {
    let db = real_db();
    let (mut saved, _) = played(&db, 2);
    assert_eq!(saved.cards_version, db.version());
    saved.cards_version = "0000000000000000".into();
    match saved.replay(db) {
        Err(ReplayError::VersionMismatch { saved, current }) => {
            assert_eq!(saved, "0000000000000000");
            assert_ne!(saved, current);
        }
        other => panic!("expected a version mismatch, got {:?}", other.map(|_| ())),
    }
}

#[test]
fn replay_refuses_another_engine_version() {
    let db = real_db();
    let (mut saved, _) = played(&db, 2);
    assert_eq!(saved.engine_version, env!("CARGO_PKG_VERSION"));
    saved.engine_version = "0.0.0-other".into();
    match saved.replay(db) {
        Err(ReplayError::EngineVersion { saved, current }) => {
            assert_eq!(saved, "0.0.0-other");
            assert_eq!(current, env!("CARGO_PKG_VERSION"));
        }
        other => panic!("expected an engine version mismatch, got {:?}", other.map(|_| ())),
    }
}

#[test]
fn replay_names_the_step_of_a_choice_that_isnt_an_option() {
    let db = real_db();
    let (mut saved, _) = played(&db, 4);
    saved.choices[3] = 99_999;
    assert!(matches!(
        saved.replay(db),
        Err(ReplayError::BadChoice {
            step: 3,
            choice: 99_999,
            ..
        })
    ));
}

#[test]
fn replay_refuses_choices_after_the_game_ended() {
    let db = real_db();
    let (mut saved, _) = played(&db, 6);
    let n = saved.choices.len();
    saved.choices.push(0);
    assert!(matches!(
        saved.replay(db),
        Err(ReplayError::BadChoice { step, options: 0, .. }) if step == n
    ));
}

#[test]
fn replay_reports_a_bad_deck() {
    let db = real_db();
    let mut saved = SavedGame::new(&db, deck_texts(), Seat::P0, 1);
    saved.decks[1] = "1xNOT-A-CARD\n".into();
    assert!(matches!(
        saved.replay(db),
        Err(ReplayError::Deck { seat: 1, .. })
    ));
}
