//! Final-review probe: after Crocodile & Mihawk's replacement is declined, does the owner order the
//! two Characters Gravity Blade puts at the bottom of their deck (CR 3-1-7, OP06-058 Q&A)?
use optcg_cards::testing::real_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Seat, ZoneKind};

#[test]
#[ignore = "final-review probe: fails today, the owner is not asked"]
fn owner_orders_after_a_declined_replacement() {
    let (p0, p1) = (Seat::P0, Seat::P1);
    let filler = ["OP02-060"; 8];
    let mut g = Scenario::new(real_db(), ["OP09-042", "OP17-039"])
        .turn(4, p1)
        .deck(p0, &filler)
        .deck(p1, &filler)
        .life(p0, &["OP02-060", "OP02-060"])
        .life(p1, &["OP02-060", "OP02-060"])
        .don(p0, 10, 0, 0)
        .don(p1, 10, 0, 0)
        .field(p0, &["ST25-003", "ST25-002", "ST25-001"])
        .hand(p0, &["EB05-026", "OP01-065"])
        .hand(p1, &["OP06-058"])
        .build();
    let tiger = uid(&g, p1, ZoneKind::Hand, "OP06-058");
    let cabaji = uid(&g, p0, ZoneKind::Characters, "ST25-002");
    let alvida = uid(&g, p0, ZoneKind::Characters, "ST25-001");
    for a in [Action::Activate { card: tiger, choice: 0 }, Action::Pick(cabaji), Action::Pick(alvida), Action::Button { kind: ButtonKind::Cancel, choice: -1 }] {
        println!("{:?} decides {:?}", g.decision().actor, g.decision().options);
        g.apply(&a).unwrap();
    }
    println!("after the decline: {:?} decides {:?}", g.decision().actor, g.decision().options);
    let asked_owner = g.decision().actor == p0
        && g.decision().options.iter().any(|o| matches!(o, Action::Button { kind: ButtonKind::FinalizeTopDeck, .. }));
    assert!(asked_owner, "the owner is not asked to order Cabaji and Alvida");
}
