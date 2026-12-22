//! Which cards of a deck list still lack a piece, read from a card dump, and random games of two
//! decks against each other with every card allowed, tested or not. Both read the files that the
//! environment names and do nothing without them:
//!
//! - `PIECES_DUMP`: the card dump (`ID<TAB>json` lines), default `data/1.45b/cards.jsonl`.
//! - `PIECES_DECKS`: deck files, separated by `:`.
//! - `PIECES_GAMES`: how many random games to play, default 200.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use optcg_cards::{CardDb, Deck, parse_deck, repo_path};
use optcg_core::Event;
use optcg_core::bot::{RandomBot, first_player};
use optcg_core::setup::new_game_unchecked;

const CAP: usize = 3000;
/// Every this many decisions, the deciding seat's copy of the game must show what the game shows and
/// take the same move.
const SEAT_COPY_EVERY: usize = 5;

fn dump_path() -> PathBuf {
    std::env::var_os("PIECES_DUMP").map_or_else(|| repo_path("data/1.45b/cards.jsonl"), PathBuf::from)
}

fn deck_paths() -> Vec<PathBuf> {
    std::env::var("PIECES_DECKS")
        .map(|v| v.split(':').filter(|p| !p.is_empty()).map(PathBuf::from).collect())
        .unwrap_or_default()
}

fn load(dump: &Path) -> Arc<CardDb> {
    let text = repo_path("data/card_text.jsonl");
    Arc::new(CardDb::load(dump, &text).expect("the card dump loads"))
}

fn decks(db: &CardDb, paths: &[PathBuf]) -> Vec<Deck> {
    paths
        .iter()
        .map(|p| {
            let text = std::fs::read_to_string(p).expect("a deck file reads");
            parse_deck(&text, db).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
        })
        .collect()
}

/// Every card of the decks that uses a setting no typed field consumes, with those settings.
#[test]
fn no_card_of_the_decks_lacks_a_piece() {
    let (dump, paths) = (dump_path(), deck_paths());
    if !dump.exists() || paths.is_empty() {
        eprintln!("skipped: PIECES_DECKS or the dump is missing");
        return;
    }
    let db = load(&dump);
    let mut missing: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for (deck, path) in decks(&db, &paths).into_iter().zip(&paths) {
        println!("{}:", path.display());
        for idx in std::iter::once(deck.leader).chain(deck.cards.iter().copied()) {
            let def = db.def(idx);
            if seen.insert(def.id.clone()) {
                println!("  {} {}: unsupported {:?}", def.id, def.name, def.unsupported);
            }
            if !def.unsupported.is_empty() {
                missing.insert(def.id.clone(), def.unsupported.iter().cloned().collect());
            }
        }
    }
    assert!(missing.is_empty(), "cards with a missing piece: {missing:?}");
}

/// Random games of the first two decks against each other, neither seat's deck checked, with the
/// deciding seat's copy checked every few decisions. Odd seeds swap which deck sits in which seat. It counts how often each card's effect started.
#[test]
fn random_games_of_the_decks_end_without_a_panic() {
    let (dump, paths) = (dump_path(), deck_paths());
    if !dump.exists() || paths.len() < 2 {
        eprintln!("skipped: PIECES_DECKS or the dump is missing");
        return;
    }
    let games: u64 = std::env::var("PIECES_GAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(200);
    let db = load(&dump);
    let decks = decks(&db, &paths);
    let (mut over_cap, mut wins, mut longest) = (Vec::new(), [0u32; 2], 0);
    let mut started: BTreeMap<String, u32> = BTreeMap::new();
    for seed in 0..games {
        let swapped = seed % 2 == 1;
        let pair = if swapped {
            [decks[1].clone(), decks[0].clone()]
        } else {
            [decks[0].clone(), decks[1].clone()]
        };
        let mut g = new_game_unchecked(Arc::clone(&db), pair, first_player(seed), seed);
        let mut bots = RandomBot::pair(seed);
        let mut decisions = 0;
        while g.outcome().is_none() && decisions < CAP {
            let actor = g.decision().actor;
            let view = g.view(actor);
            let options = &g.decision().options;
            let action = options[bots[actor.index()].choose(&view, options)];
            if decisions % SEAT_COPY_EVERY == 0 {
                let mut copy = g.seat_copy(actor, seed ^ decisions as u64);
                assert_eq!(copy.view(actor), view, "seed {seed} decision {decisions}: the seat copy changes what {actor:?} sees");
                copy.apply(&action).unwrap_or_else(|e| {
                    panic!("seed {seed} decision {decisions}: the seat copy refused {action:?}: {e}")
                });
            }
            let events = g.apply(&action).unwrap_or_else(|e| panic!("seed {seed}: {action:?} was refused: {e}"));
            for e in events {
                if let Event::EffectStarted { uid, .. } = e {
                    *started.entry(db.def(g.card(uid).card).id.clone()).or_default() += 1;
                }
            }
            decisions += 1;
        }
        longest = longest.max(decisions);
        match g.outcome() {
            None => over_cap.push(seed),
            Some(o) => {
                if let Some(winner) = o.winner {
                    wins[winner.index() ^ usize::from(swapped)] += 1;
                }
            }
        }
    }
    println!("{games} games: wins by deck {wins:?}, longest {longest} decisions, over the cap {over_cap:?}");
    println!("effects started by card: {started:?}");
    assert!(over_cap.is_empty(), "games over {CAP} decisions: {over_cap:?}");
}
