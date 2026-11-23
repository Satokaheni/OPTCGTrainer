//! The card pictures: copied once from Zach's sim install into `engine/card-art/`, then loaded
//! from there. The sim folder is only ever read. Without a picture a box stays plain text.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use bevy::prelude::*;
use optcg_cards::parse_deck;

use crate::Library;

/// What one `sync_art` run did, as paths under the art folder (`OP09/OP09-001.jpg`).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ArtReport {
    pub copied: Vec<String>,
    pub present: Vec<String>,
    /// Pictures the sim folder doesn't have. A full picture is named with `.jpg`.
    pub missing: Vec<String>,
    /// Pictures the sim folder has but that couldn't be copied.
    pub failed: Vec<String>,
}

/// The sim's own folder for the pictures, under `<sim>` (`…/OPTCGSim.app/Contents/Resources/Data`).
fn sim_assets(sim: &Path) -> PathBuf {
    sim.join("StreamingAssets")
}

/// `OP09` for `OP09-001`, `P` for `P-001`.
fn set_of(id: &str) -> &str {
    id.split('-').next().unwrap_or(id)
}

/// Copies the full picture and the `_small.jpg` of each id, the card back and Don.png from the
/// sim folder `from` into `to`, in the same `<set>/` layout. Only files `to` lacks are copied,
/// and nothing is written under `from`. A missing `from` copies nothing and is no error.
pub fn sync_art(from: &Path, to: &Path, ids: &[String]) -> ArtReport {
    let assets = sim_assets(from);
    if !assets.is_dir() {
        warn!(
            "no card pictures to copy: {} is not a folder (set it with --art-from)",
            assets.display()
        );
    }
    let mut wanted: Vec<(String, Option<PathBuf>)> = Vec::new();
    for id in ids {
        let set = set_of(id);
        let dir = assets.join("Cards").join(set);
        let full = ["jpg", "png"]
            .iter()
            .map(|ext| dir.join(format!("{id}.{ext}")))
            .find(|p| p.is_file());
        let name = |file: &Path| format!("{set}/{}", file_name(file));
        match full {
            Some(source) => wanted.push((name(&source), Some(source))),
            None => wanted.push((format!("{set}/{id}.jpg"), None)),
        }
        let small = dir.join(format!("{id}_small.jpg"));
        wanted.push((name(&small), small.is_file().then_some(small)));
    }
    for (name, source) in [
        (
            "CardBackRegular.png",
            assets.join("CardBacks/CardBackRegular.png"),
        ),
        ("Don.png", assets.join("Cards/Don/Don.png")),
    ] {
        wanted.push((name.to_owned(), source.is_file().then_some(source)));
    }

    let mut report = ArtReport::default();
    for (name, source) in wanted {
        let target = to.join(&name);
        if target.is_file() {
            report.present.push(name);
        } else if let Some(source) = source {
            match copy(&source, &target) {
                Ok(()) => report.copied.push(name),
                Err(e) => {
                    warn!("couldn't copy {}: {e}", source.display());
                    report.failed.push(name);
                }
            }
        } else {
            report.missing.push(name);
        }
    }
    report
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
}

/// Copies through a temp file, so a picture in `to` is always whole.
fn copy(source: &Path, target: &Path) -> std::io::Result<()> {
    if let Some(dir) = target.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let temp = target.with_extension("part");
    std::fs::copy(source, &temp)?;
    std::fs::rename(&temp, target)
}

/// The pictures in the art folder, as image handles. The folder is the asset folder
/// (`AssetPlugin::file_path`), so a picture loads by its name there. A handle is kept once
/// loaded, so a redraw never loads a picture twice.
#[derive(Resource)]
pub struct CardArt {
    dir: PathBuf,
    server: AssetServer,
    loaded: HashMap<String, Option<Handle<Image>>>,
}

impl CardArt {
    pub fn new(dir: PathBuf, server: AssetServer) -> CardArt {
        CardArt {
            dir,
            server,
            loaded: HashMap::new(),
        }
    }

    fn file(&mut self, names: &[String]) -> Option<Handle<Image>> {
        let key = names.join("|");
        if let Some(handle) = self.loaded.get(&key) {
            return handle.clone().filter(|h| {
                !matches!(
                    self.server.get_load_state(h.id()),
                    Some(bevy::asset::LoadState::Failed(_))
                )
            });
        }
        let handle = names
            .iter()
            .find(|name| self.dir.join(name).is_file())
            .map(|name| self.server.load(name.clone()));
        self.loaded.insert(key, handle.clone());
        handle
    }

    /// The `_small.jpg` that fills a card box, else the full picture.
    pub fn small(&mut self, id: &str) -> Option<Handle<Image>> {
        let set = set_of(id);
        self.file(&[
            format!("{set}/{id}_small.jpg"),
            format!("{set}/{id}.jpg"),
            format!("{set}/{id}.png"),
        ])
    }

    /// The full picture, for the Card panel.
    pub fn full(&mut self, id: &str) -> Option<Handle<Image>> {
        let set = set_of(id);
        self.file(&[format!("{set}/{id}.jpg"), format!("{set}/{id}.png")])
    }

    pub fn back(&mut self) -> Option<Handle<Image>> {
        self.file(&["CardBackRegular.png".to_owned()])
    }

    pub fn don(&mut self) -> Option<Handle<Image>> {
        self.file(&["Don.png".to_owned()])
    }

    /// Whether every picture asked for so far has loaded or failed, for the screenshot.
    pub fn settled(&self) -> bool {
        self.loaded.values().flatten().all(|h| {
            matches!(
                self.server.get_load_state(h.id()),
                Some(bevy::asset::LoadState::Loaded | bevy::asset::LoadState::Failed(_)) | None
            )
        })
    }
}

/// Where the pictures come from (the sim folder) and where they are kept (`engine/card-art`).
#[derive(Resource)]
pub(crate) struct ArtPaths {
    pub from: PathBuf,
    pub to: PathBuf,
}

/// Copies the pictures of every card in the playable decks, logs what happened, and makes the
/// art folder's pictures available to the board.
pub(crate) fn load_art(
    mut commands: Commands,
    paths: Res<ArtPaths>,
    library: Res<Library>,
    server: Res<AssetServer>,
) {
    let mut ids: Vec<String> = Vec::new();
    for deck in library.decks.iter().filter(|d| d.refusal.is_none()) {
        match parse_deck(&deck.file.text, &library.db) {
            Ok(parsed) => ids.extend(
                std::iter::once(parsed.leader)
                    .chain(parsed.cards)
                    .map(|card| library.db.def(card).id.clone()),
            ),
            Err(e) => warn!("card art: deck {} can't be read: {e}", deck.file.name),
        }
    }
    ids.sort();
    ids.dedup();
    let report = sync_art(&paths.from, &paths.to, &ids);
    info!(
        "card art: {} copied, {} present, {} missing, {} failed (from {})",
        report.copied.len(),
        report.present.len(),
        report.missing.len(),
        report.failed.len(),
        paths.from.display()
    );
    if !report.missing.is_empty() {
        info!("card art missing: {}", report.missing.join(", "));
    }
    commands.insert_resource(CardArt::new(paths.to.clone(), server.clone()));
}
