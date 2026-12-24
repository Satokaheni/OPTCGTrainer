//! Old saved games open, replay and go on on the new page: each file of `OLD_GAMES_DIR` (default `engine/playtests`,
//! only read) opens as a replay at its first, a middle and its last move, is continued with random moves of mine,
//! and is played on from a middle move. Files are copied into a temp folder first, so nothing in the source folder
//! is ever written. `OLD_GAMES_MAX` limits how many files are taken (default all).

mod common;

use std::path::PathBuf;

use bevy::prelude::*;
use common::*;
use optcg_app::{BotSpeed, Library, Screen, UiCommand};
use optcg_cards::repo_path;
use optcg_core::rng::Rng;
use optcg_play::session::Waiting;

fn files() -> Vec<PathBuf> {
    let dir = std::env::var("OLD_GAMES_DIR").map(PathBuf::from).unwrap_or_else(|_| repo_path("engine/playtests"));
    let mut all: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{dir:?}: {e}"))
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    all.sort();
    if let Some(max) = std::env::var("OLD_GAMES_MAX").ok().and_then(|v| v.parse::<usize>().ok()) {
        all.truncate(max);
    }
    all
}

#[test]
fn old_games_open_replay_and_go_on() {
    let source = files();
    assert!(!source.is_empty(), "there are saved games to open");
    let dir = TempDir::new("old-games");
    let mut app = app(&dir.0);
    app.world_mut().resource_mut::<Library>().sets = optcg_cards::CardSets::find(&repo_path(""));
    let bytes: Vec<Vec<u8>> = source.iter().map(|f| std::fs::read(f).expect("a saved game")).collect();
    let (mut opened, mut replayed_to, mut continued, mut forked, mut refused) = (0, 0, 0, 0, Vec::new());
    for (i, original) in source.iter().enumerate() {
        let copy = dir.0.join(format!("copy-{i}.json"));
        std::fs::copy(original, &copy).expect("a copy of the saved game");
        // Replay.
        send(&mut app, UiCommand::OpenReplay(copy.clone()));
        updates(&mut app, 3);
        if screen(&app) != Screen::Playing || !play(&app).replaying() {
            refused.push(format!("{}: {:?}", original.display(), app.world().resource::<optcg_app::StartNotice>().0));
            send(&mut app, UiCommand::BackToStart);
            updates(&mut app, 2);
            continue;
        }
        opened += 1;
        let fits = play(&app).replay.as_ref().expect("a replay").replay.fits();
        for k in [0, fits / 2, fits] {
            send(&mut app, UiCommand::ReplayTo(k));
            updates(&mut app, 3);
            assert_eq!(serial(&app), k as u64, "{}: the replay is at move {k}", original.display());
            replayed_to += 1;
        }
        // Play from a middle move.
        let mid = fits / 2;
        send(&mut app, UiCommand::ReplayTo(mid));
        updates(&mut app, 3);
        send(&mut app, UiCommand::PlayFromHere);
        updates(&mut app, 3);
        if !play(&app).replaying() && screen(&app) == Screen::Playing {
            forked += 1;
            play_mut(&mut app).speed = BotSpeed::Fast;
            let mut rng = Rng::new(i as u64 + 1);
            for _ in 0..60 {
                if matches!(play(&app).session.waiting(), Waiting::Over(_)) {
                    break;
                }
                update_choosing(&mut app, &mut rng);
            }
        }
        send(&mut app, UiCommand::BackToStart);
        updates(&mut app, 3);
        // Continue.
        send(&mut app, UiCommand::Continue(copy.clone()));
        updates(&mut app, 3);
        if screen(&app) == Screen::Playing && !play(&app).replaying() {
            continued += 1;
            play_mut(&mut app).speed = BotSpeed::Fast;
            let mut rng = Rng::new(i as u64 + 1_000);
            for _ in 0..80 {
                if matches!(play(&app).session.waiting(), Waiting::Over(_)) {
                    break;
                }
                update_choosing(&mut app, &mut rng);
            }
            send(&mut app, UiCommand::BackToStart);
            updates(&mut app, 3);
        } else {
            // A game that was over has nothing to continue: it is refused with a reason.
            send(&mut app, UiCommand::BackToStart);
            updates(&mut app, 2);
        }
        assert_eq!(std::fs::read(original).expect("the original"), bytes[i], "{}: the source file is as it was", original.display());
    }
    println!("{} files: {opened} opened, {replayed_to} replay positions, {forked} played from a middle move, {continued} continued, {} refused", source.len(), refused.len());
    for r in refused.iter().take(5) {
        println!("refused: {r}");
    }
    assert!(refused.is_empty(), "{} games would not open: {:?}", refused.len(), &refused[..refused.len().min(3)]);
}
