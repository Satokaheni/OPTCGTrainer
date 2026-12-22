//! Decks for the twin tests that are full of the cards wave 4 freed (the ten pieces: `Banish`,
//! `SendToDeckTop`, `ChangeCostToOppEnd`, `BecomeDefenderCharacter`, `AllyFieldCostChange`,
//! `CantRest`, `FieldPowerBuff`, `TrashXOrMore`, `AllyCostOrMore`, `LifeXOrMore`), with the cards that
//! make like copies, from every card the engine plays that isn't held back. One file, used by
//! `twin_like.rs` and (through its path) by `play/tests/twin_board.rs`, as `reveal_decks.rs` is, so the
//! 70 cards are really in the twins (the tested list holds none of them).
use std::sync::Arc;

use optcg_cards::v3::Action;
use optcg_cards::{CardDb, CardIdx, CardKind, Deck};
use optcg_core::rng::Rng;

fn uses_a_wave4_piece(a: &Action) -> bool {
    let p = &a.proc;
    p.trash_x_or_more > 0
        || p.ally_cost_or_more > 0
        || p.life_x_or_more > 0
        || a.steps.iter().any(|s| {
            let e = &s.effect;
            e.banish
                || e.send_to_deck_top
                || e.change_cost_to_opp_end != 0
                || e.become_defender_character
                || e.ally_field_cost_change != 0
                || e.cant_rest
                || e.field_power_buff != 0
        })
}

pub fn decks(db: &Arc<CardDb>, list: &[String], r: &mut Rng) -> [Deck; 2] {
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
    let wave4 = |i: CardIdx| db.def(i).actions.iter().any(uses_a_wave4_piece);
    let all: Vec<CardIdx> = (0..db.len() as u16).map(CardIdx).filter(|&i| plays(i)).collect();
    let leaders: Vec<CardIdx> = all.iter().copied().filter(|&i| db.def(i).kind == CardKind::Leader).collect();
    let cards: Vec<CardIdx> = all.iter().copied().filter(|&i| db.def(i).kind != CardKind::Leader).collect();
    let mut one = || {
        // Half the decks lead with a Leader of the wave, the rest with any Leader that has cards of the
        // wave to play.
        let leader = loop {
            let l = leaders[r.below(leaders.len() as u32) as usize];
            let fits = |c: &CardIdx| optcg_cards::fits_leader(db.def(l), db.def(*c), optcg_cards::DeckFormat::Unlimited, db);
            let own = wave4(l);
            if cards.iter().copied().filter(|c| fits(c) && wave4(*c)).count() >= 6 && (own || r.below(2) == 0) {
                break l;
            }
        };
        let fits = |c: &CardIdx| optcg_cards::fits_leader(db.def(leader), db.def(*c), optcg_cards::DeckFormat::Unlimited, db);
        let mut wave: Vec<CardIdx> = cards.iter().copied().filter(|c| fits(c) && wave4(*c)).collect();
        let mut rest: Vec<CardIdx> = cards.iter().copied().filter(|c| fits(c) && !wave4(*c)).collect();
        r.shuffle(&mut wave);
        r.shuffle(&mut rest);
        let mut pool: Vec<CardIdx> = wave.into_iter().take(9).collect();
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
