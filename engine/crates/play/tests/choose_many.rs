//! `Session::choose_many` (ruling R39): the cards of a step that picks two or more, sent at once,
//! each pick a recorded move.

mod common;

use optcg_core::rng::Rng;
use optcg_core::{Seat, Uid};
use optcg_play::playtest::Playtest;
use optcg_play::session::{ChooseError, First, GameSetup, PickError, Session, Waiting};

/// Zach's game cut before move `at`.
fn zachs_game(at: usize) -> Session {
    let path = optcg_cards::repo_path("engine/playtests/1794844682-buggy_user-vs-rocks.json");
    let mut playtest = Playtest::load(&path).expect("Zach's game loads");
    playtest.saved.choices.truncate(at);
    playtest.flags.retain(|f| f.decision <= at);
    playtest.log.clear();
    playtest.result = None;
    Session::resume(common::db(), playtest).expect("the cut game resumes")
}

/// Zach's game at ST25-001 Alvida's "[On Play] ... draw 3 cards and trash 2 cards from your
/// hand", which Zach answered one card at a time.
fn alvida_trashes_two() -> Session {
    let s = zachs_game(64);
    let board = s.board(false);
    assert_eq!(
        board.step.as_ref().map(|l| l.text.as_str()),
        Some("Alvida's effect, step 2 of 2: trash 2 cards from your hand."),
    );
    s
}

/// A step part done takes only what it has left: in Zach's game after his first Alvida pick, one
/// card is left to trash, so the board keeps the menus for it instead of asking for two.
#[test]
fn a_step_part_done_takes_what_is_left() {
    let s = zachs_game(65);
    let board = s.board(false);
    assert_eq!(
        board.step.as_ref().map(|l| l.text.as_str()),
        Some("Alvida's effect, step 2 of 2: trash 2 cards from your hand."),
    );
    assert!(
        s.options().iter().any(|o| o.label.starts_with("Trash ")),
        "a card is still to trash"
    );
    assert_eq!(
        board.many, None,
        "one card is left, so it is picked from its menu"
    );
}

fn log_texts(s: &Session) -> Vec<String> {
    s.log().iter().map(|l| l.text.clone()).collect()
}

#[test]
fn choose_many_makes_every_pick() {
    let mut s = alvida_trashes_two();
    let many = s.board(false).many.expect("a step that picks two");
    assert_eq!((many.most, many.exact), (2, true));
    let hand = s.board(false).me.hand;
    let picks: Vec<Uid> = many.cards[..2].to_vec();
    let names: Vec<String> = picks
        .iter()
        .map(|&u| {
            hand.iter()
                .find(|b| b.uid == Some(u))
                .expect("in hand")
                .name
                .clone()
        })
        .collect();
    let (serial, lines) = (s.serial(), s.log().len());
    let trash_before = s.board(false).me.trash.len();

    assert_eq!(s.choose_many(serial, &picks), Ok(2));
    let after = s.board(false);
    assert_eq!(s.serial(), serial + 2, "each pick is a recorded move");
    assert!(
        after
            .me
            .hand
            .iter()
            .all(|b| b.uid.is_none_or(|u| !picks.contains(&u))),
        "both cards left my hand"
    );
    assert_eq!(
        after.me.trash.len(),
        trash_before + 2,
        "both cards are in my trash"
    );
    assert!(
        after.step.is_none() && after.many.is_none(),
        "the step is over"
    );
    let choices: Vec<String> = log_texts(&s)
        .split_off(lines)
        .into_iter()
        .filter(|l| l.starts_with("You: "))
        .collect();
    let want: Vec<String> = names.iter().map(|n| format!("You: Trash {n}")).collect();
    assert_eq!(choices, want, "one line per pick, in the order given");

    let resumed = Session::resume(common::db(), s.playtest().clone()).expect("resumes");
    assert_eq!(resumed.board(false), after, "resuming reproduces the board");
    assert_eq!(log_texts(&resumed), log_texts(&s));
    assert_eq!(resumed.serial(), s.serial());
}

/// A game at a decision of mine where `found` holds: both decks on both sides, my picks random.
fn a_game_where(what: &str, found: impl Fn(&Session) -> bool) -> Session {
    for seed in 1..200 {
        for (mine, bots) in [("buggy_user", "rocks"), ("rocks", "buggy_user")] {
            let setup = GameSetup {
                mine: common::deck_file(mine),
                bots: common::deck_file(bots),
                me: Seat::P0,
                first: First::Me,
                seed,
            };
            let mut s = Session::start(common::db(), &setup, common::STARTED).expect("starts");
            let mut rng = Rng::new(seed);
            for _ in 0..1_500 {
                if s.waiting() == Waiting::Me && found(&s) {
                    return s;
                }
                if !common::step(&mut s, &mut rng) {
                    break;
                }
            }
        }
    }
    panic!("no game reached {what}");
}

/// A game at a step of mine that picks up to N cards, N of 2 or more, with N of them on offer.
fn up_to_many() -> Session {
    a_game_where("a step of mine that picks up to 2 or more", |s| {
        s.board(false).many.is_some_and(|m| !m.exact && m.most >= 2)
    })
}

#[test]
fn choose_many_ends_an_up_to_step_picked_short() {
    let mut s = up_to_many();
    let board = s.board(false);
    let many = board.many.clone().expect("an up-to step");
    let (serial, lines) = (s.serial(), s.log().len());
    assert_eq!(s.choose_many(serial, &many.cards[..1]), Ok(1));
    let after = s.board(false);
    assert_eq!(
        s.serial(),
        serial + 2,
        "the pick and Done choosing, each a recorded move"
    );
    let choices: Vec<String> = log_texts(&s)
        .split_off(lines)
        .into_iter()
        .filter(|l| l.starts_with("You: "))
        .collect();
    assert_eq!(choices.len(), 2, "{choices:?}");
    assert_eq!(
        choices[1], "You: Done choosing",
        "the step ended short of its most"
    );
    let resumed = Session::resume(common::db(), s.playtest().clone()).expect("resumes");
    assert_eq!(resumed.board(false), after);
    assert_eq!(log_texts(&resumed), log_texts(&s));
}

#[test]
fn choose_many_rejects_bad_requests() {
    let mut s = alvida_trashes_two();
    let board = s.board(false);
    let many = board.many.clone().expect("a step that picks two");
    let (serial, log) = (s.serial(), log_texts(&s));
    let unchanged = |s: &Session, what: &str| {
        assert_eq!(s.board(false), board, "{what}: the board");
        assert_eq!(s.serial(), serial, "{what}: the serial");
        assert_eq!(log_texts(s), log, "{what}: the log");
    };
    let (a, b, c) = (many.cards[0], many.cards[1], many.cards[2]);
    let leader = board.me.leader.uid.expect("my Leader");

    assert_eq!(
        s.choose_many(serial - 1, &[a, b]),
        Err(ChooseError::Stale {
            now: serial,
            got: serial - 1
        })
    );
    unchanged(&s, "a stale serial");
    assert_eq!(
        s.choose_many(serial, &[]),
        Err(ChooseError::Picks(PickError::Empty))
    );
    unchanged(&s, "no picks");
    assert_eq!(
        s.choose_many(serial, &[a, a]),
        Err(ChooseError::Picks(PickError::Repeated))
    );
    unchanged(&s, "a card twice");
    assert_eq!(
        s.choose_many(serial, &[a, leader]),
        Err(ChooseError::Picks(PickError::NotOffered))
    );
    unchanged(&s, "a card not on offer");
    assert_eq!(
        s.choose_many(serial, &[a, b, c]),
        Err(ChooseError::Picks(PickError::TooMany))
    );
    unchanged(&s, "too many");
    assert_eq!(
        s.choose_many(serial, &[a]),
        Err(ChooseError::Picks(PickError::TooFew))
    );
    unchanged(&s, "too few for exactly 2");
}

/// OP17-119 Loki: "[On Play] K.O. your opponent's Characters with a total cost of 4 or less",
/// with Kyo (cost 2), Don Marlon (3) and Streusen (1) on the bot's field. After Kyo, Don Marlon
/// no longer fits the total, so Kyo and Don Marlon pass every check made before the picks and
/// fail only on the way. The decks the random games play have no such step, so the test builds
/// it.
fn loki_knocks_out_a_total() -> Session {
    use optcg_core::ZoneKind;
    use optcg_core::testing::{Scenario, uid};
    let mut game = Scenario::new(common::db(), ["OP17-039", "OP17-039"])
        .hand(Seat::P0, &["OP17-119"])
        .field(Seat::P1, &["OP17-045", "OP17-052", "OP17-050"])
        .deck(Seat::P0, &["OP17-040"; 6])
        .deck(Seat::P1, &["OP17-040"; 6])
        .don(Seat::P0, 10, 0, 0)
        .build();
    let loki = uid(&game, Seat::P0, ZoneKind::Hand, "OP17-119");
    game.apply(&optcg_core::Action::Deploy(loki))
        .expect("Loki plays");
    Session::around(game, Seat::P0)
}

/// A pick that the step stops offering after an earlier pick is refused before any move: the
/// game tries the whole list on a copy first.
#[test]
fn choose_many_tries_the_whole_list_first() {
    let mut s = loki_knocks_out_a_total();
    let board = s.board(false);
    let many = board.many.clone().expect("a step that picks several");
    let named = |name: &str| {
        board
            .opp
            .characters
            .iter()
            .find(|b| b.name == name)
            .and_then(|b| b.uid)
            .expect("on the bot's field")
    };
    let (kyo, marlon) = (named("Kyo"), named("Don Marlon"));
    assert!(
        many.cards.contains(&kyo) && many.cards.contains(&marlon),
        "both on offer"
    );
    assert_eq!(many.most, 2);
    assert!(s.picks_fit(&[kyo]) && s.picks_fit(&[marlon]));
    assert!(!s.picks_fit(&[kyo, marlon]), "together they cost 5");
    let (serial, log) = (s.serial(), log_texts(&s));
    assert_eq!(
        s.choose_many(serial, &[kyo, marlon]),
        Err(ChooseError::Picks(PickError::NotOffered))
    );
    assert_eq!(s.board(false), board, "nothing moved");
    assert_eq!(s.serial(), serial);
    assert_eq!(log_texts(&s), log);
}

/// The bot's steps are never mine to send.
#[test]
fn choose_many_refuses_when_the_bot_decides() {
    let mut s = common::start(Seat::P0, First::Bot, 4);
    assert_eq!(s.waiting(), Waiting::Bot);
    let serial = s.serial();
    assert_eq!(
        s.choose_many(serial, &[1, 2]),
        Err(ChooseError::NotMyDecision)
    );
}
