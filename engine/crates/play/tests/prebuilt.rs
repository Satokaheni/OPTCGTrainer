//! The copies of the training decks that start in the person's own list.

use std::path::{Path, PathBuf};

use optcg_cards::DeckList;
use optcg_play::decks::{delete_deck, seed_prebuilt};

struct Root(PathBuf);

impl Root {
    /// A folder with the four training decks in `decks/`.
    fn new(tag: &str) -> Root {
        use std::sync::atomic::{AtomicU64, Ordering};
        static MADE: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!("optcg-play-prebuilt-{tag}-{}-{}", std::process::id(), MADE.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(dir.join("decks")).expect("a folder");
        for entry in std::fs::read_dir(optcg_cards::repo_path("decks")).expect("the training decks").flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "txt") {
                std::fs::copy(&path, dir.join("decks").join(path.file_name().expect("a name"))).expect("copied");
            }
        }
        Root(dir)
    }

    fn mine(&self) -> PathBuf {
        self.0.join("decks/mine")
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::set_permissions(self.0.join("decks/mine"), std::os::unix::fs::PermissionsExt::from_mode(0o755));
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The `*.txt` files of a folder, with their bytes, by name.
fn texts(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut found: Vec<(String, Vec<u8>)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "txt"))
        .map(|e| (e.file_name().to_string_lossy().into_owned(), std::fs::read(e.path()).expect("readable")))
        .collect();
    found.sort();
    found
}

fn cards(bytes: &[u8]) -> (Option<String>, Vec<(String, u8)>) {
    let list = DeckList::read(&String::from_utf8_lossy(bytes)).0;
    let mut cards = list.cards.clone();
    cards.sort();
    (list.leader, cards)
}

#[test]
fn each_training_deck_gets_a_copy_with_its_cards() {
    let root = Root::new("four");
    let before = texts(&root.0.join("decks"));
    let mut made = seed_prebuilt(&root.0).expect("the copies are made");
    made.sort();
    assert_eq!(made, ["Buggy", "Luffy", "Robin", "Rocks copy"], "the shown names; Rocks is taken by the training deck's own name");
    let mine = texts(&root.mine());
    assert_eq!(mine.len(), 4, "{mine:?}");
    for (training, copy) in [("buggy_user", "Buggy"), ("luffy_rg", "Luffy"), ("robin_gy", "Robin"), ("rocks", "Rocks copy")] {
        let from = before.iter().find(|(n, _)| *n == format!("{training}.txt")).expect("a training deck");
        let to = mine.iter().find(|(n, _)| *n == format!("{copy}.txt")).unwrap_or_else(|| panic!("{copy}: {:?}", mine.iter().map(|m| &m.0).collect::<Vec<_>>()));
        assert_eq!(cards(&to.1), cards(&from.1), "{copy} holds the cards of {training}");
    }
    assert_eq!(texts(&root.0.join("decks")), before, "the training decks are not written");
}

#[test]
fn a_second_start_makes_none() {
    let root = Root::new("second");
    seed_prebuilt(&root.0).expect("first");
    let after_first = texts(&root.mine());
    assert_eq!(seed_prebuilt(&root.0).expect("second"), Vec::<String>::new());
    assert_eq!(texts(&root.mine()), after_first);
}

#[test]
fn a_deleted_copy_stays_deleted() {
    let root = Root::new("deleted");
    seed_prebuilt(&root.0).expect("first");
    delete_deck(&root.0, "Luffy").expect("deleted");
    assert_eq!(seed_prebuilt(&root.0).expect("second"), Vec::<String>::new());
    assert!(texts(&root.mine()).iter().all(|(n, _)| n != "Luffy.txt"), "Luffy didn't come back");
}

#[test]
fn my_own_buggy_is_untouched_and_the_copy_has_another_name() {
    let root = Root::new("own");
    std::fs::create_dir_all(root.mine()).expect("my decks");
    let own = b"1xOP09-042\n4xOP09-056\n";
    std::fs::write(root.mine().join("Buggy.txt"), own).expect("a deck of mine");
    let made = seed_prebuilt(&root.0).expect("the copies are made");
    assert!(made.contains(&"Buggy copy".to_owned()), "{made:?}");
    assert!(!made.contains(&"Buggy".to_owned()));
    assert_eq!(std::fs::read(root.mine().join("Buggy.txt")).expect("still there"), own, "byte for byte");
    let copy = std::fs::read(root.mine().join("Buggy copy.txt")).expect("the copy");
    let training = std::fs::read(root.0.join("decks/buggy_user.txt")).expect("the training deck");
    assert_eq!(cards(&copy), cards(&training));
}

#[test]
fn a_folder_that_cant_be_written_fails_in_words_and_changes_nothing() {
    use std::os::unix::fs::PermissionsExt;
    let root = Root::new("readonly");
    std::fs::create_dir_all(root.mine()).expect("my decks");
    std::fs::set_permissions(root.mine(), std::fs::Permissions::from_mode(0o555)).expect("read only");
    let why = seed_prebuilt(&root.0).expect_err("it fails");
    assert!(!why.to_string().is_empty());
    assert!(texts(&root.mine()).is_empty(), "nothing was written");
    std::fs::set_permissions(root.mine(), std::fs::Permissions::from_mode(0o755)).expect("writable again");
    assert_eq!(seed_prebuilt(&root.0).expect("tried again").len(), 4, "the next start tries again: no marker was left");
}

#[test]
fn a_copy_that_was_made_is_not_made_again_after_a_failure_and_a_deleted_one_stays_deleted() {
    let root = Root::new("partial");
    seed_prebuilt(&root.0).expect("all four");
    delete_deck(&root.0, "Robin").expect("deleted");
    // A training deck that came later is copied once, and the others are left be.
    std::fs::write(root.0.join("decks/zzz.txt"), "1xOP17-039\n").expect("a new training deck");
    let made = seed_prebuilt(&root.0).expect("the new deck is copied");
    assert_eq!(made, ["zzz copy"], "only the new one, named as a copy as Rocks is");
    assert!(texts(&root.mine()).iter().all(|(n, _)| n != "Robin.txt"), "Robin stays deleted");
}

#[test]
fn starts_at_the_same_moment_make_each_copy_once() {
    let root = Root::new("threads");
    let path = root.0.clone();
    let handles: Vec<_> = (0..6)
        .map(|_| {
            let path = path.clone();
            std::thread::spawn(move || seed_prebuilt(&path).map(|made| made.len()))
        })
        .collect();
    let total: usize = handles.into_iter().map(|h| h.join().expect("a thread").expect("no error")).sum();
    assert_eq!(total, 4);
    assert_eq!(texts(&root.mine()).len(), 4, "{:?}", texts(&root.mine()).iter().map(|t| &t.0).collect::<Vec<_>>());
}

fn mark(root: &Root, stem: &str) -> String {
    std::fs::read_to_string(root.mine().join(format!(".prebuilt-{stem}"))).unwrap_or_default()
}

/// The copy of a training deck as the app writes it, for a test that leaves one lying about.
fn copy_text_of(root: &Root, stem: &str) -> String {
    std::fs::read_to_string(root.0.join(format!("decks/{stem}.txt"))).expect("a training deck")
}

#[test]
fn killed_after_the_mark_before_the_copy_the_copy_is_made_at_the_next_start() {
    let root = Root::new("kill-mark");
    std::fs::create_dir_all(root.mine()).expect("my decks");
    std::fs::write(root.mine().join(".prebuilt-rocks"), "making Rocks copy").expect("the mark");
    std::fs::write(root.mine().join(".prebuilt-rocks.9-9.copy"), copy_text_of(&root, "rocks")).expect("the temporary file");
    let mut made = seed_prebuilt(&root.0).expect("the next start");
    made.sort();
    assert_eq!(made, ["Buggy", "Luffy", "Robin", "Rocks copy"]);
    assert!(root.mine().join("Rocks copy.txt").is_file());
    assert!(!root.mine().join("Rocks copy 2.txt").exists(), "one copy only");
    assert_eq!(mark(&root, "rocks"), "done");
}

#[test]
fn killed_after_the_copy_before_done_it_counts_as_done_and_a_deleted_copy_stays_deleted() {
    let root = Root::new("kill-done");
    std::fs::create_dir_all(root.mine()).expect("my decks");
    std::fs::write(root.mine().join(".prebuilt-rocks"), "making Rocks copy").expect("the mark");
    std::fs::write(root.mine().join("Rocks copy.txt"), copy_text_of(&root, "rocks")).expect("the copy");
    let made = seed_prebuilt(&root.0).expect("the next start");
    assert!(!made.contains(&"Rocks copy".to_owned()), "it was made already: {made:?}");
    assert!(!root.mine().join("Rocks copy 2.txt").exists());
    assert_eq!(mark(&root, "rocks"), "done");
    delete_deck(&root.0, "Rocks copy").expect("deleted");
    assert_eq!(seed_prebuilt(&root.0).expect("and after"), Vec::<String>::new());
    assert!(!root.mine().join("Rocks copy.txt").exists(), "it stays deleted");
}

#[test]
fn killed_after_the_temporary_file_before_the_mark_nothing_doubles() {
    let root = Root::new("kill-temp");
    std::fs::create_dir_all(root.mine()).expect("my decks");
    std::fs::write(root.mine().join(".prebuilt-rocks.9-9.copy"), copy_text_of(&root, "rocks")).expect("the temporary file");
    assert_eq!(seed_prebuilt(&root.0).expect("a start").len(), 4);
    assert_eq!(texts(&root.mine()).len(), 4);
}

#[test]
fn a_training_file_that_cant_be_read_doesnt_stop_the_others() {
    let root = Root::new("unreadable");
    std::fs::write(root.0.join("decks/aaa.txt"), [0xff, 0xfe, 0xfd]).expect("a file that isn't text");
    let why = seed_prebuilt(&root.0).expect_err("it says so");
    let line = why.to_string();
    assert!(line.contains("aaa") && !line.contains('\n'), "one plain line that names it: {line}");
    assert_eq!(texts(&root.mine()).len(), 4, "the other four were made: {:?}", texts(&root.mine()).iter().map(|t| &t.0).collect::<Vec<_>>());
    std::fs::write(root.0.join("decks/aaa.txt"), "1xOP17-039\n").expect("mended");
    assert_eq!(seed_prebuilt(&root.0).expect("the next start"), ["aaa copy"], "only the one that failed");
}
