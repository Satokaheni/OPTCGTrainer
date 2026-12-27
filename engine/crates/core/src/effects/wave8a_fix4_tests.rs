//! Wave 8a fix round 4: the review of fix round 3 (`reports/wave8a-fix3-review.md`), its probes taken over without `rv_`:
//! seat copies while two [Trigger] questions of effect damage wait (I2), the tie after a used first question (I3), and
//! the invariants around a [Trigger] used from the hand (N1).

use std::collections::BTreeSet;

use optcg_cards::testing::test_db;
use serde_json::json;

use crate::actions::{Action, ButtonKind};
use crate::events::Event;
use crate::ids::{Seat, Uid, ZoneKind};
use crate::state::Game;
use crate::testing::{Scenario, uid};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const ROCKS: &str = "OP17-039";
const GLORIOSA: &str = "EB05-052";

fn ids(g: &Game, seat: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone_uids(seat, z).to_vec()
}

/// Plays `a` and checks the invariants after it.
fn go(g: &mut Game, a: Action) -> Vec<Event> {
    let ev = g.apply(&a).unwrap_or_else(|e| panic!("{a:?}: {e}"));
    g.assert_invariants();
    ev
}

const USE: Action = Action::Button { kind: ButtonKind::TriggerOutOfOrder, choice: -1 };

fn order_picks(g: &Game) -> Vec<Action> {
    g.decision().options.iter().copied().filter(|a| matches!(a, Action::Pick(p) if *p >= crate::effects::ORDER_BASE)).collect()
}

/// Made-up cards: two [Trigger]s "trash this card, then draw 1", a [Trigger] that deals 1 damage, and two [On Play]s, "deal
/// 1 damage, then draw 1" and "deal 1 damage twice".
fn db() -> std::sync::Arc<optcg_cards::CardDb> {
    let step = |effect: serde_json::Value| json!({ "details": {}, "target": [], "effect": effect });
    let ch = |name: &str, proc: serde_json::Value, steps: Vec<serde_json::Value>| {
        json!({ "cardType": 1, "characterName": name, "cardCost": 1, "cardPower": 1000, "actionV3s": [{ "proc": proc, "steps": steps }] })
    };
    let made_up = [
        ("TRIG", ch("Trig", json!({ "Trigger": true }), vec![step(json!({ "TrashSelf": true })), step(json!({ "DrawCards": 1 }))])),
        ("TRIG2", ch("Trig Two", json!({ "Trigger": true }), vec![step(json!({ "TrashSelf": true })), step(json!({ "DrawCards": 1 }))])),
        ("TDEAL", ch("Trig Deal", json!({ "Trigger": true }), vec![step(json!({ "TrashSelf": true })), step(json!({ "DealDamage": true }))])),
        ("DEAL", ch("Deal", json!({ "OnPlay": true }), vec![step(json!({ "DealDamage": true })), step(json!({ "DrawCards": 1 }))])),
        ("DEAL2", ch("Deal Twice", json!({ "OnPlay": true }), vec![step(json!({ "DealDamage": true })), step(json!({ "DealDamage": true }))])),
    ];
    let file = std::fs::read_to_string(optcg_cards::repo_path("data/1.46b/cards.jsonl")).expect("the card data");
    let mut lines = String::new();
    for line in file.lines() {
        if line.split_once('\t').is_some_and(|(id, _)| [ROCKS, FILLER, GLORIOSA, "OP16-119"].contains(&id)) {
            lines.push_str(line);
            lines.push('\n');
        }
    }
    for (id, def) in made_up {
        lines.push_str(&format!("{id}\t{}\n", json!({ "cardDefinition": def })));
    }
    test_db(&lines)
}

/// P0's turn 3, ten filler cards in each deck, 10 DON!! each.
fn table(p0_life: &[&str], p1_life: &[&str]) -> Scenario {
    let deck = [FILLER; 10];
    Scenario::new(db(), [ROCKS, ROCKS])
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, p0_life)
        .life(P1, p1_life)
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

/// I2. A seat copy for the dealer while two questions still wait (two damages in one effect: their owner orders them).
/// Each card in the hand is dealt like any unknown card with a [Trigger], not kept in place because its question waits;
/// each question names its dealt card's [Trigger], and the copy plays on to the question. Its owner's copy keeps them.
#[test]
fn seat_copy_while_a_chance_waits() {
    let deck = ["TRIG2", FILLER, "TRIG2", FILLER, "OP16-119", FILLER];
    let mut g = table(&[FILLER], &["TRIG", "TRIG", FILLER]).deck(P1, &deck).hand(P0, &["DEAL2"]).build();
    let deal = uid(&g, P0, ZoneKind::Hand, "DEAL2");
    go(&mut g, Action::Deploy(deal));
    let cards: Vec<Uid> = g.effects.pending.iter().filter(|p| p.chance).map(|p| p.source).collect();
    assert_eq!(cards.len(), 2, "both questions wait: {:?} {:?}", g.effects.pending, g.decision().labels);
    assert_eq!(g.trigger_chance(), None, "not asked yet");
    let hand = ids(&g, P1, ZoneKind::Hand);
    let places: Vec<usize> = cards.iter().map(|c| hand.iter().position(|u| u == c).expect("in the hand")).collect();
    let mut dealt = BTreeSet::new();
    for seed in 0..40 {
        let mut c = g.seat_copy(P0, seed);
        for &place in &places {
            let there = c.zone_uids(P1, ZoneKind::Hand)[place];
            let p = c
                .effects
                .pending
                .iter()
                .find(|p| p.chance && p.source == there)
                .unwrap_or_else(|| panic!("seed {seed}: no question for the card dealt there"));
            assert!(c.action_of(there, p.action).proc.trigger, "seed {seed}: the question names a [Trigger]");
            dealt.insert(c.card(there).card);
        }
        let o = order_picks(&c);
        c.apply(&o[0]).expect("the order");
        let asked = c.trigger_chance().expect("asked");
        assert!(places.iter().any(|&p| c.zone_uids(P1, ZoneKind::Hand)[p] == asked), "seed {seed}");
        c.apply(&USE).expect("used");
        let own = g.seat_copy(P1, seed);
        assert!(places.iter().zip(&cards).all(|(&p, &card)| own.zone_uids(P1, ZoneKind::Hand)[p] == card), "its owner's copy keeps them");
    }
    assert!(dealt.len() > 1, "always the real card: {dealt:?}");
}

/// Two damages in one effect, then the first question used and played to the order question that follows.
fn a_used_first_question(check: bool) -> (Game, Uid) {
    let step = |g: &mut Game, a: Action| {
        if check {
            go(g, a);
        } else {
            g.apply(&a).unwrap_or_else(|e| panic!("{a:?}: {e}"));
        }
    };
    let mut g = table(&[FILLER], &["TRIG", "TRIG2", FILLER]).hand(P0, &["DEAL2"]).build();
    let deal = uid(&g, P0, ZoneKind::Hand, "DEAL2");
    step(&mut g, Action::Deploy(deal));
    let o = order_picks(&g);
    assert_eq!(o.len(), 2, "{:?}", g.decision().labels);
    step(&mut g, o[0]);
    let first = g.trigger_chance().expect("asked");
    step(&mut g, USE);
    (g, first)
}

/// I3. The first question used: its [Trigger] is queued one below the current number (`TriggerEffect` 30297), which is
/// the second question's own number. Sim: both are at the lowest number and neither refuses the other
/// (`InvalidV3ActionChoice` 22328 skips a chance, `InvalidTriggerChanceChoice` 22281 needs a lower number), so their owner
/// orders them (`NumActionChoicesForCurrentPlayer` 33573: two).
#[test]
fn a_used_first_question_ties_with_the_second() {
    let (g, first) = a_used_first_question(false);
    let o = order_picks(&g);
    assert_eq!(
        (g.decision().actor, o.len()),
        (P1, 2),
        "the [Trigger] of {first} and the other question: {:?} {:?}",
        g.decision().labels,
        g.effects.pending
    );
}

/// N1. The same, with the invariants checked at every decision: at the order question the used card is in no area while
/// its [Trigger] waits.
#[test]
fn the_invariants_hold_at_the_tie() {
    let (g, first) = a_used_first_question(true);
    assert_eq!(g.zone_of_opt(first), None, "in no area");
    assert_eq!(order_picks(&g).len(), 2);
}

/// N1. Gloriosa used from the hand after effect damage: her [Trigger] (draw 2, then trash 1) asks a pick while her card is
/// in no area, and the invariants hold there.
#[test]
fn invariants_at_a_pick_inside_a_trigger_used_from_the_hand() {
    let mut g = table(&[FILLER], &[GLORIOSA, FILLER]).hand(P0, &["DEAL"]).build();
    let deal = uid(&g, P0, ZoneKind::Hand, "DEAL");
    go(&mut g, Action::Deploy(deal));
    if let Some(&p) = order_picks(&g).first() {
        go(&mut g, p);
    }
    let card = g.trigger_chance().expect("asked");
    go(&mut g, USE);
    assert_eq!(g.zone_of_opt(card), None, "in no area at the pick: {:?}", g.decision().labels);
    let pick = g.decision().options.iter().copied().find(|a| matches!(a, Action::Pick(_))).expect("the trash pick");
    go(&mut g, pick);
    assert_eq!(g.zone_of_opt(card), Some(ZoneKind::Trash), "trashed once her effect is done");
}

/// N1. The game ends inside a [Trigger] used from the hand (its damage takes the dealer's last Life): the card stays in
/// no area, and the invariants hold at the end.
#[test]
fn invariants_when_the_game_ends_inside_a_trigger_used_from_the_hand() {
    let mut g = table(&[], &["TDEAL", FILLER]).hand(P0, &["DEAL"]).build();
    let deal = uid(&g, P0, ZoneKind::Hand, "DEAL");
    go(&mut g, Action::Deploy(deal));
    let card = g.trigger_chance().expect("asked");
    go(&mut g, USE);
    assert!(g.outcome().is_some());
    assert_eq!(g.zone_of_opt(card), None);
}

/// N1, nothing wider: a card used from the hand whose effect no longer runs, in no area while the game goes on, is a card
/// in no zone.
#[test]
#[should_panic(expected = "every card is in exactly one zone")]
fn a_used_card_whose_effect_is_over_is_in_no_zone() {
    let mut g = table(&[FILLER], &[FILLER]).hand(P1, &["TRIG"]).build();
    let card = uid(&g, P1, ZoneKind::Hand, "TRIG");
    g.lift(card);
    g.card_mut(card).known = [crate::knowledge::Knowledge::FULL; 2];
    g.effects.loose_triggers.push(card);
    g.assert_invariants();
}
