//! `Session::give_don` (ruling R27): several "Give 1 DON!!" moves at once, each recorded.

mod common;

use optcg_core::rng::Rng;
use optcg_core::{Action, Seat, Uid};
use optcg_play::session::{ChooseError, First, Session, Waiting};

/// A game at a decision of mine with my Leader offered DON!! and at least 4 active DON!!.
fn main_phase_with_don() -> (Session, Uid) {
    for seed in 1..50 {
        let mut s = common::start(Seat::P0, First::Me, seed);
        let mut rng = Rng::new(seed);
        for _ in 0..400 {
            if s.waiting() == Waiting::Me {
                let board = s.board(false);
                let leader = board.me.leader.uid.expect("my Leader has a uid");
                let offered = s
                    .options()
                    .iter()
                    .any(|o| o.action == Action::AttachDon(leader));
                if offered && board.me.don_active >= 4 {
                    return (s, leader);
                }
            }
            if !common::step(&mut s, &mut rng) {
                break;
            }
        }
    }
    panic!("no game reached my Main phase with 4 active DON!!");
}

fn log_texts(s: &Session) -> Vec<String> {
    s.log().iter().map(|l| l.text.clone()).collect()
}

#[test]
fn give_don_gives_several_at_once() {
    let (mut s, leader) = main_phase_with_don();
    let before = s.board(false);
    let (serial, lines) = (s.serial(), s.log().len());
    assert_eq!(s.give_don(serial, leader, 3), Ok(3));
    let after = s.board(false);
    assert_eq!(after.me.leader.don, before.me.leader.don + 3);
    assert_eq!(after.me.don_active, before.me.don_active - 3);
    assert_eq!(s.serial(), serial + 3, "three moves, each recorded");
    let name = &before.me.leader.name;
    let choices: Vec<String> = log_texts(&s)
        .split_off(lines)
        .into_iter()
        .filter(|l| l.starts_with("You: "))
        .collect();
    assert_eq!(choices, vec![format!("You: Give 1 DON!! to {name}"); 3]);

    let resumed = Session::resume(common::db(), s.playtest().clone()).expect("resumes");
    assert_eq!(resumed.board(false), after);
    assert_eq!(log_texts(&resumed), log_texts(&s));
    assert_eq!(resumed.serial(), s.serial());
}

#[test]
fn give_don_rejects_bad_requests() {
    let (mut s, leader) = main_phase_with_don();
    let board = s.board(false);
    let (serial, log) = (s.serial(), log_texts(&s));
    let bots_leader = board.opp.leader.uid.expect("the bot's Leader has a uid");
    let active = board.me.don_active;
    let unchanged = |s: &Session, what: &str| {
        assert_eq!(s.board(false), board, "{what}: the board");
        assert_eq!(s.serial(), serial, "{what}: the serial");
        assert_eq!(log_texts(s), log, "{what}: the log");
    };
    assert_eq!(
        s.give_don(serial + 1, leader, 1),
        Err(ChooseError::Stale {
            now: serial,
            got: serial + 1
        })
    );
    unchanged(&s, "a stale serial");
    assert_eq!(
        s.give_don(serial, bots_leader, 1),
        Err(ChooseError::CantGiveDon)
    );
    unchanged(&s, "a card with no Give 1 DON!! option");
    assert_eq!(s.give_don(serial, leader, 0), Err(ChooseError::CantGiveDon));
    unchanged(&s, "a count of 0");
    assert_eq!(
        s.give_don(serial, leader, active + 1),
        Err(ChooseError::CantGiveDon)
    );
    unchanged(&s, "more than my active DON!!");
    assert_eq!(
        s.give_don(serial, leader, active),
        Ok(active),
        "all of them"
    );
}

#[test]
fn give_don_is_refused_while_the_bot_decides() {
    let mut s = common::start(Seat::P0, First::Bot, 3);
    assert_eq!(s.waiting(), Waiting::Bot);
    let leader = s.board(false).me.leader.uid.expect("a uid");
    assert_eq!(
        s.give_don(s.serial(), leader, 1),
        Err(ChooseError::NotMyDecision)
    );
}
