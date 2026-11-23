//! Ruling R22: the cards an effect puts back in a deck go in the order Zach drags them into, sent
//! as one order. Each placement is a move like any other, so a saved game replays it.

mod common;

use optcg_core::rng::Rng;
use optcg_core::{Seat, Uid, ZoneKind};
use optcg_play::playtest::Playtest;
use optcg_play::session::{ChooseError, First, GameSetup, Session, Waiting};

/// The engine's label for keeping the cards left as laid out, offered at every put-back.
const KEEP: &str = "Keep the rest in this order";

fn setup(mine: &str, bots: &str, me: Seat, seed: u64) -> GameSetup {
    GameSetup {
        mine: common::deck_file(mine),
        bots: common::deck_file(bots),
        me,
        first: First::Me,
        seed,
    }
}

/// Whether whoever decides now is putting cards back: the engine offers `KEEP`.
fn putting_back(s: &Session) -> bool {
    s.game().decision().labels.iter().any(|l| l == KEEP)
}

/// Plays buggy_user (Mr.3) for me against rocks with random picks until I put at least `n` cards
/// back. Searches seeds in order, so the position is the same every run.
fn to_my_put_back(n: usize) -> Session {
    for seed in 1..200 {
        let mut s = Session::start(
            common::db(),
            &setup("buggy_user", "rocks", Seat::P0, seed),
            common::STARTED,
        )
        .expect("the decks start");
        let mut rng = Rng::new(seed);
        for _ in 0..1_500 {
            if s.waiting() == Waiting::Me && putting_back(&s) && s.options().len() > n {
                return s;
            }
            if !common::step(&mut s, &mut rng) {
                break;
            }
        }
    }
    panic!("no game of 200 put {n} cards back for me");
}

fn deck(s: &Session) -> Vec<Uid> {
    s.game()
        .zone(s.me(), ZoneKind::Deck)
        .into_iter()
        .map(|(u, _)| u)
        .collect()
}

#[test]
fn arrange_puts_cards_in_the_dragged_order() {
    let mut s = to_my_put_back(3);
    let view = s.board(false).arrange.expect("my put-back is on the board");
    let engine: Vec<Uid> = view
        .cards
        .iter()
        .map(|c| c.uid.expect("a card being put back has a uid"))
        .collect();
    assert!(engine.len() >= 3, "{} cards", engine.len());
    let mut order = engine.clone();
    order.reverse();
    assert_ne!(order, engine, "the order differs from the engine's");

    s.arrange(s.serial(), &order)
        .expect("the order is the cards left");
    assert!(s.board(false).arrange.is_none(), "every card is placed");
    let after = deck(&s);
    let placed = if view.to_bottom {
        &after[after.len() - order.len()..]
    } else {
        &after[..order.len()]
    };
    assert_eq!(placed, order, "top to bottom, as dragged");

    let dir = common::temp_dir("arrange");
    let path = s.save(&dir).expect("saved");
    let resumed = Session::resume(common::db(), Playtest::load(&path).expect("the file loads"))
        .expect("the file replays");
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(resumed.serial(), s.serial());
    assert_eq!(resumed.board(true), s.board(true), "the same board");
    assert_eq!(deck(&resumed), after, "the same deck order");
    assert_eq!(resumed.log(), s.log());
}

#[test]
fn arrange_rejects_a_wrong_order() {
    let mut s = to_my_put_back(3);
    let engine: Vec<Uid> = s
        .board(false)
        .arrange
        .expect("my put-back is on the board")
        .cards
        .iter()
        .filter_map(|c| c.uid)
        .collect();
    let leader = s.board(false).me.leader.uid.expect("my Leader has a uid");
    let now = s.serial();
    let (board, log) = (s.board(true), s.log().to_vec());
    let mut duplicate = engine.clone();
    let last = duplicate.len() - 1;
    duplicate[last] = duplicate[0];
    let wrong = [
        ("a missing card", engine[..last].to_vec()),
        ("an extra card", [engine.clone(), vec![leader]].concat()),
        ("a duplicate", duplicate),
    ];
    for (what, order) in wrong {
        assert_eq!(
            s.arrange(now, &order),
            Err(ChooseError::WrongOrder),
            "{what}"
        );
    }
    assert!(
        matches!(s.arrange(now - 1, &engine), Err(ChooseError::Stale { .. })),
        "a stale serial"
    );
    assert_eq!(s.serial(), now, "no move was made");
    assert_eq!(s.board(true), board, "the game is unchanged");
    assert_eq!(s.log(), log);
    s.arrange(now, &engine)
        .expect("the right order still plays");
}

#[test]
fn the_bots_arrangement_is_not_shown() {
    let mut seen = 0;
    for seed in 1..60 {
        let mut s = Session::start(
            common::db(),
            &setup("rocks", "buggy_user", Seat::P0, seed),
            common::STARTED,
        )
        .expect("the decks start");
        let mut rng = Rng::new(seed);
        for _ in 0..1_500 {
            if s.waiting() == Waiting::Bot && putting_back(&s) {
                seen += 1;
                assert!(s.board(false).arrange.is_none(), "seed {seed}");
                assert!(
                    s.board(true).arrange.is_none(),
                    "not even with show-everything, seed {seed}"
                );
            }
            if !common::step(&mut s, &mut rng) {
                break;
            }
        }
        if seen >= 3 {
            return;
        }
    }
    panic!("the bot put cards back {seen} times in 60 games");
}
