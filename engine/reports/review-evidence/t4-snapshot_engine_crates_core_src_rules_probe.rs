use crate::actions::{Action, ButtonKind};
use crate::ids::{Seat, Uid, ZoneKind};
use crate::rng::Rng;
use crate::state::{Game, Place};
use crate::testing::{Scenario, vanilla_db, vanilla_decks};

fn snapshot(g: &Game) -> String {
    let mut r = g.rng.clone();
    format!(
        "{:?}|{:?}|{:?}|{:?}|{:?}|{}|{:?}|{}|{}",
        g.cards,
        g.zones,
        g.don,
        g.step,
        g.decision,
        g.turn,
        g.turn_player,
        g.counter_amount,
        r.next_u64()
    )
}

fn candidates(g: &Game) -> Vec<Action> {
    let mut v = vec![Action::EndTurn];
    for c in &g.cards {
        let u = c.uid;
        v.extend([
            Action::Deploy(u),
            Action::AttachDon(u),
            Action::Attack(u),
            Action::Pick(u),
            Action::Activate { card: u, choice: 0 },
        ]);
    }
    for u in [0, 5, 9999, -9999] {
        v.extend([Action::Deploy(u), Action::AttachDon(u), Action::Pick(u), Action::Attack(u)]);
    }
    for kind in ButtonKind::ALL {
        for choice in [-1, 0, 1, 2, 3] {
            v.push(Action::Button { kind, choice });
        }
    }
    v
}

#[test]
fn probe_illegal_actions_change_nothing_and_give_reasons() {
    let db = vanilla_db();
    let mut refused = 0;
    for seed in 0..15 {
        let mut g = Game::new(db.clone(), vanilla_decks(&db), Seat::P0, seed).unwrap();
        let mut rng = Rng::new(seed + 7);
        for _ in 0..120 {
            let before = snapshot(&g);
            for a in candidates(&g) {
                let offered = g.decision().options.contains(&a);
                if offered {
                    assert!(g.why_not(&a).is_none());
                    continue;
                }
                let mut c = g.clone();
                let err = c.apply(&a).expect_err("not offered");
                assert!(!err.why.rule.is_empty() && !err.why.text.is_empty());
                assert_eq!(snapshot(&c), before, "{a:?} changed the game");
                refused += 1;
            }
            if g.outcome().is_some() {
                break;
            }
            let o = g.decision().options.clone();
            g.apply(&o[rng.below(o.len() as u32) as usize]).unwrap();
        }
    }
    assert!(refused > 10_000, "{refused}");
}

/// A Character its owner plays during the opponent's turn (a Trigger "play this card", later) is
/// not played "on the turn" of its owner's next turn, so CR 3-7-4 lets it attack then.
#[test]
fn probe_off_turn_play_stays_sick_into_owners_turn() {
    let mut g = Scenario::new(vanilla_db(), ["L1", "L2"])
        .turn(4, Seat::P1)
        .hand(Seat::P0, &["C1"])
        .deck(Seat::P0, &["C1", "C1", "C1"])
        .deck(Seat::P1, &["C1", "C1", "C1"])
        .build();
    let c1 = g.zone_uids(Seat::P0, ZoneKind::Hand)[0];
    g.move_card(c1, ZoneKind::Characters, Place::Last);
    g.card_mut(c1).sick = true;
    g.decision = g.decide();
    g.apply(&Action::EndTurn).unwrap();
    assert_eq!((g.turn, g.turn_player), (5, Seat::P0));
    println!("PROBE off-turn play: sick on owner's next turn = {}", g.card(c1).sick);
    assert!(g.card(c1).sick, "documents the T5/T6 trap: still sick");
}

/// Raw events carry uids, and a uid decodes to its card in any copy: an opponent's Drew event
/// handed to a bot names the drawn card.
#[test]
fn probe_raw_drew_event_names_the_card_through_the_uid() {
    let db = vanilla_db();
    let mut g = Game::new(db.clone(), vanilla_decks(&db), Seat::P0, 3).unwrap();
    let keep = g.decision().options[0];
    g.apply(&keep).unwrap();
    g.apply(&keep).unwrap();
    let ev = g.apply(&Action::EndTurn).unwrap();
    let drew: Uid = ev
        .iter()
        .find_map(|e| match e {
            crate::Event::Drew { seat: Seat::P1, uid } => Some(*uid),
            _ => None,
        })
        .unwrap();
    for seed in 0..20 {
        let copy = g.seat_copy(Seat::P0, seed);
        assert_eq!(copy.card(drew).card, g.card(drew).card);
    }
}

/// Whether a redraw that forgets the hand but doesn't reorder the deck is caught anywhere.
#[test]
fn probe_redraw_moves_old_hand_into_shuffled_deck() {
    let db = vanilla_db();
    let mut hits = 0;
    for seed in 0..200 {
        let mut g = Game::new(db.clone(), vanilla_decks(&db), Seat::P0, seed).unwrap();
        let old: Vec<Uid> = g.zone_uids(Seat::P0, ZoneKind::Hand).to_vec();
        let redraw = g.decision().options[1];
        g.apply(&redraw).unwrap();
        let deck = g.zone_uids(Seat::P0, ZoneKind::Deck);
        let tail = &deck[deck.len() - 5..];
        if old.iter().all(|u| tail.contains(u)) {
            hits += 1;
        }
    }
    assert!(hits < 5, "old hand sat at the deck bottom in {hits}/200 games");
}
