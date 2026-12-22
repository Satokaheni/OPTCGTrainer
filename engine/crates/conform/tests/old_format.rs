//! The replay of the sim's old-format cards: spans, the order-free matching of clicks, every
//! offered set, and the borders of a span. No recording holds an old card, so every span here is
//! made up: the questions are built by hand or from the engine's own game, in the shape the sim's
//! code gives them (the review `reports/legacy1-review.md`), and the tables are then spoiled. What
//! these tests don't show is that the sim's own recordings look like the made-up ones.

mod common;

use std::collections::BTreeSet;

use common::{diffs, move_of, partial_game};
use optcg_cards::testing::set_db;
use optcg_conform::load::RecordedMove;
use optcg_conform::old_format::{
    Chosen, Place, Question, Span, SpanError, before_difference, cancelled_after_paying, cancelled_for_free, effect_card,
    questions, recorded_place, recorded_trash, run, spans, with_old_counter,
};
use optcg_conform::replay::{GameReport, ReplayOptions, first_difference, replay};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Action, ButtonKind, Game, Seat, Uid, ZoneKind};
use optcg_simfmt::{export_state, to_sim_action};
use serde_json::{Value, json};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";

fn base() -> Scenario {
    Scenario::new(set_db("1.46b"), ["OP17-039", "OP09-042"])
        .turn(3, P0)
        .deck(P0, &[FILLER; 14])
        .deck(P1, &[FILLER; 12])
        .life(P0, &[FILLER; 2])
        .life(P1, &[FILLER; 2])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

fn ids(g: &Game, seat: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone(seat, z).into_iter().map(|(u, _)| u).collect()
}

fn card(c: Uid, place: Place, offered: &[Uid]) -> Question {
    Question::new(offered.iter().copied().collect::<BTreeSet<_>>(), Chosen::Card { card: c, place })
}

fn button(name: &str, offered: &[Uid]) -> Question {
    Question::new(offered.iter().copied().collect::<BTreeSet<_>>(), Chosen::Button(name.to_owned()))
}

fn has(g: &Game, k: ButtonKind) -> Option<Action> {
    g.decision().options.iter().copied().find(|a| matches!(a, Action::Button { kind, .. } if *kind == k))
}

fn press(g: &mut Game, k: ButtonKind) {
    let a = has(g, k).unwrap_or_else(|| panic!("no {k:?}: {:?}", g.decision().labels));
    g.apply(&a).unwrap();
}

fn pick_cards(g: &Game) -> Vec<Uid> {
    g.decision().options.iter().filter_map(|a| if let Action::Pick(u) = a { Some(*u) } else { None }).collect()
}

// ---------------------------------------------------------------------------------------------
// Answering the engine's questions from the recorded ones

/// The Stage OP05-021: "You may trash 1 card from your hand and rest this Stage: Look at 3 cards
/// from the top of your deck; reveal up to 1 {Revolutionary Army} type card and add it to your hand.
/// Then, place the rest at the bottom of your deck in any order." The sim takes the hand card
/// first (19722) and the engine asks for it first too, but the order of clicks must not matter.
fn stage_game() -> (Game, Uid, Uid, Vec<Uid>) {
    let mut g = base().deck(P0, &["OP05-012", "OP02-028", FILLER]).hand(P0, &[FILLER]).field(P0, &["OP05-021"]).build();
    let stage = uid(&g, P0, ZoneKind::Stage, "OP05-021");
    let hand_card = ids(&g, P0, ZoneKind::Hand)[0];
    let look = ids(&g, P0, ZoneKind::Deck)[..3].to_vec();
    g.apply(&Action::Activate { card: stage, choice: 0 }).unwrap();
    (g, stage, hand_card, look)
}

#[test]
fn recorded_clicks_in_another_order_answer_the_engines_questions() {
    let (mut g, stage, hand_card, look) = stage_game();
    let qs = [card(look[0], Place::LookedAt, &[look[0]]), card(hand_card, Place::Hand, &[hand_card]), button("DrawNone", &[])];
    let done = run(&mut g, &qs, stage).expect("the span is followed");
    assert_eq!(done.picks, 2);
    assert!(g.card(stage).rested, "the price was paid");
    assert!(ids(&g, P0, ZoneKind::Hand).contains(&look[0]));
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&hand_card));
    assert!(g.effect().is_none(), "the effect is over");
}

#[test]
fn a_click_for_nothing_ends_the_look_without_a_card() {
    let (mut g, stage, hand_card, look) = stage_game();
    let qs = [card(hand_card, Place::Hand, &[hand_card]), button("DrawNone", &[look[0]])];
    assert_eq!(run(&mut g, &qs, stage).expect("none is taken").picks, 1);
    assert!(!look.iter().any(|u| ids(&g, P0, ZoneKind::Hand).contains(u)), "nobody was taken");
}

#[test]
fn a_card_the_sim_offered_and_the_engine_does_not_fails_the_pick() {
    let (mut g, stage, hand_card, look) = stage_game();
    let other: Uid = 77;
    let qs = [card(hand_card, Place::Hand, &[hand_card, other]), card(look[0], Place::LookedAt, &[look[0]])];
    match run(&mut g, &qs, stage) {
        Err(SpanError::Offered { only_sim, only_engine, .. }) => assert_eq!((only_sim, only_engine), (vec![other], vec![])),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_card_the_engine_offers_and_the_sim_did_not_fails_the_pick() {
    let (mut g, stage, hand_card, look) = stage_game();
    let qs = [card(hand_card, Place::Hand, &[]), card(look[0], Place::LookedAt, &[look[0]])];
    assert!(matches!(run(&mut g, &qs, stage), Err(SpanError::Offered { only_engine, .. }) if only_engine == vec![hand_card]));
}

#[test]
fn a_recorded_pick_no_question_takes_fails_the_span() {
    let (mut g, stage, hand_card, look) = stage_game();
    let stray: Uid = 77;
    let qs = [card(hand_card, Place::Hand, &[hand_card]), card(look[0], Place::LookedAt, &[look[0]]), card(stray, Place::OtherField, &[stray])];
    assert!(matches!(run(&mut g, &qs, stage), Err(SpanError::ClicksLeft(left)) if left == vec![stray]));
}

/// OP05-048 Bastille: "[DON!! x1] [When Attacking] Place up to 1 Character with a cost of 2 or less
/// at the bottom of the owner's deck." The engine offers the opponent's cost-1 Character.
fn bastille() -> (Game, Uid, Uid, Uid) {
    let mut g = base().field(P0, &["OP05-048", "OP01-065"]).field(P1, &[FILLER]).build();
    let (d, own) = (uid(&g, P0, ZoneKind::Characters, "OP05-048"), uid(&g, P0, ZoneKind::Characters, "OP01-065"));
    let foe = ids(&g, P1, ZoneKind::Characters)[0];
    let them = ids(&g, P1, ZoneKind::Leader)[0];
    g.apply(&Action::AttachDon(d)).unwrap();
    g.apply(&Action::Attack(d)).unwrap();
    g.apply(&Action::Pick(them)).unwrap();
    (g, d, own, foe)
}

/// Review 3: the cards offered are compared for every place and for a declined question too.
#[test]
fn an_offer_in_another_place_is_compared() {
    let (mut g, d, own, foe) = bastille();
    let qs = [card(foe, Place::OtherField, &[foe, own])];
    assert!(matches!(run(&mut g, &qs, d), Err(SpanError::Offered { only_sim, .. }) if only_sim == vec![own]));
    let (mut g, d, _, foe) = bastille();
    assert_eq!(run(&mut g, &[card(foe, Place::OtherField, &[foe])], d).unwrap().picks, 1, "the same list passes");
}

#[test]
fn a_declined_question_is_compared_too() {
    let (mut g, d, own, foe) = bastille();
    assert!(matches!(run(&mut g, &[button("Cancel", &[own])], d), Err(SpanError::Offered { only_sim, only_engine, .. }) if only_sim == vec![own] && only_engine == vec![foe]));
    let (mut g, d, _, foe) = bastille();
    let done = run(&mut g, &[button("Cancel", &[foe])], d).expect("declined with the same list");
    assert_eq!(done.picks, 0);
    assert!(g.effect().is_none());
}

/// OP04-016 Bad Manners Kick Course as the sim plays it: one click, the price card. The attacked
/// card gets the +3000 by itself (21399), which the engine asks about (review 4).
fn counter_step() -> (Game, Uid, Uid, Uid) {
    let mut g = base().turn(4, P1).hand(P0, &["OP04-016", FILLER, FILLER]).field(P1, &["EB05-026"]).build();
    let atk = ids(&g, P1, ZoneKind::Characters)[0];
    let lead = ids(&g, P0, ZoneKind::Leader)[0];
    g.apply(&Action::Attack(atk)).unwrap();
    g.apply(&Action::Pick(lead)).unwrap();
    press(&mut g, ButtonKind::NoBlocker);
    let (ev, pay) = (uid(&g, P0, ZoneKind::Hand, "OP04-016"), ids(&g, P0, ZoneKind::Hand).into_iter().find(|&u| g.card(u).card != g.card(uid(&g, P0, ZoneKind::Hand, "OP04-016")).card).unwrap());
    (g, ev, pay, lead)
}

fn counter_game() -> (Game, Uid, Uid, Uid) {
    let (mut g, ev, pay, lead) = counter_step();
    g.apply(&Action::Pick(ev)).unwrap();
    (g, ev, pay, lead)
}

#[test]
fn a_counter_event_with_only_the_price_clicked_boosts_the_attacked_card() {
    let (mut g, ev, pay, lead) = counter_game();
    let before = g.power(lead);
    let hand: Vec<Uid> = ids(&g, P0, ZoneKind::Hand);
    let done = run(&mut g, &[card(pay, Place::Hand, &hand)], ev).expect("the span is followed");
    assert!(done.boost_to_attacked);
    assert_eq!(g.power(lead), before + 3000, "the attacked Leader has it");
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&pay));
}

/// Review 9: the old effect is over, and the opponent's newer effect waits: the span ends there.
#[test]
fn the_run_stops_at_the_end_of_the_old_effect() {
    let mut g = base().field(P0, &["OP05-048"]).field(P1, &[FILLER, "OP17-064"]).hand(P1, &[FILLER]).build();
    let d = uid(&g, P0, ZoneKind::Characters, "OP05-048");
    let foe = uid(&g, P1, ZoneKind::Characters, FILLER);
    let them = ids(&g, P1, ZoneKind::Leader)[0];
    g.apply(&Action::AttachDon(d)).unwrap();
    g.apply(&Action::Attack(d)).unwrap();
    g.apply(&Action::Pick(them)).unwrap();
    let offered: Vec<Uid> = pick_cards(&g).into_iter().filter(|&u| u < 1_000_000).collect();
    let done = run(&mut g, &[card(foe, Place::OtherField, &offered)], d).expect("only the old effect is followed");
    assert_eq!(done.picks, 1);
    assert_ne!(g.effect().map(|e| e.card), Some(d), "the old effect is over");
}

/// Review 7: a click on a DON!! card. The engine names a kind of DON!!, the recording a card.
#[test]
fn a_don_click_in_a_span() {
    let mut g = base().turn(4, P1).life(P0, &["OP05-073", "OP05-073"]).field(P1, &["EB05-026"]).build();
    let (atk, lead) = (ids(&g, P1, ZoneKind::Characters)[0], ids(&g, P0, ZoneKind::Leader)[0]);
    let trigger = uid(&g, P0, ZoneKind::Life, "OP05-073");
    g.apply(&Action::Attack(atk)).unwrap();
    g.apply(&Action::Pick(lead)).unwrap();
    for _ in 0..4 {
        let d = g.decision().clone();
        if let Some(i) = d.labels.iter().position(|l| l.contains("Activate the [Trigger]")) {
            g.apply(&d.options[i]).unwrap();
            break;
        }
        let k = [ButtonKind::NoBlocker, ButtonKind::ResolveAttack].into_iter().find(|k| has(&g, *k).is_some());
        press(&mut g, k.expect("a button"));
    }
    let spot = g.decision().options.iter().copied().find(|a| matches!(a, Action::PickDon(_))).expect("a DON!! is asked");
    // the card is played, and its own [On Play] (the same card's effect, so the same span) is declined
    let qs = [Question::new(BTreeSet::new(), Chosen::Don(Some(spot))), button("Cancel", &[])];
    let done = run(&mut g, &qs, trigger).expect("the DON!! click is answered");
    assert_eq!(done.picks, 0);
    assert!(ids(&g, P0, ZoneKind::Characters).contains(&trigger), "the Trigger card is played");
    assert_eq!(g.don(P0).deck, 1, "the DON!! went back");
}

/// Review 8, at a price that is a pick: the engine has the same way out, "Don't use it".
#[test]
fn declined_at_a_hand_price() {
    let mut g = Scenario::new(set_db("1.46b"), ["OP05-041", "OP09-042"])
        .turn(3, P0)
        .deck(P0, &[FILLER; 12])
        .deck(P1, &[FILLER; 12])
        .life(P0, &[FILLER; 2])
        .life(P1, &[FILLER; 2])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .hand(P0, &[FILLER])
        .build();
    let (lead, hand) = (ids(&g, P0, ZoneKind::Leader)[0], ids(&g, P0, ZoneKind::Hand)[0]);
    g.apply(&Action::Activate { card: lead, choice: 0 }).unwrap();
    let done = run(&mut g, &[button("Cancel", &[hand])], lead).expect("declined at the price");
    assert_eq!(done.picks, 0);
    assert_eq!(ids(&g, P0, ZoneKind::Hand), vec![hand], "nothing was paid");
}

#[test]
fn a_free_cancel_and_a_cancel_after_paying_are_told_apart() {
    let free = [button("Cancel", &[1])];
    assert!(cancelled_for_free(&free) && !cancelled_after_paying(&free));
    let paid = [card(5, Place::Hand, &[5]), button("Cancel", &[])];
    assert!(cancelled_after_paying(&paid) && !cancelled_for_free(&paid));
    let none = [card(5, Place::Hand, &[5])];
    assert!(!cancelled_after_paying(&none) && !cancelled_for_free(&none));
}

// ---------------------------------------------------------------------------------------------
// Spans and places in recorded tables

fn table(effect: Option<i64>, shown: Value) -> Value {
    json!({
        "effect": effect.map_or(Value::Null, |c| json!({"card": c, "step": 0, "targets": []})),
        "shown": shown, "defender": null, "counter_amount": 0,
        "players": [
            {"leader": {"uid": 1, "id": "OP17-039", "power": 5000}, "characters": [{"uid": 150, "id": "OP05-025"}], "stage": [],
             "hand": [{"uid": 20, "id": "OP02-060"}], "trash": [{"uid": 30, "id": "OP02-060"}], "life": [{"uid": 40, "id": "OP02-060"}],
             "don_active": 8, "don_rested": 2, "don_deck": 0},
            {"leader": {"uid": -1, "id": "OP09-042", "power": 5000}, "characters": [{"uid": -150, "id": "OP02-060"}], "stage": [], "hand": [],
             "trash": [], "life": [], "don_active": 10, "don_rested": 0, "don_deck": 0}
        ]
    })
}

fn rec(state: Value, actions: Value, chosen: usize) -> RecordedMove {
    RecordedMove {
        by: String::new(),
        step: 0,
        actor: P0,
        state,
        log: Vec::new(),
        actions: actions.as_array().cloned().unwrap_or_default(),
        chosen,
        forced: false,
        last_noop: None,
    }
}

#[test]
fn a_span_runs_from_an_old_card_effect_to_the_next_other_effect() {
    let old = |id: &str| id == "OP05-025";
    let moves = vec![
        rec(table(None, json!([])), json!([]), 0),
        rec(table(Some(150), json!([])), json!([{"kind": "click", "card": -150}]), 0),
        rec(table(Some(150), json!([])), json!([{"kind": "button", "button": "DrawNone", "choice": 0}]), 0),
        rec(table(Some(-150), json!([])), json!([]), 0),
        rec(table(None, json!([])), json!([]), 0),
    ];
    assert_eq!(effect_card(&moves[1].state), Some((150, "OP05-025".to_owned())));
    assert_eq!(spans(&moves, &old), [Span { card: 150, start: 1, end: 3 }]);
    assert!(spans(&moves, &|_| false).is_empty(), "no old card, no span");
}

/// Review 6: the bridge writes `shown` as cards, older files as numbers.
#[test]
fn clicks_land_in_the_place_the_table_says() {
    let t = table(Some(150), json!([-150]));
    assert_eq!(recorded_place(&t, 0, 20), Place::Hand);
    assert_eq!(recorded_place(&t, 0, 150), Place::OwnField);
    assert_eq!(recorded_place(&t, 0, -150), Place::LookedAt, "shown wins");
    let objects = table(Some(150), json!([{"uid": 20, "id": "OP02-060"}, {"uid": -150, "id": "OP02-060"}]));
    assert_eq!(recorded_place(&objects, 0, 20), Place::LookedAt, "a looked-at card written as a card");
    assert_eq!(recorded_place(&table(Some(150), json!([])), 0, -150), Place::OtherField);
    assert_eq!(recorded_place(&t, 0, 30), Place::Trash);
    assert_eq!(recorded_place(&t, 0, 40), Place::Life);
    assert_eq!(recorded_place(&t, 1, 20), Place::Other, "the other player's hand");
}

#[test]
fn a_look_with_shown_cards_as_objects_is_followed() {
    let (mut g, stage, hand_card, _) = stage_game();
    let mut k = g.clone();
    let m0 = rec(export_state(&k), json!([{"kind": "button", "button": "Cancel", "choice": -1}, {"kind": "click", "card": hand_card}]), 1);
    k.apply(&Action::Pick(hand_card)).unwrap();
    let state = export_state(&k);
    assert!(state["shown"][0]["uid"].is_i64(), "the engine writes shown as cards too: {}", state["shown"]);
    let take = k.shown()[0];
    let m1 = rec(state, json!([{"kind": "button", "button": "DrawNone", "choice": -1}, {"kind": "click", "card": take}]), 1);
    let qs = questions(&[m0, m1], &Span { card: stage.into(), start: 0, end: 2 }, &g);
    assert_eq!(qs[1].chosen, Chosen::Card { card: take, place: Place::LookedAt });
    run(&mut g, &qs, stage).expect("a look that takes a card is followed");
}

#[test]
fn a_recorded_trash_order_is_read_per_seat() {
    let mut t = table(None, json!([]));
    t["players"][0]["trash"] = json!([{"uid": 31}, {"uid": 30}]);
    assert_eq!(recorded_trash(&t), [vec![31, 30], vec![]]);
}

// ---------------------------------------------------------------------------------------------
// The borders of a span

/// What the price explains is not a difference at the span's first decision: the Event in the hand
/// in the sim and in the trash in the engine, the DON!! it rested, the look.
#[test]
fn the_first_table_may_differ_only_by_what_the_price_pays() {
    let sim = table(Some(20), json!([]));
    let mut engine = sim.clone();
    engine["players"][0]["hand"] = json!([]);
    engine["players"][0]["trash"] = json!([{"uid": 20, "id": "OP02-060"}, {"uid": 30, "id": "OP02-060"}]);
    engine["players"][0]["don_active"] = json!(7);
    engine["players"][0]["don_rested"] = json!(3);
    engine["effect"]["step"] = json!(2);
    engine["shown"] = json!([{"uid": 9}]);
    assert!(before_difference(&sim, &engine, 20).is_none());
    let mut power = engine.clone();
    power["players"][1]["leader"]["power"] = json!(9000);
    assert!(before_difference(&sim, &power, 20).is_some(), "9000 power for the other Leader");
    let mut don = engine.clone();
    don["players"][0]["don_active"] = json!(5);
    assert!(before_difference(&sim, &don, 20).is_some(), "3 DON!! fewer");
    let mut life = engine.clone();
    life["players"][1]["life"] = json!([{"uid": -40, "id": "OP02-060"}]);
    assert!(before_difference(&sim, &life, 20).is_some(), "a Life card more");
}

/// Review 2: D061 is for the attacked card and for the amount the Event gave.
#[test]
fn an_old_counter_is_kept_for_the_attacked_card_and_its_amount_only() {
    let mut engine = table(None, json!([]));
    engine["players"][0]["leader"]["power"] = json!(8000);
    let mut recorded = table(None, json!([]));
    recorded["counter_amount"] = json!(3000);
    let adjusted = with_old_counter(&recorded, &engine, 1, 3000).expect("3000 on the Leader");
    assert!(first_difference(&recorded, &adjusted).is_none());
    assert!(with_old_counter(&recorded, &engine, 1, 2000).is_none(), "2000 is not 3000");
    let mut other = table(None, json!([]));
    other["players"][0]["characters"][0]["power"] = json!(6000);
    other["players"][0]["leader"]["power"] = json!(5000);
    let wrong = with_old_counter(&recorded, &other, 1, 3000).expect("the sums agree");
    assert!(first_difference(&recorded, &wrong).is_some(), "the Character's power is not the sim's: a boost on the wrong card stays a difference");
}

// ---------------------------------------------------------------------------------------------
// Whole follows

fn opts() -> ReplayOptions {
    ReplayOptions { allow_unsupported: true, ..ReplayOptions::default() }
}

fn rec_move(g: &Game, n: u32, a: &Action) -> RecordedMove {
    let mut m = move_of(g, n, &[], 0);
    let want = to_sim_action(g, a);
    m.chosen = m.actions.iter().position(|x| *x == want).expect("listed");
    m
}

fn said(r: &GameReport) -> String {
    format!(
        "matched {} spans {} excused {:?} failure {:?}",
        r.matched,
        r.old_spans,
        r.excused,
        r.failure.as_ref().map(|m| (m.decision, m.cause.clone()))
    )
}

/// OP05-010 Robin played and her target picked. The recorded table at the pick is the one the
/// engine has; spoiled (a Leader with 9000 power, 3 DON!! fewer, no Life) it must fail (review 1).
#[test]
fn a_span_with_one_pick_follows_and_a_wrong_first_table_fails() {
    for spoil in [false, true] {
        let g0 = base().hand(P0, &["OP05-010"]).field(P1, &["EB01-015", "EB01-015"]).build();
        let c = uid(&g0, P0, ZoneKind::Hand, "OP05-010");
        let foe = ids(&g0, P1, ZoneKind::Characters)[0];
        let mut g = g0.clone();
        let m0 = rec_move(&g, 0, &Action::Deploy(c));
        g.apply(&Action::Deploy(c)).unwrap();
        let mut m1 = rec_move(&g, 1, &Action::Pick(foe));
        m1.actions[0] = json!({"kind": "button", "button": "Cancel", "choice": -1});
        if spoil {
            m1.state["players"][1]["leader"]["power"] = json!(9000);
            m1.state["players"][0]["don_active"] = json!(3);
            m1.state["players"][1]["life"] = json!([]);
        }
        g.apply(&Action::Pick(foe)).unwrap();
        let m2 = rec_move(&g, 2, &Action::EndTurn);
        let r = replay(set_db("1.46b"), &partial_game(P0, vec![m0, m1, m2]), &diffs(), &opts());
        if spoil {
            let f = r.failure.as_ref().unwrap_or_else(|| panic!("{}", said(&r)));
            assert_eq!(f.decision, 1, "{}", said(&r));
        } else {
            assert!(r.failure.is_none(), "{}", said(&r));
            assert_eq!((r.old_spans, r.matched), (1, 3), "{}", said(&r));
            assert_eq!(r.not_compared, 0);
        }
    }
}

/// The four [Counter] Events as the sim records them: the price clicked, nothing else; the attacked
/// Leader's +3000 in `counter_amount`, the trash in the sim's order, for as long as the battle
/// lasts, here across a second counter from the hand and the resolution (review 4 and 5).
fn counter_follow(order: bool, amount: i64) -> GameReport {
    let (mut g, ev, pay, lead) = counter_step();
    let power0 = g.power(lead);
    let m0 = rec_move(&g, 0, &Action::Pick(ev));
    g.apply(&Action::Pick(ev)).unwrap();
    let m1 = rec_move(&g, 1, &Action::Pick(pay));
    g.apply(&Action::Pick(pay)).unwrap();
    g.apply(&Action::Pick(lead)).unwrap();
    // the Counter Step again: the engine's second counter card is any other hand card
    let second = ids(&g, P0, ZoneKind::Hand).into_iter().find(|&u| u != ev && u != pay).expect("a second card");
    let sim = |mut s: Value, counter: i64, tail: usize| -> Value {
        if order && let Some(t) = s["players"][0]["trash"].as_array_mut() {
            let n = t.len() - tail;
            t[..n].reverse();
        }
        s["counter_amount"] = json!(counter);
        s["players"][0]["leader"]["power"] = json!(power0);
        s
    };
    let mut m2 = rec_move(&g, 2, &Action::Pick(second));
    m2.state = sim(m2.state, amount, 0);
    g.apply(&Action::Pick(second)).unwrap();
    let resolve = has(&g, ButtonKind::ResolveAttack).expect("the Counter Step once more");
    let mut m3 = move_of(&g, 3, &[], 0);
    m3.chosen = m3.actions.iter().position(|x| *x == to_sim_action(&g, &resolve)).unwrap();
    m3.state = sim(m3.state, amount + 1000, 1);
    g.apply(&resolve).unwrap();
    let mut m4 = rec_move(&g, 4, &Action::EndTurn);
    if order && let Some(t) = m4.state["players"][0]["trash"].as_array_mut() {
        let n = t.len() - 1;
        t[..n].reverse();
    }
    replay(set_db("1.46b"), &partial_game(P1, vec![m0, m1, m2, m3, m4]), &diffs(), &opts())
}

#[test]
fn a_counter_event_is_followed_to_the_end_of_the_battle() {
    for order in [false, true] {
        let r = counter_follow(order, 3000);
        assert!(r.failure.is_none(), "order {order}: {}", said(&r));
        assert_eq!(r.old_spans, 1, "{}", said(&r));
        assert!(r.excused.contains_key("D061"), "{}", said(&r));
        assert_eq!(r.excused.contains_key("D060"), order, "{}", said(&r));
    }
}

#[test]
fn a_counter_amount_that_is_not_the_events_fails_at_the_first_decision_after_the_span() {
    let r = counter_follow(false, 2000);
    assert_eq!(r.failure.as_ref().map(|f| f.decision), Some(2), "{}", said(&r));
}

/// Gladius, Cancel at the target: in the sim he is still active and unused (free), the engine had
/// rested him. The follow goes back to before the move that started the ability (D066).
#[test]
fn a_free_cancel_undoes_the_activation() {
    let mut g = base().field(P0, &["OP05-025"]).field(P1, &[FILLER]).build();
    let gladius = uid(&g, P0, ZoneKind::Characters, "OP05-025");
    let foe = ids(&g, P1, ZoneKind::Characters)[0];
    let g0 = g.clone();
    let m0 = rec_move(&g, 0, &Action::Activate { card: gladius, choice: 0 });
    g.apply(&Action::Activate { card: gladius, choice: 0 }).unwrap();
    let mut m1 = move_of(&g, 1, &[], 0);
    m1.actions = vec![json!({"kind": "click", "card": foe}), json!({"kind": "button", "button": "Cancel", "choice": -1})];
    m1.chosen = 1;
    let m2 = common::old_shape::without_ability(rec_move(&g0, 2, &Action::EndTurn), &g0, &Action::Activate { card: gladius, choice: 0 });
    let r = replay(set_db("1.46b"), &partial_game(P0, vec![m0.clone(), m1.clone(), m2.clone()]), &diffs(), &opts());
    assert!(r.failure.is_none(), "{}", said(&r));
    assert!(r.excused.contains_key("D066"), "{}", said(&r));
    // near case: the table after the span is not the one before it (a power of 1000 more)
    let mut m2b = m2;
    m2b.state["players"][1]["leader"]["power"] = json!(m2b.state["players"][1]["leader"]["power"].as_i64().unwrap() + 1000);
    let r = replay(set_db("1.46b"), &partial_game(P0, vec![m0, m1, m2b]), &diffs(), &opts());
    assert!(r.failure.is_some(), "another table after a free cancel is a difference: {}", said(&r));
}

/// Cancel after a card was picked: part of the price is paid in the sim, and the effect is lost. The
/// game leaves the rules there (D065); a plain mismatch is no excuse.
#[test]
fn a_cancel_after_a_pick_stops_the_game() {
    let mut g = base().hand(P0, &["OP01-055"]).field(P0, &[FILLER, "OP01-012"]).build();
    let ev = uid(&g, P0, ZoneKind::Hand, "OP01-055");
    let chars = ids(&g, P0, ZoneKind::Characters);
    let m0 = rec_move(&g, 0, &Action::Activate { card: ev, choice: 0 });
    g.apply(&Action::Activate { card: ev, choice: 0 }).unwrap();
    let m1 = rec_move(&g, 1, &Action::Pick(chars[0]));
    let mut m2 = move_of(&g, 2, &[], 0);
    m2.actions = vec![json!({"kind": "click", "card": chars[1]}), json!({"kind": "button", "button": "Cancel", "choice": -1})];
    m2.chosen = 1;
    let mut m3 = move_of(&g, 3, &[], 0);
    m3.actions = vec![to_sim_action(&g, &Action::EndTurn)];
    let r = replay(set_db("1.46b"), &partial_game(P0, vec![m0, m1, m2, m3]), &diffs(), &opts());
    assert!(r.failure.is_none(), "{}", said(&r));
    assert_eq!(r.left_rules.as_ref().map(|l| (l.0, l.1.as_str())), Some((1, "D065")), "{}", said(&r));
}
