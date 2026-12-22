//! A set has no card text, so the words of a prompt come from the set's own category names.

use std::collections::BTreeMap;
use std::fs;
use std::sync::Arc;

use optcg_cards::{CardDb, CardSets, repo_path};
use optcg_core::Seat;
use optcg_core::rng::Rng;
use optcg_play::decks::DeckFile;
use optcg_play::session::{First, GameSetup, Session, Waiting};

/// A root where the set `1.45b` has the old set's tested list, so its Rocks and Buggy decks play.
fn root(tag: &str) -> std::path::PathBuf {
    let root = std::env::temp_dir().join(format!("optcg-set-words-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("data")).unwrap();
    fs::create_dir_all(root.join("engine/cards")).unwrap();
    let link = |p: &str| std::os::unix::fs::symlink(repo_path(p), root.join(p)).unwrap();
    for p in ["data/cards_dump.jsonl", "data/card_text.jsonl", "data/1.45b"] {
        link(p);
    }
    let list = fs::read_to_string(repo_path("engine/cards/tested-1.44a.txt")).unwrap();
    fs::write(root.join("engine/cards/tested-1.44a.txt"), &list).unwrap();
    fs::write(root.join("engine/cards/tested-1.45b.txt"), list).unwrap();
    root
}

/// The step line of every prompt the person is asked in twelve random games, and whether it says
/// what the effect does, which the plain "choose 1 card" fallback doesn't.
fn prompts(db: &Arc<CardDb>) -> Vec<(String, bool)> {
    let deck = |n: &str| DeckFile {
        name: n.into(),
        text: fs::read_to_string(repo_path(&format!("decks/{n}.txt"))).unwrap(),
    };
    let mut out = Vec::new();
    for seed in 0..12 {
        let (a, b) = if seed % 2 == 0 { ("rocks", "buggy_user") } else { ("buggy_user", "rocks") };
        let setup = GameSetup { mine: deck(a), bots: deck(b), me: Seat::P0, first: First::Me, seed };
        let mut s = Session::start(Arc::clone(db), &setup, 1).unwrap();
        let mut rng = Rng::new(seed);
        for _ in 0..1500 {
            match s.waiting() {
                Waiting::Over(_) => break,
                Waiting::Bot => {
                    s.bot_move();
                }
                Waiting::Me => {
                    if let Some(line) = s.board(false).step {
                        out.push((line.text.clone(), !line.text.contains(": choose ")));
                    }
                    let n = s.options().len() as u32;
                    let pick = rng.below(n) as usize;
                    let serial = s.serial();
                    s.choose(serial, pick).unwrap();
                }
            }
        }
    }
    out
}

#[test]
fn no_prompt_on_a_set_with_no_card_text_loses_words_it_has_on_the_old_set() {
    let root = root("lost");
    let sets = CardSets::find(&root);
    let (old, new) = (prompts(&sets.named("1.44a").unwrap()), prompts(&sets.named("1.45b").unwrap()));
    assert_eq!(old.len(), new.len(), "the same games make the same prompts");
    let with_words = old.iter().filter(|(_, words)| *words).count();
    assert!(old.len() > 100 && with_words > 20, "the games reach prompts with words: {} prompts, {with_words} with words", old.len());
    let mut lost: BTreeMap<(String, String), u32> = BTreeMap::new();
    for (was, now) in old.iter().zip(&new) {
        if was.1 && !now.1 {
            *lost.entry((was.0.clone(), now.0.clone())).or_default() += 1;
        }
    }
    let _ = fs::remove_dir_all(&root);
    assert!(lost.is_empty(), "prompts that lost their words: {lost:#?}");
}

#[test]
fn a_type_with_an_official_name_says_it_on_every_set() {
    let root = root("official");
    let sets = CardSets::find(&root);
    let words: Vec<String> = prompts(&sets.named("1.45b").unwrap()).into_iter().map(|(text, _)| text).collect();
    let _ = fs::remove_dir_all(&root);
    assert!(words.iter().any(|t| t.contains("{Former Rocks Pirates}")), "the games reach a prompt about that type");
    let sim_only: Vec<&String> = words.iter().filter(|t| t.contains("{Original Rock Pirates}")).collect();
    assert!(sim_only.is_empty(), "the sim's internal name reached the board: {sim_only:?}");
}
