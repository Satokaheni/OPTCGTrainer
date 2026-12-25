//! Whole follows of old effects in the shape the bridge writes them (`common/old_shape.rs`): the
//! free Cancel with the cancelled ability hidden, a [Trigger] given up, "use this?" answered no,
//! seat 1's DON!! clicks, a card played by her [Trigger], two old effects in one battle, a DON!!
//! given to a card that trashes itself, and the declined questions that must be compared.

mod common;

use std::collections::BTreeSet;

use common::old_shape::{ask, button, click, don_number, engine_move, trigger_in_hand, without_ability};
use common::{diffs, partial_game};
use optcg_cards::testing::set_db;
use optcg_conform::load::RecordedMove;
use optcg_conform::old_format::{Chosen, Question, Span, SpanError, questions, run};
use optcg_conform::replay::{GameReport, ReplayOptions, replay};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Action, ButtonKind, Game, Seat, Uid, ZoneKind};
use optcg_simfmt::export_state;
use serde_json::{Value, json};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const F: &str = "OP02-060";

fn base() -> Scenario {
    Scenario::new(set_db("1.46b"), ["OP17-039", "OP09-042"])
        .turn(3, P0)
        .deck(P0, &[F; 14])
        .deck(P1, &[F; 12])
        .life(P0, &[F; 2])
        .life(P1, &[F; 2])
        .don(P0, 9, 0, 1)
        .don(P1, 10, 0, 0)
}

fn ids(g: &Game, s: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone(s, z).into_iter().map(|(u, _)| u).collect()
}

fn has(g: &Game, k: ButtonKind) -> Option<Action> {
    g.decision().options.iter().copied().find(|a| matches!(a, Action::Button { kind, .. } if *kind == k))
}

fn press(g: &mut Game, k: ButtonKind) {
    let a = has(g, k).unwrap_or_else(|| panic!("no {k:?} in {:?}", g.decision().labels));
    g.apply(&a).unwrap();
}

fn go(first: Seat, moves: Vec<RecordedMove>) -> GameReport {
    replay(set_db("1.46b"), &partial_game(first, moves), &diffs(), &ReplayOptions { allow_unsupported: true, ..ReplayOptions::default() })
}

fn said(r: &GameReport) -> String {
    format!(
        "matched {} spans {} excused {:?} left {:?} failure {:?}",
        r.matched,
        r.old_spans,
        r.excused,
        r.left_rules,
        r.failure.as_ref().map(|m| (m.decision, m.cause.clone(), m.detail.chars().take(160).collect::<String>(), m.expected.to_string(), m.got.to_string()))
    )
}

fn clean(r: &GameReport) {
    assert!(r.failure.is_none() && r.left_rules.is_none(), "{}", said(r));
}

/// The sim's last move of a span, a main-phase decision with nothing else to do.
fn end_of(g: &Game) -> RecordedMove {
    engine_move(g, &Action::EndTurn)
}

fn attack(g: &mut Game, who: Seat) -> Vec<RecordedMove> {
    let (atk, l) = (ids(g, who, ZoneKind::Characters)[0], ids(g, who.other(), ZoneKind::Leader)[0]);
    let mut v = vec![];
    for a in [Action::Attack(atk), Action::Pick(l)] {
        v.push(engine_move(g, &a));
        g.apply(&a).unwrap();
    }
    while let Some(a) = has(g, ButtonKind::NoBlocker).or(has(g, ButtonKind::ResolveAttack)) {
        v.push(engine_move(g, &a));
        g.apply(&a).unwrap();
    }
    v
}

// ---------------------------------------------------------------------------------------------

/// The recorder's one log line, as the tests write it, is the line `OldFormat.cs` writes.
#[test]
fn the_log_line_is_the_one_oldformat_cs_writes() {
    let cs = std::fs::read_to_string(optcg_cards::repo_path("bridge/OldFormat.cs")).expect("the recorder's source");
    assert!(cs.contains(common::old_shape::LOG_LINE_IN_CS), "OldFormat.cs and common/old_shape.rs write different lines");
    assert_eq!(
        common::old_shape::log_line("OP05-025", 0, &[-150, 20], &["Cancel"]),
        "[optcg old] OP05-025 action 0: 2 cards offered (-150 20); buttons Cancel"
    );
}

/// Review 1 and 8: Gladius given up at the target. The sim's only free move, and the bridge then
/// doesn't list his ability until something else happens, so the engine mustn't either. The list
/// the sim showed is compared too.
#[test]
fn a_free_cancel_hides_the_ability_and_compares_the_list() {
    let g = base().field(P0, &["OP05-025", "OP01-065"]).field(P1, &[F]).build();
    let me = uid(&g, P0, ZoneKind::Characters, "OP05-025");
    let own = uid(&g, P0, ZoneKind::Characters, "OP01-065");
    let foe = ids(&g, P1, ZoneKind::Characters)[0];
    let act = Action::Activate { card: me, choice: 0 };
    let s0 = export_state(&g);
    let moves = |offered: Value| {
        vec![
            engine_move(&g, &act),
            ask(&s0, P0, me, "OP05-025", 0, vec![button("Cancel"), offered], 0),
            without_ability(end_of(&g), &g, &act),
        ]
    };
    let r = go(P0, moves(click(foe.into())));
    clean(&r);
    assert!(r.excused.contains_key("D066"), "{}", said(&r));
    let r = go(P0, moves(click(own.into())));
    assert!(r.failure.is_some(), "the sim listed another Character: {}", said(&r));
}

/// Review 2: an old [Trigger] used and then given up before anything is paid. The sim leaves the card
/// in the hand, the engine has trashed it: back to the question, "no Trigger".
#[test]
fn a_trigger_given_up_for_free_is_followed() {
    for (card, hand) in [("OP04-016", vec![]), ("OP05-105", vec![F])] {
        let mut g = base().turn(4, P1).life(P0, &[card, F]).hand(P0, &hand).field(P1, &["EB05-026"]).build();
        let t = uid(&g, P0, ZoneKind::Life, card);
        let mut moves = attack(&mut g, P1);
        let yes = has(&g, ButtonKind::Trigger).expect("the Trigger question");
        moves.push(engine_move(&g, &yes));
        // the sim's log lines of the two moves (the card to the hand, the reveal), written by the engine
        let mut seq = 0;
        let mut no = g.clone();
        let no_move = has(&no, ButtonKind::NoTrigger).unwrap();
        let no_events = no.apply(&no_move).unwrap();
        let no_lines = optcg_simfmt::log_lines(&g, &no_events, &mut seq);
        let mut during = g.clone();
        during.apply(&yes).unwrap();
        let s = trigger_in_hand(export_state(&during), P0, t, card);
        let list: Vec<Value> = if card == "OP04-016" {
            [ids(&g, P1, ZoneKind::Leader), ids(&g, P1, ZoneKind::Characters)].concat().into_iter().map(|u| click(u.into())).collect()
        } else {
            ids(&g, P0, ZoneKind::Hand).into_iter().map(|u| click(u.into())).collect()
        };
        let asked = ask(&s, P0, t, card, 1, [vec![button("Cancel")], list].concat(), 0);
        moves.push(asked);
        let mut last = engine_move(&no, &no.decision().options.last().copied().unwrap());
        last.log = no_lines;
        moves.push(last);
        let r = go(P1, moves);
        clean(&r);
        assert!(r.excused.contains_key("D066"), "{card}: {}", said(&r));
    }
}

/// Review 3: OP05-073's [On Play], "use this?" answered no, yes and paid, and yes and then given up.
#[test]
fn use_this_is_answered_no_yes_and_paid_or_given_up() {
    for way in ["no", "yes and pay", "yes then cancel"] {
        let mut g = base().hand(P0, &["OP05-073", F]).build();
        let (m, pay) = (uid(&g, P0, ZoneKind::Hand, "OP05-073"), uid(&g, P0, ZoneKind::Hand, F));
        let mut moves = vec![engine_move(&g, &Action::Deploy(m))];
        g.apply(&Action::Deploy(m)).unwrap();
        let s = export_state(&g);
        moves.push(ask(&s, P0, m, "OP05-073", 0, vec![button("Cancel"), button("UseOnPlay")], usize::from(way != "no")));
        if way != "no" {
            moves.push(ask(&s, P0, m, "OP05-073", 0, vec![button("Cancel"), click(pay.into())], usize::from(way == "yes and pay")));
        }
        if way == "yes and pay" {
            g.apply(&Action::Pick(pay)).unwrap();
            let yes = g.decision().options[1];
            g.apply(&yes).unwrap();
        } else {
            press(&mut g, ButtonKind::Cancel);
        }
        moves.push(end_of(&g));
        let r = go(P0, moves);
        assert!(r.failure.is_none(), "{way}: {}", said(&r));
        assert!(!r.excused.contains_key("D065"), "{way}: {}", said(&r));
    }
}

/// Review 4: the bridge numbers seat 1's DON!! from -10000. A click there is a DON!! click, and the
/// run answers it, for both seats.
#[test]
fn don_clicks_of_both_seats_are_dons() {
    for seat in [P0, P1] {
        let mut g = base().turn(if seat == P0 { 4 } else { 3 }, seat.other()).life(seat, &["OP05-073", F]).field(seat.other(), &["EB05-026"]).build();
        let t = uid(&g, seat, ZoneKind::Life, "OP05-073");
        attack(&mut g, seat.other());
        let d = g.decision().clone();
        let at = d.labels.iter().position(|l| l.contains("Activate the [Trigger]")).expect("the Trigger question");
        g.apply(&d.options[at]).unwrap();
        let mut s = trigger_in_hand(export_state(&g), seat, t, "OP05-073");
        s["effect"] = json!({"card": t, "step": 0, "targets": []});
        let dons: Vec<Value> = (0..10).map(|i| json!({"uid": don_number(seat, i), "rested": false, "held": false, "on": null})).collect();
        s["don_cards"] = if seat == P0 { json!([dons, []]) } else { json!([[], dons]) };
        let mut options = vec![button("Cancel")];
        options.extend((0..10).map(|i| click(don_number(seat, i))));
        let m = RecordedMove {
            by: "synthetic".into(),
            step: 0,
            actor: seat,
            state: s,
            log: vec![],
            actions: options,
            chosen: 1,
            forced: false,
            last_noop: None,
        };
        let qs = questions(&[m], &Span { card: t.into(), start: 0, end: 1 }, &g);
        assert!(matches!(qs[0].chosen, Chosen::Don(_)), "{seat:?}: {:?}", qs[0].chosen);
        assert!(qs[0].offered.is_empty(), "{seat:?}: a DON!! is no card");
        // the card is played and her own [On Play] has the same card: declined
        let qs = [qs[0].clone(), Question::new(BTreeSet::new(), Chosen::Button("Cancel".into()))];
        run(&mut g, &qs, t).unwrap_or_else(|e| panic!("{seat:?}: {e:?}"));
        assert!(ids(&g, seat, ZoneKind::Characters).contains(&t), "{seat:?}: played");
    }
}

/// Review 5: OP05-073 played by her [Trigger]. One span holds two abilities. With an empty hand the
/// engine doesn't queue her [On Play] either, as the sim doesn't (27643, CR 8-3-1-3); with a card in hand and
/// "no" there, nobody left the rules: the DON!! belonged to the other ability.
#[test]
fn doublefinger_played_by_her_trigger() {
    for hand in [vec![], vec![F]] {
        let mut g = base().turn(4, P1).life(P0, &["OP05-073", F]).hand(P0, &hand).field(P1, &["EB05-026"]).build();
        let t = uid(&g, P0, ZoneKind::Life, "OP05-073");
        let mut moves = attack(&mut g, P1);
        let yes = g.decision().options.iter().copied().zip(g.decision().labels.clone()).find(|(_, l)| l.contains("Activate the [Trigger]")).unwrap().0;
        moves.push(engine_move(&g, &yes));
        g.apply(&yes).unwrap();
        let s = trigger_in_hand(export_state(&g), P0, t, "OP05-073");
        let mut o = vec![button("Cancel")];
        o.extend((0..10).map(|i| click(don_number(P0, i))));
        moves.push(ask(&s, P0, t, "OP05-073", 1, o, 1));
        let d = g.decision().options.iter().copied().find(|a| matches!(a, Action::PickDon(_))).unwrap();
        g.apply(&d).unwrap();
        if !hand.is_empty() {
            let s2 = export_state(&g);
            moves.push(ask(&s2, P0, t, "OP05-073", 0, vec![button("Cancel"), button("UseOnPlay")], 0));
            press(&mut g, ButtonKind::Cancel);
        }
        moves.push(engine_move(&g, &g.decision().options.last().copied().unwrap()));
        let r = go(P1, moves);
        clean(&r);
    }
}

/// Review 6: two old [Counter] Events in one battle: 3000 and then 6000 in the sim's `counter_amount`.
#[test]
fn two_old_counter_events_in_one_battle() {
    let mut g = base().turn(4, P1).hand(P0, &["OP04-016", "OP03-072", F, "EB01-015"]).field(P1, &["EB05-026"]).build();
    let (atk, l) = (ids(&g, P1, ZoneKind::Characters)[0], ids(&g, P0, ZoneKind::Leader)[0]);
    g.apply(&Action::Attack(atk)).unwrap();
    g.apply(&Action::Pick(l)).unwrap();
    press(&mut g, ButtonKind::NoBlocker);
    let p0 = g.power(l);
    let hand = |g: &Game, i: &str| uid(g, P0, ZoneKind::Hand, i);
    let (e1, e2, p1, p2) = (hand(&g, "OP04-016"), hand(&g, "OP03-072"), hand(&g, F), hand(&g, "EB01-015"));
    let sim = |mut s: Value, counter: i64, swapped: &[(Uid, Uid)]| {
        s["counter_amount"] = json!(counter);
        s["players"][0]["leader"]["power"] = json!(p0);
        if let Some(t) = s["players"][0]["trash"].as_array_mut() {
            for (e, p) in swapped {
                let (a, b) = (t.iter().position(|x| x["uid"] == *e), t.iter().position(|x| x["uid"] == *p));
                if let (Some(a), Some(b)) = (a, b) {
                    t.swap(a, b);
                }
            }
        }
        s
    };
    let mut moves = vec![];
    for (k, (e, p)) in [(e1, p1), (e2, p2)].into_iter().enumerate() {
        let done: Vec<(Uid, Uid)> = [(e1, p1)][..k].to_vec();
        let mut m = engine_move(&g, &Action::Pick(e));
        m.state = sim(m.state, 3000 * k as i64, &done);
        let pre = m.state.clone();
        moves.push(m);
        let rest: Vec<Value> = ids(&g, P0, ZoneKind::Hand).into_iter().filter(|&u| u != e).map(|u| click(u.into())).collect();
        let at = 1 + ids(&g, P0, ZoneKind::Hand).into_iter().filter(|&u| u != e).position(|u| u == p).unwrap();
        let id = if k == 0 { "OP04-016" } else { "OP03-072" };
        moves.push(ask(&pre, P0, e, id, 0, [vec![button("Cancel")], rest].concat(), at));
        for a in [Action::Pick(e), Action::Pick(p), Action::Pick(l)] {
            g.apply(&a).unwrap();
        }
    }
    let mut m = engine_move(&g, &has(&g, ButtonKind::ResolveAttack).unwrap());
    m.state = sim(m.state, 6000, &[(e1, p1), (e2, p2)]);
    moves.push(m);
    let r = go(P1, moves);
    clean(&r);
    assert!(r.excused.contains_key("D061"), "{}", said(&r));
}

/// Review 7: OP05-027 and 028 with a DON!! given to them. The engine has put it back in the cost
/// area when it trashes the card, the sim's table still has it on the card.
#[test]
fn a_card_that_trashes_itself_with_a_given_don() {
    for (id, rested) in [("OP05-027", false), ("OP05-028", true)] {
        for don in [false, true] {
            let mut sc = base();
            sc = if rested { sc.field(P0, &[id]).rested_field(P1, &[F]) } else { sc.field(P0, &[id]).field(P1, &[F]) };
            let mut g = sc.build();
            let me = uid(&g, P0, ZoneKind::Characters, id);
            let foe = ids(&g, P1, ZoneKind::Characters)[0];
            if don {
                g.apply(&Action::AttachDon(me)).unwrap();
            }
            let act = Action::Activate { card: me, choice: 0 };
            let s = export_state(&g);
            let m0 = engine_move(&g, &act);
            g.apply(&act).unwrap();
            g.apply(&Action::Pick(foe)).unwrap();
            let moves = vec![m0, ask(&s, P0, me, id, 0, vec![button("Cancel"), click(foe.into())], 1), end_of(&g)];
            let r = go(P0, moves);
            assert!(r.failure.is_none(), "{id} with a given DON!! {don}: {}", said(&r));
        }
    }
}

/// Review 8: a declined question the engine never asks, and a DON!! click no question takes.
#[test]
fn a_question_the_engine_never_asks_fails_the_span() {
    let mut g = base().field(P0, &["OP05-010"]).field(P1, &[F]).build();
    let r = uid(&g, P0, ZoneKind::Characters, "OP05-010");
    let foe = ids(&g, P1, ZoneKind::Characters)[0];
    let declined = Question::new([foe].into_iter().collect(), Chosen::Button("Cancel".into()));
    assert!(matches!(run(&mut g.clone(), &[declined], r), Err(SpanError::Unasked(_))), "a declined question of the sim");
    let don = Question::new(BTreeSet::new(), Chosen::Don(None));
    assert!(matches!(run(&mut g, &[don], r), Err(SpanError::DonLeft(1))), "a DON!! click left over");
}

/// Minor (b): a newer card plays an old Character from the hand, and her [On Play] is declined. The
/// pick of her from the hand is not the start of her span: D066 must not undo the play.
#[test]
fn a_character_played_by_another_effect_is_not_taken_back() {
    let mut g = base().hand(P0, &["EB03-024", "OP05-010"]).field(P1, &["EB01-015"]).build();
    let (x, r) = (uid(&g, P0, ZoneKind::Hand, "EB03-024"), uid(&g, P0, ZoneKind::Hand, "OP05-010"));
    let foe = ids(&g, P1, ZoneKind::Characters)[0];
    let mut moves = vec![engine_move(&g, &Action::Deploy(x))];
    g.apply(&Action::Deploy(x)).unwrap();
    for _ in 0..3 {
        if g.decision().options.contains(&Action::Pick(r)) {
            break;
        }
        let Some(a) = has(&g, ButtonKind::UseV3OnPlay) else { break };
        moves.push(engine_move(&g, &a));
        g.apply(&a).unwrap();
    }
    assert!(g.decision().options.contains(&Action::Pick(r)), "EB03-024 offers her: {:?}", g.decision().labels);
    moves.push(engine_move(&g, &Action::Pick(r)));
    g.apply(&Action::Pick(r)).unwrap();
    let s = export_state(&g);
    moves.push(ask(&s, P0, r, "OP05-010", 0, vec![button("Cancel"), click(foe.into())], 0));
    press(&mut g, ButtonKind::SelectEnemyCharacters);
    while g.effect().is_some() {
        let a = g.decision().options[0];
        moves.push(engine_move(&g, &a));
        g.apply(&a).unwrap();
    }
    moves.push(end_of(&g));
    let r = go(P0, moves);
    assert!(r.failure.is_none(), "{}", said(&r));
    assert!(!r.excused.contains_key("D066"), "the play was not undone: {}", said(&r));
}
