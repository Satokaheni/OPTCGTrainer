//! Every check runs over 200 setup positions, for both seats. Positions alternate the first player
//! and which deck sits at which seat.

use std::collections::{BTreeMap, BTreeSet};

use optcg_cards::repo_path;

use optcg_cards::testing::real_db;
use optcg_cards::{CardIdx, Deck, load_deck};
use optcg_core::actions::Action;
use optcg_core::rng::Rng;
use optcg_core::setup::new_game_unchecked;
use optcg_core::state::{CardState, DonCounts};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const SEATS: [Seat; 2] = Seat::BOTH;

fn setups() -> Vec<(Game, [Deck; 2])> {
    let db = real_db();
    let load = |f: &str| load_deck(&repo_path(f), &db).expect("deck loads");
    let (rocks, buggy) = (load("decks/rocks.txt"), load("decks/buggy_user.txt"));
    (0..200u64)
        .map(|seed| {
            let decks = if seed % 4 < 2 {
                [rocks.clone(), buggy.clone()]
            } else {
                [buggy.clone(), rocks.clone()]
            };
            let first = if seed % 2 == 0 { Seat::P0 } else { Seat::P1 };
            (
                new_game_unchecked(db.clone(), decks.clone(), first, seed),
                decks,
            )
        })
        .collect()
}

fn positions() -> Vec<Game> {
    setups().into_iter().map(|(g, _)| g).collect()
}

/// The card the sim's numbering gives `uid`, which anyone holding the decklists can work out.
fn decode(decks: &[Deck; 2], uid: Uid) -> CardIdx {
    let deck = &decks[if uid > 0 { 0 } else { 1 }];
    match uid.unsigned_abs() {
        1 => deck.leader,
        n => deck.cards[(n / 10 - 1) as usize],
    }
}

/// A card's state apart from which card it is: what belongs to the place it sits in.
fn place_state(c: &CardState) -> CardState {
    CardState {
        uid: 0,
        card: CardIdx(0),
        ..c.clone()
    }
}

fn knows(g: &Game, s: Seat, uid: Uid) -> bool {
    g.card(uid).known[s.index()].identity
}

fn all_uids(g: &Game) -> Vec<Uid> {
    SEATS
        .iter()
        .flat_map(|&o| ZoneKind::ALL.iter().flat_map(move |&z| g.zone(o, z)))
        .map(|(u, _)| u)
        .collect()
}

type Table = (
    Vec<Vec<(Uid, CardIdx)>>,
    Vec<CardState>,
    [DonCounts; 2],
    u32,
    Seat,
    Vec<u64>,
);

/// Everything a game holds, in a comparable form.
fn table(g: &Game) -> Table {
    let zones = SEATS
        .iter()
        .flat_map(|&o| ZoneKind::ALL.iter().map(move |&z| g.zone(o, z)))
        .collect();
    let mut uids = all_uids(g);
    uids.sort_unstable();
    let cards = uids.iter().map(|&u| g.card(u).clone()).collect();
    let mut rng = g.rng().clone();
    let stream = (0..4).map(|_| rng.next_u64()).collect();
    (
        zones,
        cards,
        [g.don(Seat::P0), g.don(Seat::P1)],
        g.turn(),
        g.turn_player(),
        stream,
    )
}

fn owned(g: &Game, owner: Seat) -> BTreeMap<CardIdx, usize> {
    let mut m = BTreeMap::new();
    for z in ZoneKind::ALL {
        for (_, c) in g.zone(owner, z) {
            *m.entry(c).or_default() += 1;
        }
    }
    m
}

/// The uids a view prints, read back out of its `Debug` text so that no field can hide one.
fn uids_in_debug(text: &str) -> BTreeSet<Uid> {
    text.match_indices("uid: ")
        .map(|(i, m)| {
            let rest = &text[i + m.len()..];
            let end = rest
                .find(|c: char| c != '-' && !c.is_ascii_digit())
                .unwrap_or(rest.len());
            rest[..end].parse().expect("a uid follows `uid: `")
        })
        .collect()
}

fn copy_seed(i: usize, s: Seat) -> u64 {
    1000 + 2 * i as u64 + s.index() as u64
}

fn check_view_unchanged(i: usize, g: &Game, s: Seat) {
    let c = g.seat_copy(s, copy_seed(i, s));
    assert_eq!(c.view(s), g.view(s), "position {i}, seat {s:?}");
}

fn check_multisets(i: usize, g: &Game, s: Seat) {
    let c = g.seat_copy(s, copy_seed(i, s));
    for owner in SEATS {
        assert_eq!(
            owned(&c, owner),
            owned(g, owner),
            "position {i}, seat {s:?}, owner {owner:?}"
        );
        assert_eq!(owned(g, owner).values().sum::<usize>(), 51);
    }
    let sorted = |g: &Game| {
        let mut u = all_uids(g);
        u.sort_unstable();
        u
    };
    assert_eq!(
        sorted(&c),
        sorted(g),
        "position {i}: the same cards, each once"
    );
}

/// Known cards keep their uid and place, so the root decision's options map back to the real game.
/// Every place keeps its state (knowledge, rested, DON!!); only unknown cards trade places.
fn check_keeps_known(i: usize, g: &Game, s: Seat) {
    let c = g.seat_copy(s, copy_seed(i, s));
    let mut kept = 0;
    for owner in SEATS {
        for z in ZoneKind::ALL {
            let (real, copied) = (g.zone(owner, z), c.zone(owner, z));
            assert_eq!(
                real.len(),
                copied.len(),
                "position {i}, seat {s:?}: {owner:?} {z:?} size"
            );
            for (&(uid, _), &(cuid, _)) in real.iter().zip(&copied) {
                let at = format!("position {i}, seat {s:?}, {owner:?} {z:?} uid {uid}");
                assert_eq!(
                    place_state(c.card(cuid)),
                    place_state(g.card(uid)),
                    "{at}: the place keeps its state"
                );
                if knows(g, s, uid) {
                    assert_eq!(cuid, uid, "{at}: a known card keeps its uid and place");
                    assert_eq!(c.card(cuid), g.card(uid), "{at}");
                    kept += 1;
                }
            }
        }
    }
    assert!(
        kept >= 7,
        "both leaders and my 5 hand cards are known to me"
    );
}

fn check_hides_uids_and_reseeds(i: usize, g: &Game, s: Seat) {
    let c = g.seat_copy(s, copy_seed(i, s));
    let mut visible: BTreeSet<Uid> = g
        .zone(s, ZoneKind::Hand)
        .into_iter()
        .map(|(u, _)| u)
        .collect();
    for owner in SEATS {
        for z in [ZoneKind::Leader, ZoneKind::Characters, ZoneKind::Stage] {
            visible.extend(g.zone(owner, z).into_iter().map(|(u, _)| u));
        }
    }
    for game in [g, &c] {
        let shown = uids_in_debug(&format!("{:?}", game.view(s)));
        assert_eq!(
            shown, visible,
            "position {i}, seat {s:?}: the view shows exactly the cards it may"
        );
        for uid in all_uids(g).into_iter().filter(|&u| !knows(g, s, u)) {
            assert!(
                !shown.contains(&uid),
                "position {i}, seat {s:?}: view leaks hidden uid {uid}"
            );
        }
    }

    let stream = |r: &Rng| {
        let mut r = r.clone();
        (0..4).map(|_| r.next_u64()).collect::<Vec<_>>()
    };
    assert_ne!(
        stream(c.rng()),
        stream(g.rng()),
        "position {i}: the copy must not replay the real future"
    );
}

#[test]
fn seat_copy_view_unchanged() {
    for (i, g) in positions().iter().enumerate() {
        for s in SEATS {
            check_view_unchanged(i, g, s);
        }
    }
}

#[test]
fn seat_copy_preserves_card_multisets() {
    for (i, g) in positions().iter().enumerate() {
        for s in SEATS {
            check_multisets(i, g, s);
        }
    }
}

#[test]
fn seat_copy_keeps_known_cards() {
    for (i, g) in positions().iter().enumerate() {
        for s in SEATS {
            check_keeps_known(i, g, s);
        }
    }
}

/// The plan asks for at least one varying opponent hand place. This checks every unknown opponent
/// hand place and my own top deck place, which nobody knows either.
#[test]
fn seat_copy_varies_unknown_cards() {
    for (i, g) in positions().iter().enumerate().take(20) {
        for s in SEATS {
            let opp = s.other();
            assert!(
                g.view(s).opp_pool.len() > 1,
                "the pool has more than one distinct card"
            );
            let mut places: Vec<(Seat, ZoneKind, usize)> = (0..g.zone(opp, ZoneKind::Hand).len())
                .map(|p| (opp, ZoneKind::Hand, p))
                .collect();
            places.push((s, ZoneKind::Deck, 0));
            for (owner, z, p) in places {
                assert!(!knows(g, s, g.zone(owner, z)[p].0));
                let seen: BTreeSet<CardIdx> = (0..50)
                    .map(|k| g.seat_copy(s, k).zone(owner, z)[p].1)
                    .collect();
                assert!(
                    seen.len() > 1,
                    "position {i}, seat {s:?}: {owner:?} {z:?}[{p}] always got {seen:?}"
                );
            }
        }
    }
}

#[test]
fn seat_copy_is_deterministic() {
    for g in &positions() {
        for s in SEATS {
            assert_eq!(table(&g.seat_copy(s, 9)), table(&g.seat_copy(s, 9)));
            assert_ne!(
                table(&g.seat_copy(s, 9)),
                table(&g.seat_copy(s, 10)),
                "the seed matters"
            );
        }
    }
}

#[test]
fn seat_copy_hides_uid_identity_and_reseeds() {
    for (i, g) in positions().iter().enumerate() {
        for s in SEATS {
            check_hides_uids_and_reseeds(i, g, s);
        }
    }
    let (mut matches, mut chance, mut variance) = (0usize, 0f64, 0f64);
    let (mut whole_hands, mut whole_chance) = (0usize, 0f64);
    for (i, (g, decks)) in setups().iter().enumerate().take(20) {
        for s in SEATS {
            let opp = s.other();
            let pool: Vec<CardIdx> = all_uids(g)
                .into_iter()
                .filter(|&u| g.card(u).owner == opp && !knows(g, s, u))
                .map(|u| decode(decks, u))
                .collect();
            let real_hand = g.zone(opp, ZoneKind::Hand);
            let unknown_in_hand = real_hand.iter().filter(|&&(u, _)| !knows(g, s, u)).count();
            let copies: Vec<Game> = (0..50).map(|k| g.seat_copy(s, k)).collect();

            if pool.len() > 1 {
                let tops: BTreeSet<Uid> = copies
                    .iter()
                    .map(|c| c.zone(opp, ZoneKind::Deck)[0].0)
                    .collect();
                assert!(
                    tops.len() > 1,
                    "position {i}, seat {s:?}: the opponent's top deck always holds {tops:?}"
                );
            }
            if unknown_in_hand > 0 && pool.len() > unknown_in_hand {
                let hands: BTreeSet<BTreeSet<Uid>> = copies
                    .iter()
                    .map(|c| {
                        c.zone(opp, ZoneKind::Hand)
                            .into_iter()
                            .map(|(u, _)| u)
                            .collect()
                    })
                    .collect();
                assert!(
                    hands.len() > 1,
                    "position {i}, seat {s:?}: the opponent's hand always holds uids {hands:?}"
                );
            }

            for c in &copies {
                let (mut whole, mut whole_p) = (true, 1.0);
                for (&(real_uid, real_card), (uid, dealt)) in
                    real_hand.iter().zip(c.zone(opp, ZoneKind::Hand))
                {
                    assert_eq!(
                        decode(decks, uid),
                        dealt,
                        "position {i}, seat {s:?}: uid {uid} decodes to its card"
                    );
                    if !knows(g, s, real_uid) {
                        let p = pool.iter().filter(|&&card| card == real_card).count() as f64
                            / pool.len() as f64;
                        matches += usize::from(decode(decks, uid) == real_card);
                        chance += p;
                        variance += p * (1.0 - p);
                        whole &= decode(decks, uid) == real_card;
                        whole_p *= p;
                    }
                }
                whole_hands += usize::from(whole && unknown_in_hand > 0);
                whole_chance += whole_p;
            }
        }
    }
    let bound = chance + 5.0 * variance.sqrt();
    assert!(
        (matches as f64) <= bound,
        "decoding the copy's opponent hand uids matched the real hand {matches} times; chance is about {chance:.0}"
    );
    assert!(
        (whole_hands as f64) <= whole_chance + 3.0 * whole_chance.sqrt() + 1.0,
        "{whole_hands} copies decode to the opponent's whole real hand, in order; chance is about {whole_chance:.2}"
    );
}

/// Anyone holding the decklists can decode a uid through the numbering scheme, so every game, real
/// or copied, must hold exactly the card that decoding gives.
#[test]
fn uid_always_holds_its_canonical_card() {
    for (i, (g, decks)) in setups().iter().enumerate() {
        for s in SEATS {
            let copies = (0..20).map(|k| g.seat_copy(s, 31 * k + s.index() as u64));
            for (n, game) in std::iter::once(g.clone()).chain(copies).enumerate() {
                for owner in SEATS {
                    for z in ZoneKind::ALL {
                        for (uid, card) in game.zone(owner, z) {
                            let at = format!(
                                "position {i}, seat {s:?}, game {n} (0 is real), {owner:?} {z:?}"
                            );
                            assert_eq!(card, decode(decks, uid), "{at}: uid {uid}");
                            assert_eq!(game.card(uid).card, card, "{at}: uid {uid}");
                        }
                    }
                }
            }
        }
    }
}

/// A seat copy is a function of what the seat knows and the seed, nothing else: copying a world
/// that differs from the real one only in what `s` cannot know gives the same result.
#[test]
fn seat_copy_depends_only_on_what_the_seat_knows() {
    for (i, g) in positions().iter().enumerate() {
        for s in SEATS {
            let other_world = g.seat_copy(s, 77);
            assert_ne!(
                table(&other_world),
                table(g),
                "position {i}: the other world differs"
            );
            assert_eq!(
                table(&other_world.seat_copy(s, 5)),
                table(&g.seat_copy(s, 5)),
                "position {i}, seat {s:?}"
            );
        }
    }
}

#[test]
fn full_copy_is_the_whole_game() {
    for g in &positions() {
        assert_eq!(table(&g.full_copy()), table(g));
    }
}

/// Each of 200 positions is a setup plus up to 40 uniformly random legal moves: mulligans, plays,
/// DON!! given, turns passed. Every check above must hold on all of them, for both seats.
#[test]
fn seat_copy_checks_hold_after_random_play() {
    let mut deploys = 0;
    let mut turns_played = 0;
    for (i, (mut g, _)) in setups().into_iter().enumerate() {
        let mut rng = Rng::new(7000 + i as u64);
        for step in 0..rng.below(41) {
            let options = &g.decision().options;
            let choice = options[rng.below(options.len() as u32) as usize];
            g.apply(&choice).unwrap_or_else(|e| {
                panic!("position {i}, move {step}: {choice:?} was offered but refused: {e}")
            });
            deploys += usize::from(matches!(choice, Action::Deploy(_)));
        }
        turns_played += g.turn();
        for s in SEATS {
            check_view_unchanged(i, &g, s);
            check_multisets(i, &g, s);
            check_keeps_known(i, &g, s);
            check_hides_uids_and_reseeds(i, &g, s);
            let copy = g.seat_copy(s, copy_seed(i, s));
            assert_eq!(copy.phase(), g.phase(), "position {i}, seat {s:?}");
            assert_eq!(
                copy.decision().actor,
                g.decision().actor,
                "position {i}, seat {s:?}"
            );
            if g.decision().actor == s {
                assert_eq!(
                    copy.decision(),
                    g.decision(),
                    "position {i}, seat {s:?}: my own choice is the same"
                );
            }
        }
    }
    assert!(
        deploys > 100,
        "the walks reach the Main Phase and play cards: {deploys} deploys"
    );
    assert!(
        turns_played > 300,
        "the walks pass turns: {turns_played} turns over 200 positions"
    );
}

/// Prints the table size and copy costs for sizing look-ahead; asserts nothing.
#[test]
#[ignore = "slow; Task 12's `optcg bench` replaces it"]
fn prints_table_size_and_copy_cost() {
    use std::hint::black_box;
    use std::time::Instant;

    let g = &positions()[0];
    let heap = 102 * size_of::<CardState>() + 102 * size_of::<Uid>();
    println!(
        "size_of::<Game>() = {} bytes, size_of::<CardState>() = {}, heap per copy about {heap} bytes",
        size_of::<Game>(),
        size_of::<CardState>()
    );
    let n = 100_000;
    let t = Instant::now();
    for _ in 0..n {
        black_box(black_box(g).full_copy());
    }
    let full = t.elapsed() / n;
    let t = Instant::now();
    for k in 0..n {
        black_box(black_box(g).seat_copy(Seat::P0, u64::from(k)));
    }
    let seat = t.elapsed() / n;
    println!("full_copy {full:?} each, seat_copy {seat:?} each, over {n} copies");
}
