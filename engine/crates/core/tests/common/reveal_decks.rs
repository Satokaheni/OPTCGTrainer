//! Decks for the twin tests that are full of cards that show hand cards (`RevealCard`), the Events they
//! ask for and like copies of both, from every card the engine plays that isn't held back. One file,
//! used by `twin_like.rs` and (through its path) by `play/tests/twin_board.rs`, so the two can't
//! drift apart.
use std::sync::Arc;

use optcg_cards::{CardDb, CardIdx, CardKind, Deck};
use optcg_core::rng::Rng;

pub fn decks(db: &Arc<CardDb>, list: &[String], r: &mut Rng) -> [Deck; 2] {
    // Decks full of the cards that show hand cards (`RevealCard`), with the Events and the cards of
    // the same name that make like copies, from every card the engine plays that isn't held back (not only the tested list).
    let _ = list;
    let held: Vec<String> = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../cards/held-back.txt"))
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_owned)
        .collect();
    let plays = |i: CardIdx| {
        let d = db.def(i);
        d.unsupported.is_empty() && !d.actions.is_empty() && !held.contains(&d.id)
    };
    let reveals = |i: CardIdx| db.def(i).actions.iter().any(|a| a.steps.iter().any(|s| s.effect.reveal_card));
    let all: Vec<CardIdx> = (0..db.len() as u16).map(CardIdx).filter(|&i| plays(i)).collect();
    let leaders: Vec<CardIdx> = all.iter().copied().filter(|&i| db.def(i).kind == CardKind::Leader).collect();
    let cards: Vec<CardIdx> = all.iter().copied().filter(|&i| db.def(i).kind != CardKind::Leader).collect();
    let mut one = || {
        let leader = loop {
            let l = leaders[r.below(leaders.len() as u32) as usize];
            let fits = |c: &CardIdx| optcg_cards::fits_leader(db.def(l), db.def(*c), optcg_cards::DeckFormat::Unlimited, db);
            if cards.iter().copied().filter(|c| fits(c) && reveals(*c)).count() >= 4 {
                break l;
            }
        };
        let fits = |c: &CardIdx| optcg_cards::fits_leader(db.def(leader), db.def(*c), optcg_cards::DeckFormat::Unlimited, db);
        let mut shows: Vec<CardIdx> = cards.iter().copied().filter(|c| fits(c) && reveals(*c)).collect();
        let mut events: Vec<CardIdx> = cards.iter().copied().filter(|c| fits(c) && db.def(*c).kind == CardKind::Event && !reveals(*c)).collect();
        let mut rest: Vec<CardIdx> = cards.iter().copied().filter(|c| fits(c) && db.def(*c).kind != CardKind::Event && !reveals(*c)).collect();
        r.shuffle(&mut shows);
        r.shuffle(&mut events);
        r.shuffle(&mut rest);
        let mut pool: Vec<CardIdx> = shows.into_iter().take(6).collect();
        pool.extend(events.into_iter().take(4));
        pool.extend(rest.into_iter().take(13 - pool.len().min(13)));
        while pool.len() < 13 {
            let c = cards[r.below(cards.len() as u32) as usize];
            if fits(&c) {
                pool.push(c);
            }
        }
        let mut v: Vec<CardIdx> = (0..50).map(|i| pool[i % pool.len().min(13)]).collect();
        v.sort();
        Deck { name: "twin".into(), leader, cards: v }
    };
    [one(), one()]
}
