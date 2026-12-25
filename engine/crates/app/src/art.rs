//! The card pictures: copied once from Zach's sim install into `engine/card-art/`, then loaded
//! from there. The sim folder is only ever read. Without a picture a box stays plain text.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use bevy::prelude::*;
use optcg_cards::{CardIdx, parse_deck};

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

/// Where the pictures come from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArtSources {
    /// The sim app's `Data` folder, which holds every card's picture.
    pub app: PathBuf,
    /// The folder of pictures the sim fetched into its own data folder, full size only. They win
    /// over the app's.
    pub updates: Option<PathBuf>,
}

/// The sim's own folder for the pictures, under `<sim>` (`…/OPTCGSim.app/Contents/Resources/Data`).
fn sim_assets(sim: &Path) -> PathBuf {
    sim.join("StreamingAssets")
}

/// `OP09` for `OP09-001`, `P` for `P-001`.
fn set_of(id: &str) -> &str {
    id.split('-').next().unwrap_or(id)
}

/// The download of the sim version `version` (`1.46a`), which holds the app.
fn app_data(home: &Path, version: &str) -> PathBuf {
    home.join(format!("Downloads/{version}_Mac/OPTCGSim.app/Contents/Resources/Data"))
}

/// Where the patched copy of the sim version `version` keeps the pictures it fetched itself.
fn updates_dir(home: &Path, version: &str) -> PathBuf {
    home.join(format!("Library/Application Support/com.Batsu.OPTCGSim.ai-{version}/{version}/Cards"))
}

/// The pictures of the app of sim version `current` in `<home>/Downloads/<version>_Mac`, or else of
/// the newest app there. With none, the path it looked at first, so the warning names it.
pub fn default_sources(home: &Path, current: &str) -> ArtSources {
    let downloads = home.join("Downloads");
    let versions: Vec<String> = std::fs::read_dir(&downloads)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.file_name().to_string_lossy().strip_suffix("_Mac").map(str::to_owned))
        .filter(|version| app_data(home, version).is_dir())
        .collect();
    let version = if versions.iter().any(|v| v == current) {
        Some(current)
    } else {
        optcg_cards::newest_version(versions.iter().map(String::as_str))
    };
    match version {
        Some(version) => ArtSources { app: app_data(home, version), updates: Some(updates_dir(home, version)) },
        None => ArtSources { app: app_data(home, current), updates: None },
    }
}

/// `default_sources` for the current set under `root`, with the home folder from `$HOME`.
pub fn default_sources_for(root: &Path) -> ArtSources {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let sets = optcg_cards::CardSets::find(root);
    let current = sets.current_name().and_then(|name| sets.sim_version(name)).unwrap_or_default();
    default_sources(&home, &current)
}

/// One picture to have in the art folder: its name there, where it would come from, and whether
/// a copy that is already there is replaced when the source is another size (the sim's updates).
struct Want {
    name: String,
    source: Option<PathBuf>,
    replaces: bool,
    /// A full picture, which a card has under one extension only.
    full: bool,
}

/// The full picture of `id`: the sim's update of it when there is one, else the app's.
fn full_want(sources: &ArtSources, id: &str) -> Want {
    let set = set_of(id);
    let find = |dir: &Path| ["jpg", "png"].iter().map(|ext| dir.join(format!("{id}.{ext}"))).find(|p| p.is_file());
    let update = sources.updates.as_deref().and_then(find);
    let replaces = update.is_some();
    match update.or_else(|| find(&sim_assets(&sources.app).join("Cards").join(set))) {
        Some(source) => Want { name: format!("{set}/{}", file_name(&source)), source: Some(source), replaces, full: true },
        None => Want { name: format!("{set}/{id}.jpg"), source: None, replaces, full: true },
    }
}

fn small_want(sources: &ArtSources, id: &str) -> Want {
    let set = set_of(id);
    let small = sim_assets(&sources.app).join("Cards").join(set).join(format!("{id}_small.jpg"));
    Want { name: format!("{set}/{}", file_name(&small)), source: small.is_file().then_some(small), replaces: false, full: false }
}

/// Copies what `wanted` names that `to` lacks, or has in other bytes when the want replaces. A
/// full picture copied leaves no picture of the same card under the other extension.
fn copy_wanted(wanted: Vec<Want>, to: &Path) -> ArtReport {
    let mut report = ArtReport::default();
    for Want { name, source, replaces, full } in wanted {
        let target = to.join(&name);
        let there = std::fs::metadata(&target).ok().filter(|m| m.is_file());
        let stale = |source: &Path| {
            replaces
                && there.as_ref().is_some_and(|m| {
                    std::fs::metadata(source).is_ok_and(|s| s.len() != m.len()) || !same_bytes(source, &target)
                })
        };
        match source {
            _ if there.is_some() && !source.as_deref().is_some_and(stale) => report.present.push(name),
            Some(source) => match copy(&source, &target) {
                Ok(()) => {
                    if full {
                        drop_other_extension(&target);
                    }
                    report.copied.push(name);
                }
                Err(e) => {
                    warn!("couldn't copy {}: {e}", source.display());
                    report.failed.push(name);
                }
            },
            None => report.missing.push(name),
        }
    }
    report
}

/// Whether the two files hold the same bytes, as far as can be read: a file that can't be read is
/// taken as the same, so a damaged read never replaces a good picture.
fn same_bytes(a: &Path, b: &Path) -> bool {
    match (std::fs::read(a), std::fs::read(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => true,
    }
}

/// After a full picture is in place as `.jpg`, a `.png` of the same card would never be read, and
/// the other way round: it is a stale copy, so it goes.
fn drop_other_extension(target: &Path) {
    let other = match target.extension().and_then(|e| e.to_str()) {
        Some("jpg") => "png",
        Some("png") => "jpg",
        _ => return,
    };
    let _ = std::fs::remove_file(target.with_extension(other));
}

/// Copies the full picture and the `_small.jpg` of each id, the card back and Don.png from the
/// sim folder `from` into `to`, in the same `<set>/` layout. Only files `to` lacks are copied,
/// except that a picture the sim fetched itself (`updates`) replaces a copy of another size.
/// Nothing is written under `from` or `updates`. A missing `from` copies nothing and is no error.
pub fn sync_art(from: &Path, updates: Option<&Path>, to: &Path, ids: &[String]) -> ArtReport {
    let assets = sim_assets(from);
    if !assets.is_dir() {
        warn!(
            "no card pictures to copy: {} is not a folder (set it with --art-from)",
            assets.display()
        );
    }
    let sources = ArtSources { app: from.to_owned(), updates: updates.map(Path::to_owned) };
    let mut wanted: Vec<Want> = Vec::new();
    for id in ids {
        wanted.push(full_want(&sources, id));
        wanted.push(small_want(&sources, id));
    }
    for (name, source) in [
        ("CardBackRegular.png", assets.join("CardBacks/CardBackRegular.png")),
        ("Don.png", assets.join("Cards/Don/Don.png")),
    ] {
        wanted.push(Want { name: name.to_owned(), source: source.is_file().then_some(source), replaces: false, full: false });
    }
    copy_wanted(wanted, to)
}

/// Copies the `_small.jpg` of each id that `to` lacks, and nothing else.
pub fn sync_small(from: &Path, to: &Path, ids: &[String]) -> ArtReport {
    let sources = ArtSources { app: from.to_owned(), updates: None };
    copy_wanted(ids.iter().map(|id| small_want(&sources, id)).collect(), to)
}

/// Makes sure the full picture of `id` is in `to`, copying it when it isn't. Whether it is there
/// afterwards.
pub fn sync_full(sources: &ArtSources, to: &Path, id: &str) -> bool {
    let report = copy_wanted(vec![full_want(sources, id)], to);
    report.missing.is_empty() && report.failed.is_empty()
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
    // A name of its own for each copy, so that two writers of one picture (the art thread and the
    // board) never share a temporary file.
    static WRITERS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let made = WRITERS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let temp = target.with_file_name(format!(".{}.{}-{made}.part", file_name(target), std::process::id()));
    let done = std::fs::copy(source, &temp).and_then(|_| std::fs::rename(&temp, target));
    if done.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    done
}

/// The pictures in the art folder, as image handles. The folder is the asset folder
/// (`AssetPlugin::file_path`), so a picture loads by its name there. A handle is kept once
/// loaded, so a redraw never loads a picture twice. A picture that isn't there yet is asked for
/// again at the next redraw, because the copy that runs at start may have brought it since.
#[derive(Resource)]
pub struct CardArt {
    dir: PathBuf,
    sources: ArtSources,
    server: AssetServer,
    loaded: HashMap<String, Handle<Image>>,
    /// Each card whose pictures were compared with the sim's updates, and whether the sim has one.
    updated: HashMap<String, bool>,
}

impl CardArt {
    pub fn new(dir: PathBuf, sources: ArtSources, server: AssetServer) -> CardArt {
        CardArt {
            dir,
            sources,
            server,
            loaded: HashMap::new(),
            updated: HashMap::new(),
        }
    }

    /// Whether the sim fetched a picture of `id` itself. The first time it is asked, that picture
    /// replaces a copy of another size in the art folder, so a picture the sim updated later is
    /// the one that shows, whether the card is in a deck or not.
    fn updated(&mut self, id: &str) -> bool {
        if let Some(&known) = self.updated.get(id) {
            return known;
        }
        let known = self.sources.updates.is_some() && full_want(&self.sources, id).replaces;
        if known {
            sync_full(&self.sources, &self.dir, id);
        }
        self.updated.insert(id.to_owned(), known);
        known
    }

    fn file(&mut self, names: &[String]) -> Option<Handle<Image>> {
        let key = names.join("|");
        if let Some(handle) = self.loaded.get(&key) {
            return Some(handle.clone()).filter(|h| {
                !matches!(
                    self.server.get_load_state(h.id()),
                    Some(bevy::asset::LoadState::Failed(_))
                )
            });
        }
        let handle = names
            .iter()
            .find(|name| self.dir.join(name).is_file())
            .map(|name| self.server.load(name.clone()))?;
        self.loaded.insert(key, handle.clone());
        Some(handle)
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

    /// The picture of a card in the deck builder's grid: its `_small.jpg` and never the full
    /// picture, which is a lot to load for 40 cards at once. A card the sim fetched a picture of
    /// has no small one that is current, so it shows that picture. `None` until the file is
    /// there: the card shows plain and asks again.
    pub fn grid(&mut self, id: &str) -> Option<Handle<Image>> {
        let set = set_of(id);
        if self.updated(id) {
            return self.file(&[format!("{set}/{id}.jpg"), format!("{set}/{id}.png")]);
        }
        self.file(&[format!("{set}/{id}_small.jpg")])
    }

    /// The full picture, for the reader. It is copied from the sim's folder now when it isn't in
    /// the art folder yet, or when the sim fetched a picture of its own that differs from the copy.
    pub fn full(&mut self, id: &str) -> Option<Handle<Image>> {
        let set = set_of(id);
        let names = [format!("{set}/{id}.jpg"), format!("{set}/{id}.png")];
        if !self.updated(id) && !names.iter().any(|name| self.dir.join(name).is_file()) {
            sync_full(&self.sources, &self.dir, id);
        }
        self.file(&names)
    }

    pub fn back(&mut self) -> Option<Handle<Image>> {
        self.file(&["CardBackRegular.png".to_owned()])
    }

    pub fn don(&mut self) -> Option<Handle<Image>> {
        self.file(&["Don.png".to_owned()])
    }

    /// Whether every picture asked for so far has loaded or failed, for the screenshot.
    pub fn settled(&self) -> bool {
        self.loaded.values().all(|h| {
            matches!(
                self.server.get_load_state(h.id()),
                Some(bevy::asset::LoadState::Loaded | bevy::asset::LoadState::Failed(_)) | None
            )
        })
    }
}

/// How many cards the art load takes at a time.
const ART_CHUNK: usize = 8;

/// What the load of the card art has done so far, for the splash page's lights. The load runs on
/// a thread of its own, a few cards at a time.
#[derive(Resource, Clone)]
pub struct ArtProgress(std::sync::Arc<Counts>);

struct Counts {
    done: std::sync::atomic::AtomicUsize,
    total: usize,
}

impl ArtProgress {
    /// Starts `work` on a thread of its own for each `chunk` cards of `ids` in turn, and returns at
    /// once. The count of cards done grows as each chunk is.
    pub fn start(ids: Vec<String>, chunk: usize, work: impl Fn(&[String]) + Send + 'static) -> ArtProgress {
        let counts = std::sync::Arc::new(Counts { done: std::sync::atomic::AtomicUsize::new(0), total: ids.len() });
        let thread_counts = counts.clone();
        std::thread::spawn(move || {
            for cards in ids.chunks(chunk.max(1)) {
                // Cards whose pictures can't be copied count as done all the same.
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(cards)));
                thread_counts.done.fetch_add(cards.len(), std::sync::atomic::Ordering::Release);
            }
        });
        ArtProgress(counts)
    }

    pub fn done(&self) -> usize {
        self.0.done.load(std::sync::atomic::Ordering::Acquire)
    }

    pub fn total(&self) -> usize {
        self.0.total
    }

    /// The share done, 1 when there is nothing to do.
    pub fn fraction(&self) -> f32 {
        if self.0.total == 0 { 1.0 } else { self.done() as f32 / self.0.total as f32 }
    }

    pub fn finished(&self) -> bool {
        self.done() >= self.0.total
    }
}

/// Where the pictures come from and where they are kept (`engine/card-art`).
#[derive(Resource)]
pub(crate) struct ArtPaths {
    pub sources: ArtSources,
    pub to: PathBuf,
    /// Run before each chunk of the load, on its thread: a test makes the load slow with it.
    pub pause: Option<std::sync::Arc<dyn Fn() + Send + Sync>>,
}

/// Makes the card art available to the board, and starts copying the pictures of every card in
/// the playable decks, a few at a time, on a thread of its own, so that the window opens at once on
/// the splash page; `ArtProgress` counts what is done. The small picture of every other card of the
/// current set is copied on another thread. A picture that isn't copied yet shows plain, and comes
/// by itself once it is.
pub(crate) fn load_art(
    mut commands: Commands,
    paths: Res<ArtPaths>,
    library: Res<Library>,
    server: Res<AssetServer>,
) {
    let mut ids: Vec<String> = Vec::new();
    for deck in library.decks.iter().filter(|d| d.refusal.is_none()) {
        match parse_deck(&deck.list.copy_text(), &library.db) {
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
    let from = paths.sources.app.clone();
    let (updates, to) = (paths.sources.updates.clone(), paths.to.clone());
    let total = ids.len();
    let sum = std::sync::Mutex::new((ArtReport::default(), 0usize));
    let (work_from, work_to) = (from.clone(), to.clone());
    // With no folder of pictures to copy from there is nothing to wait for.
    let wanted = if sim_assets(&from).is_dir() {
        ids.clone()
    } else {
        warn!("no card pictures to copy: {} is not a folder (set it with --art-from)", from.display());
        Vec::new()
    };
    let pause = paths.pause.clone();
    let progress = ArtProgress::start(wanted, ART_CHUNK, move |cards| {
        if let Some(pause) = &pause {
            pause();
        }
        let report = sync_art(&work_from, updates.as_deref(), &work_to, cards);
        let Ok(mut sum) = sum.lock() else { return };
        sum.1 += cards.len();
        sum.0.copied.extend(report.copied);
        sum.0.present.extend(report.present);
        sum.0.missing.extend(report.missing);
        sum.0.failed.extend(report.failed);
        if sum.1 >= total {
            info!(
                "card art: {} copied, {} present, {} missing, {} failed (from {})",
                sum.0.copied.len(),
                sum.0.present.len(),
                sum.0.missing.len(),
                sum.0.failed.len(),
                work_from.display()
            );
            if !sum.0.missing.is_empty() {
                info!("card art missing: {}", sum.0.missing.join(", "));
            }
        }
    });
    commands.insert_resource(progress);

    let others: Vec<String> = (0..library.db.len())
        .filter_map(|i| u16::try_from(i).ok())
        .map(|i| library.db.def(CardIdx(i)).id.clone())
        .filter(|id| !id.is_empty() && ids.binary_search(id).is_err())
        .collect();
    let (from, to) = (from.clone(), paths.to.clone());
    std::thread::spawn(move || {
        let report = sync_small(&from, &to, &others);
        info!(
            "small card art: {} copied, {} present, {} missing, {} failed",
            report.copied.len(),
            report.present.len(),
            report.missing.len(),
            report.failed.len()
        );
    });
    commands.insert_resource(CardArt::new(paths.to.clone(), paths.sources.clone(), server.clone()));
}

#[cfg(test)]
mod progress_tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    #[test]
    fn the_load_starts_at_once_and_its_count_grows_as_it_goes() {
        let go = Arc::new(AtomicBool::new(false));
        let gate = go.clone();
        let ids: Vec<String> = (0..6).map(|i| i.to_string()).collect();
        let began = Instant::now();
        let progress = ArtProgress::start(ids, 2, move |_| {
            while !gate.load(Ordering::Acquire) {
                std::thread::sleep(Duration::from_millis(1));
            }
        });
        assert!(began.elapsed() < Duration::from_millis(100), "it returned while the work waited");
        assert_eq!((progress.done(), progress.total(), progress.finished()), (0, 6, false));
        go.store(true, Ordering::Release);
        let until = Instant::now() + Duration::from_secs(5);
        while !progress.finished() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!((progress.done(), progress.fraction()), (6, 1.0));
    }

    #[test]
    fn nothing_to_load_is_finished() {
        let progress = ArtProgress::start(Vec::new(), 8, |_| {});
        assert!(progress.finished() && progress.fraction() == 1.0);
    }

    #[test]
    fn a_load_whose_work_fails_still_counts_its_cards() {
        let ids: Vec<String> = (0..5).map(|i| i.to_string()).collect();
        let progress = ArtProgress::start(ids, 2, |cards| {
            if cards.iter().any(|c| c == "2") {
                panic!("a picture that can't be copied");
            }
        });
        let until = Instant::now() + Duration::from_secs(5);
        while !progress.finished() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(progress.finished(), "{} of {}", progress.done(), progress.total());
    }

    #[test]
    fn two_copies_of_one_picture_at_once_never_fail_and_never_show_half() {
        let dir = std::env::temp_dir().join(format!("optcg-art-race-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let (source, target) = (dir.join("source.jpg"), dir.join("OP01/OP01-001.jpg"));
        std::fs::write(&source, vec![7u8; 400_000]).expect("a picture");
        let failed = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let writers: Vec<_> = (0..2)
            .map(|_| {
                let (source, target, failed) = (source.clone(), target.clone(), failed.clone());
                std::thread::spawn(move || {
                    for _ in 0..100 {
                        if copy(&source, &target).is_err() {
                            failed.fetch_add(1, Ordering::Relaxed);
                        }
                        if let Ok(meta) = std::fs::metadata(&target) {
                            assert_eq!(meta.len(), 400_000, "a half written picture was seen");
                        }
                    }
                })
            })
            .collect();
        for w in writers {
            w.join().expect("a writer");
        }
        assert_eq!(failed.load(Ordering::Relaxed), 0, "no copy failed");
        assert_eq!(std::fs::metadata(&target).expect("there").len(), 400_000);
        std::fs::remove_dir_all(&dir).expect("gone");
    }

    #[test]
    fn load_art_returns_before_the_art_is_copied() {
        use bevy::ecs::system::RunSystemOnce;
        let dir = std::env::temp_dir().join(format!("optcg-art-load-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sim/StreamingAssets")).expect("a sim folder");
        let began = Instant::now();
        let seen = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let (calls, gate) = (seen.clone(), Arc::new(AtomicBool::new(false)));
        let hold = gate.clone();
        // The work waits for the test, but for two seconds at most.
        let hook: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
            calls.fetch_add(1, Ordering::Relaxed);
            let until = Instant::now() + Duration::from_secs(2);
            while !hold.load(Ordering::Acquire) && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(1));
            }
        });
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .insert_resource(Library::load(&optcg_cards::repo_path("")).expect("the repo's card data"))
            .insert_resource(ArtPaths {
                sources: ArtSources { app: dir.join("sim"), updates: None },
                to: dir.join("art"),
                pause: Some(hook),
            });
        app.world_mut().run_system_once(load_art).expect("it runs");
        let took = began.elapsed();
        let progress = app.world().resource::<ArtProgress>().clone();
        assert!(took < Duration::from_millis(1500), "it returned before the art was copied: {took:?}");
        assert!(app.world().contains_resource::<CardArt>(), "the board can ask for pictures at once");
        assert!(progress.total() > 0 && !progress.finished(), "{} of {}", progress.done(), progress.total());
        let until = Instant::now() + Duration::from_secs(5);
        while seen.load(Ordering::Relaxed) == 0 && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(seen.load(Ordering::Relaxed) > 0, "the load ran on its own thread");
        gate.store(true, Ordering::Release);
        while !progress.finished() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(progress.finished(), "and it finishes, with every picture missing counted");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
