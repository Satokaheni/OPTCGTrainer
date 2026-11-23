use optcg_cards::testing::test_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::events::Event;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const BUGGY: &str = "OP09-042";
const ROCKS: &str = "OP17-039";
const FILLER: &str = "OP02-060";
const VERGO: &str = "OP01-065";
const HINA: &str = "EB05-026";

fn button(kind: ButtonKind) -> Action {
    Action::Button { kind, choice: -1 }
}
fn act(g: &mut Game, a: Action) -> Vec<Event> {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?} refused: {e}"))
}
fn ids(g: &Game, seat: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone(seat, z).into_iter().map(|(u, _)| u).collect()
}

fn build(blade: &str) -> (Game, Uid, Uid, Uid) {
    let db = test_db(include_str!("zz_cards.jsonl"));
    let deck = [FILLER; 8];
    let mut g = Scenario::new(db, [BUGGY, ROCKS])
        .turn(4, P1)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .field(P0, &["ST25-003", "ST25-002", "ST25-001"])
        .hand(P0, &[HINA, VERGO])
        .hand(P1, &[blade])
        .build();
    let tiger = uid(&g, P1, ZoneKind::Hand, blade);
    let cabaji = uid(&g, P0, ZoneKind::Characters, "ST25-002");
    let alvida = uid(&g, P0, ZoneKind::Characters, "ST25-001");
    act(&mut g, Action::Activate { card: tiger, choice: 0 });
    act(&mut g, Action::Pick(cabaji));
    act(&mut g, Action::Pick(alvida));
    (g, tiger, cabaji, alvida)
}

fn count(ev: &[Event], f: impl Fn(&Event) -> bool) -> usize {
    ev.iter().filter(|e| f(e)).count()
}

fn run_variant(blade: &str, draws_after: bool) {
    let (mut g, tiger, cabaji, alvida) = build(blade);
    eprintln!("[{blade}] after targets: actor {:?} options {:?}", g.decision().actor, g.decision().options);
    if g.decision().options.iter().all(|o| matches!(o, Action::Pick(u) if *u >= 1_000_000)) {
        let first = g.decision().options[0];
        act(&mut g, first);
        eprintln!("[{blade}] after order click: actor {:?} options {:?}", g.decision().actor, g.decision().options);
    }
    assert_eq!(g.decision().actor, P0, "the replacement is asked first");
    let p1_hand_before = ids(&g, P1, ZoneKind::Hand).len();
    // the removing effect so far
    let mut events: Vec<Event> = Vec::new();
    events.extend(act(&mut g, Action::Button { kind: ButtonKind::Cancel, choice: -1 }));
    assert_eq!(g.decision().actor, P0, "the owner is asked to order");
    let eff = g.effect().expect("an effect shows");
    eprintln!("[{blade}] ordering question: effect {eff:?} options {:?}", g.decision().options);
    // hand has not changed yet: the removing effect has not drawn
    assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), p1_hand_before, "no draw before the question is answered");

    // seat copies at this question
    for seat in Seat::BOTH {
        for seed in 0..25u64 {
            let c = g.seat_copy(seat, 900 + seed);
            c.assert_invariants();
            assert_eq!(c.decision().actor, g.decision().actor, "{seat:?} copy actor");
            assert_eq!(c.decision().options, g.decision().options, "{seat:?} copy options");
            assert_eq!(c.effect(), g.effect(), "{seat:?} copy effect");
            for opt in g.decision().options.clone() {
                let (mut a, mut b) = (g.full_copy(), c.clone());
                let (ea, eb) = (a.apply(&opt).unwrap(), b.apply(&opt).unwrap());
                assert_eq!(a.decision().actor, b.decision().actor, "{seat:?} seed {seed} {opt:?} actor");
                assert_eq!(count(&ea, |e| matches!(e, Event::EffectStarted { .. })), count(&eb, |e| matches!(e, Event::EffectStarted { .. })));
                let tail = |g: &Game| ids(g, P0, ZoneKind::Deck)[ids(g, P0, ZoneKind::Deck).len() - 2..].to_vec();
                assert_eq!(tail(&a), tail(&b), "{seat:?} seed {seed} {opt:?} deck bottom order");
                a.assert_invariants();
                b.assert_invariants();
            }
        }
    }

    // answer by Finalize, count events
    let after = act(&mut g, button(ButtonKind::FinalizeTopDeck));
    events.extend(after.iter().cloned());
    let started = count(&events, |e| matches!(e, Event::EffectStarted { uid, .. } if *uid == tiger));
    let ended = count(&events, |e| matches!(e, Event::EffectEnded { uid } if *uid == tiger));
    eprintln!("[{blade}] after Finalize: P1 hand {} -> {}, EffectStarted(tiger) {started}, EffectEnded(tiger) {ended}, actor {:?} phase {:?}", p1_hand_before, ids(&g, P1, ZoneKind::Hand).len(), g.decision().actor, g.phase());
    assert_eq!(started, 0, "no start of the removing effect after the decline (it started before)");
    assert_eq!(ended, if draws_after { 1 } else { 0 }, "the removing effect ends once, at its own end");
    let drew = ids(&g, P1, ZoneKind::Hand).len() as i64 - p1_hand_before as i64;
    assert_eq!(drew, if draws_after { 1 } else { 0 }, "the third step ran exactly once");
    let deck = ids(&g, P0, ZoneKind::Deck);
    assert_eq!(deck[deck.len() - 2..], [alvida, cabaji]);
    assert_eq!(g.decision().actor, P1);
    g.assert_invariants();
}

#[test]
fn b1_plain_gravity_blade() {
    run_variant("OP06-058", false);
}

#[test]
fn b1_remover_with_a_step_after_the_removal() {
    run_variant("ZZ-058", true);
}
