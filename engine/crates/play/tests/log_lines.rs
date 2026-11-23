//! Ruling R41: the log reads plainly. Put-back cards say which end of the deck they went to, no
//! line or option label shows an engine name, DON!! going back say whose cards they were on, and
//! a finished game has one game-over line.

mod common;

use optcg_core::rng::Rng;
use optcg_core::{ButtonKind, Seat};
use optcg_play::session::{First, GameSetup, Session};

/// An engine name: `ButtonChoiceType`, a sim button name, or a word run together in camel case
/// ("ConfirmRevealedCard").
fn engine_name(text: &str) -> Option<String> {
    if text.contains("ButtonChoiceType") {
        return Some("ButtonChoiceType".to_owned());
    }
    let sim = ButtonKind::ALL
        .into_iter()
        .map(ButtonKind::sim_name)
        .filter(|n| n.chars().skip(1).any(char::is_uppercase) || n.contains('_'))
        .find(|n| text.contains(n));
    if let Some(n) = sim {
        return Some(n.to_owned());
    }
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
        .find(|word| {
            word.contains('_')
                || word
                    .chars()
                    .zip(word.chars().skip(1))
                    .any(|(a, b)| a.is_lowercase() && b.is_uppercase())
        })
        .map(str::to_owned)
}

fn is_game_over(text: &str) -> bool {
    ["You won", "You lost", "Draw:", "Both players lost"]
        .iter()
        .any(|head| text.starts_with(head))
}

#[test]
fn log_lines_read_plainly() {
    let (mut put_back, mut confirms, mut returned, mut finished) = (0, 0, 0, 0);
    for seed in 1..16 {
        for (mine, bots) in [("buggy_user", "rocks"), ("rocks", "buggy_user")] {
            let setup = GameSetup {
                mine: common::deck_file(mine),
                bots: common::deck_file(bots),
                me: Seat::P0,
                first: First::CoinFlip,
                seed,
            };
            let mut s = Session::start(common::db(), &setup, common::STARTED).expect("starts");
            let mut rng = Rng::new(seed);
            let at = format!("seed {seed}, {mine} against {bots}");
            loop {
                for o in s.options() {
                    assert_eq!(engine_name(&o.label), None, "{at}: option {:?}", o.label);
                }
                if !common::step(&mut s, &mut rng) {
                    break;
                }
            }
            finished += 1;
            let texts: Vec<&str> = s.log().iter().map(|l| l.text.as_str()).collect();
            for t in &texts {
                assert!(!t.contains("from the deck to the deck"), "{at}: {t}");
                assert_eq!(engine_name(t), None, "{at}: {t}");
                assert!(!t.contains("DON!! given to"), "{at}: {t}");
            }
            put_back += texts
                .iter()
                .filter(|t| t.contains(" at the bottom of ") && t.contains(" put "))
                .count();
            confirms += texts
                .iter()
                .filter(|t| t.ends_with(": Confirm the reveal"))
                .count();
            for t in texts
                .iter()
                .filter(|t| t.contains("went back to the cost area"))
            {
                returned += 1;
                let words = t.split_once(" DON!! on ").map(|(_, rest)| rest);
                assert!(
                    words.is_some_and(|w| {
                        w == "your cards went back to the cost area, rested."
                            || w == "your opponent's cards went back to the cost area, rested."
                    }),
                    "{at}: {t}"
                );
            }
            let over: Vec<&&str> = texts.iter().filter(|t| is_game_over(t)).collect();
            assert_eq!(over.len(), 1, "{at}: one game-over line: {over:?}");
        }
    }
    assert!(finished >= 30, "{finished} games finished");
    assert!(put_back > 0, "a put-back to the bottom came up");
    assert!(confirms > 0, "a reveal was confirmed");
    assert!(returned > 0, "DON!! went back to a cost area");
}

/// Zach's play-test game, resumed: its saved log had the rough lines; the replayed log reads
/// plainly and keeps every flag.
#[test]
fn zachs_game_reads_plainly_on_resume() {
    let path = optcg_cards::repo_path("engine/playtests/1794844682-buggy_user-vs-rocks.json");
    let playtest = optcg_play::playtest::Playtest::load(&path).expect("Zach's game loads");
    let s = Session::resume(common::db(), playtest).expect("resumes");
    let texts: Vec<&str> = s.log().iter().map(|l| l.text.as_str()).collect();
    for t in &texts {
        assert!(!t.contains("from the deck to the deck"), "{t}");
        assert_eq!(engine_name(t), None, "{t}");
    }
    assert!(
        texts.contains(&"You put Mohji at the bottom of your deck."),
        "{texts:#?}"
    );
    assert!(texts.contains(&"Bot: Confirm the reveal"));
    assert!(
        texts.contains(&"2 DON!! on your opponent's cards went back to the cost area, rested.")
    );
    assert_eq!(texts.iter().filter(|t| is_game_over(t)).count(), 1);
}
