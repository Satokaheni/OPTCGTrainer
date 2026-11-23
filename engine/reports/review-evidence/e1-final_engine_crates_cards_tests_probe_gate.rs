//! Final-review probe: which real cards pass `check_deck` alone.
use optcg_cards::testing::real_db;
use optcg_cards::{CardIdx, Deck, check_deck};

#[test]
#[ignore]
fn which_real_cards_pass_the_gate() {
    let db = real_db();
    let verified: Vec<&str> = include_str!("../verified.txt").lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    let (mut pass, mut pass_effect, mut pass_unlisted_effect) = (0, 0, Vec::new());
    for i in 0..db.len() {
        let idx = CardIdx(i as u16);
        let def = db.def(idx);
        let deck = Deck { name: String::new(), leader: idx, cards: Vec::new() };
        if check_deck(&deck, &db).is_ok() {
            pass += 1;
            let effect = !def.actions.is_empty() || def.text.as_ref().is_some_and(|t| !t.effect.is_empty() || !t.trigger.is_empty());
            if effect {
                pass_effect += 1;
                if !verified.contains(&def.id.as_str()) {
                    pass_unlisted_effect.push(def.id.clone());
                }
            }
            if def.text.is_none() && def.id != "" {
                println!("passes with no official text at all: {} ({} actions)", def.id, def.actions.len());
            }
        }
    }
    println!("cards {} pass {pass}, with effects {pass_effect}, unlisted with effects {pass_unlisted_effect:?}", db.len());
    let missing: Vec<&&str> = verified.iter().filter(|id| db.idx(id).is_none()).collect();
    println!("verified ids not in the db: {missing:?}");
}
