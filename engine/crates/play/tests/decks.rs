//! The deck list: every `*.txt`, offered or refused with a reason.

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use optcg_cards::testing::set_db;
use optcg_cards::{DeckFormat, DeckList, repo_path};
use optcg_play::decks::{
    DeckFile, Held, How, Origin, Run, SaveDeckError, deck_choices, deck_text, delete_deck, delete_deck_keeping, discard_unsaved, list_text,
    nearest_name, notes_of, offered_unsaved, read_bytes, read_list, save_deck, save_deck_from, unsaved_bytes,
};
use optcg_play::session::{First, GameSetup, Session};
use optcg_core::Seat;

#[test]
fn deck_choices_offer_rocks_and_buggy_and_refuse_the_others() {
    let db = common::db();
    let root = root_with_training("offer-training");
    let choices = deck_choices(&root.join("decks"), &db);
    let names: Vec<&str> = choices.iter().map(|c| c.file.name.as_str()).collect();
    assert_eq!(names, ["buggy_user", "luffy_rg", "robin_gy", "rocks"]);

    let by = |name: &str| choices.iter().find(|c| c.file.name == name).expect(name);
    assert_eq!(by("rocks").refusal, None);
    assert_eq!(by("buggy_user").refusal, None);
    let luffy = by("luffy_rg")
        .refusal
        .as_deref()
        .expect("luffy_rg is refused");
    assert!(luffy.starts_with("16 of 17"), "{luffy}");
    assert!(
        luffy.ends_with("different cards can't be played yet"),
        "{luffy}"
    );
    assert!(by("robin_gy").refusal.is_some());
    assert!(
        by("rocks").file.text.starts_with("1x"),
        "the text is the file's"
    );
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[test]
fn a_deck_file_that_does_not_parse_says_why() {
    let dir = common::temp_dir("decks");
    std::fs::write(dir.join("broken.txt"), "garbage\n").expect("write");
    std::fs::write(dir.join("notes.md"), "not a deck").expect("write");
    let rocks = std::fs::read_to_string(repo_path("decks/rocks.txt")).expect("rocks");
    std::fs::write(dir.join("a.txt"), rocks).expect("write");

    let choices = deck_choices(&dir, &common::db());
    let names: Vec<&str> = choices.iter().map(|c| c.file.name.as_str()).collect();
    assert_eq!(names, ["a", "broken"], "only *.txt, sorted by name");
    assert_eq!(choices[0].refusal, None);
    assert_eq!(
        choices[1].refusal.as_deref(),
        Some("deck line 1 is not NxCARDID: \"garbage\"")
    );
    std::fs::remove_dir_all(&dir).expect("clean up");
}

#[test]
fn a_missing_folder_offers_no_decks() {
    let dir = common::temp_dir("decks-missing");
    std::fs::remove_dir_all(&dir).expect("remove");
    assert!(deck_choices(&dir, &common::db()).is_empty());
}

const TRAINING: [&str; 4] = ["buggy_user", "luffy_rg", "robin_gy", "rocks"];

const BLACKBEARD: &str = "1xOP09-081\n4xOP09-089\n4xOP09-095\n4xOP11-083\n2xOP17-095\n4xEB05-046\n4xOP09-086\n4xOP18-080\n\
1xPRB02-015\n1xOP09-084\n4xOP10-082\n3xST27-003\n3xOP09-093\n4xOP09-096\n1xOP09-097\n3xOP09-098\n4xOP09-099\n";

/// A made-up project folder holding copies of the four training decks.
fn root_with_training(tag: &str) -> PathBuf {
    let root = common::temp_dir(tag);
    std::fs::create_dir_all(root.join("decks")).expect("decks folder");
    for name in TRAINING {
        std::fs::copy(repo_path(&format!("decks/{name}.txt")), root.join(format!("decks/{name}.txt"))).expect("copy");
    }
    root
}

/// Every file under `dir`, by path below it. A link is one entry holding where it points, and is
/// never followed.
fn tree(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(base: &Path, dir: &Path, found: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in std::fs::read_dir(dir).expect("read folder").map(|e| e.expect("entry")) {
            let path = entry.path();
            let kind = entry.file_type().expect("file type");
            let below = path.strip_prefix(base).expect("below").to_owned();
            if kind.is_symlink() {
                found.insert(below, std::fs::read_link(&path).expect("link").to_string_lossy().into_owned().into_bytes());
            } else if kind.is_dir() {
                found.insert(below, b"<folder>".to_vec());
                walk(base, &path, found);
            } else {
                found.insert(below, std::fs::read(&path).expect("read"));
            }
        }
    }
    let mut found = BTreeMap::new();
    walk(dir, dir, &mut found);
    found
}

fn blackbeard() -> DeckList {
    DeckList::read(BLACKBEARD).0
}

#[test]
fn a_name_never_reaches_another_folder() {
    let root = root_with_training("name-folder");
    let before = tree(&root);
    let list = blackbeard();
    for name in ["", " ", "..", ".", "../rocks", "../../rocks", "a/b", "a\\b", "mine/../rocks", "/etc/x", "rocks.txt", "x.txt", "a\0b", "tab\t"] {
        for replace in [false, true] {
            let error = save_deck(&root, name, &list, replace).expect_err(name);
            assert!(matches!(error, SaveDeckError::BadName(_)) || matches!(error, SaveDeckError::TrainingName(_)), "{name:?}: {error}");
        }
    }
    assert_eq!(tree(&root), before, "a refused name writes nothing anywhere");

    let path = save_deck(&root, "Black beard's 2nd-try_1", &list, false).expect("a good name saves");
    assert_eq!(path, root.join("decks/mine/Black beard's 2nd-try_1.txt"));
    assert_eq!(std::fs::read_to_string(&path).expect("file"), list.file_text());

    let again = save_deck(&root, "Black beard's 2nd-try_1", &list, false).expect_err("taken");
    assert!(matches!(again, SaveDeckError::Exists), "{again}");
    let mut other = list.clone();
    other.cards.pop();
    save_deck(&root, "Black beard's 2nd-try_1", &other, true).expect("replace is asked for");
    assert_eq!(std::fs::read_to_string(&path).expect("file"), other.file_text());

    let kept = tree(&root);
    let same_but_case = save_deck(&root, "BLACK BEARD'S 2ND-TRY_1", &list, false).expect_err("a name that differs by case is the same file");
    assert!(matches!(same_but_case, SaveDeckError::Exists), "{same_but_case}");
    assert_eq!(tree(&root), kept);

    let long = "a".repeat(41);
    assert!(matches!(save_deck(&root, &long, &list, false), Err(SaveDeckError::BadName(_))));
    save_deck(&root, &"a".repeat(40), &list, false).expect("40 characters are allowed");
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[test]
fn a_bad_name_says_what_is_allowed() {
    let root = root_with_training("name-words");
    let error = save_deck(&root, "a/b", &blackbeard(), false).expect_err("bad").to_string();
    assert_eq!(error, "A name can hold letters, digits, spaces, - _ and ' (up to 40 characters).");
    let error = save_deck(&root, "", &blackbeard(), false).expect_err("bad").to_string();
    assert_eq!(error, "Give the deck a name.");
    let error = save_deck(&root, "rocks", &blackbeard(), false).expect_err("bad").to_string();
    assert_eq!(error, "rocks is the name of a training deck. Pick another name.");
    let error = save_deck(&root, " pad", &blackbeard(), false).expect_err("bad").to_string();
    assert_eq!(error, "A name can't start or end with a space.");
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[test]
fn the_four_training_decks_are_never_written() {
    let root = root_with_training("four");
    let before = tree(&root);
    let list = blackbeard();
    let mut names: Vec<String> = Vec::new();
    for deck in TRAINING {
        names.extend([
            deck.to_owned(),
            deck.to_uppercase(),
            format!("{deck}.txt"),
            format!("../{deck}"),
            format!("../{deck}.txt"),
            format!("./{deck}"),
            format!("mine/../{deck}"),
            format!("mine/../../decks/{deck}"),
            format!("decks/{deck}"),
            format!("../decks/{deck}"),
            format!("{deck} "),
            format!(" {deck}"),
            format!("{deck}."),
            format!("{deck}/"),
            format!("{deck}\0"),
            format!("{deck}\n"),
            format!("{deck}\r\n"),
            format!("..\\{deck}"),
            format!("{deck}%00"),
            format!("{deck}\u{202e}"),
            format!("\u{2215}{deck}"),
            deck.replace('o', "\u{43e}"),
            format!("{deck}/../{deck}"),
            format!("~/{deck}"),
            format!("$HOME/{deck}"),
            format!("{}{deck}", "../".repeat(30)),
        ]);
    }
    names.extend(["deleted".into(), "deleted/rocks".into(), "mine".into(), "mine/rocks".into(), "*".into(), "?".into(), "-".into(), "--".into()]);
    for name in &names {
        for replace in [false, true] {
            if let Ok(path) = save_deck(&root, name, &list, replace) {
                assert_eq!(path.parent(), Some(root.join("decks/mine").as_path()), "{name:?} saved to {path:?}");
            }
            let _ = delete_deck(&root, name);
        }
    }
    let after = tree(&root);
    for (path, bytes) in &before {
        assert_eq!(after.get(path), Some(bytes), "{path:?} changed");
    }
    for path in after.keys().filter(|p| !before.contains_key(*p)) {
        assert!(path.starts_with("decks/mine"), "{path:?} appeared outside decks/mine");
    }
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[cfg(unix)]
#[test]
fn a_link_in_the_folder_of_mine_is_replaced_not_followed() {
    let root = root_with_training("link");
    std::fs::create_dir_all(root.join("decks/mine")).expect("mine");
    std::os::unix::fs::symlink("../rocks.txt", root.join("decks/mine/trap.txt")).expect("link");
    let before = std::fs::read(root.join("decks/rocks.txt")).expect("rocks");
    save_deck(&root, "trap", &blackbeard(), true).expect("replaces the link");
    assert_eq!(std::fs::read(root.join("decks/rocks.txt")).expect("rocks"), before);
    assert_eq!(std::fs::read_to_string(root.join("decks/mine/trap.txt")).expect("trap"), blackbeard().file_text());
    delete_deck(&root, "trap").expect("moves aside");
    assert_eq!(std::fs::read(root.join("decks/rocks.txt")).expect("rocks"), before);
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[test]
fn an_unfinished_deck_saves_and_reads_back() {
    let root = root_with_training("unfinished");
    let list = DeckList {
        format: DeckFormat::Unlimited,
        leader: None,
        cards: vec![("OP09-089".to_owned(), 1), ("OP09-095".to_owned(), 3), ("OP99-001".to_owned(), 2)],
    };
    save_deck(&root, "half done", &list, false).expect("an unfinished deck saves");
    let choices = deck_choices(&root.join("decks"), &set_db("1.45b"));
    let mine = choices.iter().find(|c| c.file.name == "half done").expect("it is offered");
    assert_eq!(mine.origin, Origin::Mine);
    assert_eq!(mine.list, list);
    let refusal = mine.refusal.as_deref().expect("it can't be played");
    assert!(refusal.starts_with("6 of 50 cards and "), "{refusal}");
    assert!(refusal.ends_with(" more"), "{refusal}");
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[test]
fn decks_of_mine_come_first_and_say_why_they_are_refused() {
    let root = root_with_training("mine-first");
    let db = set_db("1.45b");
    let mut short = blackbeard();
    short.cards[0].1 = 3;
    save_deck(&root, "short", &short, false).expect("saves");
    let mut headless = short.clone();
    headless.leader = None;
    save_deck(&root, "headless", &headless, false).expect("saves");
    let mut rocks = DeckList::read(&std::fs::read_to_string(root.join("decks/rocks.txt")).expect("rocks")).0;
    rocks.format = DeckFormat::Unlimited;
    save_deck(&root, "rocks again", &rocks, false).expect("saves");
    save_deck(&root, "blackbeard", &blackbeard(), false).expect("saves");

    let choices = deck_choices(&root.join("decks"), &db);
    let seen: Vec<(&str, Origin)> = choices.iter().map(|c| (c.file.name.as_str(), c.origin)).collect();
    assert_eq!(
        seen,
        [
            ("blackbeard", Origin::Mine),
            ("headless", Origin::Mine),
            ("rocks again", Origin::Mine),
            ("short", Origin::Mine),
            ("buggy_user", Origin::Training),
            ("luffy_rg", Origin::Training),
            ("robin_gy", Origin::Training),
            ("rocks", Origin::Training),
        ]
    );
    let by = |name: &str| choices.iter().find(|c| c.file.name == name).expect(name);
    assert_eq!(by("short").refusal.as_deref(), Some("49 of 50 cards"));
    assert_eq!(by("headless").refusal.as_deref(), Some("49 of 50 cards and 1 more"));
    assert_eq!(by("rocks again").refusal, None, "legal in Unlimited, and every card of it plays");
    let legal_but_not_playable = by("blackbeard").refusal.as_deref().expect("Blackbeard's cards aren't all playable yet");
    assert!(legal_but_not_playable.ends_with(" different cards can't be played yet"), "{legal_but_not_playable}");
    assert!(by("short").file.text.starts_with("1xOP09-081\n"), "the text is the file's");
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[test]
fn a_training_deck_is_judged_only_by_its_cards() {
    let root = root_with_training("training-judged");
    let choices = deck_choices(&root.join("decks"), &set_db("1.45b"));
    for choice in &choices {
        assert_eq!(choice.origin, Origin::Training);
        assert_eq!(choice.list.format, DeckFormat::Unlimited, "{}", choice.file.name);
    }
    let rocks = choices.iter().find(|c| c.file.name == "rocks").expect("rocks");
    assert_eq!(rocks.refusal, None);
    let mut read = DeckList::read(&rocks.file.text).0;
    read.format = DeckFormat::Unlimited;
    assert_eq!(rocks.list, read);
    let luffy = choices.iter().find(|c| c.file.name == "luffy_rg").expect("luffy");
    assert!(luffy.refusal.as_deref().expect("refused").ends_with("different cards can't be played yet"));
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[test]
fn a_deleted_deck_is_moved_aside_not_lost() {
    let root = root_with_training("delete");
    let list = blackbeard();
    save_deck(&root, "gone", &list, false).expect("saves");
    delete_deck(&root, "gone").expect("deletes");
    assert!(!root.join("decks/mine/gone.txt").exists());
    assert_eq!(std::fs::read_to_string(root.join("decks/mine/deleted/gone.txt")).expect("kept"), list.file_text());
    assert!(deck_choices(&root.join("decks"), &set_db("1.45b")).iter().all(|c| c.file.name != "gone"));

    let mut second = list.clone();
    second.cards.pop();
    save_deck(&root, "gone", &second, false).expect("the name is free again");
    delete_deck(&root, "gone").expect("deletes");
    assert_eq!(std::fs::read_to_string(root.join("decks/mine/deleted/gone.txt")).expect("kept"), list.file_text());
    assert_eq!(std::fs::read_to_string(root.join("decks/mine/deleted/gone-2.txt")).expect("kept too"), second.file_text());

    assert_eq!(delete_deck(&root, "never was").expect_err("no such deck").kind(), std::io::ErrorKind::NotFound);
    assert_eq!(delete_deck(&root, "rocks").expect_err("not mine").kind(), std::io::ErrorKind::NotFound);
    assert!(root.join("decks/rocks.txt").exists());
    assert_eq!(delete_deck(&root, "../decks/rocks").expect_err("bad name").kind(), std::io::ErrorKind::InvalidInput);
    std::fs::remove_dir_all(&root).expect("clean up");
}

/// What every file of `dir` holds, sorted.
fn texts_in(dir: &Path) -> Vec<String> {
    let mut texts: Vec<String> = names_in(dir)
        .into_iter()
        .filter(|name| dir.join(name).is_file())
        .map(|name| std::fs::read_to_string(dir.join(name)).expect("read"))
        .collect();
    texts.sort();
    texts
}

/// Two decks deleted at the same moment, one named like the other's free name in `deleted`: each
/// takes a name of its own, and both are kept. 400 rounds, since a lost deck depends on timing.
#[test]
fn two_deletes_at_the_same_moment_never_lose_a_deck() {
    let root = root_with_training("delete-race");
    let (mine, deleted) = (root.join("decks/mine"), root.join("decks/mine/deleted"));
    let mut lost = Vec::new();
    for round in 0..400 {
        let _ = std::fs::remove_dir_all(&mine);
        std::fs::create_dir_all(&deleted).expect("deleted folder");
        std::fs::write(deleted.join("a.txt"), "1xOP09-089\n").expect("an old deleted deck");
        std::fs::write(mine.join("a.txt"), "3xOP09-089\n").expect("deck a");
        std::fs::write(mine.join("a-2.txt"), "2xOP09-089\n").expect("deck a-2");
        let barrier = std::sync::Barrier::new(2);
        let results: Vec<std::io::Result<()>> = std::thread::scope(|scope| {
            let deletes: Vec<_> = ["a", "a-2"]
                .into_iter()
                .map(|name| {
                    let (root, barrier) = (&root, &barrier);
                    scope.spawn(move || {
                        barrier.wait();
                        delete_deck(root, name)
                    })
                })
                .collect();
            deletes.into_iter().map(|d| d.join().expect("no panic")).collect()
        });
        let kept = texts_in(&deleted);
        if results.iter().any(Result::is_err) || kept != ["1xOP09-089\n", "2xOP09-089\n", "3xOP09-089\n"] || names_in(&deleted).len() != 3 {
            lost.push(format!("round {round}: {results:?} kept {kept:?} {:?}", names_in(&deleted)));
        }
        assert!(!mine.join("a.txt").exists() && !mine.join("a-2.txt").exists(), "round {round}: a deck is still in mine");
    }
    assert!(lost.is_empty(), "{} of 400 rounds lost or refused a deck:\n{}", lost.len(), lost.iter().take(5).cloned().collect::<Vec<_>>().join("\n"));
}

/// The same deck deleted by several at once: one moves it, the others find nothing, and no empty
/// file is left behind.
#[test]
fn the_same_deck_deleted_at_the_same_moment_is_kept_once_with_no_empty_file_left() {
    let root = root_with_training("delete-race-same");
    let (mine, deleted) = (root.join("decks/mine"), root.join("decks/mine/deleted"));
    for round in 0..400 {
        let _ = std::fs::remove_dir_all(&mine);
        std::fs::create_dir_all(&mine).expect("mine");
        std::fs::write(mine.join("a.txt"), "3xOP09-089\n").expect("deck a");
        let barrier = std::sync::Barrier::new(4);
        let results: Vec<std::io::Result<()>> = std::thread::scope(|scope| {
            let deletes: Vec<_> = (0..4)
                .map(|_| {
                    let (root, barrier) = (&root, &barrier);
                    scope.spawn(move || {
                        barrier.wait();
                        delete_deck(root, "a")
                    })
                })
                .collect();
            deletes.into_iter().map(|d| d.join().expect("no panic")).collect()
        });
        assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1, "round {round}: {results:?}");
        for failed in results.iter().filter_map(|r| r.as_ref().err()) {
            assert_eq!(failed.kind(), std::io::ErrorKind::NotFound, "round {round}: {failed}");
        }
        assert_eq!(texts_in(&deleted), ["3xOP09-089\n"], "round {round}: {:?}", names_in(&deleted));
        assert_eq!(names_in(&deleted).len(), 1, "round {round}");
    }
}

#[cfg(unix)]
#[test]
fn a_delete_whose_move_fails_leaves_the_deck_and_no_empty_file() {
    use std::os::unix::fs::PermissionsExt;
    let root = root_with_training("delete-fails");
    save_deck(&root, "a", &blackbeard(), false).expect("saves");
    let (mine, deleted) = (root.join("decks/mine"), root.join("decks/mine/deleted"));
    std::fs::create_dir_all(&deleted).expect("deleted folder");
    std::fs::write(deleted.join("a.txt"), "an older deck").expect("an older deck");
    let before = tree(&root);
    std::fs::set_permissions(&mine, std::fs::Permissions::from_mode(0o555)).expect("chmod");
    let result = delete_deck(&root, "a");
    std::fs::set_permissions(&mine, std::fs::Permissions::from_mode(0o755)).expect("chmod back");
    result.expect_err("the move can't happen in a folder that can't be written");
    assert_eq!(tree(&root), before, "the deck is where it was, the older deck is whole, no empty file is left");
    delete_deck(&root, "a").expect("it deletes once the folder can be written");
    assert_eq!(names_in(&deleted), ["a-2.txt", "a.txt"]);
}

#[test]
fn a_saved_game_keeps_no_comment_line_of_a_deck_file() {
    let rocks = std::fs::read_to_string(repo_path("decks/rocks.txt")).expect("rocks");
    let mut unlimited = DeckList::read(&rocks).0;
    unlimited.format = DeckFormat::Unlimited;
    let file = |name: &str, text: String| DeckFile { name: name.to_owned(), text };
    let setup = GameSetup {
        mine: file("mine", unlimited.file_text()),
        bots: file("rocks", rocks.clone()),
        me: Seat::P0,
        first: First::Me,
        seed: 7,
    };
    assert!(setup.mine.text.starts_with("// Unlimited\n"));
    let session = Session::start(common::db(), &setup, common::STARTED).expect("starts");
    let saved = &session.playtest().saved.decks;
    assert_eq!(saved[0], unlimited.copy_text());
    assert_eq!(saved[1], rocks, "a deck without comment lines is stored as it was");
}

/// The names in `dir` but the folder `deleted`, where a replace keeps what it replaced.
fn without_deleted(dir: &Path) -> Vec<String> {
    names_in(dir).into_iter().filter(|n| n != "deleted").collect()
}

fn names_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> =
        std::fs::read_dir(dir).map(|d| d.map(|e| e.expect("entry").file_name().into_string().expect("utf8")).collect()).unwrap_or_default();
    names.sort();
    names
}

#[cfg(unix)]
#[test]
fn a_link_at_mine_or_deleted_stops_save_and_delete_with_nothing_changed() {
    use std::os::unix::fs::symlink;
    let list = blackbeard();

    let root = root_with_training("mine-is-link");
    symlink(".", root.join("decks/mine")).expect("link");
    let before = tree(&root);
    for name in TRAINING.into_iter().chain(["new one", "rocks again"]) {
        for replace in [false, true] {
            let saved = save_deck(&root, name, &list, replace).expect_err(name).to_string();
            assert!(saved.contains("decks/mine") && saved.contains("link"), "{saved}");
        }
        let deleted = delete_deck(&root, name).expect_err(name).to_string();
        assert!(deleted.contains("decks/mine") && deleted.contains("link"), "{deleted}");
    }
    assert_eq!(tree(&root), before, "a link at decks/mine: nothing is written, moved or made");

    let root = root_with_training("mine-is-link-elsewhere");
    let elsewhere = common::temp_dir("mine-elsewhere");
    symlink(&elsewhere, root.join("decks/mine")).expect("link");
    save_deck(&root, "a", &list, false).expect_err("a link");
    assert_eq!(names_in(&elsewhere), Vec::<String>::new());

    let root = root_with_training("deleted-is-link");
    save_deck(&root, "a", &list, false).expect("saves");
    let outside = common::temp_dir("deleted-outside");
    symlink(&outside, root.join("decks/mine/deleted")).expect("link");
    let before = tree(&root);
    let error = delete_deck(&root, "a").expect_err("deleted is a link").to_string();
    assert!(error.contains("decks/mine/deleted") && error.contains("link"), "{error}");
    assert_eq!(tree(&root), before, "the deck stays where it was");
    assert_eq!(names_in(&outside), Vec::<String>::new(), "nothing goes outside the project");
    for replace in [false, true] {
        let saved = save_deck(&root, "b", &list, replace).expect_err("deleted is a link").to_string();
        assert!(saved.contains("decks/mine/deleted") && saved.contains("link"), "{saved}");
    }
    assert_eq!(tree(&root), before, "a link at deleted: saving writes nothing either");
    assert_eq!(names_in(&outside), Vec::<String>::new());

    let root = root_with_training("deleted-is-file");
    save_deck(&root, "a", &list, false).expect("saves");
    std::fs::write(root.join("decks/mine/deleted"), "a file").expect("file");
    assert!(delete_deck(&root, "a").is_err());
    assert!(root.join("decks/mine/a.txt").exists());
    let before = tree(&root);
    assert!(save_deck(&root, "b", &list, false).is_err(), "deleted is a file: nothing is saved");
    assert_eq!(tree(&root), before);
}

#[test]
fn every_deck_listed_under_mine_can_be_deleted_whatever_its_name_and_a_training_deck_never_is() {
    let root = root_with_training("delete-any");
    let mine = root.join("decks/mine");
    std::fs::create_dir_all(&mine).expect("mine");
    let text = blackbeard().file_text();
    for name in ["rocks", "X (unsaved)", "Big"] {
        std::fs::write(mine.join(format!("{name}.txt")), &text).expect("a hand-made file");
    }
    std::fs::write(mine.join("SHOUT.TXT"), &text).expect("a file with a big extension");
    let db = set_db("1.45b");
    let listed: Vec<String> = optcg_play::decks::listed_decks(&root.join("decks"), &db)
        .into_iter()
        .filter(|l| l.choice.origin == Origin::Mine)
        .map(|l| l.choice.file.name)
        .collect();
    assert_eq!(listed, ["Big", "SHOUT", "X (unsaved)", "rocks"], "a .TXT is a deck too");
    for name in &listed {
        delete_deck(&root, name).unwrap_or_else(|e| panic!("{name}: {e}"));
    }
    assert!(root.join("decks/rocks.txt").is_file(), "the training deck is where it was");
    assert_eq!(texts_in(&mine.join("deleted")).len(), 4);
    assert_eq!(delete_deck(&root, "rocks").expect_err("none of mine now").kind(), std::io::ErrorKind::NotFound);
    assert!(root.join("decks/rocks.txt").is_file(), "a training deck isn't one of mine");
    assert_eq!(delete_deck(&root, "../rocks").expect_err("a path").kind(), std::io::ErrorKind::InvalidInput);
    std::fs::remove_dir_all(&root).expect("clean up");
}

/// The text of a training deck as one reader gives it back: the file.
fn text_of(name: &str) -> String {
    std::fs::read_to_string(repo_path(&format!("decks/{name}.txt"))).expect("deck")
}

#[test]
fn the_training_decks_come_out_of_the_one_reader_as_the_file_they_are() {
    for name in TRAINING {
        let text = text_of(name);
        let (list, unread) = DeckList::read(&text);
        assert!(unread.is_empty(), "{name}: {unread:?}");
        assert_eq!(list.copy_text(), text, "{name}: byte for byte");
    }
}

#[test]
fn a_saved_game_stores_the_decks_copy_text_and_the_training_decks_are_unchanged() {
    for (mine, bots) in [("rocks", "buggy_user"), ("buggy_user", "rocks")] {
        let setup = GameSetup { mine: common::deck_file(mine), bots: common::deck_file(bots), me: Seat::P0, first: First::Me, seed: 3 };
        let session = Session::start(common::db(), &setup, common::STARTED).expect("starts");
        assert_eq!(session.playtest().saved.decks, [text_of(mine), text_of(bots)], "{mine} vs {bots}");
    }

    let rocks = text_of("rocks");
    let untidy = rocks
        .lines()
        .enumerate()
        .map(|(i, l)| match i {
            0 => format!("\u{feff}// Unlimited\r\n{}", l.to_lowercase()),
            1 => l.replacen("x", " x ", 1),
            2 => format!("{l}_p1"),
            _ => l.to_owned(),
        })
        .collect::<Vec<_>>()
        .join("\r\n")
        + "\r\n10xDON!!\r\n";
    let setup = GameSetup {
        mine: DeckFile { name: "untidy".to_owned(), text: untidy },
        bots: common::deck_file("buggy_user"),
        me: Seat::P0,
        first: First::Me,
        seed: 3,
    };
    let session = Session::start(common::db(), &setup, common::STARTED).expect("an untidy file is the same deck");
    assert_eq!(session.playtest().saved.decks[0], rocks, "the game keeps the deck's own lines, the Leader first");
}

#[test]
fn a_game_refuses_a_deck_file_with_a_line_it_couldnt_read_and_says_which() {
    let rocks = text_of("rocks");
    let mut lines: Vec<&str> = rocks.lines().collect();
    lines.insert(3, "+4xOP17-055");
    let setup = GameSetup {
        mine: DeckFile { name: "odd".to_owned(), text: lines.join("\n") },
        bots: common::deck_file("buggy_user"),
        me: Seat::P0,
        first: First::Me,
        seed: 3,
    };
    let error = Session::start(common::db(), &setup, common::STARTED).err().expect("refused").to_string();
    assert_eq!(error, "Deck odd: deck line 4 is not NxCARDID: \"+4xOP17-055\"");
}

/// What the old code said of a hand-made file that plays: nothing.
#[test]
fn a_deck_file_the_reader_understands_is_offered_with_no_untrue_refusal() {
    let root = root_with_training("hand-made");
    let mine = root.join("decks/mine");
    std::fs::create_dir_all(&mine).expect("mine");
    let rocks = text_of("rocks");
    let leader_last = {
        let mut lines: Vec<&str> = rocks.lines().collect();
        let first = lines.remove(0);
        lines.push(first);
        lines.join("\n")
    };
    let files = [
        ("plain", format!("// Unlimited\n{rocks}")),
        ("don", format!("// Unlimited\n{rocks}10xDon\n")),
        ("bom", format!("\u{feff}// Unlimited\n{rocks}")),
        ("indent", format!(" // Unlimited\n{rocks}")),
        ("lower", format!("// Unlimited\n{}", rocks.to_lowercase())),
        ("art", format!("// Unlimited\n{}", rocks.replacen("\n4x", "\n4x ", 1))),
        ("suffix", format!("// Unlimited\n{}", rocks.replacen("OP17-055", "OP17-055_p1", 1))),
        ("crlf", format!("// Unlimited\r\n{}", rocks.replace('\n', "\r\n"))),
        ("old mac", format!("// Unlimited\r{}", rocks.replace('\n', "\r"))),
        ("leader last", format!("// Unlimited\n{leader_last}")),
    ];
    for (name, text) in &files {
        std::fs::write(mine.join(format!("{name}.txt")), text).expect("write");
    }
    let choices = deck_choices(&root.join("decks"), &set_db("1.45b"));
    for (name, _) in &files {
        let choice = choices.iter().find(|c| c.origin == Origin::Mine && c.file.name == *name).expect(name);
        assert_eq!(choice.refusal, None, "{name}");
        assert_eq!(choice.list.copy_text(), rocks, "{name}: read as the rocks deck");
    }
}

#[test]
fn a_deck_of_mine_with_a_line_that_cant_be_read_is_refused_and_names_it() {
    let root = root_with_training("unread-mine");
    let mine = root.join("decks/mine");
    std::fs::create_dir_all(&mine).expect("mine");
    let rocks = text_of("rocks");
    std::fs::write(mine.join("odd.txt"), format!("{rocks}Marshall D. Teach\n+4xOP17-055\n")).expect("write");
    let choices = deck_choices(&root.join("decks"), &set_db("1.45b"));
    let odd = choices.iter().find(|c| c.file.name == "odd").expect("offered");
    let refusal = odd.refusal.as_deref().expect("refused");
    assert!(refusal.starts_with("Can't read the line \"Marshall D. Teach\""), "{refusal}");
    assert!(refusal.ends_with(" and 1 more"), "{refusal}");
}

#[test]
fn an_unknown_card_in_the_first_line_is_one_problem_not_a_deck_of_51() {
    let root = root_with_training("unknown-leader");
    let list = DeckList::read(&BLACKBEARD.replacen("1xOP09-081", "1xOP99-001", 1)).0;
    save_deck(&root, "newer leader", &list, false).expect("saves");
    let choices = deck_choices(&root.join("decks"), &set_db("1.45b"));
    let choice = choices.iter().find(|c| c.file.name == "newer leader").expect("offered");
    assert_eq!(choice.refusal.as_deref(), Some("No Leader and 1 more"));
}

#[test]
fn a_leftover_temporary_file_doesnt_stop_a_save() {
    let root = root_with_training("stale-temp");
    let list = blackbeard();
    let path = save_deck(&root, "a", &list, false).expect("saves");
    let mine = root.join("decks/mine");
    for name in ["a", "b"] {
        std::fs::write(mine.join(format!(".{name}.{}.tmp", std::process::id())), "left by a crash").expect("stale");
    }
    let mut other = list.clone();
    other.cards.pop();
    save_deck(&root, "a", &other, true).expect("replaces despite the leftover");
    assert_eq!(std::fs::read_to_string(&path).expect("file"), other.file_text());
    save_deck(&root, "b", &other, false).expect("a new name saves the first time");
}

#[test]
fn saves_at_the_same_moment_each_get_their_own_temporary_file() {
    let list = blackbeard();
    let root = root_with_training("same-moment");
    let results: Vec<Result<PathBuf, String>> = std::thread::scope(|scope| {
        let saves: Vec<_> = (0..8).map(|_| scope.spawn(|| save_deck(&root, "a", &list, true).map_err(|e| e.to_string()))).collect();
        saves.into_iter().map(|s| s.join().expect("no panic")).collect()
    });
    assert!(results.iter().all(Result::is_ok), "{results:?}");
    assert_eq!(std::fs::read_to_string(root.join("decks/mine/a.txt")).expect("file"), list.file_text());
    assert_eq!(without_deleted(&root.join("decks/mine")), ["a.txt"], "no temporary file is left");

    let root = root_with_training("same-moment-new");
    let results: Vec<Result<PathBuf, String>> = std::thread::scope(|scope| {
        let saves: Vec<_> = (0..8).map(|_| scope.spawn(|| save_deck(&root, "a", &list, false).map_err(|e| e.to_string()))).collect();
        saves.into_iter().map(|s| s.join().expect("no panic")).collect()
    });
    assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1, "one save makes the deck: {results:?}");
    for failed in results.iter().filter_map(|r| r.as_ref().err()) {
        assert_eq!(failed, "A deck with that name is already saved.");
    }
    assert_eq!(std::fs::read_to_string(root.join("decks/mine/a.txt")).expect("file"), list.file_text());
    assert_eq!(without_deleted(&root.join("decks/mine")), ["a.txt"]);
}

#[cfg(unix)]
#[test]
fn a_folder_that_cant_be_written_says_so_not_that_the_deck_exists() {
    use std::os::unix::fs::PermissionsExt;
    let root = root_with_training("read-only");
    let list = blackbeard();
    save_deck(&root, "a", &list, false).expect("saves");
    let mine = root.join("decks/mine");
    std::fs::set_permissions(&mine, std::fs::Permissions::from_mode(0o555)).expect("chmod");
    let mut other = list.clone();
    other.cards.pop();
    let error = save_deck(&root, "a", &other, true);
    let error_new = save_deck(&root, "fresh", &other, false);
    std::fs::set_permissions(&mine, std::fs::Permissions::from_mode(0o755)).expect("chmod back");
    for error in [error, error_new] {
        let error = error.expect_err("can't write");
        assert!(matches!(error, SaveDeckError::Io(_)), "{error}");
        assert!(error.to_string().starts_with("The deck wasn't saved: "), "{error}");
    }
    assert_eq!(std::fs::read_to_string(mine.join("a.txt")).expect("old deck"), list.file_text(), "the old deck is whole");
}

#[test]
fn saving_blackbeard_over_blackbeard_leaves_the_new_spelling() {
    let root = root_with_training("spelling");
    let list = blackbeard();
    save_deck(&root, "Blackbeard", &list, false).expect("saves");
    let mut other = list.clone();
    other.cards.pop();
    let path = save_deck(&root, "blackbeard", &other, true).expect("replaces");
    let mine = root.join("decks/mine");
    assert_eq!(without_deleted(&mine), ["blackbeard.txt"]);
    assert_eq!(path, mine.join("blackbeard.txt"));
    assert_eq!(std::fs::read_to_string(&path).expect("file"), other.file_text());
    assert!(matches!(save_deck(&root, "BLACKBEARD", &list, false), Err(SaveDeckError::Exists)));
}

/// Names this disk may treat as one file though lower-casing doesn't join them.
const FOLDED: [(&str, &str); 7] = [
    ("Blackbeard", "blackbeard"),
    ("stra\u{df}e", "STRASSE"),
    ("Bo\u{17f}\u{17f}", "Boss"),
    ("\u{fb01}n", "fin"),
    ("\u{3a3}", "\u{3c2}"),
    ("caf\u{e9}", "CAF\u{c9}"),
    ("\u{d55c}", "\u{1112}\u{1161}\u{11ab}"),
];

#[test]
fn saving_over_a_deck_leaves_the_new_spelling_whatever_the_letters() {
    let list = blackbeard();
    let mut other = list.clone();
    other.cards.pop();
    let mut folded = 0;
    for (old, new) in FOLDED {
        let root = root_with_training("fold");
        let first = save_deck(&root, old, &list, false).expect("saves");
        let mine = root.join("decks/mine");
        let same_file = matches!(save_deck(&root, new, &other, false), Err(SaveDeckError::Exists));
        let path = save_deck(&root, new, &other, true).unwrap_or_else(|e| panic!("{old:?} -> {new:?}: {e}"));
        if !same_file {
            assert_ne!(path, first, "{old:?} and {new:?} are two decks on this disk");
            continue;
        }
        folded += 1;
        let names = without_deleted(&mine);
        assert_eq!(names.len(), 1, "{old:?} -> {new:?}: {names:?}");
        assert_eq!(names[0], format!("{new}.txt"), "{old:?} -> {new:?}: the name keeps its old letters");
        assert_eq!(path, mine.join(format!("{new}.txt")), "{old:?} -> {new:?}");
        assert_eq!(std::fs::read_to_string(&path).expect("the returned path opens"), other.file_text());
        std::fs::remove_dir_all(&root).expect("clean up");
    }
    eprintln!("{folded} of {} pairs are one file on this disk", FOLDED.len());
    assert!(folded >= 5, "only {folded} pairs are one file on this disk");
}

#[test]
fn the_letters_of_a_name_that_this_disk_folds_are_tested_here() {
    let root = root_with_training("fold-precondition");
    save_deck(&root, "stra\u{df}e", &blackbeard(), false).expect("saves");
    let again = save_deck(&root, "STRASSE", &blackbeard(), false);
    assert!(matches!(again, Err(SaveDeckError::Exists)), "this disk doesn't fold sharp s: {again:?}");
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[test]
fn every_saved_playtest_still_opens_and_its_decks_are_what_the_one_reader_writes() {
    let dir = repo_path("engine/playtests");
    let mut opened = 0;
    for path in std::fs::read_dir(dir).expect("playtests").map(|e| e.expect("entry").path()) {
        if path.extension().is_none_or(|x| x != "json") {
            continue;
        }
        let file = optcg_play::playtest::Playtest::load(&path).expect("the file loads");
        for deck in &file.saved.decks {
            let (list, unread) = DeckList::read(deck);
            assert!(unread.is_empty(), "{}: {unread:?}", path.display());
            assert_eq!(&list.copy_text(), deck, "{}: a saved deck is its copy text", path.display());
        }
        let moves = file.saved.choices.len() as u64;
        let session = Session::resume(common::db(), file).unwrap_or_else(|e| panic!("{}: {e:?}", path.display()));
        assert_eq!(session.serial(), moves, "{}", path.display());
        opened += 1;
    }
    assert_eq!(opened, 8, "Zach's eight saved games");
}

// ---- the rule above all: no deck of Zach's is ever lost ---------------------------------------

fn held_of(saved: &optcg_play::decks::Saved) -> Held {
    Held { name: saved.name.clone(), bytes: saved.bytes.clone(), complete: true }
}

fn deleted_bytes(root: &Path) -> Vec<Vec<u8>> {
    std::fs::read_dir(root.join("decks/mine/deleted"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| std::fs::read(e.path()).expect("a kept file"))
        .collect()
}

#[test]
fn a_save_takes_along_what_it_read_and_refuses_a_file_that_is_something_else() {
    let root = root_with_training("held");
    let list = blackbeard();
    let first = save_deck_from(&root, "a", &list, &[], None, How::default()).expect("a new deck");
    let held = held_of(&first);
    let mut other = list.clone();
    other.cards.pop();
    let again = save_deck_from(&root, "a", &other, &[], Some(&held), How::default()).expect("the file is what the deck was saved as");
    assert!(again.kept.is_empty() && !root.join("decks/mine/deleted").exists(), "nothing is kept: its bytes were the deck's own");

    let path = root.join("decks/mine/a.txt");
    std::fs::write(&path, "1xOP09-042\n4xOP09-056\n").expect("changed from outside");
    let held = held_of(&again);
    let refused = save_deck_from(&root, "a", &list, &[], Some(&held), How::default()).expect_err("it isn't what was saved");
    assert!(matches!(&refused, SaveDeckError::ChangedOutside(name) if name == "a"), "{refused:?}");
    assert_eq!(refused.to_string(), "a was changed outside this app. Replace it, or save yours as a copy?");
    assert_eq!(std::fs::read_to_string(&path).expect("file"), "1xOP09-042\n4xOP09-056\n", "nothing was written");

    let replaced = save_deck_from(&root, "a", &list, &[], Some(&held), How { replace: true, copy: false }).expect("replace is asked for");
    assert_eq!(replaced.kept.len(), 1);
    assert!(deleted_bytes(&root).contains(&b"1xOP09-042\n4xOP09-056\n".to_vec()), "what was replaced is kept first");

    std::fs::remove_file(&path).expect("taken away from outside");
    let held = held_of(&replaced);
    assert!(matches!(
        save_deck_from(&root, "a", &list, &[], Some(&held), How::default()),
        Err(SaveDeckError::ChangedOutside(_))
    ));
    assert!(!path.exists(), "nothing was written");
    save_deck_from(&root, "a", &list, &[], Some(&held), How { replace: true, copy: false }).expect("saved again on a yes");
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[test]
fn a_name_that_is_another_deck_asks_and_what_it_replaces_is_kept() {
    let root = root_with_training("replace-kept");
    let list = blackbeard();
    let mut other = list.clone();
    other.cards.pop();
    let held = held_of(&save_deck_from(&root, "a", &list, &[], None, How::default()).expect("a"));
    save_deck_from(&root, "b", &other, &[], None, How::default()).expect("b");
    let asked = save_deck_from(&root, "b", &list, &[], Some(&held), How::default()).expect_err("b is another deck");
    assert!(matches!(asked, SaveDeckError::Exists), "{asked:?}");
    let done = save_deck_from(&root, "b", &list, &[], Some(&held), How { replace: true, copy: false }).expect("on a yes");
    assert_eq!(done.moved_aside.as_deref(), Some("a"), "a rename moves the old deck away");
    assert!(!root.join("decks/mine/a.txt").exists());
    let kept = deleted_bytes(&root);
    assert!(kept.contains(&other.file_text().into_bytes()), "the replaced b is kept");
    assert!(kept.contains(&list.file_text().into_bytes()), "and the renamed a");
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[test]
fn a_rename_never_moves_away_the_file_it_just_wrote() {
    for (old, new) in [("\u{c9}lan", "\u{e9}lan"), ("Stra\u{df}e", "Strasse"), ("E\u{301}lan", "\u{c9}lan"), ("Big", "big"), ("a", "A")] {
        let root = root_with_training("fold");
        let list = blackbeard();
        let held = held_of(&save_deck_from(&root, old, &list, &[], None, How::default()).expect("saved"));
        let mut other = list.clone();
        other.cards.pop();
        let done = save_deck_from(&root, new, &other, &[], Some(&held), How::default())
            .unwrap_or_else(|e| panic!("{old:?} to {new:?}: {e}"));
        let files: Vec<String> = names_in(&root.join("decks/mine")).into_iter().filter(|n| n.ends_with(".txt")).collect();
        assert_eq!(files.len(), 1, "{old:?} to {new:?}: {files:?}");
        assert_eq!(std::fs::read(&done.path).expect("the deck"), other.file_text().into_bytes(), "{old:?} to {new:?}");
        std::fs::remove_dir_all(&root).expect("clean up");
    }
}

#[test]
fn a_file_with_lines_that_werent_read_is_kept_before_a_save_replaces_it() {
    let root = root_with_training("unread-kept");
    let original: &[u8] = b"1xOP09-081\n4xOP09-089 Stronger\xe9\n4xOP09-O95 Laffitte\n";
    std::fs::create_dir_all(root.join("decks/mine")).expect("mine");
    std::fs::write(root.join("decks/mine/odd.txt"), original).expect("a deck with odd lines");
    let db = set_db("1.45b");
    let listed = optcg_play::decks::listed_decks(&root.join("decks"), &db);
    let odd = listed.iter().find(|l| l.choice.file.name == "odd").expect("listed");
    assert_eq!(odd.bytes, original);
    assert_eq!(odd.unread.len(), 2, "the bad byte and the card number it doesn't know: {:?}", odd.unread);
    assert!(odd.choice.list.cards.is_empty(), "{:?}", odd.choice.list.cards);
    let held = Held { name: "odd".into(), bytes: odd.bytes.clone(), complete: odd.unread.is_empty() };
    let saved = save_deck_from(&root, "odd", &odd.choice.list, &[], Some(&held), How::default()).expect("saves");
    assert_eq!(saved.kept.len(), 1);
    assert!(deleted_bytes(&root).contains(&original.to_vec()), "the original, byte for byte");
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[cfg(unix)]
#[test]
fn when_the_old_file_cant_be_kept_nothing_is_written() {
    use std::os::unix::fs::PermissionsExt;
    let root = root_with_training("keep-fails");
    let list = blackbeard();
    save_deck(&root, "a", &list, false).expect("saves");
    let path = root.join("decks/mine/a.txt");
    std::fs::write(&path, "1xOP09-042\n").expect("changed from outside");
    std::fs::create_dir_all(root.join("decks/mine/deleted")).expect("deleted");
    let deleted = root.join("decks/mine/deleted");
    std::fs::set_permissions(&deleted, std::fs::Permissions::from_mode(0o555)).expect("chmod");
    let result = save_deck(&root, "a", &list, true);
    std::fs::set_permissions(&deleted, std::fs::Permissions::from_mode(0o755)).expect("chmod back");
    assert!(matches!(result, Err(SaveDeckError::Io(_))), "{result:?}");
    assert_eq!(std::fs::read_to_string(&path).expect("file"), "1xOP09-042\n", "the old file is as it was");
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[test]
fn only_a_leader_stands_in_the_leaders_place_and_a_list_without_one_comes_back_the_same() {
    let db = set_db("1.45b");
    let (list, _) = read_list("1xOP09-084\n4xOP09-089\n4xOP09-095\n", &db);
    assert_eq!(list.leader, None, "Catarina Devon isn't a Leader");
    assert_eq!(list.cards, [("OP09-084".to_owned(), 1), ("OP09-089".to_owned(), 4), ("OP09-095".to_owned(), 4)]);
    let (back, unread) = read_list(&list_text(&list), &db);
    assert!(unread.is_empty());
    assert_eq!(back, list, "what Copy list gives, Paste list takes back");
    let (unknown, _) = read_list("1xOP99-001\n4xOP09-089\n", &db);
    assert_eq!(unknown.leader.as_deref(), Some("OP99-001"), "an id the card list doesn't know may stay");
    let (real, _) = read_list(BLACKBEARD, &db);
    assert_eq!(real.leader.as_deref(), Some("OP09-081"));
    let mut four_first = list.clone();
    four_first.cards.rotate_left(1);
    assert_eq!(read_list(&list_text(&four_first), &db).0, four_first, "even when the first card has four copies");
}

#[test]
fn bytes_that_arent_text_are_lines_not_read() {
    let db = set_db("1.45b");
    let (list, unread) = read_bytes(b"1xOP09-081\n4xOP09-089 caf\xe9\n3xOP09-098\n", &db);
    assert_eq!(unread.len(), 1);
    assert_eq!(unread[0].0, 2);
    assert_eq!(list.leader.as_deref(), Some("OP09-081"));
    assert_eq!(list.cards, [("OP09-098".to_owned(), 3)], "the good lines are read");
}

#[test]
fn a_name_the_app_doesnt_allow_has_a_nearest_one_and_a_line() {
    assert_eq!(nearest_name("Fine name"), None);
    assert_eq!(nearest_name("E\u{301}lan"), None, "an accent as its own character is allowed");
    let (nearest, line) = nearest_name("BB v1.2").expect("a dot isn't allowed");
    assert_eq!(nearest, "BB v12");
    assert!(line.contains("can't hold \".\""), "{line}");
    assert_eq!(nearest_name("a/b").map(|n| n.0).as_deref(), Some("ab"));
    assert_eq!(nearest_name("").map(|n| n.0).as_deref(), Some("Deck"));
    assert_eq!(nearest_name(" pad ").map(|n| n.0).as_deref(), Some("pad"));
    assert_eq!(nearest_name(&"x".repeat(60)).map(|n| n.0.chars().count()), Some(40));
}

/// A deck with a line the app couldn't read, changed and not saved when the app ended: the next run
/// still knows the line was never read, so saving keeps the original first.
#[test]
fn unsaved_work_on_a_deck_with_unread_lines_still_keeps_the_original() {
    let root = root_with_training("unsaved-unread");
    let db = set_db("1.45b");
    let original = b"1xOP09-081\n4xOP09-089\n4xOP09-O95 Laffitte\n".to_vec();
    std::fs::create_dir_all(root.join("decks/mine")).expect("mine");
    std::fs::write(root.join("decks/mine/Odd.txt"), &original).expect("a file by hand");
    let held = Held { name: "Odd".to_owned(), bytes: original.clone(), complete: false };
    let list = read_list("1xOP09-081\n3xOP09-089\n", &db).0;
    let mut run = Run::start(&root).expect("a run");
    let slot = run.new_slot();
    run.write(slot, &unsaved_bytes("Odd", Some(&held), &list, &[])).expect("written");
    drop(run);

    let found = offered_unsaved(&root, &db).pop().expect("it is there");
    assert_eq!(found.from.as_ref(), Some(&held), "the next run knows that not every line was read");
    save_deck_from(&root, "Odd", &found.list, &found.notes, found.from.as_ref(), How::default()).expect("saved");
    assert!(deleted_bytes(&root).contains(&original), "the original is kept");
    std::fs::remove_dir_all(&root).expect("clean up");
}

/// The files of unsaved work in `decks/mine/.unsaved/`, without the locks.
fn unsaved_files(root: &Path) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(root.join("decks/mine/.unsaved"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| !n.ends_with(".lock"))
        .collect();
    found.sort();
    found
}

#[test]
fn each_run_keeps_its_unsaved_decks_in_files_of_its_own_and_offers_only_those_of_runs_that_ended() {
    let root = root_with_training("unsaved-runs");
    let db = set_db("1.45b");
    let list = blackbeard();
    let mut a = Run::start(&root).expect("a run");
    let mut b = Run::start(&root).expect("a second run, at the same moment");
    let (a1, a2, b1) = (a.new_slot(), a.new_slot(), b.new_slot());
    let mut edits = Vec::new();
    for (run, slot, name) in [(&a, a1, "A1"), (&a, a2, "A2"), (&b, b1, "B1")] {
        let mut edited = list.clone();
        edited.cards.pop();
        edited.cards.push((format!("OP09-{:03}", 100 + edits.len()), 1));
        run.write(slot, &unsaved_bytes(name, None, &edited, &[])).expect("written");
        edits.push(edited);
    }
    let files = unsaved_files(&root);
    assert_eq!(files.len(), 3, "{files:?}");
    let pid = std::process::id().to_string();
    assert!(files.iter().all(|f| f.starts_with(&format!("{pid}-")) && f.rsplit('-').next().is_some_and(|n| n.parse::<u64>().is_ok())), "{files:?}");
    assert!(offered_unsaved(&root, &db).is_empty(), "both runs are going: nothing is offered");

    a.clear(a1);
    assert_eq!(unsaved_files(&root).len(), 2, "a run clears its own");
    b.clear(a2);
    assert_eq!(unsaved_files(&root).len(), 2, "and only its own: B's slot number isn't A's file");

    drop(b);
    let offered = offered_unsaved(&root, &db);
    assert_eq!(offered.iter().map(|u| u.name.as_str()).collect::<Vec<_>>(), ["B1"], "B ended, A is going: only B's");
    assert_eq!(offered[0].list, edits[2]);
    drop(a);
    let names: Vec<String> = offered_unsaved(&root, &db).into_iter().map(|u| u.name).collect();
    assert_eq!(names, ["B1", "A2"], "newest first: {names:?}");
    assert!(deleted_bytes(&root).is_empty(), "nothing was copied to deleted/");
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[test]
fn an_offered_file_is_opened_by_adopting_it_and_thrown_away_into_deleted() {
    let root = root_with_training("unsaved-adopt");
    let db = set_db("1.45b");
    let list = blackbeard();
    let mut gone = Run::start(&root).expect("a run");
    let slot = gone.new_slot();
    let bytes = unsaved_bytes("Gone", None, &list, &["// kept note".to_owned()]);
    gone.write(slot, &bytes).expect("written");
    drop(gone);
    let mut other = Run::start(&root).expect("another run");
    let offer = offered_unsaved(&root, &db).pop().expect("offered");
    assert_eq!(offer.notes, ["// kept note"]);
    assert_eq!(offer.list, list);

    let mine = other.adopt(&offer.id).expect("a run that ended is taken over");
    assert!(offered_unsaved(&root, &db).is_empty(), "now it is this run's own");
    assert_eq!(unsaved_files(&root).len(), 1);
    assert!(other.adopt(&offer.id).is_err(), "it isn't there any more");
    other.clear(mine);
    assert!(unsaved_files(&root).is_empty());

    let mut gone = Run::start(&root).expect("a run");
    let slot = gone.new_slot();
    gone.write(slot, &bytes).expect("written");
    let id = unsaved_files(&root).pop().expect("a file");
    assert!(discard_unsaved(&root, &id).is_err(), "a run that is going keeps its file");
    drop(gone);
    discard_unsaved(&root, &id).expect("thrown away");
    assert!(unsaved_files(&root).is_empty());
    assert_eq!(deleted_bytes(&root), [bytes], "it moved to deleted/ whole");
    assert!(names_in(&root.join("decks/mine/deleted")).contains(&"Gone (unsaved).txt".to_owned()));
    assert!(discard_unsaved(&root, "../x").is_err() && discard_unsaved(&root, "a/b").is_err());
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[test]
fn a_file_that_changed_isnt_offered_as_the_base_and_notes_stay_with_the_unsaved_deck() {
    let root = root_with_training("unsaved-base");
    let db = set_db("1.45b");
    let list = blackbeard();
    let note = "// Blackbeard, locals 12 Dec".to_owned();
    let held = held_of(&save_deck_from(&root, "BB", &list, std::slice::from_ref(&note), None, How::default()).expect("saved"));
    let mut edited = list.clone();
    edited.cards.pop();
    let mut run = Run::start(&root).expect("a run");
    let slot = run.new_slot();
    run.write(slot, &unsaved_bytes("BB", Some(&held), &edited, std::slice::from_ref(&note))).expect("written");
    drop(run);
    let found = offered_unsaved(&root, &db).pop().expect("there");
    assert_eq!((found.name.as_str(), &found.list, &found.notes), ("BB", &edited, &vec![note]));
    assert_eq!(found.from.as_ref(), Some(&held), "the file it came from is still what it was");
    assert!(!names_in(&root.join("decks/mine")).iter().any(|n| n.starts_with(".unsaved") && n.ends_with(".txt")), "no deck row for it");
    assert!(deck_choices(&root.join("decks"), &db).iter().all(|c| !c.file.name.starts_with(".unsaved")));
    std::fs::write(root.join("decks/mine/BB.txt"), "1xOP09-042\n").expect("changed from outside");
    assert!(offered_unsaved(&root, &db).pop().expect("still there").from.is_none(), "a file that changed isn't offered as the base");
    std::fs::remove_dir_all(&root).expect("clean up");
}

// ---- C1, I3, I4, M3 ----------------------------------------------------------------------------

#[test]
fn a_delete_keeps_the_file_as_it_was_and_the_unsaved_changes_or_deletes_nothing() {
    let root = root_with_training("delete-unsaved");
    let list = blackbeard();
    let mut edited = list.clone();
    edited.cards.pop();
    save_deck(&root, "X", &list, false).expect("saved");
    let deleted = delete_deck_keeping(&root, "X", Some(edited.file_text().as_bytes())).expect("deleted");
    assert!(!root.join("decks/mine/X.txt").exists());
    assert_eq!(std::fs::read_to_string(&deleted.file).expect("the file as it was"), list.file_text());
    let unsaved = deleted.unsaved.expect("the unsaved changes are kept");
    assert_eq!(unsaved.file_name().and_then(|n| n.to_str()), Some("X (unsaved).txt"));
    assert_eq!(std::fs::read_to_string(unsaved).expect("kept"), edited.file_text());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let lock = |dir: &Path, mode: u32| std::fs::set_permissions(dir, std::fs::Permissions::from_mode(mode)).expect("chmod");
        for (locked, why) in [("decks/mine/deleted", "the unsaved changes can't be kept"), ("decks/mine", "the file can't be moved")] {
            let root = root_with_training("delete-unsaved-fails");
            save_deck(&root, "X", &list, false).expect("saved");
            std::fs::create_dir_all(root.join("decks/mine/deleted")).expect("deleted");
            let before = tree(&root.join("decks"));
            lock(&root.join(locked), 0o555);
            let result = delete_deck_keeping(&root, "X", Some(edited.file_text().as_bytes()));
            lock(&root.join(locked), 0o755);
            assert!(result.is_err(), "{why}");
            assert_eq!(tree(&root.join("decks")), before, "{why}: nothing is deleted and nothing is left behind");
            std::fs::remove_dir_all(&root).expect("clean up");
        }
    }
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[test]
fn a_rename_of_a_file_changed_outside_asks_like_a_save_and_keeps_both() {
    let root = root_with_training("rename-outside");
    let list = blackbeard();
    let held = held_of(&save_deck_from(&root, "X", &list, &[], None, How::default()).expect("saved"));
    let outside = "1xOP09-042\n4xOP09-056\n";
    std::fs::write(root.join("decks/mine/X.txt"), outside).expect("changed outside");
    let mut edited = list.clone();
    edited.cards.pop();
    let asked = save_deck_from(&root, "Y", &edited, &[], Some(&held), How::default()).expect_err("asked");
    assert!(matches!(&asked, SaveDeckError::ChangedOutside(name) if name == "X"), "{asked:?}");
    assert_eq!(names_in(&root.join("decks/mine")).into_iter().filter(|n| n.ends_with(".txt")).collect::<Vec<_>>(), ["X.txt"], "nothing was written");
    assert_eq!(std::fs::read_to_string(root.join("decks/mine/X.txt")).expect("x"), outside);
    let copy = save_deck_from(&root, "Y", &edited, &[], Some(&held), How { replace: false, copy: true }).expect("a copy asks nothing");
    assert!(copy.moved_aside.is_none() && root.join("decks/mine/X.txt").exists());
    std::fs::remove_file(root.join("decks/mine/Y.txt")).expect("take the copy away again");

    let done = save_deck_from(&root, "Y", &edited, &[], Some(&held), How { replace: true, copy: false }).expect("on a yes");
    assert_eq!(done.moved_aside.as_deref(), Some("X"));
    assert_eq!(std::fs::read_to_string(done.aside_to.expect("where it went")).expect("kept"), outside, "the newer file is kept");
    assert_eq!(std::fs::read(root.join("decks/mine/Y.txt")).expect("y"), edited.file_text().into_bytes());
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[test]
fn the_notes_of_a_deck_file_are_kept_in_order_at_the_top_through_save_rename_and_copy() {
    let root = root_with_training("notes");
    let db = set_db("1.45b");
    let text = "// Blackbeard, locals 12 Dec\n// cut 1 Kuzan for Laffitte\n// Unlimited\n1xOP09-081\n4xOP09-089\n";
    std::fs::create_dir_all(root.join("decks/mine")).expect("mine");
    std::fs::write(root.join("decks/mine/N.txt"), text).expect("a deck with notes");
    let listed = optcg_play::decks::listed_decks(&root.join("decks"), &db);
    let n = listed.iter().find(|l| l.choice.file.name == "N").expect("listed");
    assert!(n.unread.is_empty() && n.choice.list.format == DeckFormat::Unlimited);
    let notes = notes_of(&n.bytes);
    assert_eq!(notes, ["// Blackbeard, locals 12 Dec", "// cut 1 Kuzan for Laffitte"], "the format comment is the app's own");
    let held = Held { name: "N".into(), bytes: n.bytes.clone(), complete: true };
    let mut list = n.choice.list.clone();
    list.cards.push(("OP09-095".to_owned(), 1));

    let saved = save_deck_from(&root, "N", &list, &notes, Some(&held), How::default()).expect("saved");
    let want = "// Blackbeard, locals 12 Dec\n// cut 1 Kuzan for Laffitte\n// Unlimited\n1xOP09-081\n4xOP09-089\n1xOP09-095\n";
    assert_eq!(String::from_utf8_lossy(&saved.bytes), want, "notes first, in order, the format once");
    let again = save_deck_from(&root, "N", &list, &notes_of(&saved.bytes), Some(&held_of(&saved)), How::default()).expect("saved again");
    assert_eq!(again.bytes, saved.bytes, "saving again piles nothing up");

    let renamed = save_deck_from(&root, "M", &list, &notes_of(&again.bytes), Some(&held_of(&again)), How::default()).expect("renamed");
    assert_eq!(renamed.bytes, saved.bytes);
    let copy = save_deck_from(&root, "C", &list, &notes_of(&renamed.bytes), Some(&held_of(&renamed)), How { replace: false, copy: true }).expect("a copy");
    assert_eq!(copy.bytes, saved.bytes);

    let mut none = list.clone();
    none.leader = None;
    let text = deck_text(&none, &["// a note".to_owned()]);
    assert_eq!(text.matches("// No Leader yet").count(), 1);
    assert!(text.starts_with("// a note\n// Unlimited\n// No Leader yet\n"), "{text}");
    assert_eq!(notes_of(text.as_bytes()), ["// a note"], "no Leader yet isn't a note");

    let rocks = std::fs::read_to_string(repo_path("decks/rocks.txt")).expect("rocks");
    let setup = GameSetup {
        mine: DeckFile { name: "N".into(), text: format!("// a note\n{rocks}") },
        bots: DeckFile { name: "rocks".into(), text: rocks.clone() },
        me: Seat::P0,
        first: First::Me,
        seed: 7,
    };
    let session = Session::start(common::db(), &setup, common::STARTED).expect("starts");
    assert!(session.playtest().saved.decks.iter().all(|d| !d.contains("//")), "a saved game holds no notes");
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[test]
fn a_list_without_a_leader_never_gives_the_leader_place_to_a_second_leader() {
    let db = set_db("1.45b");
    let (list, _) = read_list("1xOP09-081\n1xOP09-042\n4xOP09-089\n", &db);
    assert_eq!(list.leader.as_deref(), Some("OP09-081"), "the first Leader leads");
    assert!(list.cards.iter().any(|(id, n)| id == "OP09-042" && *n == 1), "the second stays a card: {:?}", list.cards);
    let mut none = list.clone();
    none.leader = None;
    none.cards.insert(0, ("OP09-081".to_owned(), 1));
    let (back, unread) = read_list(&deck_text(&none, &[]), &db);
    assert!(unread.is_empty());
    assert_eq!(back, none, "after a restart: still no Leader, and both Leaders still cards");
}

// ---- the third review ------------------------------------------------------------------------------

use optcg_play::decks::{Check, Line, deleted_names, lines_of_file, tidy_unsaved, unreadable_unsaved};

struct Mix(u64);

impl Mix {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// A made-up file of every mix: the lines it was made of, by kind, and its bytes.
struct Made {
    bytes: Vec<u8>,
    cards: usize,
    notes: Vec<String>,
    own: usize,
    unread: usize,
    blank: usize,
}

fn made_up(mix: &mut Mix) -> Made {
    const IDS: [&str; 5] = ["OP09-081", "OP09-089", "OP09-095", "OP11-083", "OP09-056"];
    let ends = ["\n", "\r\n", "\r"];
    let one_end = ends[mix.below(3)];
    let mut made = Made { bytes: Vec::new(), cards: 0, notes: Vec::new(), own: 0, unread: 0, blank: 0 };
    if mix.below(3) == 0 {
        made.bytes.extend_from_slice("\u{feff}".as_bytes());
    }
    let lines = 1 + mix.below(14);
    for n in 0..lines {
        let line: Vec<u8> = match mix.below(10) {
            0..=3 => {
                made.cards += 1;
                format!("{}x{}", 1 + mix.below(3), IDS[mix.below(IDS.len())]).into_bytes()
            }
            4 => {
                let note = ["// locals 12 Dec", "/ one slash", "//no space", "DON!! x10"][mix.below(4)];
                made.notes.push(note.to_owned());
                note.as_bytes().to_vec()
            }
            5 => {
                made.own += 1;
                ["// Unlimited", "// No Leader yet", "// Standard"][mix.below(3)].as_bytes().to_vec()
            }
            6 => {
                made.blank += 1;
                ["   ", "\t"][mix.below(2)].as_bytes().to_vec()
            }
            7 => {
                made.unread += 1;
                b"this is not a card".to_vec()
            }
            8 => {
                made.unread += 1;
                b"4xOP09-089 caf\xe9".to_vec()
            }
            _ => {
                made.cards += 1;
                format!("  {}x{}  ", 1 + mix.below(3), IDS[mix.below(IDS.len())]).into_bytes()
            }
        };
        made.bytes.extend_from_slice(&line);
        if n + 1 < lines || mix.below(2) == 0 {
            made.bytes.extend_from_slice(if mix.below(4) == 0 { ends[mix.below(3)] } else { one_end }.as_bytes());
        }
    }
    made
}

#[test]
fn one_rule_splits_every_file_into_cards_notes_lines_not_read_and_the_apps_own() {
    let db = set_db("1.45b");
    let mut mix = Mix(0x1234_5678_9abc_def1);
    for round in 0..400 {
        let made = made_up(&mut mix);
        let lines = lines_of_file(&made.bytes);
        let count = |f: fn(&Line) -> bool| lines.iter().filter(|l| f(l)).count();
        let shown = || String::from_utf8_lossy(&made.bytes).into_owned();
        assert_eq!(count(|l| matches!(l, Line::Card)), made.cards, "round {round}: {:?}", shown());
        assert_eq!(count(|l| matches!(l, Line::Own)), made.own, "round {round}: {:?}", shown());
        assert_eq!(count(|l| matches!(l, Line::Unread(_))), made.unread, "round {round}: {:?}", shown());
        assert_eq!(count(|l| matches!(l, Line::Blank)), made.blank, "round {round}: {:?}", shown());
        assert_eq!(notes_of(&made.bytes), made.notes, "round {round}: {:?}", shown());
        assert_eq!(read_bytes(&made.bytes, &db).1.len(), made.unread, "round {round}: the count of lines not read");
        let non_blank = lines.iter().filter(|l| !matches!(l, Line::Blank)).count();
        assert_eq!(made.cards + made.notes.len() + made.unread + made.own, non_blank, "round {round}: nothing falls between");

        let (list, _) = read_bytes(&made.bytes, &db);
        let notes = notes_of(&made.bytes);
        let saved = deck_text(&list, &notes).into_bytes();
        let (again, unread) = read_bytes(&saved, &db);
        assert!(unread.is_empty(), "round {round}: what is written is all read");
        assert_eq!(again, list, "round {round}: the same cards after a save: {:?}", String::from_utf8_lossy(&saved));
        assert_eq!(notes_of(&saved), notes, "round {round}: the same notes after a save");
        assert_eq!(deck_text(&again, &notes_of(&saved)).into_bytes(), saved, "round {round}: a second save writes the same");
    }
}

#[test]
fn a_file_with_old_mac_line_ends_and_a_note_doesnt_double_its_cards() {
    let root = root_with_training("cr-note");
    let db = set_db("1.45b");
    std::fs::create_dir_all(root.join("decks/mine")).expect("mine");
    let text = format!("// locals\n{BLACKBEARD}").replace('\n', "\r");
    std::fs::write(root.join("decks/mine/N.txt"), &text).expect("a file");
    let listed = optcg_play::decks::listed_decks(&root.join("decks"), &db);
    let n = listed.iter().find(|l| l.choice.file.name == "N").expect("listed");
    assert!(n.unread.is_empty());
    assert_eq!(notes_of(&n.bytes), ["// locals"]);
    let held = Held { name: "N".into(), bytes: n.bytes.clone(), complete: true };
    let mut list = n.choice.list.clone();
    list.cards.last_mut().expect("a card").1 -= 1;
    let saved = save_deck_from(&root, "N", &list, &notes_of(&n.bytes), Some(&held), How::default()).expect("saved");
    let (back, unread) = read_bytes(&saved.bytes, &db);
    assert!(unread.is_empty());
    assert_eq!(back, list, "the cards that were saved are the cards that were read");
    assert_eq!(notes_of(&saved.bytes), ["// locals"]);
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[test]
fn a_byte_order_mark_a_one_slash_note_and_a_don_line_are_kept_as_notes() {
    let db = set_db("1.45b");
    let text = "\u{feff}// my note\n/ one slash\nDON!! x10\n1xOP09-081\n4xOP09-089\n";
    assert_eq!(notes_of(text.as_bytes()), ["// my note", "/ one slash", "DON!! x10"]);
    let (list, unread) = read_bytes(text.as_bytes(), &db);
    assert!(unread.is_empty());
    let saved = deck_text(&list, &notes_of(text.as_bytes()));
    assert!(saved.starts_with("// my note\n/ one slash\nDON!! x10\n"), "{saved}");
}

#[test]
fn a_note_that_looks_like_a_header_line_stays_a_note_through_unsaved_work() {
    let root = root_with_training("header");
    let db = set_db("1.45b");
    let list = blackbeard();
    let notes = ["// from: Egman, regional top 8".to_owned(), "// name: not a name".to_owned(), "// second note".to_owned()];
    let mut run = Run::start(&root).expect("a run");
    let slot = run.new_slot();
    run.write(slot, &unsaved_bytes("Copy of one", None, &list, &notes)).expect("written");
    drop(run);
    let found = offered_unsaved(&root, &db).pop().expect("offered");
    assert_eq!((found.name.as_str(), &found.notes), ("Copy of one", &notes.to_vec()));
    assert!(found.from.is_none());
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[test]
fn a_run_notices_that_its_folder_its_lock_or_its_file_has_gone() {
    let root = root_with_training("check");
    let mut run = Run::start(&root).expect("a run");
    let slot = run.new_slot();
    let bytes = unsaved_bytes("A", None, &blackbeard(), &[]);
    assert_eq!(run.check(Some(slot), &bytes), Check::Rewrite, "no file yet");
    run.write(slot, &bytes).expect("written");
    assert_eq!(run.check(Some(slot), &bytes), Check::Fine);
    std::fs::write(root.join("decks/mine/.unsaved").join(unsaved_files(&root).pop().expect("a file")), "changed").expect("changed");
    assert_eq!(run.check(Some(slot), &bytes), Check::Rewrite, "the file holds something else");
    run.write(slot, &bytes).expect("written again");
    let lock = std::fs::read_dir(root.join("decks/mine/.unsaved")).expect("folder").flatten().map(|e| e.path()).find(|p| p.extension().is_some_and(|e| e == "lock")).expect("the lock file");
    std::fs::remove_file(&lock).expect("the lock file goes");
    assert_eq!(run.check(Some(slot), &bytes), Check::Rebuild, "no lock file");
    std::fs::write(&lock, "").expect("another file of that name");
    assert_eq!(run.check(None, &[]), Check::Rebuild, "a lock file this run doesn't hold");
    std::fs::remove_dir_all(root.join("decks/mine/.unsaved")).expect("the folder goes");
    assert_eq!(run.check(None, &[]), Check::Rebuild);
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[test]
fn unsaved_work_that_the_saved_file_already_holds_isnt_offered_and_is_removed() {
    let root = root_with_training("redundant");
    let db = set_db("1.45b");
    let list = blackbeard();
    let held = held_of(&save_deck_from(&root, "BB", &list, &[], None, How::default()).expect("saved"));
    let mut edited = list.clone();
    edited.cards.pop();
    let mut run = Run::start(&root).expect("a run");
    let (a, b) = (run.new_slot(), run.new_slot());
    run.write(a, &unsaved_bytes("BB", Some(&held), &list, &[])).expect("the same as the file");
    run.write(b, &unsaved_bytes("BB", Some(&held), &edited, &[])).expect("a change");
    drop(run);
    let offered = offered_unsaved(&root, &db);
    assert_eq!(offered.len(), 1, "only the change: {:?}", offered.iter().map(|u| &u.id).collect::<Vec<_>>());
    assert_eq!(offered[0].list, edited);
    assert_eq!(unsaved_files(&root).len(), 2);
    tidy_unsaved(&root, &db);
    assert_eq!(unsaved_files(&root).len(), 1, "the one that held nothing new is taken away");
    assert_eq!(offered_unsaved(&root, &db).len(), 1);
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[cfg(unix)]
#[test]
fn an_unsaved_file_that_cant_be_read_is_named_with_why() {
    use std::os::unix::fs::PermissionsExt;
    let root = root_with_training("unreadable");
    let db = set_db("1.45b");
    let mut run = Run::start(&root).expect("a run");
    let (a, b) = (run.new_slot(), run.new_slot());
    run.write(a, &unsaved_bytes("A", None, &blackbeard(), &[])).expect("written");
    run.write(b, &unsaved_bytes("B", None, &blackbeard(), &[])).expect("written");
    drop(run);
    let files = unsaved_files(&root);
    let hidden = root.join("decks/mine/.unsaved").join(&files[1]);
    std::fs::set_permissions(&hidden, std::fs::Permissions::from_mode(0o000)).expect("chmod");
    let offered = offered_unsaved(&root, &db).len();
    let unreadable = unreadable_unsaved(&root);
    std::fs::set_permissions(&hidden, std::fs::Permissions::from_mode(0o644)).expect("chmod back");
    assert_eq!(offered, 1);
    assert_eq!(unreadable.len(), 1, "{unreadable:?}");
    assert_eq!(unreadable[0].0, files[1]);
    assert!(unreadable[0].1.to_lowercase().contains("permission"), "{unreadable:?}");
    assert!(unreadable_unsaved(&root).is_empty(), "readable again");
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[test]
fn a_rename_onto_another_deck_after_an_outside_change_names_both_and_one_yes_keeps_both() {
    let root = root_with_training("two-files");
    let list = blackbeard();
    let held = held_of(&save_deck_from(&root, "X", &list, &[], None, How::default()).expect("x"));
    let mut other = list.clone();
    other.cards.pop();
    save_deck_from(&root, "Y", &other, &[], None, How::default()).expect("y");
    std::fs::write(root.join("decks/mine/X.txt"), "1xOP09-042\n4xOP09-056\n").expect("changed outside");
    let asked = save_deck_from(&root, "Y", &list, &[], Some(&held), How::default()).expect_err("asked");
    assert!(matches!(&asked, SaveDeckError::ChangedOutsideAndTaken { file, taken } if file == "X" && taken == "Y"), "{asked:?}");
    assert_eq!(asked.to_string(), "X was changed outside this app, and a deck named Y is already saved.");
    save_deck_from(&root, "Y", &list, &[], Some(&held), How { replace: true, copy: false }).expect("on a yes");
    let kept = deleted_bytes(&root);
    assert!(kept.contains(&b"1xOP09-042\n4xOP09-056\n".to_vec()) && kept.contains(&other.file_text().into_bytes()), "both are kept");
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[test]
fn the_names_a_delete_will_give_are_the_names_it_gives() {
    let root = root_with_training("names");
    let list = blackbeard();
    save_deck(&root, "X", &list, false).expect("saved");
    std::fs::create_dir_all(root.join("decks/mine/deleted")).expect("deleted");
    std::fs::write(root.join("decks/mine/deleted/X.txt"), "old").expect("an earlier one");
    std::fs::write(root.join("decks/mine/deleted/X (unsaved).txt"), "old").expect("an earlier one");
    std::fs::write(root.join("decks/mine/deleted/X (unsaved)-2.txt"), "old").expect("an earlier one");
    let (file, unsaved) = deleted_names(&root, "X");
    assert_eq!((file.as_str(), unsaved.as_str()), ("X-2.txt", "X (unsaved)-3.txt"));
    let done = delete_deck_keeping(&root, "X", Some(b"changes")).expect("deleted");
    assert_eq!(done.file.file_name().and_then(|n| n.to_str()), Some(file.as_str()));
    assert_eq!(done.unsaved.expect("kept").file_name().and_then(|n| n.to_str()), Some(unsaved.as_str()));
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[test]
fn a_big_extension_is_a_deck_and_saving_over_it_replaces_it_once() {
    let root = root_with_training("big-ext");
    let list = blackbeard();
    std::fs::create_dir_all(root.join("decks/mine")).expect("mine");
    std::fs::write(root.join("decks/mine/BIG.TXT"), "1xOP09-042\n4xOP09-056\n").expect("a file");
    let asked = save_deck(&root, "Big", &list, false).expect_err("a deck of that name exists");
    assert!(matches!(asked, SaveDeckError::Exists), "{asked:?}");
    save_deck(&root, "Big", &list, true).expect("replaced on a yes, the first time");
    assert_eq!(names_in(&root.join("decks/mine")).into_iter().filter(|n| n.to_lowercase().ends_with(".txt")).count(), 1);
    assert!(deleted_bytes(&root).contains(&b"1xOP09-042\n4xOP09-056\n".to_vec()), "what it replaced is kept");
    std::fs::remove_dir_all(&root).expect("clean up");
}

#[test]
fn a_run_never_starts_on_the_single_file_of_an_older_version() {
    let root = root_with_training("no-legacy");
    std::fs::create_dir_all(root.join("decks/mine")).expect("mine");
    std::fs::write(root.join("decks/mine/.unsaved"), "x").expect("a file");
    assert!(Run::start(&root).is_err(), "the code knows nothing of it: it is not a folder");
    assert_eq!(std::fs::read(root.join("decks/mine/.unsaved")).expect("it stays"), b"x");
    std::fs::remove_dir_all(&root).expect("clean up");
}

struct Rand(u64);

impl Rand {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// Every deck list that is in `decks/mine`, in `decks/mine/.unsaved` or in `deleted/`.
fn lists_on_disk(root: &Path) -> Vec<DeckList> {
    let mine = root.join("decks/mine");
    let mut found = Vec::new();
    for dir in [mine.clone(), mine.join(".unsaved"), mine.join("deleted")] {
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if path.is_file() && !name.starts_with('.') || path.parent().is_some_and(|p| p.ends_with(".unsaved")) && !name.ends_with(".lock") && !name.starts_with('.') {
                found.push(DeckList::read(&String::from_utf8_lossy(&std::fs::read(&path).expect("a file"))).0);
            }
        }
    }
    found
}

#[cfg(unix)]
#[test]
fn three_thousand_random_steps_lose_no_deck() {
    use std::collections::BTreeSet;
    use std::os::unix::fs::PermissionsExt;
    let root = root_with_training("storm");
    let db = set_db("1.45b");
    let mine = root.join("decks/mine");
    let deleted = mine.join("deleted");
    let names = ["a", "B", "\u{c9}lan", "\u{e9}lan", "Stra\u{df}e", "Strasse"];
    let mut rng = Rand(0x9e37_79b9_7f4a_7c15);
    let mut must: BTreeSet<Vec<u8>> = BTreeSet::new();
    let mut unsaved_must: Vec<DeckList> = Vec::new();
    let mut screen: (String, Option<Held>) = ("a".to_owned(), None);
    let mut runs: Vec<(Run, Vec<(u64, DeckList)>)> = Vec::new();
    let mut counter = 0u32;
    let fresh = |counter: &mut u32| -> DeckList {
        *counter += 1;
        DeckList { leader: Some("OP09-081".to_owned()), cards: vec![("OP09-089".to_owned(), 1 + (*counter % 4) as u8), (format!("OP09-{:03}", 100 + *counter % 800), 1)], ..DeckList::default() }
    };
    let present = |mine: &Path, deleted: &Path| -> BTreeSet<Vec<u8>> {
        let mut found = BTreeSet::new();
        for dir in [mine, deleted] {
            for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                if entry.path().is_file() {
                    found.insert(std::fs::read(entry.path()).expect("a file"));
                }
            }
        }
        found
    };
    let lock = |dir: &Path, mode: u32| {
        if dir.is_dir() {
            std::fs::set_permissions(dir, std::fs::Permissions::from_mode(mode)).expect("chmod");
        }
    };
    let mut saves_ok = 0;
    let mut deletes_with_unsaved = 0;
    for step in 0..3000 {
        let name = names[rng.below(names.len())];
        match rng.below(13) {
            0..=3 => {
                let list = fresh(&mut counter);
                let how = How { replace: rng.below(4) == 0, copy: rng.below(8) == 0 };
                let held = if rng.below(6) == 0 { None } else { screen.1.clone() };
                match rng.below(7) {
                    0 => lock(&mine, 0o555),
                    1 => lock(&deleted, 0o555),
                    _ => {}
                }
                let before = held.as_ref().and_then(|h| std::fs::read(mine.join(format!("{}.txt", h.name))).ok());
                let result = save_deck_from(&root, name, &list, &[], held.as_ref(), how);
                lock(&mine, 0o755);
                lock(&deleted, 0o755);
                if let Ok(saved) = result {
                    saves_ok += 1;
                    let own_file = held.as_ref().is_some_and(|h| !how.copy && Some(&h.bytes) == before.as_ref() && saved.kept.is_empty() && saved.moved_aside.is_none());
                    if own_file && let Some(h) = &held {
                        must.remove(&h.bytes);
                    }
                    must.insert(saved.bytes.clone());
                    screen = (saved.name.clone(), Some(held_of(&saved)));
                }
            }
            4 => {
                let path = mine.join(format!("{name}.txt"));
                std::fs::create_dir_all(&mine).expect("mine");
                if let Ok(old) = std::fs::read(&path) {
                    must.remove(&old);
                }
                counter += 1;
                let end = ["\n", "\r\n", "\r"][counter as usize % 3];
                let mut text = format!("// outside {counter}\n1xOP09-042\n{}xOP09-056\nDON!! x{counter}\n", 1 + counter % 4).replace('\n', end);
                if counter.is_multiple_of(5) {
                    text.insert(0, '\u{feff}');
                }
                let bytes = text.into_bytes();
                std::fs::write(&path, &bytes).expect("outside write");
                must.insert(bytes);
            }
            5 => {
                let path = mine.join(format!("{name}.txt"));
                if let Ok(old) = std::fs::read(&path) {
                    must.remove(&old);
                    std::fs::remove_file(&path).expect("outside removal");
                }
            }
            6 => {
                if let Ok(bytes) = std::fs::read(mine.join(format!("{name}.txt"))) {
                    screen = (name.to_owned(), Some(Held { name: name.to_owned(), bytes, complete: rng.below(3) != 0 }));
                }
            }
            7 => {
                let edited = fresh(&mut counter);
                let with_unsaved = rng.below(2) == 0;
                let file = std::fs::read(mine.join(format!("{name}.txt"))).ok();
                let fails = rng.below(6) == 0;
                if fails {
                    lock(&deleted, 0o555);
                }
                let result = delete_deck_keeping(&root, name, with_unsaved.then(|| edited.file_text().into_bytes()).as_deref());
                lock(&deleted, 0o755);
                if result.is_ok() {
                    if let Some(old) = file {
                        must.insert(old);
                    }
                    if with_unsaved {
                        deletes_with_unsaved += 1;
                        must.insert(edited.file_text().into_bytes());
                    }
                }
            }
            8 | 9 => {
                if runs.len() < 3 && (runs.is_empty() || rng.below(4) == 0) {
                    let run = Run::start(&root).expect("a run starts");
                    runs.push((run, Vec::new()));
                }
                let which = rng.below(runs.len());
                counter += 1;
                let list = fresh(&mut counter);
                let held = screen.1.clone();
                let bytes = unsaved_bytes(name, held.as_ref(), &list, &[]);
                let (run, slots) = &mut runs[which];
                let slot = match slots.last() {
                    Some((slot, _)) if rng.below(3) != 0 => *slot,
                    _ => run.new_slot(),
                };
                let broken = rng.below(6) == 0;
                if broken {
                    lock(&mine, 0o555);
                    lock(&mine.join(".unsaved"), 0o555);
                }
                let result = run.write(slot, &bytes);
                lock(&mine, 0o755);
                lock(&mine.join(".unsaved"), 0o755);
                if result.is_ok() {
                    slots.retain(|(s, _)| *s != slot);
                    slots.push((slot, list));
                }
            }
            10 => {
                if !runs.is_empty() {
                    let which = rng.below(runs.len());
                    let (run, slots) = &mut runs[which];
                    if let Some((slot, _)) = slots.pop() {
                        run.clear(slot);
                    }
                }
            }
            11 => {
                if !runs.is_empty() {
                    let (_, slots) = runs.remove(rng.below(runs.len()));
                    unsaved_must.extend(slots.into_iter().map(|(_, list)| list));
                }
            }
            _ => {
                if let Some(offer) = offered_unsaved(&root, &db).into_iter().nth(rng.below(3)) {
                    if rng.below(2) == 0 && !runs.is_empty() {
                        let which = rng.below(runs.len());
                        if let Ok(slot) = runs[which].0.adopt(&offer.id) {
                            unsaved_must.retain(|l| *l != offer.list);
                            runs[which].1.push((slot, offer.list));
                        }
                    } else if discard_unsaved(&root, &offer.id).is_ok() {
                        unsaved_must.push(offer.list);
                    }
                }
            }
        }
        let now = present(&mine, &deleted);
        let lost: Vec<String> = must.iter().filter(|b| !now.contains(*b)).map(|b| String::from_utf8_lossy(b).into_owned()).collect();
        assert!(lost.is_empty(), "step {step}: lost {lost:?}");
        let on_disk = lists_on_disk(&root);
        let live: Vec<&DeckList> = runs.iter().flat_map(|(_, slots)| slots.iter().map(|(_, l)| l)).collect();
        let missing: Vec<String> = live.into_iter().chain(unsaved_must.iter()).filter(|l| !on_disk.contains(l)).map(DeckList::file_text).collect();
        assert!(missing.is_empty(), "step {step}: unsaved work missing {missing:?}");
    }
    assert!(saves_ok > 100 && deletes_with_unsaved > 10, "{saves_ok} saves, {deletes_with_unsaved} deletes with unsaved changes went through");
    std::fs::remove_dir_all(&root).expect("clean up");
}
