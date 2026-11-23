use optcg_cards::testing::real_db;
use optcg_cards::{CardIdx, CardKind, Deck};
use optcg_core::rng::Rng;
use optcg_core::{Game, Seat};

fn supported(db: &optcg_cards::CardDb) -> (Vec<CardIdx>, Vec<CardIdx>) {
    let mut leaders = vec![];
    let mut chars = vec![];
    for i in 0..db.len() {
        let idx = CardIdx(i as u16);
        let d = db.def(idx);
        if !d.unsupported.is_empty() { continue; }
        match d.kind {
            CardKind::Leader => leaders.push(idx),
            CardKind::Character if !d.actions.is_empty() => chars.push(idx),
            _ => {}
        }
    }
    (leaders, chars)
}

#[test]
fn leaders_that_pass() {
    let db = real_db();
    let (l, _) = supported(&db);
    for i in &l { let d = db.def(*i); println!("LEADER {} {} actions={}", d.id, d.name, d.actions.len()); }
}

#[test]
fn fuzz_supported_cards() {
    let db = real_db();
    let (leaders, chars) = supported(&db);
    let mut rng = Rng::new(7);
    let mut games = 0; let mut decisions = 0; let mut effects = 0;
    for seed in 0..300u64 {
        let mk = |rng: &mut Rng| {
            let leader = leaders[(rng.next_u64() as usize) % leaders.len()];
            let cards = (0..50).map(|_| chars[(rng.next_u64() as usize) % chars.len()]).collect();
            Deck { name: "fz".into(), leader, cards }
        };
        let decks = [mk(&mut rng), mk(&mut rng)];
        let first = if seed % 2 == 0 { Seat::P0 } else { Seat::P1 };
        let mut g = Game::new(db.clone(), decks, first, seed).expect("supported");
        let mut pick = Rng::new(seed ^ 0xabc);
        for step in 0..4000 {
            if g.outcome().is_some() { break; }
            let d = g.decision().clone();
            assert!(!d.options.is_empty(), "no options at {:?}", d.phase);
            if g.effect().is_some() { effects += 1; }
            // seat copy must stay playable and keep the same shape of decision
            if step % 7 == 0 {
                let c = g.seat_copy(d.actor, seed * 31 + step);
                assert_eq!(c.decision().phase, d.phase);
                assert_eq!(c.decision().options.len(), d.options.len(), "options len differ in copy at {:?}", d.phase);
                let c2 = g.seat_copy(d.actor.other(), seed * 17 + step);
                assert_eq!(c2.decision().phase, d.phase);
            }
            let a = d.options[(pick.next_u64() as usize) % d.options.len()];
            g.apply(&a).unwrap();
            decisions += 1;
        }
        games += 1;
    }
    println!("games {games} decisions {decisions} effect decisions {effects}");
}

mod blockers {
    use optcg_cards::testing::real_db;
    use optcg_core::actions::Action;
    use optcg_core::testing::{Scenario, uid};
    use optcg_core::{Seat, ZoneKind};

    fn blocker_offered(card: &str, leader1: &str, hand1: usize) -> (bool, bool) {
        let filler = ["OP02-060"; 8];
        let hand: Vec<&str> = vec!["OP02-060"; hand1];
        let mut g = Scenario::new(real_db(), ["OP09-042", leader1])
            .turn(3, Seat::P0)
            .deck(Seat::P0, &filler).deck(Seat::P1, &filler)
            .hand(Seat::P1, &hand)
            .field(Seat::P1, &[card])
            .field(Seat::P0, &["OP02-060"])
            .build();
        let att = uid(&g, Seat::P0, ZoneKind::Characters, "OP02-060");
        let b = uid(&g, Seat::P1, ZoneKind::Characters, card);
        g.apply(&Action::Attack(att)).unwrap();
        let l = uid(&g, Seat::P1, ZoneKind::Leader, leader1);
        g.apply(&Action::Pick(l)).unwrap();
        let d = g.decision();
        (d.options.contains(&Action::Pick(b)), true)
    }

    #[test]
    fn borsalino_blocks_with_big_hand() {
        // OP06-054: "If you have 5 or less cards in your hand, this Character gains [Blocker]"
        println!("Borsalino, hand 8 (must NOT block): {:?}", blocker_offered("OP06-054", "OP17-039", 8));
        println!("Borsalino, hand 3 (blocks): {:?}", blocker_offered("OP06-054", "OP17-039", 3));
        println!("Pedro, hand 8 (must NOT block): {:?}", blocker_offered("OP11-057", "OP17-039", 8));
        // OP06-010 Douglas Bullet needs a {FILM} Leader; OP17-039 is not
        println!("Douglas Bullet, non-FILM leader (must NOT block): {:?}", blocker_offered("OP06-010", "OP17-039", 3));
    }
}

mod fuzz2 {
    use optcg_cards::testing::real_db;
    use optcg_cards::{CardIdx, CardKind};
    use optcg_core::rng::Rng;
    use optcg_core::testing::Scenario;
    use optcg_core::Seat;
    use std::collections::BTreeSet;

    #[test]
    fn scenario_fuzz() {
        let db = real_db();
        let mut ids: Vec<String> = vec![];
        for i in 0..db.len() {
            let d = db.def(CardIdx(i as u16));
            if d.unsupported.is_empty() && d.kind == CardKind::Character && !d.actions.is_empty() {
                ids.push(d.id.clone());
            }
        }
        let mut r = Rng::new(99);
        let (mut dec, mut eff) = (0usize, 0usize);
        let mut phases = BTreeSet::new();
        for seed in 0..400u64 {
            let mut pick = |n: usize| (r.next_u64() as usize) % n;
            let mut lists: Vec<Vec<String>> = vec![];
            for _ in 0..2 {
                lists.push((0..40).map(|_| ids[pick(ids.len())].clone()).collect());
            }
            fn s(v: &[String], a: usize, b: usize) -> Vec<&str> { v[a..b].iter().map(String::as_str).collect() }
            let l0 = lists[0].clone(); let l1 = lists[1].clone();
            let mut g = Scenario::new(db.clone(), ["OP09-042", "OP17-039"])
                .turn(3, if seed % 2 == 0 { Seat::P0 } else { Seat::P1 })
                .hand(Seat::P0, &s(&l0, 0, 6)).deck(Seat::P0, &s(&l0, 6, 30)).life(Seat::P0, &s(&l0, 30, 35))
                .field(Seat::P0, &s(&l0, 35, 37)).trash(Seat::P0, &s(&l0, 37, 40))
                .hand(Seat::P1, &s(&l1, 0, 6)).deck(Seat::P1, &s(&l1, 6, 30)).life(Seat::P1, &s(&l1, 30, 35))
                .field(Seat::P1, &s(&l1, 35, 37)).trash(Seat::P1, &s(&l1, 37, 40))
                .don(Seat::P0, 10, 0, 0).don(Seat::P1, 10, 0, 0)
                .build();
            let mut rr = Rng::new(seed ^ 0x77);
            for step in 0..600u64 {
                if g.outcome().is_some() { break; }
                let d = g.decision().clone();
                phases.insert(format!("{:?}", d.phase));
                if g.effect().is_some() { eff += 1; }
                for viewer in Seat::BOTH {
                    if step % 3 == 0 {
                        let c = g.seat_copy(viewer, seed * 1000 + step);
                        if viewer == d.actor {
                            assert_eq!(c.decision().options, d.options, "actor's copy decision differs at {:?} step {}", d.phase, step);
                        } else {
                            let _ = 0;
                        }
                        let mut c2 = c.clone();
                        let o = c2.decision().options.clone();
                        let a = o[(rr.next_u64() as usize) % o.len()];
                        c2.apply(&a).unwrap();
                    }
                }
                let a = d.options[(rr.next_u64() as usize) % d.options.len()];
                g.apply(&a).unwrap();
                dec += 1;
            }
        }
        println!("decisions {dec} with effect {eff} phases {phases:?}");
    }
}

mod swapprev {
    use optcg_cards::testing::real_db;
    use optcg_core::actions::Action;
    use optcg_core::testing::{Scenario, uid};
    use optcg_core::{Seat, ZoneKind};

    #[test]
    fn dadan_second_step_after_swap_victim() {
        let filler = ["OP02-060"; 8];
        let mut g = Scenario::new(real_db(), ["OP09-042", "OP17-039"])
            .turn(3, Seat::P0)
            .deck(Seat::P0, &filler).deck(Seat::P1, &filler)
            .hand(Seat::P0, &["ST13-006", "ST13-007", "OP01-024", "ST13-010"])
            .field(Seat::P0, &["OP01-024", "OP01-024", "OP02-060", "OP02-060", "OP02-060"])
            .don(Seat::P0, 10, 0, 0)
            .build();
        let dadan = uid(&g, Seat::P0, ZoneKind::Hand, "ST13-006");
        g.apply(&Action::Deploy(dadan)).unwrap();
        let victim = g.decision().options.iter().find_map(|a| if let Action::Pick(u) = a { Some(*u) } else { None }).unwrap();
        // pick the last filler as victim (not a Luffy)
        let fillers: Vec<_> = g.zone(Seat::P0, ZoneKind::Characters).into_iter().filter(|&(_, c)| g.zone(Seat::P0, ZoneKind::Characters).len() > 0 && real_db().def(c).id == "OP02-060").map(|(u, _)| u).collect();
        let _ = victim;
        g.apply(&Action::Pick(fillers[0])).unwrap();
        println!("after Dadan play phase {:?} options {:?}", g.phase(), g.decision().options);
        let sabo = uid(&g, Seat::P0, ZoneKind::Hand, "ST13-007");
        g.apply(&Action::Pick(sabo)).unwrap();
        println!("after Sabo pick: {:?}", g.decision().options);
        let luffy_field = g.zone(Seat::P0, ZoneKind::Characters).into_iter().find(|&(_, c)| real_db().def(c).id == "OP01-024").unwrap().0;
        g.apply(&Action::Pick(luffy_field)).unwrap();
        println!("effect state {:?}", g.effect());
        println!("after victim: phase {:?} options {:?}", g.phase(), g.decision().options);
        let hand_luffy = uid(&g, Seat::P0, ZoneKind::Hand, "OP01-024");
        let ace = uid(&g, Seat::P0, ZoneKind::Hand, "ST13-010");
        println!("hand luffy {hand_luffy} offered? {}  ace {ace} offered? {}", g.decision().options.contains(&Action::Pick(hand_luffy)), g.decision().options.contains(&Action::Pick(ace)));
    }
}

mod bonclay {
    use optcg_cards::testing::real_db;
    use optcg_cards::{CardIdx, CardKind};
    use optcg_core::actions::Action;
    use optcg_core::testing::{Scenario, uid};
    use optcg_core::{Seat, ZoneKind};

    #[test]
    fn on_ko_flow_phase_and_options() {
        let db = real_db();
        let mut bw = vec![];
        for i in 0..db.len() {
            let d = db.def(CardIdx(i as u16));
            if d.kind == CardKind::Character && d.cost <= 5 && d.cost >= 1 && (d.categories.contains(&20) || d.categories.contains(&57)) && d.actions.is_empty() && d.id != "OP14-091" {
                bw.push(d.id.clone());
            }
        }
        println!("bw vanilla candidates {:?}", &bw[..bw.len().min(4)]);
        let (h, t) = (bw[0].as_str(), bw[1].as_str());
        let filler = ["OP02-060"; 8];
        let strong = (0..db.len()).map(|i| db.def(CardIdx(i as u16))).find(|d| d.kind == CardKind::Character && d.power >= 7000 && d.actions.is_empty() && d.unsupported.is_empty()).unwrap().id.clone();
        let mut g = Scenario::new(db.clone(), ["OP09-042", "OP17-039"])
            .turn(3, Seat::P0)
            .deck(Seat::P0, &filler).deck(Seat::P1, &filler)
            .field(Seat::P0, &[strong.as_str()])
            .rested_field(Seat::P1, &["OP14-091"])
            .hand(Seat::P1, &[h]).trash(Seat::P1, &[t])
            .don(Seat::P0, 10, 0, 0).don(Seat::P1, 0, 0, 10)
            .build();
        let att = g.zone(Seat::P0, ZoneKind::Characters)[0].0;
        g.apply(&Action::Attack(att)).unwrap();
        let bc = uid(&g, Seat::P1, ZoneKind::Characters, "OP14-091");
        // P0 power: need >= Bon Clay power (cost4 -> ~?)
        println!("powers att {} bc {}", g.power(att), g.power(bc));
        g.apply(&Action::Pick(bc)).unwrap();
        println!("phase {:?} actor {:?}", g.phase(), g.decision().actor);
        g.apply(&optcg_core::Action::Button { kind: optcg_core::ButtonKind::NoBlocker, choice: -1 }).unwrap();
        g.apply(&optcg_core::Action::Button { kind: optcg_core::ButtonKind::ResolveAttack, choice: -1 }).unwrap();
        println!("after resolve: phase {:?} actor {:?} effect {:?} opts {:?}", g.phase(), g.decision().actor, g.effect(), g.decision().options);
    }
}

mod deckout {
    use optcg_cards::testing::real_db;
    use optcg_core::actions::Action;
    use optcg_core::testing::{Scenario, uid};
    use optcg_core::{Seat, ZoneKind};

    #[test]
    fn draw2_on_one_card_deck() {
        let mut g = Scenario::new(real_db(), ["OP09-042", "OP17-039"])
            .turn(3, Seat::P0)
            .deck(Seat::P0, &["OP02-060"]).deck(Seat::P1, &["OP02-060"; 5])
            .hand(Seat::P0, &["OP13-041"])
            .don(Seat::P0, 10, 0, 0)
            .build();
        let c = uid(&g, Seat::P0, ZoneKind::Hand, "OP13-041");
        g.apply(&Action::Deploy(c)).unwrap();
        println!("outcome {:?} hand {}", g.outcome(), g.zone(Seat::P0, ZoneKind::Hand).len());
    }
}
