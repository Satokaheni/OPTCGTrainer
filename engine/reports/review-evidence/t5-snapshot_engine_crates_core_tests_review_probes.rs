use optcg_core::actions::{Action, ButtonKind};
use optcg_core::phase::Phase;
use optcg_core::testing::{Scenario, uid, vanilla_db};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;

fn button(kind: ButtonKind) -> Action {
    Action::Button { kind, choice: -1 }
}

fn act(g: &mut Game, a: Action) {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?}: {e}"));
}

fn given(g: &Game, seat: Seat) -> u8 {
    [ZoneKind::Leader, ZoneKind::Characters]
        .iter()
        .flat_map(|&z| g.zone(seat, z))
        .map(|(u, _)| g.card(u).don)
        .sum()
}

fn total_don(g: &Game, seat: Seat) -> u8 {
    let d = g.don(seat);
    d.deck + d.active + d.rested + given(g, seat)
}

fn leader(g: &Game, s: Seat) -> Uid {
    g.zone(s, ZoneKind::Leader)[0].0
}

#[test]
fn probe_ko_of_a_defender_with_don_returns_it() {
    let mut g = Scenario::new(vanilla_db(), ["L1", "L2"])
        .turn(3, P1)
        .deck(P0, &["C1", "C1", "C1"])
        .deck(P1, &["C1", "C1", "C1"])
        .life(P0, &["C1", "C1"])
        .field(P1, &["C2"])
        .don(P1, 2, 0, 8)
        .build();
    let c2 = uid(&g, P1, ZoneKind::Characters, "C2");
    act(&mut g, Action::AttachDon(c2));
    act(&mut g, Action::AttachDon(c2));
    act(&mut g, Action::Attack(c2));
    let l = leader(&g, P0);
    act(&mut g, Action::Pick(l));
    act(&mut g, button(ButtonKind::NoBlocker));
    act(&mut g, button(ButtonKind::ResolveAttack));
    act(&mut g, Action::EndTurn);
    assert_eq!(g.card(c2).don, 2, "still given on P0's turn");
    assert!(g.card(c2).rested);
    assert_eq!(g.power(c2), 3000, "no DON!! power on the other turn");
    let l = leader(&g, P0);
    act(&mut g, Action::Attack(l));
    act(&mut g, Action::Pick(c2));
    act(&mut g, button(ButtonKind::NoBlocker));
    act(&mut g, button(ButtonKind::ResolveAttack));
    assert_eq!(g.zone(P1, ZoneKind::Trash).last().map(|x| x.0), Some(c2));
    assert_eq!(g.don(P1).rested, 2);
    assert_eq!(total_don(&g, P1), 10);
    assert_eq!(total_don(&g, P0), 10);
}

#[test]
fn probe_deploy_swap_returns_the_trashed_characters_don() {
    let mut g = Scenario::new(vanilla_db(), ["L1", "L2"])
        .turn(3, P0)
        .deck(P0, &["C1", "C1", "C1"])
        .deck(P1, &["C1", "C1", "C1"])
        .hand(P0, &["C1"])
        .field(P0, &["C2", "C3", "C4", "C5", "C6"])
        .don(P0, 3, 0, 7)
        .build();
    let c4 = uid(&g, P0, ZoneKind::Characters, "C4");
    act(&mut g, Action::AttachDon(c4));
    act(&mut g, Action::AttachDon(c4));
    let c1 = uid(&g, P0, ZoneKind::Hand, "C1");
    act(&mut g, Action::Deploy(c1));
    assert_eq!(g.decision().phase, Phase::DeploySwap);
    act(&mut g, Action::Pick(c4));
    assert_eq!(g.card(c4).don, 0);
    assert_eq!(g.don(P0).rested, 3, "1 paid + 2 returned");
    assert_eq!(total_don(&g, P0), 10);
}

/// In the attacker's copy at the Trigger prompt, is the re-dealt top Life card always a card
/// with a [Trigger]? The real phase says it is.
#[test]
fn probe_attacker_copy_at_trigger_prompt_keeps_a_trigger_card_on_top() {
    let mut g = Scenario::new(vanilla_db(), ["L1", "L2"])
        .turn(3, P0)
        .deck(P0, &["C1", "C1", "C1"])
        .deck(P1, &["C1", "C2", "C3"])
        .hand(P1, &["C4", "C5"])
        .life(P1, &["T1", "C1", "C2"])
        .build();
    let l = leader(&g, P0);
    act(&mut g, Action::Attack(l));
    let l = leader(&g, P1);
    act(&mut g, Action::Pick(l));
    act(&mut g, button(ButtonKind::NoBlocker));
    act(&mut g, button(ButtonKind::ResolveAttack));
    assert_eq!(g.phase(), Phase::LifeTrigger);
    let trig = button(ButtonKind::Trigger);
    assert!(g.decision().options.contains(&trig));
    let mut missing = 0;
    let mut refused = 0;
    for seed in 0..200u64 {
        let mut c = g.seat_copy(P0, 0xABCDEF ^ seed);
        assert_eq!(c.phase(), Phase::LifeTrigger);
        if !c.decision().options.contains(&trig) {
            missing += 1;
            if c.apply(&trig).is_err() {
                refused += 1;
            }
        }
    }
    println!("attacker copies without a Trigger option: {missing}/200, Trigger refused in {refused}");
    assert_eq!(missing, 0, "{missing}/200 attacker copies offer no Trigger at a Trigger prompt");
}
