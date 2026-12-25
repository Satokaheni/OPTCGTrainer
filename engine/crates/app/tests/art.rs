//! Copying the card pictures from a sim folder: only what is missing, and never a write to the
//! source.

mod common;

use std::path::{Path, PathBuf};

use common::TempDir;
use bevy::asset::AssetPlugin;
use bevy::prelude::*;
use optcg_app::art::{ArtSources, CardArt, default_sources, sync_art, sync_full, sync_small};

fn write(path: &Path, bytes: &[u8]) {
    std::fs::create_dir_all(path.parent().expect("a parent")).expect("folder");
    std::fs::write(path, bytes).expect("file");
}

/// Every file under `dir`, with its size, sorted.
fn listing(dir: &Path) -> Vec<(PathBuf, u64)> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_owned()];
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(&d).expect("readable") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let size = std::fs::metadata(&path).expect("metadata").len();
                out.push((path.strip_prefix(dir).expect("under dir").to_owned(), size));
            }
        }
    }
    out.sort();
    out
}

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn sync_art_copies_only_what_is_missing() {
    let sim = TempDir::new("art-sim");
    let assets = sim.0.join("StreamingAssets");
    write(&assets.join("Cards/OP09/OP09-001.jpg"), b"full jpg");
    write(&assets.join("Cards/OP09/OP09-001_small.jpg"), b"small");
    write(&assets.join("Cards/OP08/OP08-051.png"), b"full png!");
    write(&assets.join("Cards/OP08/OP08-051_small.jpg"), b"small 2");
    write(&assets.join("CardBacks/CardBackRegular.png"), b"back");
    write(&assets.join("Cards/Don/Don.png"), b"don");
    let source_before = listing(&sim.0);

    let out = TempDir::new("art-out");
    let to = out.0.join("card-art");
    let first = sync_art(&sim.0, None, &to, &ids(&["OP09-001", "OP08-051"]));
    let mut copied = first.copied.clone();
    copied.sort();
    assert_eq!(
        copied,
        ids(&[
            "CardBackRegular.png",
            "Don.png",
            "OP08/OP08-051.png",
            "OP08/OP08-051_small.jpg",
            "OP09/OP09-001.jpg",
            "OP09/OP09-001_small.jpg",
        ])
    );
    assert!(first.present.is_empty() && first.missing.is_empty() && first.failed.is_empty());
    assert_eq!(
        std::fs::read(to.join("OP08/OP08-051.png")).expect("copied"),
        b"full png!"
    );

    let second = sync_art(&sim.0, None, &to, &ids(&["OP09-001", "OP08-051", "ST99-001"]));
    assert!(second.copied.is_empty(), "nothing is copied twice");
    assert_eq!(second.present.len(), 6);
    assert_eq!(
        second.missing,
        ids(&["ST99/ST99-001.jpg", "ST99/ST99-001_small.jpg"]),
        "a card with no picture is reported"
    );

    let nowhere = sync_art(
        &sim.0.join("not-here"),
        None,
        &to,
        &ids(&["OP09-001", "ST99-001"]),
    );
    assert!(
        nowhere.copied.is_empty(),
        "a missing sim folder copies nothing"
    );
    assert_eq!(nowhere.missing.len(), 2);

    let blocked = out.0.join("blocked");
    write(&blocked.join("OP09"), b"a file where the set folder goes");
    let cant = sync_art(&sim.0, None, &blocked, &ids(&["OP09-001"]));
    assert_eq!(
        cant.failed,
        ids(&["OP09/OP09-001.jpg", "OP09/OP09-001_small.jpg"]),
        "a copy that fails is told apart from a picture the sim lacks"
    );
    assert!(cant.missing.is_empty());

    assert_eq!(
        listing(&sim.0),
        source_before,
        "the sim folder is unchanged"
    );
}

/// A sim app folder with one full picture and its small one for each id.
fn sim_with(dir: &Path, ids: &[&str]) {
    let assets = dir.join("StreamingAssets");
    for id in ids {
        let set = id.split('-').next().expect("a set");
        write(&assets.join(format!("Cards/{set}/{id}.jpg")), format!("app full {id}").as_bytes());
        write(&assets.join(format!("Cards/{set}/{id}_small.jpg")), format!("app small {id}").as_bytes());
    }
}

#[test]
fn the_sims_own_update_wins_over_the_apps_picture() {
    let sim = TempDir::new("art-upd-sim");
    sim_with(&sim.0, &["OP18-001", "OP18-002"]);
    let updates = TempDir::new("art-upd");
    write(&updates.0.join("OP18-001.jpg"), b"updated full");
    let out = TempDir::new("art-upd-out");
    let to = out.0.join("card-art");
    let first = sync_art(&sim.0, Some(&updates.0), &to, &ids(&["OP18-001", "OP18-002"]));
    assert!(first.failed.is_empty());
    assert_eq!(first.missing, ids(&["CardBackRegular.png", "Don.png"]), "the fixture has only the cards");
    assert_eq!(std::fs::read(to.join("OP18/OP18-001.jpg")).expect("copied"), b"updated full");
    assert_eq!(std::fs::read(to.join("OP18/OP18-002.jpg")).expect("copied"), b"app full OP18-002");
    assert_eq!(
        std::fs::read(to.join("OP18/OP18-001_small.jpg")).expect("copied"),
        b"app small OP18-001",
        "the sim's updates are full size only, so the small one comes from the app"
    );

    // A picture copied from the app before the update arrived is replaced, once.
    let late = TempDir::new("art-upd-late");
    let to_late = late.0.join("card-art");
    sync_art(&sim.0, None, &to_late, &ids(&["OP18-001"]));
    assert_eq!(std::fs::read(to_late.join("OP18/OP18-001.jpg")).expect("copied"), b"app full OP18-001");
    let again = sync_art(&sim.0, Some(&updates.0), &to_late, &ids(&["OP18-001"]));
    assert_eq!(std::fs::read(to_late.join("OP18/OP18-001.jpg")).expect("replaced"), b"updated full");
    assert_eq!(again.copied, ids(&["OP18/OP18-001.jpg"]));
    let third = sync_art(&sim.0, Some(&updates.0), &to_late, &ids(&["OP18-001"]));
    assert!(third.copied.is_empty(), "an update already copied is not copied again");
}

#[test]
fn small_pictures_are_copied_alone() {
    let sim = TempDir::new("art-small-sim");
    sim_with(&sim.0, &["OP18-001", "OP18-002", "ST01-001"]);
    let out = TempDir::new("art-small-out");
    let to = out.0.join("card-art");
    write(&to.join("OP18/OP18-001_small.jpg"), b"already here");
    let report = sync_small(&sim.0, &to, &ids(&["OP18-001", "OP18-002", "ST01-001", "ST99-001"]));
    let mut copied = report.copied.clone();
    copied.sort();
    assert_eq!(copied, ids(&["OP18/OP18-002_small.jpg", "ST01/ST01-001_small.jpg"]));
    assert_eq!(report.present, ids(&["OP18/OP18-001_small.jpg"]));
    assert_eq!(report.missing, ids(&["ST99/ST99-001_small.jpg"]));
    assert!(!to.join("OP18/OP18-002.jpg").exists() && !to.join("Don.png").exists(), "no full picture, no card back");
    assert_eq!(std::fs::read(to.join("OP18/OP18-001_small.jpg")).expect("kept"), b"already here");
}

#[test]
fn a_full_picture_is_copied_when_it_is_asked_for() {
    let sim = TempDir::new("art-full-sim");
    sim_with(&sim.0, &["OP18-001", "OP18-002"]);
    let updates = TempDir::new("art-full-upd");
    write(&updates.0.join("OP18-002.png"), b"updated png");
    let out = TempDir::new("art-full-out");
    let to = out.0.join("card-art");
    let sources = ArtSources { app: sim.0.clone(), updates: Some(updates.0.clone()) };
    let early = ArtSources { updates: None, ..sources.clone() };
    assert!(sync_full(&early, &to, "OP18-002"));
    assert!(to.join("OP18/OP18-002.jpg").exists(), "the app's picture, before the update arrived");
    assert!(sync_full(&sources, &to, "OP18-001"));
    assert_eq!(std::fs::read(to.join("OP18/OP18-001.jpg")).expect("copied"), b"app full OP18-001");
    assert!(sync_full(&sources, &to, "OP18-002"));
    assert_eq!(std::fs::read(to.join("OP18/OP18-002.png")).expect("copied"), b"updated png", "the update wins, whatever its extension");
    assert!(!to.join("OP18/OP18-002.jpg").exists(), "a card keeps one full picture, or the old one would be read first");
    assert!(sync_full(&sources, &to, "OP18-001"), "a picture already there counts");
    assert!(!sync_full(&sources, &to, "ST99-001"), "a card with no picture anywhere");
    assert!(!to.join("OP18/OP18-001_small.jpg").exists(), "only the full picture");
}

fn home_with_downloads(apps: &[&str], not_apps: &[&str]) -> TempDir {
    let home = TempDir::new("art-home");
    for version in apps {
        std::fs::create_dir_all(home.0.join(format!("Downloads/{version}_Mac/OPTCGSim.app/Contents/Resources/Data")))
            .expect("an app");
    }
    for folder in not_apps {
        std::fs::create_dir_all(home.0.join("Downloads").join(folder)).expect("a folder");
    }
    home
}

#[test]
fn the_default_art_is_the_current_sets_app_then_the_newest_one() {
    let data = |home: &Path, version: &str| {
        home.join(format!("Downloads/{version}_Mac/OPTCGSim.app/Contents/Resources/Data"))
    };
    let home = home_with_downloads(&["1.45b", "1.46a"], &["1.47a_Mac", "notes", "1.9a_Mac.zip"]);
    assert_eq!(default_sources(&home.0, "1.45b").app, data(&home.0, "1.45b"));
    assert_eq!(default_sources(&home.0, "1.46a").app, data(&home.0, "1.46a"));
    assert_eq!(
        default_sources(&home.0, "1.44a").app,
        data(&home.0, "1.46a"),
        "no 1.44a download: the newest one that holds an app, not the folder with no app in it"
    );

    let updates = |version: &str| {
        home.0.join(format!("Library/Application Support/com.Batsu.OPTCGSim.ai-{version}/{version}/Cards"))
    };
    assert_eq!(default_sources(&home.0, "1.44a").updates, Some(updates("1.46a")), "the updates of the app the pictures come from");
    assert_eq!(default_sources(&home.0, "1.45b").updates, Some(updates("1.45b")));

    let empty = home_with_downloads(&[], &[]);
    let none = default_sources(&empty.0, "1.46a");
    assert_eq!(none.app, data(&empty.0, "1.46a"), "with no download, the path it looked at");
    assert_eq!(none.updates, None);
}


fn art_app() -> (App, AssetServer) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), bevy::image::ImagePlugin::default()));
    let server = app.world().resource::<AssetServer>().clone();
    (app, server)
}

fn path_of(app: &App, handle: &Handle<Image>) -> String {
    app.world().resource::<AssetServer>().get_path(handle.id()).expect("a path").to_string()
}

#[test]
fn the_grid_shows_only_the_small_picture_and_asks_again_until_it_is_there() {
    let (app, server) = art_app();
    let (dir, sim) = (TempDir::new("grid-art"), TempDir::new("grid-sim"));
    let mut art = CardArt::new(dir.0.clone(), ArtSources { app: sim.0.clone(), updates: None }, server);
    assert!(art.grid("OP09-001").is_none(), "nothing is there yet");
    write(&dir.0.join("OP09/OP09-001.jpg"), b"full");
    assert!(art.grid("OP09-001").is_none(), "a full picture is a lot to load for 40 cards: the grid waits for the small one");
    write(&dir.0.join("OP09/OP09-001_small.jpg"), b"small");
    let handle = art.grid("OP09-001").expect("the small picture, once it is there");
    assert_eq!(path_of(&app, &handle), "OP09/OP09-001_small.jpg");
}

#[test]
fn a_picture_the_sim_updated_replaces_the_copied_ones() {
    let (app, server) = art_app();
    let (dir, sim, updates) = (TempDir::new("upd-art"), TempDir::new("upd-sim"), TempDir::new("upd-new"));
    write(&dir.0.join("OP09/OP09-002.jpg"), b"old picture");
    write(&dir.0.join("OP09/OP09-002_small.jpg"), b"old small");
    write(&dir.0.join("OP09/OP09-003_small.jpg"), b"small three");
    write(&updates.0.join("OP09-002.jpg"), b"new picture");
    let mut art = CardArt::new(
        dir.0.clone(),
        ArtSources { app: sim.0.clone(), updates: Some(updates.0.clone()) },
        server,
    );
    let handle = art.grid("OP09-002").expect("a picture");
    assert_eq!(path_of(&app, &handle), "OP09/OP09-002.jpg", "the grid shows the sim's picture, not the old small one");
    assert_eq!(
        std::fs::read(dir.0.join("OP09/OP09-002.jpg")).expect("copied"),
        b"new picture",
        "the old copy of the same size is replaced even though the card is in no deck"
    );
    let other = art.grid("OP09-003").expect("a picture");
    assert_eq!(path_of(&app, &other), "OP09/OP09-003_small.jpg", "a card the sim didn't update keeps its small picture");
    let full = art.full("OP09-002").expect("the full picture");
    assert_eq!(path_of(&app, &full), "OP09/OP09-002.jpg");
    assert_eq!(std::fs::read(updates.0.join("OP09-002.jpg")).expect("source"), b"new picture", "the update is only read");
}

#[test]
fn an_update_of_the_same_size_with_other_bytes_replaces_the_copy() {
    let (to, sim, updates) = (TempDir::new("same-to"), TempDir::new("same-sim"), TempDir::new("same-new"));
    write(&to.0.join("OP09/OP09-004.jpg"), b"aaaa");
    write(&updates.0.join("OP09-004.jpg"), b"bbbb");
    let sources = ArtSources { app: sim.0.clone(), updates: Some(updates.0.clone()) };
    assert!(sync_full(&sources, &to.0, "OP09-004"));
    assert_eq!(std::fs::read(to.0.join("OP09/OP09-004.jpg")).expect("copy"), b"bbbb");
}
