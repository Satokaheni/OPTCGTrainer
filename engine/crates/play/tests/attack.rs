//! `Session::attack_targets` and `Session::attack` (one click attacks): the attacker and its
//! target are two recorded moves of mine, sent together.

mod common;

use std::sync::Arc;

use optcg_cards::{CardDb, CardIdx, CardKind, CardSets, Deck, DeckFormat, DeckList, fits_leader, idle_under, parse_deck, problems};
use optcg_core::effects::ORDER_BASE;
use optcg_core::rng::Rng;
use optcg_core::setup::new_game_unchecked;
use optcg_core::{Action, Seat, Uid};
use optcg_play::replay::Replay;
use optcg_play::session::{ChooseError, First, Session, Waiting};

#[derive(Default)]
struct Tally {
    games: u64,
    attacks: u64,
    with_targets: u64,
    question_between: Vec<String>,
}

/// Every offered attack of mine at this decision, checked on a copy of the real game.
fn check_attacks(s: &Session, tally: &mut Tally) {
    let offered: Vec<Uid> = s
        .options()
        .iter()
        .filter_map(|o| match o.action {
            Action::Attack(u) => Some(u),
            _ => None,
        })
        .collect();
    for attacker in offered {
        let mut copy = s.game().clone();
        let before = copy.decision().options.clone();
        let index = before.iter().position(|&a| a == Action::Attack(attacker)).expect("offered");
        copy.apply(&before[index]).expect("an offered attack plays");
        let d = copy.decision();
        let picks: Vec<Uid> = d
            .options
            .iter()
            .filter_map(|a| match *a {
                Action::Pick(t) if t < ORDER_BASE => Some(t),
                _ => None,
            })
            .collect();
        if picks.len() != d.options.len() || d.actor != s.me() {
            tally.question_between.push(format!("{attacker}: {:?}", d.options));
        }
        let mut shown = s.attack_targets(attacker);
        let mut engine = picks;
        shown.sort_unstable();
        engine.sort_unstable();
        assert_eq!(shown, engine, "the lit targets of attacker {attacker} are the engine's targets");
        tally.attacks += 1;
        tally.with_targets += u64::from(!shown.is_empty());
    }
}

#[test]
fn lit_targets_are_the_engines_targets() {
    let mut tally = Tally::default();
    for seed in 1..=300u64 {
        let me = if seed % 2 == 0 { Seat::P0 } else { Seat::P1 };
        let mut s = common::start(me, First::Me, seed);
        let mut rng = Rng::new(seed);
        loop {
            if s.waiting() == Waiting::Me {
                check_attacks(&s, &mut tally);
            }
            if !common::step(&mut s, &mut rng) {
                break;
            }
            assert!(s.serial() < 3000, "the game should end");
        }
        tally.games += 1;
    }
    println!("{} games, {} offered attacks, {} with targets", tally.games, tally.attacks, tally.with_targets);
    assert!(tally.with_targets > 300, "the games reach attacks: {}", tally.with_targets);
    assert!(tally.question_between.is_empty(), "a question stands between the attack and its target: {:?}", tally.question_between);
}

fn wave2_db() -> Arc<CardDb> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    CardSets::find(&root).current().expect("the newest set")
}

fn held_back() -> Vec<String> {
    let text = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../cards/held-back.txt")).expect("held-back.txt");
    text.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_whitespace().next()).map(str::to_owned).collect()
}

fn deck(db: &CardDb, leader: CardIdx, r: &mut Rng) -> Option<Deck> {
    let held = held_back();
    let l = db.def(leader);
    for format in [DeckFormat::Standard, DeckFormat::Unlimited] {
        let mut pool: Vec<CardIdx> = (0..db.len() as u16)
            .map(CardIdx)
            .filter(|&i| {
                let d = db.def(i);
                !held.contains(&d.id) && d.unsupported.is_empty() && !d.actions.is_empty() && fits_leader(l, d, format, db) && !idle_under(l, d)
            })
            .collect();
        for _ in 0..30 {
            r.shuffle(&mut pool);
            let mut list = DeckList { leader: Some(l.id.clone()), format, ..DeckList::default() };
            let mut left = 50u8;
            for &i in &pool {
                let n = left.min(4);
                if n == 0 {
                    break;
                }
                list.cards.push((db.def(i).id.clone(), n));
                left -= n;
            }
            if !problems(&list, db).is_empty() {
                continue;
            }
            return parse_deck(&list.copy_text(), db).ok();
        }
    }
    None
}

#[test]
fn lit_targets_are_the_engines_targets_with_the_wave_2_cards() {
    let db = wave2_db();
    let leaders: Vec<CardIdx> = (0..db.len() as u16)
        .map(CardIdx)
        .filter(|&i| db.def(i).kind == CardKind::Leader && db.def(i).unsupported.is_empty())
        .collect();
    let mut r = Rng::new(20_261_221);
    let usable: Vec<CardIdx> = leaders.iter().copied().filter(|&l| deck(&db, l, &mut r).is_some()).collect();
    let mut tally = Tally::default();
    for seed in 0..300u64 {
        let mut r = Rng::new(seed * 7919 + 5);
        let mut two = || {
            let l = usable[r.below(usable.len() as u32) as usize];
            deck(&db, l, &mut r).expect("a deck")
        };
        let decks = [two(), two()];
        let first = if seed % 2 == 0 { Seat::P0 } else { Seat::P1 };
        let mut s = Session::around(new_game_unchecked(Arc::clone(&db), decks, first, seed), Seat::P0);
        let mut rng = Rng::new(seed);
        loop {
            if s.waiting() == Waiting::Me {
                check_attacks(&s, &mut tally);
            }
            if !common::step(&mut s, &mut rng) {
                break;
            }
            assert!(s.serial() < 4000, "seed {seed}: the game should end");
        }
        tally.games += 1;
    }
    println!("{} games, {} offered attacks, {} with targets", tally.games, tally.attacks, tally.with_targets);
    assert!(tally.with_targets > 300, "the games reach attacks: {}", tally.with_targets);
    assert!(tally.question_between.is_empty(), "a question stands between the attack and its target: {:?}", tally.question_between);
}

/// A game at a decision of mine where an attack with a target is offered.
fn at_an_attack() -> (Session, Uid, Uid) {
    for seed in 1..200 {
        let mut s = common::start(Seat::P0, First::Me, seed);
        let mut rng = Rng::new(seed);
        for _ in 0..600 {
            if s.waiting() == Waiting::Me {
                for o in s.options() {
                    if let Action::Attack(a) = o.action
                        && let Some(&t) = s.attack_targets(a).first()
                    {
                        return (s, a, t);
                    }
                }
            }
            if !common::step(&mut s, &mut rng) {
                break;
            }
        }
    }
    panic!("no game reached an attack");
}

#[test]
fn attack_is_two_recorded_moves() {
    let (mut s, attacker, target) = at_an_attack();
    let (serial, lines) = (s.serial(), s.log().len());
    let before = s.board(false);
    assert_eq!(s.attack(serial, attacker, target), Ok(()));
    assert_eq!(s.serial(), serial + 2, "the attacker and the target, each a move");
    let saved = &s.playtest().saved.choices;
    assert_eq!(saved.len() as u64, serial + 2, "both are in the file");
    let you: Vec<String> = s.log()[lines..].iter().map(|l| l.text.clone()).filter(|t| t.starts_with("You: ")).collect();
    assert_eq!(you.len(), 2, "one line for each move: {you:?}");
    assert_ne!(s.board(false), before, "the attack is declared");
    let resumed = Session::resume(common::db(), s.playtest().clone()).expect("the file replays");
    assert_eq!(resumed.board(false), s.board(false));
    assert_eq!(resumed.serial(), s.serial());
    let texts = |s: &Session| s.log().iter().map(|l| l.text.clone()).collect::<Vec<_>>();
    assert_eq!(texts(&resumed), texts(&s));
}

#[test]
fn a_stale_or_wrong_attack_changes_nothing() {
    let (mut s, attacker, target) = at_an_attack();
    let serial = s.serial();
    let snapshot = |s: &Session| (s.board(false), s.serial(), s.playtest().clone(), s.log().len());
    let before = snapshot(&s);
    let my_leader = s.board(false).me.leader.uid.expect("my Leader has a uid");
    let theirs = s.board(false).opp.leader.uid.expect("its Leader has a uid");
    assert_eq!(s.attack(serial + 1, attacker, target), Err(ChooseError::Stale { now: serial, got: serial + 1 }));
    assert_eq!(s.attack(serial.wrapping_sub(1), attacker, target), Err(ChooseError::Stale { now: serial, got: serial.wrapping_sub(1) }));
    assert_eq!(s.attack(serial, attacker, my_leader), Err(ChooseError::CantAttack), "a target that isn't lit");
    assert_eq!(s.attack(serial, theirs, target), Err(ChooseError::CantAttack), "an attacker that isn't offered");
    assert_eq!(s.attack(serial, attacker, attacker), Err(ChooseError::CantAttack));
    assert!(s.attack_targets(theirs).is_empty());
    assert_eq!(snapshot(&s), before, "every refusal leaves the game and the file as they were");

    // Once the attack is declared, the same click is stale and offers nothing.
    assert_eq!(s.attack(serial, attacker, target), Ok(()));
    let now = s.serial();
    assert!(s.attack_targets(attacker).is_empty(), "no attack is offered after the declaration");
    let after = snapshot(&s);
    assert_eq!(s.attack(serial, attacker, target), Err(ChooseError::Stale { now, got: serial }));
    assert_eq!(s.attack(now, attacker, target), Err(ChooseError::CantAttack));
    assert_eq!(snapshot(&s), after);
}

#[test]
fn an_attack_is_refused_while_the_bot_decides_and_in_a_replay() {
    let (mut s, attacker, target) = at_an_attack();
    let serial = s.serial();
    let me = s.board(false).me.leader.uid.expect("uid");
    // The bot's turn: end mine, then try the same click.
    let end = s.options().iter().find(|o| o.action == Action::EndTurn).expect("End turn is offered").index;
    s.choose(serial, end).expect("ends the turn");
    let now = s.serial();
    if s.waiting() == Waiting::Bot {
        let log = s.log().len();
        assert_eq!(s.attack(now, attacker, target), Err(ChooseError::NotMyDecision));
        assert!(s.attack_targets(attacker).is_empty());
        assert_eq!(s.serial(), now);
        assert_eq!(s.log().len(), log);
    }
    let mut replay = Replay::open(common::db(), s.playtest().clone()).expect("a replay").at(1);
    assert!(replay.read_only());
    assert!(replay.attack_targets(me).is_empty());
    assert!(replay.attack_targets(attacker).is_empty());
    assert_eq!(replay.attack(replay.serial(), attacker, target), Err(ChooseError::ReadOnly));
}
