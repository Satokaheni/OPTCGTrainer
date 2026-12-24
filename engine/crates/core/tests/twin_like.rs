//! The twin test. Two like cards of one hand, deck or Life cards (the same card, the same owner,
//! the same area) can't be told apart by the other seat. So play the same public events twice,
//! once with one of the two used and once with the other, and the other seat must see the same
//! after every move: its view, the words of the log, and the cards shown to it. No model of what
//! may be known is needed.

#[path = "common/reveal_decks.rs"]
mod reveal_decks;
#[path = "common/wave4_decks.rs"]
mod wave4_decks;
#[path = "common/wave5_decks.rs"]
mod wave5_decks;
#[path = "common/wave6_decks.rs"]
mod wave6_decks;
#[path = "common/wave7_decks.rs"]
mod wave7_decks;
#[path = "common/legacy1_decks.rs"]
mod legacy1_decks;

use std::collections::BTreeMap;
use std::sync::Arc;

use optcg_cards::testing::set_db;
use optcg_cards::{CardDb, CardIdx, CardKind, Deck};
use optcg_core::bot::RandomBot;
use optcg_core::effects::ORDER_BASE;
use optcg_core::rng::Rng;
use optcg_core::setup::new_game_unchecked;
use optcg_core::view::{CardView, SeatView, SideView};
use optcg_core::Phase;
use optcg_core::{Action, DonSpot, Event, Game, Seat, Uid, ZoneKind};

fn zone_of(g: &Game, u: Uid) -> Option<ZoneKind> {
    ZoneKind::ALL.into_iter().find(|&z| g.zone(g.card(u).owner, z).iter().any(|&(x, _)| x == u))
}

fn swap(a: Action, u: Uid, v: Uid) -> Action {
    let sw = |x: Uid| if x == u { v } else if x == v { u } else { x };
    match a {
        Action::Deploy(x) => Action::Deploy(sw(x)),
        Action::Activate { card, choice } => Action::Activate { card: sw(card), choice },
        Action::Attack(x) => Action::Attack(sw(x)),
        Action::AttachDon(x) => Action::AttachDon(sw(x)),
        Action::Pick(x) if x < ORDER_BASE => Action::Pick(sw(x)),
        // A DON!! given to one of two like cards is told by that card.
        Action::PickDon(DonSpot::Given(x)) => Action::PickDon(DonSpot::Given(sw(x))),
        other => other,
    }
}

/// The card an action uses from a hand, a deck or the Life cards, if any.
fn used(g: &Game, a: &Action) -> Option<Uid> {
    let u = match *a {
        Action::Deploy(u) | Action::Pick(u) | Action::Activate { card: u, .. } if u < ORDER_BASE => u,
        _ => return None,
    };
    let z = zone_of(g, u)?;
    matches!(z, ZoneKind::Hand | ZoneKind::Deck | ZoneKind::Life).then_some(u)
}

/// The cards the other seat can't tell from `u`. The card whose effect is resolving is none of them: it
/// lies on the table while its effect runs, so it is known apart from the copies in the hand. One that
/// went back to the hand during its own effect (OP16-050 Miss Olive) lies among them.
fn like(g: &Game, u: Uid) -> Vec<Uid> {
    let (owner, card, zone) = (g.card(u).owner, g.card(u).card, zone_of(g, u));
    let source = g.effect().map(|e| e.card).filter(|&s| zone_of(g, s) != Some(ZoneKind::Hand));
    if source == Some(u) {
        return Vec::new();
    }
    g.zone(owner, zone.expect("an area")).into_iter().filter(|&(x, c)| x != u && c == card && Some(x) != source).map(|(x, _)| x).collect()
}

fn norm(mut v: SeatView, u: Uid, v2: Uid) -> SeatView {
    let sw = |c: &mut CardView| c.uid = if c.uid == u { v2 } else if c.uid == v2 { u } else { c.uid };
    for side in [&mut v.me, &mut v.opp] {
        sw(&mut side.leader);
        side.characters.iter_mut().for_each(sw);
        side.stage.iter_mut().for_each(sw);
    }
    v.my_hand.iter_mut().for_each(sw);
    v
}

fn lines(g: &Game, ev: &[Event], viewer: Seat) -> Vec<String> {
    ev.iter().map(|e| e.describe(g, viewer)).collect()
}

fn shown(g: &Game, viewer: Seat, u: Uid, v: Uid) -> Vec<Uid> {
    let mut s: Vec<Uid> = g.shown_to(viewer).into_iter().map(|x| if x == u { v } else if x == v { u } else { x }).collect();
    s.sort_unstable();
    s
}

/// What everybody sees: if it differs, the two games are not twins (a rule of the sim made the
/// public events differ, such as the order a look's rest is trashed in, which follows the places the
/// like cards had), and nothing is compared.
fn public(v: &SeatView) -> (Phase, u32, bool, i32, &SideView, &SideView, &Vec<CardView>, &Option<CardIdx>) {
    (v.phase, v.turn, v.my_turn, v.counter_amount, &v.me, &v.opp, &v.my_hand, &v.trigger)
}

const NOT_TWINS: &str = "not twins";

/// Compares what `viewer` sees of the two games, the second one mapped back by the swap.
fn same(viewer: Seat, g1: &Game, e1: &[Event], g2: &Game, e2: &[Event], u: Uid, v: Uid) -> Result<(), String> {
    // Both seats were shown a card from the owner's deck, and it is not the same card in the two games
    // because the owner's decks read differently by name: the owner laid a look out by choosing the like
    // card at another place (the rest of the look stays where it lay), which is a decision of theirs that
    // the other seat can't see until a card of the deck is shown. From then on the games are not twins.
    let owner = viewer.other();
    let revealed = |g: &Game, e: &[Event]| -> Vec<CardIdx> {
        e.iter().filter_map(|x| if let Event::Revealed { uid } = *x { Some(g.card(uid).card) } else { None }).collect()
    };
    let order = |g: &Game| -> Vec<CardIdx> { g.zone(owner, ZoneKind::Deck).into_iter().map(|(_, c)| c).collect() };
    if revealed(g1, e1) != revealed(g2, e2) && order(g1) != order(g2) {
        return Err(NOT_TWINS.to_owned());
    }
    let (a, b) = (g1.view(viewer), norm(g2.view(viewer), u, v));
    if public(&a) != public(&b) {
        return Err(NOT_TWINS.to_owned());
    }
    if a != b {
        let mut d = Vec::new();
        macro_rules! f { ($($n:ident),*) => { $(if a.$n != b.$n { d.push(format!("{}: {:?} / {:?}", stringify!($n), a.$n, b.$n)); })* } }
        f!(phase, turn, my_turn, counter_amount, my_hand, opp_known_hand, my_pool, opp_pool, trigger);
        macro_rules! g { ($s:ident, $($n:ident),*) => { $(if a.$s.$n != b.$s.$n { d.push(format!("{}.{}: {:?} / {:?}", stringify!($s), stringify!($n), a.$s.$n, b.$s.$n)); })* } }
        g!(me, leader, characters, stage, trash, life_count, life_face_up, hand_count, deck_count, don_active, don_rested, don_deck);
        g!(opp, leader, characters, stage, trash, life_count, life_face_up, hand_count, deck_count, don_active, don_rested, don_deck);
        return Err(format!("the views differ in {}", d.join("; ").chars().take(700).collect::<String>()));
    }
    let (l1, l2) = (lines(g1, e1, viewer), lines(g2, e2, viewer));
    if l1 != l2 {
        return Err(format!("the words differ:\n{l1:?}\n{l2:?}"));
    }
    let mut s1 = g1.shown_to(viewer);
    s1.sort_unstable();
    let s2 = shown(g2, viewer, u, v);
    if s1 != s2 {
        return Err(format!("the cards shown differ: {s1:?} {s2:?}"));
    }
    Ok(())
}

/// One twin: from `at`, the action `a` using `u` in one game and the like card `v` in the other,
/// then the same choices, for up to `steps` moves. Returns the first difference.
fn twin(at: &Game, a: Action, u: Uid, v: Uid, seed: u64, steps: usize) -> Result<Option<usize>, String> {
    if !at.decision().options.contains(&swap(a, u, v)) {
        return Ok(None);
    }
    let viewer = at.card(u).owner.other();
    let (mut g1, mut g2) = (at.clone(), at.clone());
    let mut bots = RandomBot::pair(seed);
    let (mut e1, mut e2) = (g1.apply(&a).map_err(|e| e.to_string())?, g2.apply(&swap(a, u, v)).map_err(|e| e.to_string())?);
    let mut done = 0;
    loop {
        let flags = |g: &Game| g.zone(viewer.other(), ZoneKind::Hand).iter().map(|&(x, c)| format!("{x}:{}{}", g.db().def(c).id, if g.card(x).known[viewer.index()].identity { "*" } else { "" })).collect::<Vec<_>>();
        match same(viewer, &g1, &e1, &g2, &e2, u, v) {
            Err(m) if m == NOT_TWINS => return Ok(Some(done)),
            Err(m) => return Err(format!("after {done} moves: {m} hands {:?} / {:?} effect {:?}", flags(&g1), flags(&g2), g1.effect().map(|e| e.card))),
            Ok(()) => {}
        }
        if done >= steps || g1.outcome().is_some() {
            return Ok(Some(done));
        }
        let actor = g1.decision().actor;
        let opts = g1.decision().options.clone();
        let a = opts[bots[actor.index()].choose(&g1.view(actor), &opts)];
        let b = swap(a, u, v);
        if !g2.decision().options.contains(&b) || g2.decision().actor != actor {
            return Ok(Some(done));
        }
        e1 = g1.apply(&a).map_err(|e| e.to_string())?;
        e2 = g2.apply(&b).map_err(|e| e.to_string())?;
        done += 1;
    }
}

fn decks(db: &Arc<CardDb>, list: &[String], r: &mut Rng) -> [Deck; 2] {
    let ok = |i: CardIdx| {
        let d = db.def(i);
        d.unsupported.is_empty() && !d.actions.is_empty() && list.contains(&d.id)
    };
    let all: Vec<CardIdx> = (0..db.len() as u16).map(CardIdx).filter(|&i| ok(i)).collect();
    let leaders: Vec<CardIdx> = all.iter().copied().filter(|&i| db.def(i).kind == CardKind::Leader).collect();
    let cards: Vec<CardIdx> = all.iter().copied().filter(|&i| db.def(i).kind != CardKind::Leader).collect();
    // A Leader with fewer than 13 listed cards (the yellow one) gets cards without an effect too.
    let plain: Vec<CardIdx> = (0..db.len() as u16)
        .map(CardIdx)
        .filter(|&i| {
            let d = db.def(i);
            d.kind == CardKind::Character && d.unsupported.is_empty() && d.actions.is_empty()
        })
        .collect();
    let mut one = || {
        let leader = leaders[r.below(leaders.len() as u32) as usize];
        let fits = |c: &CardIdx| optcg_cards::fits_leader(db.def(leader), db.def(*c), optcg_cards::DeckFormat::Unlimited, db);
        let mut pool: Vec<CardIdx> = cards.iter().copied().filter(fits).collect();
        r.shuffle(&mut pool);
        if pool.len() < 13 {
            let mut more: Vec<CardIdx> = plain.iter().copied().filter(fits).collect();
            r.shuffle(&mut more);
            pool.extend(more);
        }
        let mut v: Vec<CardIdx> = (0..50).map(|i| pool[i / 4]).collect();
        v.sort();
        Deck { name: "twin".into(), leader, cards: v }
    };
    [one(), one()]
}

#[derive(Default)]
struct Totals {
    games: u32,
    twins: u32,
    moves: usize,
    kinds: BTreeMap<String, u32>,
    failures: Vec<String>,
}

type Decks = fn(&Arc<CardDb>, &[String], &mut Rng) -> [Deck; 2];

fn run(games: u64, decks: Decks) -> Totals {
    let db = set_db("1.46b");
    let list: Vec<String> = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../cards/tested-1.46b.txt"))
        .expect("the tested list")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_owned)
        .collect();
    let mut t = Totals::default();
    for seed in 0..games {
        let mut r = Rng::new(seed * 7919 + 5);
        let mut g = new_game_unchecked(Arc::clone(&db), decks(&db, &list, &mut r), if seed % 2 == 0 { Seat::P0 } else { Seat::P1 }, seed);
        let mut bots = RandomBot::pair(seed);
        let mut n = 0;
        while g.outcome().is_none() && n < 500 {
            let actor = g.decision().actor;
            let opts = g.decision().options.clone();
            let a = opts[bots[actor.index()].choose(&g.view(actor), &opts)];
            if let Some(u) = used(&g, &a)
                && r.below(4) == 0
                && let Some(&v) = like(&g, u).first()
            {
                let kind = format!("{:?} {:?}", zone_of(&g, u).expect("an area"), std::mem::discriminant(&a) == std::mem::discriminant(&Action::Pick(0)));
                match twin(&g, a, u, v, seed + n as u64, 25) {
                    Ok(None) => {}
                    Ok(Some(m)) => {
                        t.twins += 1;
                        t.moves += m;
                        *t.kinds.entry(kind).or_default() += 1;
                    }
                    Err(e) if t.failures.len() < 5 => {
                        let src = g.effect().map_or("-".to_owned(), |e| db.def(g.card(e.card).card).id.clone());
                        let info = g.effect().map(|e| format!("source {} zone {:?} known {:?}; u {:?} {:?} v {:?} {:?}", e.card, zone_of(&g, e.card), g.card(e.card).known, zone_of(&g, u), g.card(u).known, zone_of(&g, v), g.card(v).known));
                        t.failures.push(format!("seed {seed} move {n} {a:?} ({src}) {kind} {info:?}: {e}"));
                    }
                    Err(_) => {}
                }
            }
            g.apply(&a).expect("an offered move");
            n += 1;
        }
        t.games += 1;
    }
    t
}

#[test]
fn like_cards_can_not_be_told_apart_by_the_other_seat() {
    let games = std::env::var("TWIN_GAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(300);
    let t = run(games, decks);
    println!("games {} twins {} moves compared {} kinds {:?}", t.games, t.twins, t.moves, t.kinds);
    assert!(t.twins > 100, "{} twins", t.twins);
    assert!(t.failures.is_empty(), "{} failures, the first:\n{}", t.failures.len(), t.failures.join("\n"));
}

/// The same twins in decks full of cards that show hand cards (`RevealCard`) and the Events they ask
/// for, from every card the engine plays that isn't held back (the tested list has no such deck).
#[test]
fn like_cards_can_not_be_told_apart_by_the_other_seat_in_reveal_decks() {
    let games = std::env::var("TWIN_GAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(300);
    let t = run(games, reveal_decks::decks);
    println!("reveal decks: games {} twins {} moves compared {} kinds {:?}", t.games, t.twins, t.moves, t.kinds);
    assert!(t.twins > 100, "{} twins", t.twins);
    assert!(t.failures.is_empty(), "{} failures, the first:\n{}", t.failures.len(), t.failures.join("\n"));
}

/// The same twins in decks full of the cards wave 4 freed, and the Leaders of the wave in half of them.
#[test]
fn like_cards_can_not_be_told_apart_by_the_other_seat_in_wave_4_decks() {
    let games = std::env::var("TWIN_GAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(300);
    let t = run(games, wave4_decks::decks);
    println!("wave 4 decks: games {} twins {} moves compared {} kinds {:?}", t.games, t.twins, t.moves, t.kinds);
    assert!(t.twins > 100, "{} twins", t.twins);
    assert!(t.failures.is_empty(), "{} failures, the first:\n{}", t.failures.len(), t.failures.join("\n"));
}

/// The owner laid out a look by choosing one of two like cards first: in a look of [C, A, B, C'] the
/// first pick of C leaves A B C' behind it, the first pick of C' leaves C A B, because the rest stays where
/// it lay. Both are one decision to the other seat, who sees none of it, until a card of that deck is
/// revealed to both: ST17-001 Crocodile reveals the top card. Both seats are shown a card, as the rules
/// say, and it is not the same card in the two games: they are twins no more, and nothing is compared
/// from there. Decks that read alike by name stay twins, so a reveal that differs between them is still
/// a difference.
#[test]
fn a_top_card_revealed_from_decks_that_differ_in_order_ends_a_twin_game() {
    use optcg_core::testing::{Scenario, uid};
    let play = |deck: &[&str]| {
        let mut g = Scenario::new(set_db("1.46b"), ["OP17-039", "OP09-042"])
            .turn(3, Seat::P0)
            .hand(Seat::P0, &["ST17-001"])
            .deck(Seat::P0, deck)
            .deck(Seat::P1, &["OP02-060"; 6])
            .don(Seat::P0, 10, 0, 0)
            .don(Seat::P1, 10, 0, 0)
            .build();
        let crocodile = uid(&g, Seat::P0, ZoneKind::Hand, "ST17-001");
        let ev = g.apply(&Action::Deploy(crocodile)).expect("played");
        (g, ev)
    };
    let a = ["OP02-060", "OP01-004", "OP01-013", "OP02-060", "OP01-016", "OP01-017"];
    let b = ["OP01-004", "OP01-013", "OP02-060", "OP02-060", "OP01-016", "OP01-017"];
    let ((g1, e1), (g2, e2)) = (play(&a), play(&b));
    let same_games = same(Seat::P1, &g1, &e1, &g2, &e2, 0, 0);
    assert_eq!(same_games, Err(NOT_TWINS.to_owned()), "a different card was revealed to both");
    let ((g3, e3), (g4, e4)) = (play(&a), play(&a));
    assert_eq!(same(Seat::P1, &g3, &e3, &g4, &e4, 0, 0), Ok(()), "decks that read alike show the same card");
}

/// The same twins in decks full of the cards wave 5 freed, and the Leaders of the wave in half of them.
#[test]
fn like_cards_can_not_be_told_apart_by_the_other_seat_in_wave_5_decks() {
    let games = std::env::var("TWIN_GAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(300);
    let t = run(games, wave5_decks::decks);
    println!("wave 5 decks: games {} twins {} moves compared {} kinds {:?}", t.games, t.twins, t.moves, t.kinds);
    assert!(t.twins > 100, "{} twins", t.twins);
    assert!(t.failures.is_empty(), "{} failures, the first:\n{}", t.failures.len(), t.failures.join("\n"));
}

/// The same twins in decks full of the first wave of the sim's older cards (the 38 pinned in
/// `engine/cards/legacy-1.46b.json`): the eight that look at the top of the deck, the hand price
/// of the Events, the DON!! cards added, and the Life cards that are [Trigger]s.
#[test]
fn like_cards_can_not_be_told_apart_by_the_other_seat_in_old_format_decks() {
    let games = std::env::var("TWIN_GAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(300);
    let t = run(games, legacy1_decks::decks);
    println!("old format decks: games {} twins {} moves compared {} kinds {:?}", t.games, t.twins, t.moves, t.kinds);
    assert!(t.twins > 100, "{} twins", t.twins);
    assert!(t.failures.is_empty(), "{} failures, the first:\n{}", t.failures.len(), t.failures.join("\n"));
}

/// The same twins in decks full of the cards wave 6 freed (and wave 5's), and the Leaders of the waves in
/// half of them.
#[test]
fn like_cards_can_not_be_told_apart_by_the_other_seat_in_wave_6_decks() {
    let games = std::env::var("TWIN_GAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(300);
    let t = run(games, wave6_decks::decks);
    println!("wave 6 decks: games {} twins {} moves compared {} kinds {:?}", t.games, t.twins, t.moves, t.kinds);
    assert!(t.twins > 100, "{} twins", t.twins);
    assert!(t.failures.is_empty(), "{} failures, the first:\n{}", t.failures.len(), t.failures.join("\n"));
}

/// The same twins in decks full of the cards wave 7 freed (and waves 5 and 6), and the Leaders of the waves in half of
/// them.
#[test]
fn like_cards_can_not_be_told_apart_by_the_other_seat_in_wave_7_decks() {
    let games = std::env::var("TWIN_GAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(300);
    let t = run(games, wave7_decks::decks);
    println!("wave 7 decks: games {} twins {} moves compared {} kinds {:?}", t.games, t.twins, t.moves, t.kinds);
    assert!(t.twins > 100, "{} twins", t.twins);
    assert!(t.failures.is_empty(), "{} failures, the first:\n{}", t.failures.len(), t.failures.join("\n"));
}
