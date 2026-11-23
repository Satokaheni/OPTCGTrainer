//! The deck list: every `*.txt`, offered or refused with a reason.

mod common;

use optcg_cards::repo_path;
use optcg_play::decks::deck_choices;

#[test]
fn deck_choices_offer_rocks_and_buggy_and_refuse_the_others() {
    let db = common::db();
    let choices = deck_choices(&repo_path("decks"), &db);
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
