//! Every card whose effect picks DON!! (a price, a rest, a set active, a hold) is played to its
//! first DON!! pick, and the sentences the board says on the way are read: the step's line, the
//! buttons' words and the log. `cargo test --release -p optcg_play --test don_round2_words --
//! --nocapture` prints them all.

use optcg_cards::CardIdx;
use optcg_cards::CardKind;
use optcg_cards::testing::real_db;
use optcg_core::testing::Scenario;
use optcg_core::{Action, Seat};
use optcg_play::log::visible_log;
use optcg_play::session::{Session, Waiting};

const FILLER: &str = "OP02-060";
const BUGGY: &str = "OP09-042";

/// What a card says on the way to its first DON!! pick, `None` when no table here gets it there.
fn read(id: &str, kind: CardKind, mode: &str) -> Option<Vec<String>> {
    let db = real_db();
    let (leaders, hand, field): ([&str; 2], Vec<&str>, Vec<&str>) = match (kind, mode) {
        (CardKind::Leader, _) => ([id, BUGGY], vec![], vec![FILLER]),
        (_, "field") => ([BUGGY, BUGGY], vec![], vec![id, FILLER]),
        _ => ([BUGGY, BUGGY], vec![id], vec![FILLER]),
    };
    let game = std::panic::catch_unwind(|| {
        Scenario::new(db, leaders)
            .turn(3, Seat::P0)
            .deck(Seat::P0, &[FILLER; 10])
            .deck(Seat::P1, &[FILLER; 10])
            .hand(Seat::P0, &hand)
            .field(Seat::P0, &field)
            .field(Seat::P1, &[FILLER, FILLER])
            .rested_field(Seat::P1, &[FILLER])
            .don(Seat::P0, 8, 2, 0)
            .don(Seat::P1, 3, 4, 3)
            .build()
    })
    .ok()?;
    let mut s = Session::around(game, Seat::P0);
    let mut said = Vec::new();
    let mut started = false;
    for _ in 0..24 {
        if s.waiting() != Waiting::Me {
            break;
        }
        let options = s.options();
        let board = s.board(false);
        if let Some(step) = &board.step {
            said.push(format!("STEP {}", step.text));
            for o in &options {
                said.push(format!("  BUTTON {}", o.label));
            }
        }
        let first_pick = options.iter().find(|o| matches!(o.action, Action::PickDon(_)));
        let go = first_pick
            .or_else(|| {
                if started {
                    options.iter().find(|o| !o.label.contains("Don't") && !o.label.starts_with("Cancel") && o.action != Action::EndTurn)
                } else {
                    options.iter().find(|o| matches!(o.action, Action::Deploy(_) | Action::Activate { .. }))
                }
            })?;
        started = true;
        let (serial, index) = (s.serial(), go.index);
        if s.choose(serial, index).is_err() {
            return None;
        }
        while s.play_at_once() {}
        if said.iter().filter(|l| l.starts_with("STEP")).count() > 8 {
            break;
        }
    }
    if !said.iter().any(|l| l.starts_with("STEP")) {
        return None;
    }
    for l in visible_log(s.log(), true) {
        said.push(format!("  LOG {}", l.text));
    }
    Some(said)
}

fn picks_don(db: &optcg_cards::CardDb, i: CardIdx) -> bool {
    db.def(i).actions.iter().any(|a| {
        a.steps.iter().any(|st| {
            st.effect.don_minus > 0 || st.targets.iter().any(|t| t.don_area_card || t.attached_don)
        })
    })
}

#[test]
fn every_sentence_of_a_don_pick_reads_plainly() {
    let db = real_db();
    let mut cards = 0;
    let mut all = Vec::new();
    for i in 0..db.len() {
        let idx = CardIdx(i as u16);
        if !picks_don(&db, idx) {
            continue;
        }
        let (id, kind) = (db.def(idx).id.clone(), db.def(idx).kind);
        let said = ["hand", "field"].iter().find_map(|m| read(&id, kind, m));
        if let Some(lines) = said {
            cards += 1;
            println!("=== {id} {}", db.def(idx).name);
            for l in &lines {
                println!("{l}");
            }
            all.extend(lines);
        }
    }
    assert!(cards >= 60, "cards read: {cards}");
    for l in &all {
        for bad in [
            "its next Refresh Phase",
            "cards from your field to your DON!! deck",
            "LOG You: Return",
        ] {
            assert!(!l.contains(bad), "{bad:?} in {l:?}");
        }
        assert!(
            !(l.contains(" of your") && l.contains("DON!! card ")),
            "a DON!! card chosen of someone's reads \"DON!! cards\": {l}"
        );
        if l.contains("LOG Bot:") {
            assert!(!l.contains("your opponent's"), "{l}");
        }
    }
}
