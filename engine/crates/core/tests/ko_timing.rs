//! An effect's K.O. happens at its own step (Zach, 2026-12-24). As an instruction, "K.O." puts the Character in its
//! owner's trash (CR 10-2-1-2), text is carried out in order (CR 2-8-3, 1-3-7) and a one-shot effect acts when it is
//! resolved (CR 8-1-4-1), so the card is in the trash before the effect's next step. Its [On K.O.] still waits for the
//! whole effect (CR 8-6-3; Q&A ST38-001, ST38-007). A "would be K.O.'d ... instead" replacement for a card of the step is
//! chosen first, and only then do the step's other K.O.s happen (Q&A OP11-001 Koby; CR 8-1-3-4-4-1).

use std::sync::Arc;

use optcg_cards::CardDb;
use optcg_cards::testing::{set_db, test_db};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Action, ButtonKind, Event, Game, Seat, Uid, ZoneKind};
use serde_json::{Value, json};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;

fn act(g: &mut Game, a: Action) -> Vec<Event> {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}"))
}

fn ids(g: &Game, seat: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone(seat, z).into_iter().map(|(u, _)| u).collect()
}

fn not_cancel(o: &[Action]) -> Action {
    o.iter().copied().find(|a| !matches!(a, Action::Button { kind: ButtonKind::Cancel, .. })).unwrap_or(o[0])
}

/// On Play: "K.O. up to 1 of your opponent's Characters. Then, rest up to 1 of your opponent's Characters."
fn ko_then_rest_db() -> Arc<CardDb> {
    let step = |details: Value, effect: Value| {
        json!({ "details": details, "target": [{ "TargetCount": 1, "DeployedCharacter": true, "EnemyOnly": true }], "effect": effect })
    };
    let character = |name: &str, actions: Value| {
        json!({ "cardDefinition": { "cardType": 1, "characterName": name, "cardCost": 1, "cardPower": 3000, "actionV3s": actions } })
    };
    let lines = [
        ("L1", json!({ "cardDefinition": { "cardType": 0, "characterName": "Leader One", "cardLife": 5, "cardPower": 5000 } })),
        ("L2", json!({ "cardDefinition": { "cardType": 0, "characterName": "Leader Two", "cardLife": 5, "cardPower": 5000 } })),
        ("C1", character("Plain", json!([]))),
        (
            "KOTHEN",
            character(
                "Ko Then",
                json!([{ "proc": { "OnPlay": true }, "steps": [
                    step(json!({ "NoCancel": true }), json!({ "KOCard": true })),
                    step(json!({}), json!({ "Rest": true }))
                ] }]),
            ),
        ),
    ];
    test_db(&lines.iter().map(|(id, def)| format!("{id}\t{def}\n")).collect::<String>())
}

/// The step after the K.O. chooses from the opponent's Characters: the one just K.O.'d is in the trash and is not
/// among them.
#[test]
fn a_later_step_can_no_longer_choose_the_character_the_k_o_step_took() {
    let db = ko_then_rest_db();
    let mut g = Scenario::new(db.clone(), ["L1", "L2"])
        .don(P0, 5, 0, 5)
        .deck(P0, &["C1"; 6])
        .deck(P1, &["C1"; 6])
        .hand(P0, &["KOTHEN"])
        .field(P1, &["C1", "C1"])
        .build();
    let card = uid(&g, P0, ZoneKind::Hand, "KOTHEN");
    act(&mut g, Action::Deploy(card));
    let [a, b] = ids(&g, P1, ZoneKind::Characters)[..] else { panic!("two Characters") };
    act(&mut g, Action::Pick(a));
    for _ in 0..6 {
        if g.effect().is_none_or(|e| e.step >= 1) {
            break;
        }
        let o = g.decision().options.clone();
        act(&mut g, not_cancel(&o));
    }
    assert_eq!(g.effect().map(|e| e.step), Some(1), "the effect waits at its second step");
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&a), "the K.O.'d Character is in the trash at the next step");
    let o = &g.decision().options;
    assert!(o.contains(&Action::Pick(b)), "the other Character can be rested: {o:?}");
    assert!(!o.contains(&Action::Pick(a)), "the K.O.'d one can't: {o:?}");
}

const FILLER: &str = "OP02-060";
const KAIDO: &str = "OP08-119";
const LIFE: &str = "OP05-087";

/// The Characters on the field and the trash of each seat, at a moment of the game.
#[derive(Debug, PartialEq)]
struct Board {
    field: [Vec<Uid>; 2],
    trash: [Vec<Uid>; 2],
}

fn board(g: &Game) -> Board {
    Board {
        field: [P0, P1].map(|s| ids(g, s, ZoneKind::Characters)),
        trash: [P0, P1].map(|s| ids(g, s, ZoneKind::Trash)),
    }
}

/// P0's OP08-119 Kaido & Linlin attacks P1's Leader and uses "DON!! -10: K.O. all Characters other than this Character.
/// Then, add up to 1 card from the top of your deck to the top of your Life cards and trash up to 1 card from the top of
/// your opponent's Life cards." Every question is answered with `pick`, else its first option that is no Cancel.
/// Returns the board at the first decision with Kaido's effect at step 2 or later, and the game when no effect is left.
fn kaido(scenario: Scenario, mut pick: impl FnMut(&Game) -> Option<Action>) -> (Option<Board>, Game) {
    let mut g = scenario.build();
    let k = uid(&g, P0, ZoneKind::Characters, KAIDO);
    act(&mut g, Action::Attack(k));
    let leader = ids(&g, P1, ZoneKind::Leader)[0];
    act(&mut g, Action::Pick(leader));
    let mut at_step_2 = None;
    for _ in 0..80 {
        if at_step_2.is_none() && g.effect().is_some_and(|e| e.card == k && e.step >= 2) {
            at_step_2 = Some(board(&g));
        }
        let o = g.decision().options.clone();
        if g.effect().is_none() && o.contains(&Action::EndTurn) {
            break;
        }
        let a = pick(&g).unwrap_or_else(|| {
            o.iter()
                .copied()
                .find(|a| matches!(a, Action::Button { kind: ButtonKind::NoBlocker | ButtonKind::ResolveAttack, .. }))
                .unwrap_or_else(|| not_cancel(&o))
        });
        act(&mut g, a);
    }
    (at_step_2, g)
}

fn kaido_scenario(p1_leader: &str, p0_field: &[&str], p1_field: &[&str]) -> Scenario {
    let deck = [FILLER; 12];
    let mut field0 = vec![KAIDO];
    field0.extend_from_slice(p0_field);
    Scenario::new(set_db("1.46b"), ["OP17-039", p1_leader])
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[LIFE, LIFE, LIFE])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .turn(3, P0)
        .field(P0, &field0)
        .field(P1, p1_field)
}

/// OP08-119 Kaido & Linlin: at step 2 every other Character of both seats is already in its owner's trash.
#[test]
fn kaido_and_linlin_has_every_other_character_in_the_trash_at_step_2() {
    let s = kaido_scenario("OP09-042", &[FILLER], &[FILLER, NAVY]);
    let before = board(&s.clone().build());
    let (at_step_2, _) = kaido(s, |_| None);
    let at = at_step_2.expect("Kaido's effect reached step 2 with a question");
    let k = before.field[0][0];
    assert_eq!(at.field, [vec![k], vec![]], "only Kaido is left on the field");
    for (seat, others) in [(0, &before.field[0][1..]), (1, &before.field[1][..])] {
        assert!(others.iter().all(|u| at.trash[seat].contains(u)), "seat {seat}'s Characters are in its trash: {at:?}");
    }
}

/// Q&A ST38-001 and ST38-007: Mr.0's [Activate: Main] "You may K.O. 1 of your Characters with a type including "Baroque
/// Works" and a base cost of 3 or more: Draw 1 card" K.O.s Drophy, then draws, and only then does Drophy's [On K.O.] "If
/// you have 4 or less cards in your hand, draw 1 card" look: with 4 cards before, the hand holds 5 and nothing more is
/// drawn.
#[test]
fn mr_0_k_os_then_draws_and_drophys_on_k_o_sees_five_cards() {
    let mut g = Scenario::new(set_db("1.46b"), ["ST38-001", "OP09-042"])
        .deck(P0, &[FILLER; 12])
        .deck(P1, &[FILLER; 12])
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .turn(3, P0)
        .hand(P0, &[FILLER; 4])
        .field(P0, &["ST38-007"])
        .build();
    let (leader, drophy) = (ids(&g, P0, ZoneKind::Leader)[0], uid(&g, P0, ZoneKind::Characters, "ST38-007"));
    let mut ev = act(&mut g, Action::Activate { card: leader, choice: 1 });
    for _ in 0..12 {
        if g.effect().is_none() && g.decision().options.contains(&Action::EndTurn) {
            break;
        }
        let o = g.decision().options.clone();
        let a = if o.contains(&Action::Pick(drophy)) { Action::Pick(drophy) } else { not_cancel(&o) };
        ev.extend(act(&mut g, a));
    }
    let ko = ev.iter().position(|e| *e == Event::KOd { uid: drophy }).expect("Drophy was K.O.'d");
    let drew: Vec<usize> = ev.iter().enumerate().filter(|(_, e)| matches!(e, Event::Drew { seat: P0, .. })).map(|(i, _)| i).collect();
    assert_eq!(drew.len(), 1, "one card drawn, by Mr.0: {ev:?}");
    assert!(ko < drew[0], "first the K.O., then the draw: {ev:?}");
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 5, "Drophy's [On K.O.] saw 5 cards and drew none");
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&drophy));
}

const KOBY: &str = "OP11-001";
const NAVY: &str = "OP02-094";

/// Q&A OP11-001 Koby: one step K.O.s two of P1's Characters, a {Navy} one that Koby's "place 3 cards from your trash at
/// the bottom of your deck instead" covers (3 cards in the trash: it can be paid) and Mohji, which nothing covers.
/// Nothing moves until the replacement is done: Mohji is on the field while Koby is asked, and not among the trash cards
/// Koby may place. Then Mohji is K.O.'d, before Kaido's next step.
#[test]
fn every_replacement_of_the_step_comes_first_then_the_steps_other_k_os() {
    let s = kaido_scenario(KOBY, &[], &[NAVY, FILLER]).trash(P1, &[FILLER, FILLER, FILLER]);
    let probe = s.clone().build();
    let (navy, mohji) = (uid(&probe, P1, ZoneKind::Characters, NAVY), uid(&probe, P1, ZoneKind::Characters, FILLER));
    let k = uid(&probe, P0, ZoneKind::Characters, KAIDO);
    let (mut asked, mut picks_seen) = (false, Vec::new());
    let (at_step_2, g) = kaido(s, |g| {
        let e = g.effect()?;
        if e.card == k {
            return None;
        }
        asked = true;
        assert!(ids(g, P1, ZoneKind::Characters).contains(&mohji), "Mohji is still on the field while Koby's replacement runs");
        let o = &g.decision().options;
        picks_seen.extend(o.iter().filter_map(|a| if let Action::Pick(u) = a { Some(*u) } else { None }));
        o.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay, .. }))
    });
    assert!(asked, "Koby's replacement was offered");
    assert!(!picks_seen.contains(&mohji), "Mohji is not a trash card Koby can place: {picks_seen:?}");
    let at = at_step_2.expect("Kaido's effect reached step 2 with a question");
    assert_eq!(at.field[1], vec![navy], "the {{Navy}} Character was saved");
    assert!(at.trash[1].contains(&mohji), "Mohji is in the trash at Kaido's step 2: {at:?}");
    assert!(ids(&g, P1, ZoneKind::Characters).contains(&navy));
}

/// Q&A OP11-001 Koby, second answer, and CR 8-1-3-4-5: with 2 cards in the trash the {Navy} Character can't be saved,
/// so the replacement is not offered at all, the Character is K.O.'d and the Leader's [Once Per Turn] is not spent.
#[test]
fn koby_is_not_offered_with_two_cards_in_the_trash() {
    let s = kaido_scenario(KOBY, &[], &[NAVY]).trash(P1, &[FILLER, FILLER]);
    let probe = s.clone().build();
    let navy = uid(&probe, P1, ZoneKind::Characters, NAVY);
    let koby = ids(&probe, P1, ZoneKind::Leader)[0];
    let mut offered = false;
    let (at_step_2, g) = kaido(s, |g| {
        if g.decision().options.iter().any(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay, .. })) {
            offered = true;
        }
        None
    });
    assert!(!offered, "no \"Use\" is offered for Koby's replacement");
    let at = at_step_2.expect("Kaido's effect reached step 2 with a question");
    assert!(at.trash[1].contains(&navy), "the Character was K.O.'d: {at:?}");
    assert_eq!(g.card(koby).used, 0, "Koby's [Once Per Turn] is not spent");
}

/// An effect of the player who isn't taking the turn: P1's "On Your Opponent's Attack: K.O. up to 1 of your opponent's
/// Characters. Then, K.O. up to 1 of your opponent's Characters." P0 has Drophy-like "[On K.O.] draw 1" and an Asker
/// ("If this Character would be K.O.'d by an effect, you may ... instead", its owner is asked first).
fn two_kos_db() -> Arc<CardDb> {
    let ko_step = || {
        json!({ "details": { "NoCancel": true }, "target": [{ "TargetCount": 1, "DeployedCharacter": true, "EnemyOnly": true }], "effect": { "KOCard": true } })
    };
    let character = |name: &str, actions: Value| {
        json!({ "cardDefinition": { "cardType": 1, "characterName": name, "cardCost": 1, "cardPower": 3000, "actionV3s": actions } })
    };
    let lines = [
        ("L1", json!({ "cardDefinition": { "cardType": 0, "characterName": "Leader One", "cardLife": 5, "cardPower": 5000 } })),
        ("L2", json!({ "cardDefinition": { "cardType": 0, "characterName": "Leader Two", "cardLife": 5, "cardPower": 5000 } })),
        ("C1", character("Plain", json!([]))),
        ("KOKO", character("Ko Ko", json!([{ "proc": { "OnOpponentAttack": true }, "steps": [ko_step(), ko_step(), json!({ "details": {}, "target": [], "effect": { "DrawCards": 1 } })] }]))),
        (
            "ONKO",
            character("On Ko", json!([{ "proc": { "OnKO": true }, "steps": [{ "details": {}, "target": [], "effect": { "DrawCards": 1 } }] }])),
        ),
        (
            "ASKER",
            character(
                "Asker",
                json!([{ "proc": { "PreKOEffectOnly": true }, "steps": [{ "details": { "ConfirmAction": true }, "target": [], "effect": {} }] }]),
            ),
        ),
    ];
    test_db(&lines.iter().map(|(id, def)| format!("{id}\t{def}\n")).collect::<String>())
}

/// P1's effect K.O.s P0's Drophy-like Character (its [On K.O.] waits for the effect), then P0's Asker, whose replacement
/// P0 is asked first; the effect steps aside for it and has one step left (P1 draws). When the replacement is done the
/// effect and the earlier [On K.O.] wait together, and the effect's owner, who isn't taking the turn, gets a one-option
/// click to resume it. The sim asks that click too: `CreateActionChoices` (decompiled 1.46b 33808) starts a lone choice
/// by itself only in its first branch, while the turn player is the one acting (33814-33835); for the other player its
/// last branch (33926-33946) makes a choice card for each of the effects of theirs that wait, one or more, and the
/// player clicks. At the replacement's end the sim has queued the [On K.O.]s (`ResolvePendingKOs`), so both wait. (Run 3
/// game 94 at 182 records the turn player's three-option click, another shape.) The effect resumes first, and its
/// [On K.O.] goes after it.
#[test]
fn a_stepped_aside_effect_beside_the_on_k_os_of_its_earlier_steps_asks_its_owner_one_click() {
    let db = two_kos_db();
    let mut g = Scenario::new(db.clone(), ["L1", "L2"])
        .turn(3, P0)
        .don(P0, 5, 0, 5)
        .deck(P0, &["C1"; 6])
        .deck(P1, &["C1"; 6])
        .field(P0, &["C1", "ONKO", "ASKER"])
        .field(P1, &["KOKO"])
        .build();
    let attacker = uid(&g, P0, ZoneKind::Characters, "C1");
    let (onko, asker) = (uid(&g, P0, ZoneKind::Characters, "ONKO"), uid(&g, P0, ZoneKind::Characters, "ASKER"));
    act(&mut g, Action::Attack(attacker));
    let leader = ids(&g, P1, ZoneKind::Leader)[0];
    act(&mut g, Action::Pick(leader));
    act(&mut g, Action::Pick(onko));
    act(&mut g, Action::Pick(asker));
    assert_eq!(g.decision().actor, P0, "P0 is asked about Asker's replacement");
    let use_it = g.decision().options.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay, .. })).expect("Use");
    act(&mut g, use_it);
    let (actor, options) = (g.decision().actor, g.decision().options.clone());
    assert_eq!((actor, options.len()), (P1, 1), "P1 gets a one-option click: {options:?}");
    assert_eq!(g.action_choices(), [uid(&g, P1, ZoneKind::Characters, "KOKO")]);
    let ev = act(&mut g, options[0]);
    let drew: Vec<Seat> = ev.iter().filter_map(|e| if let Event::Drew { seat, .. } = e { Some(*seat) } else { None }).collect();
    assert_eq!(drew, [P1, P0], "the effect resumes first, then the [On K.O.]: {ev:?}");
}
