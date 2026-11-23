use optcg_cards::testing::real_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";

fn base() -> Scenario {
    let deck = [FILLER; 8];
    Scenario::new(real_db(), ["OP09-042", "OP17-039"]).turn(4, P1).deck(P0, &deck).deck(P1, &deck)
        .life(P0, &[FILLER, FILLER]).life(P1, &[FILLER, FILLER]).don(P0, 10, 0, 0).don(P1, 10, 0, 0)
}
fn ids(g: &Game, s: Seat, z: ZoneKind) -> Vec<i32> { g.zone(s, z).into_iter().map(|(u, _)| u).collect() }
fn show(tag: &str, g: &Game) {
    println!("{tag}: actor {:?} phase {:?} effect {:?}\n    opts {:?}", g.decision().actor, g.phase(), g.effect().map(|e| (e.card, e.action, e.step, e.seat)), g.decision().options);
    println!("    P0 chars {:?} hand {:?} trash {:?} deck_tail {:?}", ids(g, P0, ZoneKind::Characters), ids(g, P0, ZoneKind::Hand), ids(g, P0, ZoneKind::Trash), ids(g, P0, ZoneKind::Deck).iter().rev().take(2).collect::<Vec<_>>());
}

fn blade(g: &mut Game, targets: &[i32]) {
    let tiger = uid(g, P1, ZoneKind::Hand, "OP06-058");
    g.apply(&Action::Activate { card: tiger, choice: 0 }).unwrap();
    for &t in targets { g.apply(&Action::Pick(t)).unwrap(); }
    if g.decision().options.contains(&Action::Button { kind: ButtonKind::SelectTargets, choice: 0 }) && g.decision().actor == P1 {
        g.apply(&Action::Button { kind: ButtonKind::SelectTargets, choice: 0 }).unwrap();
    }
}

#[test]
fn probe_cm_two_targets() {
    // C&M + Cabaji both Cross Guild removed together; Q&A: one trash saves both.
    let mut g = base().hand(P1, &["OP06-058"]).field(P0, &["ST25-003", "ST25-002", "ST25-001"]).hand(P0, &[FILLER; 3]).build();
    let (cm, cab) = (uid(&g, P0, ZoneKind::Characters, "ST25-001"), uid(&g, P0, ZoneKind::Characters, "ST25-002"));
    blade(&mut g, &[cm, cab]);
    show("after blade (C&M+Cabaji)", &g);
    let hand = ids(&g, P0, ZoneKind::Hand);
    g.apply(&Action::Pick(hand[0])).unwrap();
    show("after pick 1", &g);
}

#[test]
fn probe_cm_mixed_targets() {
    // C&M + filler (not Cross Guild): filler goes, C&M saved?
    let mut g = base().hand(P1, &["OP06-058"]).field(P0, &["ST25-003", "ST25-002", FILLER]).hand(P0, &[FILLER; 3]).build();
    let (cm, f) = (uid(&g, P0, ZoneKind::Characters, "ST25-002"), uid(&g, P0, ZoneKind::Characters, FILLER));
    blade(&mut g, &[cm, f]);
    show("after blade (C&M+filler)", &g);
    let hand = ids(&g, P0, ZoneKind::Hand);
    g.apply(&Action::Pick(hand[0])).unwrap();
    show("after pick", &g);
}

#[test]
fn probe_kyo_and_cm() {
    let mut g = base().hand(P1, &["OP06-058"]).field(P0, &["OP17-045", "ST25-003", "ST25-002"]).hand(P0, &[FILLER; 4]).build();
    let cab = uid(&g, P0, ZoneKind::Characters, "ST25-002");
    blade(&mut g, &[cab]);
    show("kyo+cm: after blade(Cabaji)", &g);
    // choose order
    let first = g.decision().options[0];
    g.apply(&first).unwrap();
    show("kyo+cm: after first order pick", &g);
}

#[test]
fn probe_one_hand_card_cm_and_kyo() {
    let mut g = base().hand(P1, &["OP06-058"]).field(P0, &["OP17-045", "ST25-003", "ST25-002"]).hand(P0, &[FILLER]).build();
    let cab = uid(&g, P0, ZoneKind::Characters, "ST25-002");
    blade(&mut g, &[cab]);
    show("1 hand card: after blade", &g);
}

#[test]
fn probe_decline_then_second() {
    let mut g = base().hand(P1, &["OP06-058", "OP06-058"]).field(P0, &["ST25-003", "ST25-002", "OP16-051"]).hand(P0, &[FILLER; 3]).build();
    let tigers = ids(&g, P1, ZoneKind::Hand);
    let cab = uid(&g, P0, ZoneKind::Characters, "ST25-002");
    g.apply(&Action::Activate { card: tigers[0], choice: 0 }).unwrap();
    g.apply(&Action::Pick(cab)).unwrap();
    g.apply(&Action::Button { kind: ButtonKind::SelectTargets, choice: 0 }).unwrap();
    show("decline: prompt", &g);
    g.apply(&Action::Button { kind: ButtonKind::Cancel, choice: -1 }).unwrap();
    show("decline: after cancel", &g);
    g.apply(&Action::EndTurn).unwrap();
    show("p0 turn", &g);
    return;
    let mohji = uid(&g, P0, ZoneKind::Characters, "OP16-051");
    g.apply(&Action::Activate { card: tigers[1], choice: 0 }).unwrap();
    g.apply(&Action::Pick(mohji)).unwrap();
    g.apply(&Action::Button { kind: ButtonKind::SelectTargets, choice: 0 }).unwrap();
    show("second removal: prompt?", &g);
}

#[test]
fn probe_kyo_and_cm_orders() {
    for second in [0usize, 1] {
        let mut g = base().hand(P1, &["OP06-058"]).field(P0, &["OP17-045", "ST25-003", "ST25-002"]).hand(P0, &[FILLER; 4]).build();
        let cab = uid(&g, P0, ZoneKind::Characters, "ST25-002");
        blade(&mut g, &[cab]);
        let o = g.decision().options[second];
        g.apply(&o).unwrap();
        let eff = g.effect().map(|e| e.card);
        let hand = ids(&g, P0, ZoneKind::Hand);
        let need = if eff == Some(uid(&g, P0, ZoneKind::Characters, "OP17-045")) { 2 } else { 1 };
        for h in hand.iter().take(need) { g.apply(&Action::Pick(*h)).unwrap(); }
        show(&format!("order {second} (first effect card {eff:?}) after paying"), &g);
    }
}

#[test]
fn probe_john_and_kidd() {
    let mut g = Scenario::new(real_db(), ["OP17-039", "OP09-042"]).turn(4, P1)
        .deck(P0, &[FILLER; 8]).deck(P1, &[FILLER; 8]).life(P0, &[FILLER; 2]).life(P1, &[FILLER; 2]).don(P0, 10, 0, 0).don(P1, 10, 0, 0)
        .rested_field(P0, &["OP17-044", "P-067"]).field(P1, &["OP17-048"]).build();
    let atk = uid(&g, P1, ZoneKind::Characters, "OP17-048");
    // Shiki is sick (rush chars) so use leader
    let l1 = ids(&g, P1, ZoneKind::Leader)[0];
    let _ = atk;
    g.apply(&Action::Attack(l1)).unwrap();
    show("john+kidd lock", &g);
}

#[test]
fn probe_moria_own_effect_no_leader_type() {
    let mut g = Scenario::new(real_db(), ["OP09-042", "OP17-039"]).turn(4, P0)
        .deck(P0, &[FILLER; 8]).deck(P1, &[FILLER; 8]).life(P0, &[FILLER; 2]).life(P1, &[FILLER; 2]).don(P0, 10, 0, 0).don(P1, 10, 0, 0)
        .hand(P0, &["OP17-046", FILLER, FILLER]).field(P0, &["OP07-042", FILLER]).build();
    let glo = uid(&g, P0, ZoneKind::Hand, "OP17-046");
    let moria = uid(&g, P0, ZoneKind::Characters, "OP07-042");
    g.apply(&Action::Deploy(glo)).unwrap();
    g.apply(&Action::Pick(moria)).unwrap();
    show("moria own-effect bottom, non-Warlord leader", &g);
}

#[test]
fn probe_shiryu_targets_own() {
    let mut g = Scenario::new(real_db(), ["OP09-042", "OP17-039"]).turn(4, P0)
        .deck(P0, &[FILLER; 8]).deck(P1, &[FILLER; 8]).life(P0, &[FILLER; 2]).life(P1, &[FILLER; 2]).don(P0, 10, 0, 0).don(P1, 10, 0, 0)
        .hand(P0, &["OP14-048"]).field(P0, &[FILLER]).field(P1, &[FILLER]).build();
    let sh = uid(&g, P0, ZoneKind::Hand, "OP14-048");
    g.apply(&Action::Deploy(sh)).unwrap();
    show("shiryu On Play targets", &g);
}

#[test]
fn probe_borsalino_deploy_cost() {
    let mut g = Scenario::new(real_db(), ["OP09-042", "OP17-039"]).turn(3, P0)
        .deck(P0, &[FILLER; 8]).deck(P1, &[FILLER; 8]).life(P0, &[FILLER; 2]).life(P1, &[FILLER; 2]).don(P0, 10, 0, 0).don(P1, 10, 0, 0)
        .hand(P0, &["OP09-048", "ST33-004"]).build();
    let m = uid(&g, P0, ZoneKind::Hand, "OP09-048");
    let b = uid(&g, P0, ZoneKind::Hand, "ST33-004");
    g.apply(&Action::Deploy(m)).unwrap();
    let drawn = *ids(&g, P0, ZoneKind::Hand).last().unwrap();
    g.apply(&Action::Pick(drawn)).unwrap();
    println!("DON active after Mihawk {} ; borsalino cost {} offered {}", g.don(P0).active, g.cost(b), g.decision().options.contains(&Action::Deploy(b)));
    g.apply(&Action::Deploy(b)).unwrap();
    println!("DON active after Borsalino {}", g.don(P0).active);
}
