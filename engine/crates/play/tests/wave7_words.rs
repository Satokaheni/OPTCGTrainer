//! The words the board uses for the wave 7 effects: the buttons of the choices that trash the opponent's Life, the
//! DON!! that Sanji lets the player return one by one, the [Blocker] a card can't activate, the power a gift gives until
//! the end of its owner's turn, the filters of the new targets, and the Cancel that ends an effect where it stands.

use optcg_cards::testing::set_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, ZoneKind};
use optcg_play::board::build_board;
use optcg_play::options::my_options;

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const BUGGY: &str = "OP09-042";
const ROCKS: &str = "OP17-039";

fn scene(leaders: [&str; 2]) -> Scenario {
    let deck = [FILLER; 8];
    Scenario::new(set_db("1.46b"), leaders)
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &["OP02-061", "OP02-062", "OP02-063"])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

fn labels(g: &Game, seat: Seat) -> Vec<String> {
    my_options(g, seat).into_iter().map(|o| o.label).collect()
}

fn line(g: &Game, seat: Seat) -> Option<String> {
    build_board(g, seat, false).step.map(|s| s.text)
}

fn act(g: &mut Game, a: Action) {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
}

/// ST04-001 Kaido: "DON!! -7: Trash up to 1 of your opponent's Life cards." The two buttons of the choice say whose Life
/// cards, where the key `Choice.Trash1Life` of the cards that trash one's own says "your".
#[test]
fn the_buttons_of_st04_001_say_the_opponents_life_cards() {
    let mut g = scene(["ST04-001", BUGGY]).build();
    let lead = uid(&g, P0, ZoneKind::Leader, "ST04-001");
    act(&mut g, Action::Activate { card: lead, choice: 0 });
    for _ in 0..7 {
        let pick = g.decision().options.iter().copied().find(|a| matches!(a, Action::PickDon(_))).expect("a DON!! to return");
        act(&mut g, pick);
    }
    let all = labels(&g, P0);
    assert!(all.iter().any(|l| l == "Trash 1 card from the top of your opponent's Life cards"), "{all:?}");
    assert!(all.iter().any(|l| l == "Don't trash a Life card"), "{all:?}");
    assert!(!all.iter().any(|l| l.contains("Choice.")), "no key on the screen: {all:?}");
}

/// OP09-065 Sanji: after the first DON!! the player returns as many more as they like and ends it with the button.
#[test]
fn the_step_of_op09_065_says_the_player_may_return_more_don_and_ends_with_done() {
    let mut g = scene([ROCKS, BUGGY]).hand(P0, &["OP09-065"]).field(P1, &[FILLER]).build();
    let sanji = uid(&g, P0, ZoneKind::Hand, "OP09-065");
    act(&mut g, Action::Deploy(sanji));
    act(&mut g, Action::Button { kind: ButtonKind::UseV3OnPlay, choice: -1 });
    let first = g.decision().options.iter().copied().find(|a| matches!(a, Action::PickDon(_))).expect("a DON!!");
    act(&mut g, first);
    let text = line(&g, P0).expect("a line");
    assert!(text.contains("as many more DON!! as you like"), "{text}");
    assert!(labels(&g, P0).iter().any(|l| l.starts_with("Return ")), "{:?}", labels(&g, P0));
}

/// OP16-063 Kuzan: "Up to 1 of your opponent's Characters cannot activate [Blocker] during this turn."
#[test]
fn the_step_of_op16_063_says_a_blocker_cannot_be_activated() {
    let mut g = scene([ROCKS, BUGGY]).field(P0, &["OP16-063"]).field(P1, &[FILLER]).build();
    let kuzan = uid(&g, P0, ZoneKind::Characters, "OP16-063");
    act(&mut g, Action::Activate { card: kuzan, choice: 1 });
    let pick = g.decision().options.iter().copied().find(|a| matches!(a, Action::PickDon(_))).expect("a DON!!");
    act(&mut g, pick);
    let text = line(&g, P0).expect("a line");
    assert!(text.contains("activating [Blocker]"), "{text}");
    assert!(labels(&g, P0).iter().any(|l| l.starts_with("Stop Mohji from activating [Blocker]")), "{:?}", labels(&g, P0));
}

/// EB05-001 Bonney: "-1000 power until the end of your opponent's next End Phase" is a gift to the end of its owner's turn.
#[test]
fn the_buttons_of_eb05_001_say_until_the_end_of_the_owners_next_turn() {
    let mut g = scene([ROCKS, BUGGY]).field(P0, &["EB05-001"]).field(P1, &["EB01-002"]).build();
    let bonney = uid(&g, P0, ZoneKind::Characters, "EB05-001");
    act(&mut g, Action::Activate { card: bonney, choice: 1 });
    let all = labels(&g, P0);
    assert!(all.iter().any(|l| l == "Give Izo −1000 power until the end of its owner's next turn"), "{all:?}");
}

/// OP06-103 Kawamatsu ("with 0 power") and OP11-006 Zephyr ("the <Special> attribute") say their filters.
#[test]
fn the_questions_of_the_new_filters_say_them() {
    let mut g = scene([ROCKS, BUGGY]).field(P0, &["OP06-103", "OP02-060"]).hand(P0, &[FILLER, FILLER]).build();
    let kawamatsu = uid(&g, P0, ZoneKind::Characters, "OP06-103");
    act(&mut g, Action::Attack(kawamatsu));
    let leader = uid(&g, P1, ZoneKind::Leader, BUGGY);
    act(&mut g, Action::Pick(leader));
    for h in g.zone(P0, ZoneKind::Hand).into_iter().map(|(u, _)| u).collect::<Vec<_>>() {
        act(&mut g, Action::Pick(h));
    }
    let text = line(&g, P0).expect("a line");
    assert!(text.contains("0 power"), "{text}");

    let mut g = scene([ROCKS, BUGGY]).field(P0, &["OP11-006"]).field(P1, &["OP08-106"]).build();
    let zephyr = uid(&g, P0, ZoneKind::Characters, "OP11-006");
    act(&mut g, Action::AttachDon(zephyr));
    act(&mut g, Action::Attack(zephyr));
    let leader = uid(&g, P1, ZoneKind::Leader, BUGGY);
    act(&mut g, Action::Pick(leader));
    let text = line(&g, P0).expect("a line");
    assert!(text.contains("<Special> attribute"), "{text}");
}

/// EB05-033 Robin: after the cards are drawn and trashed, the choice of how many DON!! to add can be left with Cancel,
/// which reads "Stop here" and not "Don't use it": what was done stays done.
#[test]
fn the_cancel_of_eb05_033_after_the_draw_says_stop_here() {
    let mut g = scene(["EB02-010", BUGGY]).hand(P0, &["EB05-033"]).don(P0, 2, 0, 8).build();
    let robin = uid(&g, P0, ZoneKind::Hand, "EB05-033");
    act(&mut g, Action::Deploy(robin));
    for _ in 0..2 {
        let pick = g.decision().options.iter().copied().find(|a| matches!(a, Action::Pick(_))).expect("a hand card to trash");
        act(&mut g, pick);
    }
    let all = labels(&g, P0);
    assert!(all.iter().any(|l| l == "Stop here"), "{all:?}");
    assert!(!all.iter().any(|l| l == "Don't use it"), "{all:?}");
}

/// Words follow the print (final6's items 2 to 4): Kalgara OP08-098 asks for "{Shandian Warrior} type Character card from
/// your hand with a cost equal to or less than the number of DON!! cards on your field" (the cost bound and the printed
/// name of the type, where the sim's list says {Shandora Warrior}); Kumacy OP14-102's [Trigger] plays the card "rested".
#[test]
fn the_questions_follow_the_print_for_the_cost_bound_the_type_name_and_rested() {
    let mut g = scene(["OP08-098", BUGGY]).hand(P0, &["OP06-111"]).build();
    let lead = uid(&g, P0, ZoneKind::Leader, "OP08-098");
    act(&mut g, Action::AttachDon(lead));
    act(&mut g, Action::Attack(lead));
    let target = uid(&g, P1, ZoneKind::Leader, BUGGY);
    act(&mut g, Action::Pick(target));
    let text = line(&g, P0).expect("a line");
    assert!(text.contains("{Shandian Warrior}"), "{text}");
    assert!(text.contains("equal to or less than the number of DON!! cards on your field"), "{text}");
    assert!(!text.contains("Shandora"), "{text}");

    let mut g = scene([ROCKS, BUGGY]).turn(3, P1).life(P0, &["OP14-102", FILLER]).trash(P0, &["OP15-090"]).build();
    let (attacker, target) = (uid(&g, P1, ZoneKind::Leader, BUGGY), uid(&g, P0, ZoneKind::Leader, ROCKS));
    act(&mut g, Action::Attack(attacker));
    act(&mut g, Action::Pick(target));
    act(&mut g, Action::Button { kind: ButtonKind::NoBlocker, choice: -1 });
    act(&mut g, Action::Button { kind: ButtonKind::ResolveAttack, choice: -1 });
    act(&mut g, Action::Button { kind: ButtonKind::Trigger, choice: -1 });
    let all = line(&g, P0).unwrap_or_default();
    assert!(all.contains("rested") || labels(&g, P0).iter().any(|l| l.ends_with(" rested")), "{all} {:?}", labels(&g, P0));
}

/// OP11-022 Shirahoshi: "Play up to 1 {Neptunian} type Character card or [Megalo] with a cost equal to or less than the
/// number of DON!! cards on your field from your hand": the name comes before the bound, as the print has it.
#[test]
fn the_question_of_op11_022_puts_the_name_before_the_bound() {
    let mut g = scene(["OP11-022", BUGGY]).hand(P0, &[FILLER]).build();
    let lead = uid(&g, P0, ZoneKind::Leader, "OP11-022");
    act(&mut g, Action::Activate { card: lead, choice: 1 });
    let text = line(&g, P0).expect("a line");
    assert!(text.contains("Character card or [Megalo] with a cost equal to or less than the number of DON!! cards on your field"), "{text}");
}

/// EB05-033 Robin adds 4 DON!! rested: the button says "rest them" because her step rests them (EB05-031 adds active ones).
#[test]
fn the_max_don_button_says_what_the_step_does_with_the_don() {
    let mut g = scene(["EB02-010", BUGGY]).hand(P0, &["EB05-033"]).don(P0, 2, 0, 8).build();
    let robin = uid(&g, P0, ZoneKind::Hand, "EB05-033");
    act(&mut g, Action::Deploy(robin));
    for _ in 0..2 {
        let pick = g.decision().options.iter().copied().find(|a| matches!(a, Action::Pick(_))).expect("a hand card to trash");
        act(&mut g, pick);
    }
    assert!(labels(&g, P0).iter().any(|l| l == "Add 4 DON!! and rest them"), "{:?}", labels(&g, P0));
}

/// A card like EB05-031 that adds its 4 DON!! active: the same key reads "set them active" there.
#[test]
fn the_max_don_button_says_active_where_the_step_adds_them_active() {
    let card = serde_json::json!({ "cardType": 1, "characterName": "Active Don", "cardCost": 1, "cardPower": 1000, "actionV3s": [
        { "proc": { "OnPlay": true }, "steps": [
            { "details": { "NoCancel": true }, "target": [], "effect": { "Choices": [{ "ButtonText": "Choice.MaxDon", "JumpToStep": 1 }] } },
            { "details": {}, "target": [], "effect": { "GainActiveDon": 4 } }] }
    ] });
    let leaders = ["L1", "L2"].map(|id| format!("{id}\t{}\n", serde_json::json!({ "cardDefinition": { "cardType": 0, "characterName": id, "cardLife": 5, "cardPower": 5000 } })));
    let db = optcg_cards::testing::test_db(&format!("{}{}AD\t{}\n", leaders[0], leaders[1], serde_json::json!({ "cardDefinition": card })));
    let mut g = Scenario::new(db, ["L1", "L2"]).turn(3, P0).deck(P0, &["AD"; 8]).deck(P1, &["AD"; 8]).life(P0, &["AD"; 3]).life(P1, &["AD"; 3]).hand(P0, &["AD"]).don(P0, 5, 0, 5).don(P1, 10, 0, 0).build();
    let ad = uid(&g, P0, ZoneKind::Hand, "AD");
    act(&mut g, Action::Deploy(ad));
    assert!(labels(&g, P0).iter().any(|l| l == "Add 4 DON!! and set them active"), "{:?}", labels(&g, P0));
}
