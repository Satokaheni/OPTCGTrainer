//! Reviewer's probes of the next version.
use optcg_cards::testing::set_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Event, Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const F: &str = "OP02-060";

fn base(leaders: [&str; 2]) -> Scenario {
    Scenario::new(set_db("1.46b"), leaders)
        .turn(3, P0)
        .deck(P0, &[F; 8])
        .deck(P1, &[F; 8])
        .life(P0, &[F; 2])
        .life(P1, &[F; 2])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}
/// Applies a move, and checks that each seat's copy shows what the game shows and that the acting
/// seat's copy takes the same move.
fn act(g: &mut Game, a: Action) -> Vec<Event> {
    let actor = g.decision().actor;
    for s in Seat::BOTH {
        for seed in 0..5 {
            let mut c = g.seat_copy(s, seed);
            assert_eq!(c.view(s), g.view(s), "{s:?} sees another table in its copy");
            if s == actor {
                assert_eq!(c.decision().options, g.decision().options, "{s:?} options");
                assert_eq!(c.decision().labels, g.decision().labels, "{s:?} labels");
                c.apply(&a).unwrap_or_else(|e| panic!("the copy refused {a:?}: {e}"));
            }
        }
    }
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?}: {e}; offered {:?}", g.decision().options))
}
fn ids(g: &Game, s: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone(s, z).into_iter().map(|(u, _)| u).collect()
}
fn picks(g: &Game) -> Vec<Uid> {
    g.decision().options.iter().filter_map(|a| if let Action::Pick(u) = *a { Some(u) } else { None }).collect()
}
fn btn(g: &Game, k: ButtonKind) -> Option<Action> {
    g.decision().options.iter().copied().find(|a| matches!(a, Action::Button { kind, .. } if *kind == k))
}
fn choice(g: &Game, n: i8) -> Action {
    g.decision().options.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::V3Choice, choice } if *choice == n)).expect("the choice")
}

// Wave 1, C1 with two other cards that rest: OP17-026 under a Red-Haired Pirates Leader, ST12-006.
#[test]
fn rv_c1_other_resters() {
    for (leader, card, don) in [("OP09-001", "OP17-026", false), ("OP17-039", "ST12-006", true)] {
        let mut g = base([leader, "OP09-042"]).field(P0, &[card]).field(P1, &["OP11-025", F]).build();
        let a = ids(&g, P0, ZoneKind::Characters)[0];
        let ish = ids(&g, P1, ZoneKind::Characters)[0];
        println!("{card}: Ishilly cost {}", g.view(P1).me.characters[0].cost);
        if don { act(&mut g, Action::AttachDon(a)); }
        act(&mut g, Action::Attack(a));
        let t = ids(&g, P1, ZoneKind::Leader)[0];
        act(&mut g, Action::Pick(t));
        if btn(&g, ButtonKind::V3Choice).is_some() { let c = choice(&g, 0); act(&mut g, c); }
        if !picks(&g).contains(&ish) { println!("{card}: can't rest Ishilly: {:?}", g.decision().labels); continue; }
        act(&mut g, Action::Pick(ish));
        assert!(g.card(ish).rested);
        assert!(btn(&g, ButtonKind::UseV3OnPlay).is_none(), "{card}: {:?}", g.decision().labels);
    }
}

// OP12-046 Zephyr "[On Play] Trash 2 cards from your hand" and OP11-083 Caribou, the same text, with 1 card.
#[test]
fn rv_trash_two_with_one_card_in_hand_trashes_it() {
    let mut kept = Vec::new();
    for card in ["OP12-046", "OP11-083"] {
        let mut g = base(["OP17-039", "OP09-042"]).hand(P0, &[card, F]).build();
        let c = uid(&g, P0, ZoneKind::Hand, card);
        act(&mut g, Action::Deploy(c));
        println!("{card}: {:?}", g.decision().labels);
        let only = uid(&g, P0, ZoneKind::Hand, F);
        act(&mut g, Action::Pick(only));
        println!("{card}: then {:?}", g.decision().labels);
        if let Some(b) = btn(&g, ButtonKind::SelectTrashTargets) { act(&mut g, b); }
        assert!(g.effect().is_none());
        if ids(&g, P0, ZoneKind::Hand).contains(&only) { kept.push(card); }
    }
    assert!(kept.is_empty(), "CR 1-3-2: the one card should be trashed; still in hand after {kept:?}");
}

// ST12-017: "reveal 1 card from the top of your deck" (both see it). OP08-054 has the same words and
// not the setting that reveals the card, so it is held back (cards/held-back.txt) and not played here.
#[test]
fn rv_a_revealed_top_card_is_seen_by_both() {
    let mut hidden = Vec::new();
    for card in ["ST12-017"] {
        let mut g = base(["OP17-039", "OP09-042"]).field(P0, &[F]).hand(P1, &[card]).build();
        let a = ids(&g, P0, ZoneKind::Leader)[0];
        let top = ids(&g, P1, ZoneKind::Deck)[0];
        act(&mut g, Action::Attack(a));
        let t = ids(&g, P1, ZoneKind::Leader)[0];
        act(&mut g, Action::Pick(t));
        for _ in 0..6 {
            if g.phase().sim_name() == "Attack_WaitOnCounters" && g.effect().is_none() { break; }
            let b = g.decision().options.iter().copied().find(|a| matches!(a, Action::Button { .. })).expect("a button");
            act(&mut g, b);
        }
        let c = uid(&g, P1, ZoneKind::Hand, card);
        let ev = g.decision().options.iter().copied().find(|a| matches!(a, Action::Activate { card, .. } if *card == c) || matches!(a, Action::Pick(u) if *u == c)).unwrap_or_else(|| panic!("{:?}", g.decision().options));
        act(&mut g, ev);
        act(&mut g, Action::Pick(t));
        assert_eq!(g.shown(), [top]);
        println!("{card}: knows {:?}", g.card(top).known);
        if !g.card(top).known[0].identity { hidden.push(card); }
    }
    assert!(hidden.is_empty(), "the other player isn't shown the revealed card of {hidden:?}");
}

fn brook(trash0: &[&str], trash1: &[&str]) -> Game {
    let mut g = base(["OP17-039", "OP09-042"]).hand(P0, &["OP06-092"]).trash(P0, trash0).trash(P1, trash1).build();
    let b = ids(&g, P0, ZoneKind::Hand)[0];
    act(&mut g, Action::Deploy(b));
    let c = choice(&g, 1);
    act(&mut g, c);
    g
}

// Brook with 0 to 12 cards in the opponent's trash: they place min(3, n) of their own, nobody is stuck.
#[test]
fn rv_brook_every_trash_size() {
    let all = ["OP02-061", "OP02-062", "OP02-063", "OP02-064", "OP02-065", "OP02-067", "OP02-068", "OP02-069", "OP02-070", "OP02-071", "OP02-074", "OP02-075"];
    for n in 0..=all.len() {
        let mut g = brook(&["OP17-045"; 4], &all[..n]);
        let before = ids(&g, P1, ZoneKind::Trash);
        let deck = ids(&g, P1, ZoneKind::Deck);
        let mut chosen = Vec::new();
        while g.effect().is_some() {
            assert_eq!(g.decision().actor, P1, "n {n}");
            assert!(g.shown().iter().all(|u| before.contains(u)), "n {n}: only their own trash is looked at");
            let p = *picks(&g).last().unwrap_or_else(|| panic!("n {n}: {:?}", g.decision().labels));
            assert!(before.contains(&p));
            assert_eq!(g.decision().options.len(), picks(&g).len(), "n {n}: only picks {:?}", g.decision().labels);
            chosen.push(p);
            act(&mut g, Action::Pick(p));
        }
        assert_eq!(chosen.len(), n.min(3), "n {n}");
        let now = ids(&g, P1, ZoneKind::Deck);
        assert_eq!(now[..deck.len()], deck[..]);
        assert_eq!(now[deck.len()..], chosen[..], "n {n}: in the order picked");
        assert_eq!(ids(&g, P0, ZoneKind::Trash).len(), 4);
        assert_eq!(g.decision().actor, P0);
        assert!(g.shown().is_empty());
        if n >= 3 {
            let k: Vec<_> = chosen.iter().map(|&u| g.card(u).known).collect();
            println!("n {n} known by P0 {:?} by P1 {:?}", k.iter().map(|k| k[0]).collect::<Vec<_>>(), k.iter().map(|k| k[1]).collect::<Vec<_>>());
            assert!(k.iter().all(|k| !k[0].position && k[1].position), "only their owner knows the order");
        }
    }
}

// ST37-010 Koza K.O.'d in the opponent's attack: "Your opponent trashes 1 card from their hand", chosen by
// the turn player, whose hand stays hidden from Koza's owner.
#[test]
fn rv_koza_ko_by_battle_forces_the_turn_player() {
    for hand in 0..3usize {
        let mut g = base(["OP17-039", "OP09-042"]).field(P0, &["OP07-044"]).rested_field(P1, &["ST37-010"]).hand(P0, &["OP02-061", "OP02-062"][..hand]).build();
        let a = ids(&g, P0, ZoneKind::Characters)[0];
        let koza = ids(&g, P1, ZoneKind::Characters)[0];
        act(&mut g, Action::Attack(a));
        act(&mut g, Action::Pick(koza));
        let mut seen = 0;
        for _ in 0..8 {
            if g.effect().is_none() && g.phase().sim_name() == "PlayerTurn_Action" { break; }
            if let Some(e) = g.effect() {
                assert_eq!(e.card, koza);
                assert_eq!(g.decision().actor, P0, "the turn player chooses");
                assert_eq!(picks(&g).len(), hand);
                seen += 1;
                let p = picks(&g)[0];
                act(&mut g, Action::Pick(p));
                continue;
            }
            let b = g.decision().options.iter().copied().find(|a| matches!(a, Action::Button { .. })).expect("a button");
            act(&mut g, b);
        }
        assert_eq!(seen, hand.min(1));
        assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), hand.saturating_sub(1));
        assert_eq!((g.phase().sim_name(), g.decision().actor), ("PlayerTurn_Action", P0), "hand {hand}");
    }
}

// The forced part names the card trashed before it. P-055: the two cards of the price came from the hand
// and lie in the open trash; every target the table names must be a card both seats know.
#[test]
fn rv_targets_named_after_a_forced_step_are_open() {
    for (card, price) in [("P-055", 2), ("OP18-089", 1)] {
        let mut g = base(["OP17-039", "OP09-042"]).hand(P0, &[card, "OP02-061", "OP02-062"]).hand(P1, &[F; 4]).field(P1, &[F, "OP02-061"]).build();
        let c = uid(&g, P0, ZoneKind::Hand, card);
        act(&mut g, Action::Deploy(c));
        for _ in 0..price { let p = picks(&g)[0]; act(&mut g, Action::Pick(p)); }
        assert_eq!(g.decision().actor, P1, "{card}");
        let e = g.effect().expect("the forced part");
        println!("{card} {e:?}");
        for u in e.targets { assert!(g.card(u).known.iter().all(|k| k.identity), "{card} names the hidden {u}"); }
        assert!(btn(&g, ButtonKind::Cancel).is_none(), "{card}: {:?}", g.decision().labels);
        let p = picks(&g)[0];
        act(&mut g, Action::Pick(p));
        assert!(g.effect().is_none());
        assert_eq!(g.decision().actor, P0);
    }
}

// OP06-119 Sanji on decks of 1 and 2, and with a playable card on top: the deck keeps its size.
#[test]
fn rv_sanji_small_decks() {
    for deck in [vec!["OP06-119"], vec!["OP06-119", F], vec!["OP02-061", F], vec!["OP08-054", F]] {
        let mut g = base(["OP17-039", "OP09-042"]).hand(P0, &["OP06-119"]).deck(P0, &deck).build();
        let top = ids(&g, P0, ZoneKind::Deck)[0];
        let s = ids(&g, P0, ZoneKind::Hand)[0];
        act(&mut g, Action::Deploy(s));
        assert!(g.card(top).known.iter().all(|k| k.identity), "revealed to both");
        let b = btn(&g, ButtonKind::SelectFriendlyTargets).expect("done");
        let ev = act(&mut g, b);
        for e in &ev { println!("{}", e.describe(&g, P1)); }
        assert_eq!(ids(&g, P0, ZoneKind::Deck).len(), deck.len());
        assert_eq!(ids(&g, P0, ZoneKind::Deck).last(), Some(&top));
        assert!(g.effect().is_none() && g.outcome().is_none());
    }
}

// Which supported cards hand a step over with an `EndAfterStep` on either side (the sim looks at the step
// after, the engine at the step before), and is OP07-093 playable?
#[test]
fn rv_force_and_end_after_step() {
    let db = set_db("1.46b");
    for i in 0..db.len() {
        let d = db.def(optcg_cards::CardIdx(i as u16));
        for a in &d.actions {
            for (k, s) in a.steps.iter().enumerate() {
                if s.effect.force_opponent && (s.details.end_after_step || a.steps.get(k + 1).is_some_and(|n| n.details.end_after_step)) {
                    println!("{} step {k} refused: {}", d.id, !d.unsupported.is_empty());
                    assert!(!d.unsupported.is_empty(), "{}", d.id);
                }
            }
        }
    }
}
