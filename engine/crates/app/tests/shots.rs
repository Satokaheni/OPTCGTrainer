//! A picture taken by the program leaves the folder of decks, and the rest of its root, as it was,
//! in every mode: the start screen, the list of decks, a deck with a question up, and a game.

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use common::TempDir;

/// Every file under `dir` with what it holds. A link is one entry and isn't followed.
fn tree(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(base: &Path, dir: &Path, found: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            let below = path.strip_prefix(base).expect("below").to_owned();
            let meta = std::fs::symlink_metadata(&path).expect("a file");
            if meta.file_type().is_symlink() {
                found.insert(below, b"<link>".to_vec());
            } else if meta.is_dir() {
                found.insert(below, b"<folder>".to_vec());
                walk(base, &path, found);
            } else {
                found.insert(below, std::fs::read(&path).expect("a file"));
            }
        }
    }
    let mut found = BTreeMap::new();
    walk(dir, dir, &mut found);
    found
}

#[test]
#[ignore = "opens the program's window once for each mode: run by hand"]
fn a_picture_leaves_the_folder_it_was_taken_in_as_it_was_in_every_mode() {
    let real = optcg_cards::repo_path("");
    let temp = TempDir::new("shots-root");
    let root = temp.0.join("root");
    let decks = root.join("decks/mine/.unsaved");
    std::fs::create_dir_all(&decks).expect("decks");
    std::fs::create_dir_all(root.join("engine/playtests")).expect("playtests");
    std::os::unix::fs::symlink(real.join("data"), root.join("data")).expect("data");
    std::os::unix::fs::symlink(real.join("engine/card-art"), root.join("engine/card-art")).expect("pictures");
    std::os::unix::fs::symlink(real.join("engine/cards"), root.join("engine/cards")).expect("the tested lists");
    for entry in std::fs::read_dir(real.join("decks")).expect("decks").flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "txt") {
            std::fs::copy(&path, root.join("decks").join(entry.file_name())).expect("a training deck");
        }
    }
    let blackbeard = std::fs::read_to_string(real.join("decks/mine/Blackbeard.txt")).expect("Blackbeard of the copy");
    std::fs::write(root.join("decks/mine/Blackbeard.txt"), &blackbeard).expect("a deck of mine");
    let list = optcg_cards::DeckList::read(&blackbeard).0;
    std::fs::write(decks.join("4242-1700000000000-1"), optcg_play::decks::unsaved_bytes("Earlier", None, &list, &[])).expect("left behind");
    std::fs::write(root.join("blackbeard.txt"), &blackbeard).expect("a list");
    let modes: [(&str, Vec<&str>); 5] = [
        ("start", vec!["--start-screen"]),
        ("decks", vec!["--deck-builder", "decks"]),
        ("question", vec!["--deck-builder", "Blackbeard", "--deck-leader", "OP09-042", "--deck-ask", "delete"]),
        ("new deck", vec!["--deck-builder", "new", "--deck-list", "blackbeard.txt"]),
        ("game", vec![]),
    ];
    for (mode, flags) in modes {
        let picture = temp.0.join(format!("{}.png", mode.replace(' ', "-")));
        let before = tree(&root);
        let mut run = Command::new(env!("CARGO_BIN_EXE_optcg-app"));
        run.arg("--root").arg(&root).arg("--screenshot").arg(&picture).args(&flags);
        if flags.contains(&"new") {
            run.current_dir(&root);
        }
        let status = run.status().expect("the program runs");
        assert!(status.success() && picture.is_file(), "{mode}: the picture was taken ({status})");
        assert_eq!(tree(&root), before, "{mode}: the folder is as it was");
    }
}
