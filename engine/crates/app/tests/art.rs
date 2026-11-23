//! Copying the card pictures from a sim folder: only what is missing, and never a write to the
//! source.

mod common;

use std::path::{Path, PathBuf};

use common::TempDir;
use optcg_app::art::sync_art;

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
    let first = sync_art(&sim.0, &to, &ids(&["OP09-001", "OP08-051"]));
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

    let second = sync_art(&sim.0, &to, &ids(&["OP09-001", "OP08-051", "ST99-001"]));
    assert!(second.copied.is_empty(), "nothing is copied twice");
    assert_eq!(second.present.len(), 6);
    assert_eq!(
        second.missing,
        ids(&["ST99/ST99-001.jpg", "ST99/ST99-001_small.jpg"]),
        "a card with no picture is reported"
    );

    let nowhere = sync_art(
        &sim.0.join("not-here"),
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
    let cant = sync_art(&sim.0, &blocked, &ids(&["OP09-001"]));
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
