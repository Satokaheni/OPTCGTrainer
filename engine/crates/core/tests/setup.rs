use std::collections::BTreeSet;

use optcg_cards::repo_path;

use optcg_cards::testing::real_db;
use optcg_cards::{CardDb, Deck, load_deck};
use optcg_core::phase::Phase;
use optcg_core::setup::new_game_unchecked;
use optcg_core::state::DonCounts;
use optcg_core::{Game, Seat, Uid, ZoneKind};

const SEATS: [Seat; 2] = Seat::BOTH;

fn decks(db: &CardDb) -> [Deck; 2] {
    let load = |f: &str| load_deck(&repo_path(f), db).expect("deck loads");
    [load("decks/rocks.txt"), load("decks/buggy_user.txt")]
}

fn game(seed: u64) -> Game {
    let db = real_db();
    let decks = decks(&db);
    new_game_unchecked(db, decks, Seat::P0, seed)
}

fn uids(g: &Game, seat: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone(seat, z).into_iter().map(|(uid, _)| uid).collect()
}

#[test]
fn new_game_deals_five() {
    for seed in 0..200 {
        let g = game(seed);
        for s in SEATS {
            assert_eq!(g.zone(s, ZoneKind::Hand).len(), 5, "seed {seed} {s:?} hand");
            assert_eq!(
                g.zone(s, ZoneKind::Deck).len(),
                45,
                "seed {seed} {s:?} deck"
            );
            assert_eq!(
                g.zone(s, ZoneKind::Leader).len(),
                1,
                "seed {seed} {s:?} leader"
            );
            for z in [ZoneKind::Characters, ZoneKind::Stage, ZoneKind::Trash] {
                assert!(g.zone(s, z).is_empty(), "seed {seed} {s:?} {z:?}");
            }
            assert!(
                g.zone(s, ZoneKind::Life).is_empty(),
                "life waits until both mulligans are done"
            );
            assert_eq!(
                g.don(s),
                DonCounts {
                    deck: 10,
                    active: 0,
                    rested: 0
                }
            );
        }
    }
}

#[test]
fn uids_follow_sim_scheme() {
    let db = real_db();
    let decks = decks(&db);
    let g = game(5);
    assert_eq!(uids(&g, Seat::P0, ZoneKind::Leader), [1]);
    assert_eq!(uids(&g, Seat::P1, ZoneKind::Leader), [-1]);

    let p0: BTreeSet<Uid> = (10..=500).step_by(10).collect();
    let p1: BTreeSet<Uid> = p0.iter().map(|u| -u).collect();
    for (s, want) in [(Seat::P0, p0), (Seat::P1, p1)] {
        let got: BTreeSet<Uid> = [ZoneKind::Hand, ZoneKind::Deck]
            .into_iter()
            .flat_map(|z| uids(&g, s, z))
            .collect();
        assert_eq!(got, want, "{s:?}");
        let deck = &decks[s.index()];
        assert_eq!(g.card(if s == Seat::P0 { 1 } else { -1 }).card, deck.leader);
        for uid in got {
            let i = (uid.unsigned_abs() / 10 - 1) as usize;
            assert_eq!(
                g.card(uid).card,
                deck.cards[i],
                "uid {uid} is decklist entry {i}"
            );
            assert_eq!(g.card(uid).owner, s);
        }
    }
}

#[test]
fn seeded_setup_is_reproducible() {
    for s in SEATS {
        assert_eq!(
            game(3).zone(s, ZoneKind::Deck),
            game(3).zone(s, ZoneKind::Deck)
        );
        assert_eq!(
            game(3).zone(s, ZoneKind::Hand),
            game(3).zone(s, ZoneKind::Hand)
        );
        assert_ne!(
            game(3).zone(s, ZoneKind::Deck),
            game(4).zone(s, ZoneKind::Deck),
            "the seed matters"
        );
    }
    let unshuffled: Vec<Uid> = (10..=500).step_by(10).collect();
    let dealt: Vec<Uid> = [ZoneKind::Hand, ZoneKind::Deck]
        .into_iter()
        .flat_map(|z| uids(&game(3), Seat::P0, z))
        .collect();
    assert_ne!(dealt, unshuffled, "the deck is shuffled before the deal");
}

#[test]
fn new_game_waits_for_first_players_mulligan() {
    let db = real_db();
    for first in SEATS {
        let g = new_game_unchecked(db.clone(), decks(&db), first, 1);
        assert_eq!(g.turn(), 0);
        assert_eq!(g.turn_player(), first);
        for s in SEATS {
            let v = g.view(s);
            assert_eq!(v.phase, Phase::Mulligan);
            assert_eq!(v.my_turn, s == first);
        }
    }
}

#[test]
fn setup_knowledge_matches_who_has_seen_what() {
    for seed in 0..200 {
        let g = game(seed);
        for owner in SEATS {
            for (uid, _) in g.zone(owner, ZoneKind::Leader) {
                for s in SEATS {
                    let k = g.card(uid).known[s.index()];
                    assert!(
                        k.identity && k.position,
                        "leaders are public: seed {seed} {uid}"
                    );
                }
            }
            for (uid, _) in g.zone(owner, ZoneKind::Hand) {
                assert!(
                    g.card(uid).known[owner.index()].identity,
                    "my hand is known to me"
                );
                let opp = g.card(uid).known[owner.other().index()];
                assert!(
                    !opp.identity && !opp.position,
                    "my hand is hidden from my opponent"
                );
            }
            for (uid, _) in g.zone(owner, ZoneKind::Deck) {
                for s in SEATS {
                    let k = g.card(uid).known[s.index()];
                    assert!(
                        !k.identity && !k.position,
                        "nobody knows a shuffled deck, its owner included"
                    );
                }
            }
        }
    }
}
