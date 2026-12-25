//! The tested list asks to see only what can be seen, by the one rule the engine notes acting by.

use optcg_cards::{CardIdx, testing::set_db};
use optcg_conform::tested::{counts, held_by_name, steps_to_see};
use optcg_core::effects::order::{can_act, effect_is_timing, forced_return, is_idle, mill_price, puts_back};

/// No card of 1.46b asks for a step that can never be noted: a step of only a price (a mill that
/// pays for what follows, a Rest of one's own card), a Rest of cards that are rested already or an
/// Activate of cards that are active already, or of only a look that puts back. A "DON!! -N" that
/// a forced opponent runs is the effect, not a price, and is asked for. A replacement
/// that is only its timing is asked for as a replaced move, not as a step that acts.
#[test]
fn no_card_asks_to_see_a_step_that_can_never_act() {
    let db = set_db("1.46b");
    let mut bad = Vec::new();
    let mut asked = 0;
    for idx in 0..db.len() {
        let def = db.def(CardIdx(idx as u16));
        if !def.unsupported.is_empty() {
            continue;
        }
        for (a, s) in steps_to_see(def) {
            asked += 1;
            let action = &def.actions[usize::from(a)];
            if effect_is_timing(action) {
                continue;
            }
            let i = usize::from(s);
            let mut e = action.steps[i].effect.clone();
            if action.steps[i].targets.first().is_some_and(|t| t.friendly_only) {
                e.rest = false;
            }
            if mill_price(action, i) > 0 {
                e.mill_deck = 0;
            }
            if puts_back(&e) {
                e.start_top_deck = 0;
            }
            if is_idle(action, i, "Rest") {
                e.rest = false;
            }
            if is_idle(action, i, "Activate") {
                e.activate = false;
            }
            e.immune_to_noncombat &= action.proc.passive;
            if !can_act(&e) && !forced_return(action, i) {
                bad.push(format!("{} {a}.{s}", def.id));
            }
        }
    }
    assert!(asked > 1000, "{asked} steps looked at");
    assert!(bad.is_empty(), "{} steps can never be seen acting: {bad:?}", bad.len());
}

/// Cards whose price is a mill or a Rest of their own card, Leader OP07-079 Lucci among them, can
/// earn their place by what comes after the price: the price step isn't asked for, and the ability
/// counts once a later step acted.
#[test]
fn a_card_with_a_price_mill_earns_its_place_by_what_comes_after() {
    let db = set_db("1.46b");
    for id in ["OP07-079", "EB04-042", "OP11-098", "EB01-051", "OP12-090", "OP06-011", "P-038", "ST35-003"] {
        let def = db.def(db.idx(id).unwrap_or_else(|| panic!("no card {id}")));
        let asked = steps_to_see(def);
        assert!(!asked.is_empty(), "{id} asks for nothing");
        for (n, action) in def.actions.iter().enumerate() {
            let mine: Vec<usize> = asked.iter().filter(|s| usize::from(s.0) == n).map(|s| usize::from(s.1)).collect();
            for &i in &mine {
                assert_eq!(mill_price(action, i), 0, "{id} ability {n} step {i} is a price and is asked for");
            }
            if !mine.is_empty() && !action.proc.passive && !action.proc.is_replacement() {
                assert!(counts(action, |s| mine.contains(&s)), "{id} ability {n} can never count");
            }
        }
    }
}

/// OP10-039 Twister Star's last step looks at nothing (it only puts back), so only the first two
/// steps of its [Main] are asked for.
#[test]
fn twister_stars_putting_back_step_is_not_asked_for() {
    let db = set_db("1.46b");
    let def = db.def(db.idx("OP10-039").expect("the card"));
    let main: Vec<u8> = steps_to_see(def).into_iter().filter(|s| s.0 == 0).map(|s| s.1).collect();
    assert_eq!(main, [0, 1], "the look and the take, not the putting back");
}

/// OP18-119 Saint Shamrock's price takes a card from either hand, as OP02-066's does.
#[test]
fn saint_shamrock_is_held_back_beside_op02_066() {
    let held = held_by_name();
    let why = held.get("OP18-119").expect("held back");
    assert!(why.contains("either hand"), "{why}");
    assert!(held.contains_key("OP02-066"));
}

/// OP08-054's data started the look at the top card without the setting that reveals it to both
/// players (`engine/cards/by-text.jsonl` puts it in now), and OP10-058's hand cards have no setting to
/// reveal at all: the other player would never be shown what they are entitled to see. OP10-058 is held
/// back, and OP08-054 and ST12-017, which have the setting, are not.
#[test]
fn cards_that_reveal_without_the_setting_are_held_back() {
    let held = held_by_name();
    let why = held.get("OP10-058").expect("OP10-058 is held back");
    assert!(why.contains("doesn't say") || why.contains("reveal"), "{why}");
    assert!(!held.contains_key("OP08-054") && !held.contains_key("ST12-017") && !held.contains_key("ST12-013"));
    let db = set_db("1.46b");
    let reveals = |id: &str| {
        let def = db.def(db.idx(id).expect("the card"));
        def.actions
            .iter()
            .flat_map(|a| &a.steps)
            .filter(|s| s.effect.start_top_deck > 0)
            .map(|s| s.effect.reveal_top_deck_to_opponent)
            .collect::<Vec<_>>()
    };
    assert_eq!(reveals("OP08-054"), [true]);
    assert_eq!(reveals("ST12-017"), [true]);
}
