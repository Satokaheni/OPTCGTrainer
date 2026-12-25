//! An Event may always be used, paid and trashed, even when its effect's price can't be paid: DON!!
//! to return, cards from the top of the deck, cards from the hand. Then nothing happens, and the log
//! says so (CR 8-5-2, 8-3-1-3; the official answers to OP01-055, OP01-089 and OP18-117). An ability
//! of a Character, a Leader or a Stage is refused instead, and so is an Event's [Trigger]. Both cases
//! of each card are tested: the price paid, and the price short.

use optcg_cards::testing::{real_db, set_db};
use optcg_cards::{CardIdx, CardKind};
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::events::Event;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const MARCO: &str = "OP01-023";
const ROCKS: &str = "OP17-039";
const BUGGY: &str = "OP09-042";
const YAMA: &str = "EB01-018";

fn base() -> Scenario {
    Scenario::new(real_db(), [ROCKS, BUGGY])
        .turn(3, P0)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .life(P0, &[FILLER; 2])
        .life(P1, &[FILLER; 2])
}

fn act(g: &mut Game, a: Action) -> Vec<Event> {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}"))
}

fn ids(g: &Game, seat: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone(seat, z).into_iter().map(|(u, _)| u).collect()
}

fn done(g: &Game) -> bool {
    g.decision().options.contains(&Action::EndTurn)
}

fn offered(g: &Game, event: Uid) -> bool {
    g.decision().options.contains(&Action::Activate { card: event, choice: 0 })
}

fn log(g: &Game, ev: &[Event]) -> Vec<String> {
    ev.iter().map(|e| e.describe(g, P0)).collect()
}

fn says_nothing_happens(g: &Game, ev: &[Event]) -> bool {
    log(g, ev).iter().any(|l| l.contains("price can't be paid, so nothing happens"))
}

/// Presses what the effect asks until the Main Phase is back: a DON!! to return, a button, a card.
fn finish(g: &mut Game) {
    for _ in 0..20 {
        if done(g) {
            return;
        }
        let o = g.decision().options.clone();
        let next = o
            .iter()
            .copied()
            .find(|a| matches!(a, Action::PickDon(_) | Action::Pick(_)))
            .or_else(|| o.iter().copied().find(|a| matches!(a, Action::Button { kind, .. } if *kind != ButtonKind::Cancel)))
            .unwrap_or(o[0]);
        act(g, next);
    }
    panic!("the effect never ended: {:?}", g.decision().labels);
}

/// `data/card_text_1.46b.jsonl`, OP15-077 Lightning Dragon: "[Main] DON!! −1: Draw 1 card. ..." With no
/// DON!! on the field the price can't be paid, and the Event is used all the same.
#[test]
fn op15_077_is_used_with_no_don_on_the_field_and_nothing_happens() {
    let mut g = base().don(P0, 0, 0, 10).hand(P0, &["OP15-077"]).build();
    let event = uid(&g, P0, ZoneKind::Hand, "OP15-077");
    assert!(offered(&g, event), "an Event may always be used: {:?}", g.decision().labels);
    let ev = act(&mut g, Action::Activate { card: event, choice: 0 });
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&event), "paid and trashed");
    assert!(ids(&g, P0, ZoneKind::Hand).is_empty(), "no card drawn");
    assert!(says_nothing_happens(&g, &ev), "{:?}", log(&g, &ev));
    assert!(done(&g), "nothing is asked: {:?}", g.decision().labels);
}

#[test]
fn op15_077_with_a_don_to_return_pays_and_draws() {
    let mut g = base().don(P0, 1, 0, 9).hand(P0, &["OP15-077"]).build();
    let event = uid(&g, P0, ZoneKind::Hand, "OP15-077");
    let ev = act(&mut g, Action::Activate { card: event, choice: 0 });
    finish(&mut g);
    assert_eq!(g.don(P0).deck, 10, "the DON!! went back");
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 1, "one card drawn");
    assert!(!says_nothing_happens(&g, &ev));
}

/// OP15-074 Varie, OP15-075 El Thor and OP15-076 Lightning Beast Kiten: "[Main] DON!! −1: If your Leader
/// is [Enel], ..." (cost 0). With no DON!! on the field and another Leader, each is used for nothing.
#[test]
fn the_enel_events_are_used_with_no_don_on_the_field() {
    for id in ["OP15-074", "OP15-075", "OP15-076"] {
        let mut g = base().don(P0, 0, 0, 10).hand(P0, &[id]).field(P1, &[YAMA]).build();
        let event = uid(&g, P0, ZoneKind::Hand, id);
        assert!(offered(&g, event), "{id}");
        let ev = act(&mut g, Action::Activate { card: event, choice: 0 });
        assert!(ids(&g, P0, ZoneKind::Trash).contains(&event), "{id}: paid and trashed");
        assert!(says_nothing_happens(&g, &ev), "{id}: {:?}", log(&g, &ev));
        assert!(done(&g), "{id}");
        assert_eq!(ids(&g, P1, ZoneKind::Characters).len(), 1, "{id}: nothing was K.O.'d");
    }
}

/// `data/card_text_1.46b.jsonl`, EB05-040: "[Main] You may return 1 of your active DON!! cards to your DON!! deck:
/// ..." With no active DON!! it is used for nothing.
#[test]
fn eb05_040_is_used_with_no_active_don() {
    let mut g = base().don(P0, 0, 10, 0).hand(P0, &["EB05-040"]).build();
    let event = uid(&g, P0, ZoneKind::Hand, "EB05-040");
    assert!(offered(&g, event), "{:?}", g.decision().labels);
    let ev = act(&mut g, Action::Activate { card: event, choice: 0 });
    assert!(says_nothing_happens(&g, &ev), "{:?}", log(&g, &ev));
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&event) && ids(&g, P0, ZoneKind::Hand).is_empty());
}

/// `data/card_text_1.46b.jsonl`, EB01-051 Finger Pistol: "[Main] You may trash 2 cards from the top of your
/// deck: K.O. up to 1 of your opponent's Characters with a cost of 5 or less." With a deck of 1 it is
/// used for nothing: 4 DON!! rested, the Event trashed, the deck as it was.
#[test]
fn eb01_051_is_used_with_a_deck_of_one() {
    let mut g = base().deck(P0, &[FILLER]).hand(P0, &["EB01-051"]).field(P1, &[YAMA]).don(P0, 10, 0, 0).build();
    let event = uid(&g, P0, ZoneKind::Hand, "EB01-051");
    assert!(offered(&g, event), "a deck of 1");
    let ev = act(&mut g, Action::Activate { card: event, choice: 0 });
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&event));
    assert_eq!(ids(&g, P0, ZoneKind::Trash).len(), 1, "no card was trashed from the deck");
    assert_eq!(ids(&g, P0, ZoneKind::Deck).len(), 1);
    assert_eq!(g.don(P0).rested, 4, "the cost was paid");
    assert!(says_nothing_happens(&g, &ev), "{:?}", log(&g, &ev));
    assert!(done(&g) && ids(&g, P1, ZoneKind::Characters).len() == 1);
}

#[test]
fn eb01_051_with_a_deck_of_three_pays_and_knocks_out() {
    let mut g = base().deck(P0, &[FILLER; 3]).hand(P0, &["EB01-051"]).field(P1, &[YAMA]).don(P0, 10, 0, 0).build();
    let event = uid(&g, P0, ZoneKind::Hand, "EB01-051");
    act(&mut g, Action::Activate { card: event, choice: 0 });
    finish(&mut g);
    assert_eq!(ids(&g, P0, ZoneKind::Deck).len(), 1, "2 cards from the top of the deck");
    assert!(ids(&g, P1, ZoneKind::Characters).is_empty(), "K.O.'d");
}

/// OP09-078 Gum-Gum Giant, a [Counter] Event: "DON!! −2, You may trash 1 card from your hand:". With no
/// other card in the hand the price can't be paid, and the Event is used for nothing all the same.
#[test]
fn a_counter_event_whose_hand_price_is_short_is_used_for_nothing() {
    let mut g = base().don(P0, 5, 0, 5).hand(P0, &["OP09-078"]).turn(4, P1).field(P1, &[MARCO]).build();
    let event = uid(&g, P0, ZoneKind::Hand, "OP09-078");
    let attacker = ids(&g, P1, ZoneKind::Characters)[0];
    let target = ids(&g, P0, ZoneKind::Leader)[0];
    act(&mut g, Action::Attack(attacker));
    act(&mut g, Action::Pick(target));
    act(&mut g, Action::Button { kind: ButtonKind::NoBlocker, choice: -1 });
    assert!(g.decision().options.contains(&Action::Pick(event)), "offered: {:?}", g.decision().labels);
    let ev = act(&mut g, Action::Pick(event));
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&event), "paid and trashed");
    assert!(says_nothing_happens(&g, &ev), "{:?}", log(&g, &ev));
    assert_eq!(g.don(P0).deck, 5, "no DON!! returned");
}

// OP10-069 ---------------------------------------------------------------------------------------

/// `data/card_text_1.46b.jsonl`, OP10-069 Fighting Fish: "[DON!! x1] [When Attacking] DON!! −1 (...): K.O.
/// up to 1 of your opponent's Characters with a cost of 1 or less." The official answer: attacked with 1
/// DON!! given and returned that very DON!! for the price, so the [DON!! x1] no longer holds: no K.O.
fn fighting_fish(given: u8, price_from_itself: bool) -> bool {
    let mut g = base().don(P0, 10, 0, 0).field(P0, &["OP10-069"]).field(P1, &[FILLER]).build();
    let (fish, victim, them) = (
        uid(&g, P0, ZoneKind::Characters, "OP10-069"),
        ids(&g, P1, ZoneKind::Characters)[0],
        ids(&g, P1, ZoneKind::Leader)[0],
    );
    for _ in 0..given {
        act(&mut g, Action::AttachDon(fish));
    }
    act(&mut g, Action::Attack(fish));
    act(&mut g, Action::Pick(them));
    for _ in 0..8 {
        let o = g.decision().options.clone();
        let pay = o.iter().copied().find(|a| match a {
            Action::PickDon(optcg_core::DonSpot::Given(u)) => price_from_itself == (*u == fish),
            Action::PickDon(spot) => !price_from_itself && !matches!(spot, optcg_core::DonSpot::Given(_)),
            _ => false,
        });
        let next = pay
            .or_else(|| o.contains(&Action::Pick(victim)).then_some(Action::Pick(victim)))
            .or_else(|| o.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::NoBlocker | ButtonKind::ResolveAttack, .. })));
        match next {
            Some(a) => {
                act(&mut g, a);
            }
            None => break,
        }
    }
    ids(&g, P1, ZoneKind::Trash).contains(&victim)
}

#[test]
fn op10_069_does_not_knock_out_when_its_price_returns_the_don_it_needed() {
    assert!(!fighting_fish(1, true), "the only DON!! given went back for the price: [DON!! x1] no longer holds");
}

#[test]
fn op10_069_knocks_out_while_the_don_it_needs_is_still_given() {
    assert!(fighting_fish(1, false), "the price came from the cost area");
    assert!(fighting_fish(2, true), "one DON!! is left on it");
}

/// The Leaders of the 1.46b set that have one of `cats` as a category (`with`) or none of `avoid`.
fn leader_of(cats: &[u16], with: bool, avoid: &[u16]) -> String {
    let db = set_db("1.46b");
    (0..db.len() as u16)
        .map(|i| db.def(CardIdx(i)))
        .find(|d| {
            d.kind == CardKind::Leader
                && if with { cats.iter().any(|c| d.categories.contains(c)) } else { !avoid.iter().any(|c| d.categories.contains(c)) }
        })
        .map(|d| d.id.clone())
        .expect("a Leader of that kind")
}

fn with_leader(lead: &str, event: &str, don: u8) -> Game {
    Scenario::new(set_db("1.46b"), [lead, BUGGY])
        .turn(3, P0)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .life(P0, &[FILLER; 2])
        .life(P1, &[FILLER; 2])
        .hand(P0, &[event, FILLER])
        .don(P0, don, 0, 10 - don)
        .build()
}

fn says_no_effect(g: &Game, ev: &[Event]) -> bool {
    log(g, ev).iter().any(|l| l.contains("nothing happens"))
}

/// OP01-089's answer: "Can I activate this Event if my Leader does not have the {The Seven Warlords of the Sea}
/// type? Yes. You can activate the Event, but nothing will happen." OP08-053 asks for the Leader's type in the
/// [Main] itself, OP10-039 in its first step. Both are used, paid and trashed, with nothing looked at.
#[test]
fn an_event_whose_leader_condition_fails_is_used_for_nothing() {
    let all = [54u16, 60, 38, 67];
    for (id, cost, cats) in [("OP08-053", 1u8, vec![54u16, 60, 38]), ("OP10-039", 3, vec![67])] {
        let wrong = leader_of(&[], false, &all);
        let mut g = with_leader(&wrong, id, 5);
        let event = uid(&g, P0, ZoneKind::Hand, id);
        assert!(offered(&g, event), "{id}: an Event may always be used: {:?}", g.decision().labels);
        let deck = ids(&g, P0, ZoneKind::Deck);
        let ev = act(&mut g, Action::Activate { card: event, choice: 0 });
        assert!(ids(&g, P0, ZoneKind::Trash).contains(&event), "{id}: paid and trashed");
        assert_eq!(g.don(P0).active, 5 - cost, "{id}: its DON!! were rested");
        assert!(says_no_effect(&g, &ev), "{id}: {:?}", log(&g, &ev));
        assert!(done(&g), "{id}: nothing is asked: {:?}", g.decision().labels);
        assert_eq!(ids(&g, P0, ZoneKind::Deck), deck, "{id}: no card was looked at or moved");
        assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 1, "{id}: the hand is the filler");

        let right = leader_of(&cats, true, &[]);
        let mut g = with_leader(&right, id, 5);
        let event = uid(&g, P0, ZoneKind::Hand, id);
        let ev = act(&mut g, Action::Activate { card: event, choice: 0 });
        assert!(!done(&g), "{id}: the right Leader gets the effect: {:?}", g.decision().labels);
        assert!(!says_no_effect(&g, &ev), "{id}");
    }
}
