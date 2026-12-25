//! Card sets, on small made-up folders: no test here needs the real `data/` folder.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use optcg_cards::{Added, CardDb, CardSets, LoadError, OLD_SET};

struct Root(PathBuf);

impl Root {
    fn new(name: &str) -> Root {
        let dir = std::env::temp_dir().join(format!("optcg-sets-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("data")).expect("temp folder");
        Root(dir)
    }

    fn data(&self) -> PathBuf {
        self.0.join("data")
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn card(id: &str, cost: u32) -> String {
    format!("{id}\t{{\"cardDefinition\":{{\"cardType\":1,\"cardCost\":{cost}}}}}\n")
}

fn cards(list: &[(&str, u32)]) -> String {
    list.iter().map(|&(id, cost)| card(id, cost)).collect()
}

const RULES: &str = r#"{"formats":[],"blocks":{},"any_number":[],"leader_refuses":{},"categories":{}}"#;

/// The old pair of files in `data/`, which is the set 1.44a.
fn write_old(root: &Root, cards: &str) {
    fs::write(root.data().join("cards_dump.jsonl"), cards).expect("dump");
    fs::write(root.data().join("card_text.jsonl"), "").expect("text");
}

/// A set folder the way `add` makes it.
fn write_set(root: &Root, name: &str, sim_version: &str, cards: &str) {
    let dir = root.data().join(name);
    fs::create_dir_all(&dir).expect("set folder");
    fs::write(dir.join("cards.jsonl"), cards).expect("cards");
    fs::write(dir.join("rules.json"), RULES).expect("rules");
    let hash = CardDb::version_of(cards.as_bytes(), b"");
    fs::write(
        dir.join("source.json"),
        format!("{{\"sim_version\":\"{sim_version}\",\"cards_version\":\"{hash}\"}}"),
    )
    .expect("source");
}

fn tested(root: &Root, set: &str, ids: &[&str]) {
    let dir = root.0.join("engine/cards");
    fs::create_dir_all(&dir).expect("tested folder");
    fs::write(dir.join(format!("tested-{set}.txt")), ids.iter().map(|id| format!("{id}\n")).collect::<String>())
        .expect("tested list");
}

/// A folder the `add` command reads: what the bridge dumps.
fn dump(root: &Root, name: &str, cards: &str, rules: &str) -> PathBuf {
    let dir = root.0.join(name);
    fs::create_dir_all(&dir).expect("dump folder");
    fs::write(dir.join("cards.jsonl"), cards).expect("cards");
    fs::write(dir.join("rules.json"), rules).expect("rules");
    dir
}

fn tree(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_owned()];
    while let Some(d) = stack.pop() {
        for entry in fs::read_dir(&d).expect("readable").flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                out.push((path.strip_prefix(dir).expect("under").to_owned(), fs::read(&path).expect("file")));
            }
        }
    }
    out.sort();
    out
}

#[test]
fn newest_first() {
    let root = Root::new("order");
    write_old(&root, &cards(&[("T-001", 1)]));
    write_set(&root, "1.45b", "1.45b", &cards(&[("T-001", 1)]));
    write_set(&root, "1.46a", "1.46a", &cards(&[("T-001", 2)]));
    write_set(&root, "1.46a.2", "1.46a", &cards(&[("T-001", 3)]));
    write_set(&root, "1.9a", "1.9a", &cards(&[("T-001", 4)]));
    for stray in ["expert", "rules", "replays", "1.47a.part"] {
        fs::create_dir_all(root.data().join(stray)).expect("a folder that is no set");
    }
    fs::write(root.data().join("1.50a"), "a file, not a set").expect("file");
    let sets = CardSets::find(&root.0);
    assert_eq!(sets.names(), ["1.46a.2", "1.46a", "1.45b", OLD_SET, "1.9a"], "1.9a is older than 1.44a");
}

#[test]
fn a_set_without_a_tested_list_is_not_current() {
    let root = Root::new("current");
    write_old(&root, &cards(&[("T-001", 1)]));
    write_set(&root, "1.45b", "1.45b", &cards(&[("T-001", 2)]));
    write_set(&root, "1.46a", "1.46a", &cards(&[("T-001", 3)]));

    let sets = CardSets::find(&root.0);
    assert!(matches!(sets.current(), Err(LoadError::NoCurrentSet)), "no list, no current set");

    tested(&root, OLD_SET, &["T-001"]);
    assert_eq!(CardSets::find(&root.0).current().expect("loads").set_name(), OLD_SET);

    tested(&root, "1.45b", &["T-001"]);
    assert_eq!(
        CardSets::find(&root.0).current().expect("loads").set_name(),
        "1.45b",
        "the newest set that has a list, though 1.46a is newer"
    );
}

#[test]
fn for_saved_finds_the_set_by_hash() {
    let root = Root::new("hash");
    write_old(&root, &cards(&[("T-001", 1)]));
    write_set(&root, "1.45b", "1.45b", &cards(&[("T-001", 2)]));
    write_set(&root, "1.46a", "1.46a", &cards(&[("T-001", 3)]));
    let sets = CardSets::find(&root.0);

    let version = |name: &str| sets.named(name).expect("loads").version();
    for name in ["1.45b", "1.46a"] {
        assert_eq!(sets.for_saved(&version(name)).expect("found").set_name(), name);
    }
    let old = sets.named(OLD_SET).expect("loads");
    assert_eq!(sets.for_saved(&old.version()).expect("found").set_name(), OLD_SET);
    assert_eq!(
        sets.for_saved("0123456789abcdef").expect("an unknown file opens as it does today").set_name(),
        OLD_SET
    );
}

#[test]
fn a_set_loads_once_and_an_unknown_name_is_refused() {
    let root = Root::new("once");
    write_old(&root, &cards(&[("T-001", 1)]));
    write_set(&root, "1.45b", "1.45b", &cards(&[("T-001", 2)]));
    let sets = CardSets::find(&root.0);
    let (first, second) = (sets.named("1.45b").expect("loads"), sets.named("1.45b").expect("loads"));
    assert!(Arc::ptr_eq(&first, &second), "the second call gets the first call's cards");
    assert!(matches!(sets.named("1.99z"), Err(LoadError::NoSuchSet(name)) if name == "1.99z"));
}

#[test]
fn a_new_set_needs_no_card_text() {
    let root = Root::new("no-text");
    write_old(&root, "");
    let list = cards(&[("T-001", 1), ("T-002", 4)]);
    write_set(&root, "1.46a", "1.46a", &list);
    assert!(!root.data().join("1.46a/card_text.jsonl").exists());

    let db = CardSets::find(&root.0).named("1.46a").expect("loads without card text");
    assert_eq!((db.set_name(), db.len()), ("1.46a", 2));
    assert!(db.def(db.idx("T-002").expect("a card")).text.is_none());
    assert_eq!(db.version(), CardDb::version_of(list.as_bytes(), b""), "the hash covers cards.jsonl alone");
    assert!(db.rules().formats.is_empty());
}

#[test]
fn the_rules_of_a_set_are_read() {
    let root = Root::new("rules");
    write_old(&root, "");
    write_set(&root, "1.46a", "1.46a", &cards(&[("T-001", 1)]));
    fs::write(
        root.data().join("1.46a/rules.json"),
        r#"{"formats":[{"formatName":"Western","bannedBlocks":[1]}],"blocks":{"ST37":5},"any_number":["T-001"],"leader_refuses":{},"categories":{"28":"BlackbeardPirates"}}"#,
    )
    .expect("rules");
    let db = CardSets::find(&root.0).named("1.46a").expect("loads");
    assert_eq!(db.rules().formats[0].name, "Western");
    assert_eq!(db.rules().blocks["ST37"], 5);
    assert!(db.rules().any_number.contains("T-001"));
    assert_eq!(db.rules().categories[&28], "BlackbeardPirates");
    let old = CardSets::find(&root.0).named(OLD_SET).expect("loads");
    assert_eq!(old.rules(), &optcg_cards::Rules::default(), "the set 1.44a has empty rules");
}

#[test]
fn the_same_version_with_other_cards_is_a_new_set() {
    let root = Root::new("same-version");
    write_old(&root, &cards(&[("T-001", 1)]));
    let first = cards(&[("T-001", 1), ("T-002", 2)]);
    let from = dump(&root, "dump-a", &first, RULES);
    let added = CardSets::add(&root.0, "1.46a", &from).expect("adds");
    assert!(matches!(&added, Added::New { name, .. } if name == "1.46a"), "{added:?}");
    let before = tree(&root.data().join("1.46a"));
    assert!(!before.is_empty());

    let other = dump(&root, "dump-b", &cards(&[("T-001", 1), ("T-002", 9)]), RULES);
    let added = CardSets::add(&root.0, "1.46a", &other).expect("adds");
    assert!(matches!(&added, Added::New { name, .. } if name == "1.46a.2"), "{added:?}");
    assert_eq!(tree(&root.data().join("1.46a")), before, "1.46a is byte for byte the same");

    let again = CardSets::add(&root.0, "1.46a", &from).expect("adds");
    assert!(matches!(&again, Added::Same { name } if name == "1.46a"), "same bytes add nothing: {again:?}");
    let again = CardSets::add(&root.0, "1.46a", &other).expect("adds");
    assert!(matches!(&again, Added::Same { name } if name == "1.46a.2"), "{again:?}");
    assert_eq!(CardSets::find(&root.0).names(), ["1.46a.2", "1.46a", OLD_SET]);

    let third = dump(&root, "dump-c", &cards(&[("T-001", 7)]), RULES);
    let added = CardSets::add(&root.0, "1.46a", &third).expect("adds");
    assert!(matches!(&added, Added::New { name, .. } if name == "1.46a.3"), "{added:?}");

    let sets = CardSets::find(&root.0);
    let hashes: Vec<String> = ["1.46a", "1.46a.2", "1.46a.3"].map(|n| sets.named(n).expect("loads").version()).into();
    assert_eq!(
        sets.for_saved(&hashes[0]).expect("found").set_name(),
        "1.46a",
        "a game saved on the first copy still opens on it"
    );
    assert_ne!(hashes[0], hashes[1]);
}

#[test]
fn a_set_is_filed_whole_or_not_at_all() {
    let root = Root::new("whole");
    write_old(&root, "");
    let bad = dump(&root, "bad", "T-001\tnot json\n", RULES);
    assert!(CardSets::add(&root.0, "1.46a", &bad).is_err());
    let no_rules = dump(&root, "no-rules", &cards(&[("T-001", 1)]), "{");
    assert!(CardSets::add(&root.0, "1.46a", &no_rules).is_err());
    assert_eq!(CardSets::find(&root.0).names(), [OLD_SET]);
    let leftovers: Vec<_> = fs::read_dir(root.data()).expect("data").flatten().map(|e| e.file_name()).collect();
    assert_eq!(leftovers.len(), 2, "only the old pair is left: {leftovers:?}");
}

#[test]
fn a_version_name_cannot_leave_data() {
    let root = Root::new("name");
    write_old(&root, "");
    let from = dump(&root, "dump", &cards(&[("T-001", 1)]), RULES);
    for bad in ["../x", "", "1.46a/..", "x y", "latest", "1.46a.2", ".hidden"] {
        assert!(CardSets::add(&root.0, bad, &from).is_err(), "{bad:?} is no sim version");
    }
    assert_eq!(CardSets::find(&root.0).names(), [OLD_SET]);
    assert_eq!(fs::read_dir(root.data()).expect("data").count(), 2);
}

#[test]
fn tested_cards_carry_over_only_from_the_same_sim_version_and_only_when_the_line_is_the_same() {
    let root = Root::new("carry");
    write_old(&root, &cards(&[("T-001", 1)]));
    let first = cards(&[("T-001", 1), ("T-002", 2), ("T-003", 3)]);
    CardSets::add(&root.0, "1.46a", &dump(&root, "a", &first, RULES)).expect("adds");
    tested(&root, "1.46a", &["T-001", "T-002", "T-003"]);

    let second = cards(&[("T-001", 1), ("T-002", 20), ("T-003", 3), ("T-004", 4)]);
    let added = CardSets::add(&root.0, "1.46a", &dump(&root, "b", &second, RULES)).expect("adds");
    assert!(matches!(&added, Added::New { name, carried: 2 } if name == "1.46a.2"), "{added:?}");
    let list = fs::read_to_string(root.0.join("engine/cards/tested-1.46a.2.txt")).expect("a carried list");
    let ids: Vec<&str> = list.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).collect();
    assert_eq!(ids, ["T-001", "T-003"], "T-002's line changed");

    let newer = CardSets::add(&root.0, "1.47a", &dump(&root, "c", &second, RULES)).expect("adds");
    assert!(matches!(&newer, Added::New { name, carried: 0 } if name == "1.47a"), "{newer:?}");
    assert!(!root.0.join("engine/cards/tested-1.47a.txt").exists(), "another sim version carries nothing");
    assert_eq!(CardSets::find(&root.0).current().expect("loads").set_name(), "1.46a.2");
}

#[test]
fn the_cards_file_of_each_set_is_found() {
    let root = Root::new("paths");
    write_old(&root, "");
    write_set(&root, "1.46a", "1.46a", &cards(&[("T-001", 1)]));
    let sets = CardSets::find(&root.0);
    assert_eq!(sets.set(OLD_SET).expect("old").cards_path(), root.data().join("cards_dump.jsonl"));
    assert_eq!(sets.set("1.46a").expect("new").cards_path(), root.data().join("1.46a/cards.jsonl"));
    assert_eq!(sets.sim_version("1.46a").as_deref(), Some("1.46a"));
    assert_eq!(sets.sim_version(OLD_SET).as_deref(), Some(OLD_SET));
    assert!(sets.set("nope").is_none());
}

#[test]
fn the_real_old_set_has_a_tested_list_of_real_cards() {
    let sets = CardSets::find(&optcg_cards::repo_path(""));
    assert!(sets.names().contains(&OLD_SET), "{:?}", sets.names());
    let db = sets.named(OLD_SET).expect("the old pair loads");
    assert_eq!(db.set_name(), OLD_SET);
    assert_eq!(db.version(), optcg_cards::testing::real_db().version(), "the same cards as `CardDb::load`");
    assert_eq!(sets.cards_version(OLD_SET).as_deref(), Some(db.version().as_str()), "the hash without loading");
    let list = fs::read_to_string(sets.tested_list(OLD_SET)).expect("engine/cards/tested-1.44a.txt");
    let ids = optcg_cards::tested_ids(&list);
    assert_eq!(ids.len(), 30);
    for id in ids {
        assert!(db.idx(id).is_some(), "{id} is a card of the old set");
    }
    assert!(sets.current_name().is_some(), "some set is current");
}

#[test]
fn a_rules_file_that_is_not_whole_utf8_is_refused_and_nothing_is_filed() {
    let root = Root::new("rules-utf8");
    write_old(&root, "");
    let from = dump(&root, "dump", &cards(&[("T-001", 1)]), RULES);
    fs::write(from.join("rules.json"), b"{\"categories\":{\"1\":\"Caf\xe9\"}}").expect("rules");
    let err = CardSets::add(&root.0, "1.46a", &from).expect_err("the set could not be loaded afterwards");
    assert!(err.to_string().contains("rules.json"), "{err}");
    assert_eq!(CardSets::find(&root.0).names(), [OLD_SET]);
    assert_eq!(fs::read_dir(root.data()).expect("data").count(), 2, "nothing was left behind");
}

/// Two adds of different cards at once each file a set whose cards are the ones its `source.json`
/// names, and neither is lost.
#[test]
fn two_adds_at_once_never_mix() {
    for round in 0..40 {
        let root = Root::new(&format!("race-{round}"));
        write_old(&root, "");
        let dumps = [
            dump(&root, "a", &cards(&[("T-001", 1), ("T-002", 2)]), RULES),
            dump(&root, "b", &cards(&[("T-001", 1), ("T-002", 3)]), RULES),
        ];
        let results: Vec<_> = std::thread::scope(|scope| {
            let handles: Vec<_> = dumps.iter().map(|from| scope.spawn(|| CardSets::add(&root.0, "1.46a", from))).collect();
            handles.into_iter().map(|h| h.join().expect("an add")).collect()
        });
        let mut names: Vec<String> = results
            .into_iter()
            .map(|r| match r.expect("both adds succeed") {
                Added::New { name, .. } | Added::Same { name } => name,
                other => panic!("{other:?}"),
            })
            .collect();
        names.sort();
        assert_eq!(names, ["1.46a", "1.46a.2"], "round {round}");
        let sets = CardSets::find(&root.0);
        for name in &names {
            let bytes = fs::read(root.data().join(name).join("cards.jsonl")).expect("cards");
            let source = fs::read_to_string(root.data().join(name).join("source.json")).expect("source");
            assert!(source.contains(&CardDb::version_of(&bytes, b"")), "{name}: {source}");
            assert_eq!(sets.cards_version(name).as_deref(), Some(CardDb::version_of(&bytes, b"").as_str()));
        }
        let leftovers: Vec<_> = fs::read_dir(root.data()).expect("data").flatten().map(|e| e.file_name()).collect();
        assert_eq!(leftovers.len(), 4, "the old pair and two sets: {leftovers:?}");
    }
}

#[test]
fn a_failed_list_write_files_nothing_and_a_later_add_carries_the_list() {
    use std::os::unix::fs::PermissionsExt;
    let root = Root::new("list-write");
    write_old(&root, "");
    let first = cards(&[("T-001", 1), ("T-002", 2)]);
    CardSets::add(&root.0, "1.46a", &dump(&root, "a", &first, RULES)).expect("adds");
    tested(&root, "1.46a", &["T-001", "T-002"]);
    let second = dump(&root, "b", &cards(&[("T-001", 1), ("T-002", 2), ("T-003", 3)]), RULES);

    let folder = root.0.join("engine/cards");
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).expect("read-only");
    let failed = CardSets::add(&root.0, "1.46a", &second);
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).expect("writable again");
    let err = failed.expect_err("the list can't be written");
    assert!(err.to_string().contains("cannot write"), "{err}");
    assert_eq!(CardSets::find(&root.0).names(), ["1.46a", OLD_SET], "no set was filed without its list");
    assert_eq!(fs::read_dir(root.data()).expect("data").count(), 3, "no temporary folder is left");

    let added = CardSets::add(&root.0, "1.46a", &second).expect("adds");
    assert!(matches!(&added, Added::New { name, carried: 2 } if name == "1.46a.2"), "{added:?}");
    assert_eq!(CardSets::find(&root.0).current().expect("loads").set_name(), "1.46a.2");
}

#[test]
fn a_set_that_is_there_without_its_list_gets_the_list_on_the_next_add() {
    let root = Root::new("list-later");
    write_old(&root, "");
    CardSets::add(&root.0, "1.46a", &dump(&root, "a", &cards(&[("T-001", 1)]), RULES)).expect("adds");
    tested(&root, "1.46a", &["T-001"]);
    let second = dump(&root, "b", &cards(&[("T-001", 1), ("T-002", 2)]), RULES);
    CardSets::add(&root.0, "1.46a", &second).expect("adds");
    let list = root.0.join("engine/cards/tested-1.46a.2.txt");
    fs::remove_file(&list).expect("the list went missing");
    assert_eq!(CardSets::find(&root.0).current_name(), Some("1.46a"));

    let again = CardSets::add(&root.0, "1.46a", &second).expect("adds");
    assert!(matches!(&again, Added::Listed { name, carried: 1 } if name == "1.46a.2"), "{again:?}");
    assert!(list.is_file());
    assert_eq!(CardSets::find(&root.0).current_name(), Some("1.46a.2"));
    let third = CardSets::add(&root.0, "1.46a", &second).expect("adds");
    assert!(matches!(&third, Added::Same { name } if name == "1.46a.2"), "{third:?}");
}
