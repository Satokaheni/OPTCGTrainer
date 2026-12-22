//! Repairs after the 1,200 recorded games of 2026-12-20 (recording repairs, round 1). Sim lines are
//! 1.46b `GameplayLogicScript.cs`.

use optcg_cards::testing::set_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
/// Mohji, a vanilla cost-1 Character with 3000 power.
const FILLER: &str = "OP02-060";

fn button(kind: ButtonKind) -> Action {
    Action::Button { kind, choice: 0 }
}

fn act(g: &mut Game, a: Action) {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
    for o in &g.decision().options {
        assert!(g.why_not(o).is_none(), "offered {o:?} is accepted");
    }
}

/// `PopulateV3Choice` 33036: a step that picks only the opponent's Stage shows `SelectEnemyStage`
/// (OP07-017 Dragon Breath's second target, OP14-088's [On K.O.]).
#[test]
fn an_enemy_stage_step_shows_the_select_enemy_stage_button() {
    let mut g = Scenario::new(set_db("1.46b"), ["OP02-001", "OP17-039"])
        .turn(3, P0)
        .hand(P0, &["OP07-017"])
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .field(P1, &[FILLER, "EB01-011"])
        .don(P0, 10, 0, 0)
        .build();
    let event = uid(&g, P0, ZoneKind::Hand, "OP07-017");
    let theirs = uid(&g, P1, ZoneKind::Characters, FILLER);
    let stage = uid(&g, P1, ZoneKind::Stage, "EB01-011");
    act(&mut g, Action::Activate { card: event, choice: 0 });
    assert_eq!(g.decision().options, [button(ButtonKind::SelectEnemyCharacters), Action::Pick(theirs)]);
    act(&mut g, Action::Pick(theirs));
    assert_eq!(g.decision().options, [button(ButtonKind::SelectEnemyStage), Action::Pick(stage)]);
    act(&mut g, Action::Pick(stage));
    assert!(g.zone(P1, ZoneKind::Stage).is_empty(), "the Stage is K.O.'d");
}

/// Speed Jil, a Whitebeard Pirates Character whose [On Play] reveals the top card and asks top or
/// bottom. Step 1, "gains [Rush]" on itself, runs only when the revealed card is a {Whitebeard
/// Pirates} type card (`TopDeckHasCategory`).
fn jil_asks_top_or_bottom(top: &str) -> Game {
    let mut g = Scenario::new(set_db("1.46b"), ["OP09-042", "OP17-039"])
        .turn(3, P0)
        .hand(P0, &["OP08-049"])
        .deck(P0, &[top; 8])
        .deck(P1, &[FILLER; 8])
        .don(P0, 10, 0, 0)
        .build();
    let jil = uid(&g, P0, ZoneKind::Hand, "OP08-049");
    act(&mut g, Action::Deploy(jil));
    assert!(
        g.decision().options.iter().any(|a| matches!(a, Action::Button { kind: ButtonKind::V3Choice, .. })),
        "{:?}",
        g.decision().options
    );
    g
}

/// `RemainingTargetsToSelect` 31959 adds the card itself to an `AutoSelf` step only once the step
/// is shown, and a step whose condition fails is never shown: the recorded table has no targets
/// (12 recorded games of OP08-049 with a top card of another type).
#[test]
fn a_step_that_does_not_run_chooses_no_target() {
    let g = jil_asks_top_or_bottom(FILLER);
    assert_eq!(g.effect().expect("the effect").targets, Vec::<Uid>::new());
}

#[test]
fn a_step_that_runs_chooses_the_card_itself() {
    let g = jil_asks_top_or_bottom("OP08-049");
    let jil = uid(&g, P0, ZoneKind::Characters, "OP08-049");
    assert_eq!(g.effect().expect("the effect").targets, vec![jil]);
}
