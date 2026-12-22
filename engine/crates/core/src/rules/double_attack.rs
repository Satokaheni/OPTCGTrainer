//! [Double Attack] against [Trigger] cards whose effects start other effects (CR 8-6-2: an effect
//! met during damage processing resolves after all of the damage; sim `CheckPendingActions` 33525
//! and the `Life_DoubleTriggering` case of `ResolveAction` 13929). Catarina OP09-084 gives herself
//! [Double Attack], and OP09-116's [Trigger] plays OP12-095 Lindbergh, whose [On Play] draws a card
//! and trashes one.

use std::sync::Arc;

use optcg_cards::testing::test_db;
use optcg_cards::{CardDb, repo_path};
use serde_json::json;

use crate::actions::{Action, ButtonKind};
use crate::events::Event;
use crate::ids::{Seat, Uid, ZoneKind};
use crate::phase::Phase;
use crate::state::Game;
use crate::testing::{Scenario, uid};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const TEACH: &str = "OP09-081";
const ROCKS: &str = "OP17-039";
const CATARINA: &str = "OP09-084";
const MIRACLE: &str = "OP09-116";
const LINDBERGH: &str = "OP12-095";
const FILLER: &str = "OP02-060";

fn db() -> Arc<CardDb> {
    let dump = std::fs::read_to_string(repo_path("data/cards_dump.jsonl")).expect("the dump");
    let mut lines = String::new();
    for line in dump.lines().map(|l| l.trim_start_matches('\u{feff}')) {
        if line
            .split_once('\t')
            .is_some_and(|(id, _)| [TEACH, ROCKS, CATARINA, MIRACLE, LINDBERGH, FILLER].contains(&id))
        {
            lines.push_str(line);
            lines.push('\n');
        }
    }
    let bounce_attacker = json!({ "proc": { "Trigger": true }, "steps": [{
        "details": { "NoCancel": true },
        "target": [{ "TargetCount": 1, "DeployedCharacter": true, "EnemyOnly": true }],
        "effect": { "SendToHand": true } }] });
    for (id, actions) in [
        ("TRIG", json!([{ "proc": { "Trigger": true }, "steps": [] }])),
        ("BOUNCE", json!([bounce_attacker])),
    ] {
        let def = json!({ "cardType": 1, "characterName": id, "cardCost": 1, "cardPower": 1000,
            "actionV3s": actions });
        lines.push_str(&format!("{id}\t{}\n", json!({ "cardDefinition": def })));
    }
    test_db(&lines)
}

fn button(kind: ButtonKind) -> Action {
    Action::Button { kind, choice: -1 }
}

fn act(g: &mut Game, a: Action) -> Vec<Event> {
    let ev = g.apply(&a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
    g.assert_invariants();
    ev
}

fn ids(g: &Game, seat: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone(seat, z).into_iter().map(|(u, _)| u).collect()
}

/// P0's Catarina has [Double Attack] and attacks P1's Leader, who has `life` and `hand`. It stops
/// at the first question the battle asks.
fn attack(life: &[&str], hand: &[&str]) -> (Game, Uid) {
    let mut g = Scenario::new(db(), [TEACH, ROCKS])
        .turn(3, P0)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .field(P0, &[CATARINA])
        .life(P1, life)
        .hand(P1, hand)
        .don(P0, 10, 0, 0)
        .build();
    let catarina = uid(&g, P0, ZoneKind::Characters, CATARINA);
    act(&mut g, Action::Activate { card: catarina, choice: 0 });
    act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: 0 });
    let target = ids(&g, P1, ZoneKind::Leader)[0];
    act(&mut g, Action::Attack(catarina));
    act(&mut g, Action::Pick(target));
    act(&mut g, button(ButtonKind::NoBlocker));
    act(&mut g, button(ButtonKind::ResolveAttack));
    (g, catarina)
}

/// Activates the [Trigger] at the question and plays Lindbergh with it.
fn play_lindbergh(g: &mut Game) -> Vec<Event> {
    act(g, button(ButtonKind::Trigger));
    let lindbergh = uid(g, P1, ZoneKind::Hand, LINDBERGH);
    act(g, Action::Pick(lindbergh))
}

/// With 3 Life, the first [Trigger] plays Lindbergh and the second damage is dealt before his
/// [On Play] draws: it asks for the card to trash with 1 Life left, and the played [Trigger] card
/// is already in the trash.
#[test]
fn an_on_play_from_the_first_trigger_waits_for_the_second_damage() {
    let (mut g, _) = attack(&[MIRACLE, FILLER, FILLER], &[LINDBERGH, FILLER, FILLER]);
    let miracle = g.trigger_question().expect("the first Life card has a [Trigger]");
    let hand = ids(&g, P1, ZoneKind::Hand).len();
    let ev = play_lindbergh(&mut g);
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 1, "both damages were dealt first");
    assert_eq!(g.effect().map(|e| e.card), Some(uid(&g, P1, ZoneKind::Characters, LINDBERGH)));
    assert_eq!(g.decision().actor, P1, "his [On Play] asks for a card to trash");
    assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), hand - 1 + 1 + 1, "played one, took the second damage, drew");
    assert_eq!(ids(&g, P1, ZoneKind::Trash), [miracle], "the [Trigger] card is trashed before the [On Play]");
    let at = |f: fn(&Event) -> bool| ev.iter().position(f).expect("the event");
    assert!(
        at(|e| matches!(e, Event::Damaged { .. })) < at(|e| matches!(e, Event::Drew { .. })),
        "{ev:?}"
    );
    let pick = g.decision().options.iter().copied().find(|o| matches!(o, Action::Pick(_))).expect("a card");
    act(&mut g, pick);
    assert_eq!(g.phase(), Phase::Main);
    assert_eq!(g.decision().actor, P0, "the battle is over");
}

/// The sim names the state of the first damage's [Trigger] question, and of what it starts,
/// `Life_DoubleTriggering`; the second damage's question is `Life_ActivateTrigger`.
#[test]
fn the_first_damage_has_its_own_sim_state_name() {
    let (mut g, _) = attack(&[MIRACLE, "TRIG", FILLER], &[LINDBERGH, FILLER, FILLER]);
    assert_eq!(g.sim_phase_name(), "Life_DoubleTriggering");
    act(&mut g, button(ButtonKind::Trigger));
    assert_eq!(g.sim_phase_name(), "Life_DoubleTriggering", "its [Trigger] resolves in the same state");
    let lindbergh = uid(&g, P1, ZoneKind::Hand, LINDBERGH);
    act(&mut g, Action::Pick(lindbergh));
    assert_eq!(g.phase(), Phase::LifeTrigger);
    assert_eq!(g.sim_phase_name(), "Life_ActivateTrigger", "the second damage's question");
}

/// A [Trigger] on the second Life card too: its question comes before the waiting [On Play]; if it
/// is activated, its effect resolves first; either way the [On Play] resolves after the damage.
#[test]
fn the_second_trigger_is_asked_before_the_waiting_on_play() {
    let (mut g, _) = attack(&[MIRACLE, "TRIG", FILLER], &[LINDBERGH, FILLER, FILLER]);
    play_lindbergh(&mut g);
    assert_eq!(g.phase(), Phase::LifeTrigger, "the second damage's [Trigger]");
    assert_eq!(g.decision().actor, P1);
    assert!(g.effect().is_none(), "the [On Play] waits");
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 2, "the second card is still in Life");
    act(&mut g, button(ButtonKind::NoTrigger));
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 1);
    assert_eq!(g.effect().map(|e| e.card), Some(uid(&g, P1, ZoneKind::Characters, LINDBERGH)));

    let (mut g, _) = attack(&[MIRACLE, "TRIG", FILLER], &[LINDBERGH, FILLER, FILLER]);
    play_lindbergh(&mut g);
    act(&mut g, button(ButtonKind::Trigger));
    // Only the [Trigger] may go first, and the player not taking the turn clicks it, as the sim has it.
    assert_eq!(g.decision().options, [Action::Pick(crate::effects::ORDER_BASE + 1)]);
    act(&mut g, Action::Pick(crate::effects::ORDER_BASE + 1));
    assert_eq!(g.effect().map(|e| e.card), Some(uid(&g, P1, ZoneKind::Characters, LINDBERGH)), "after the second [Trigger]");
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 1);
    assert_eq!(ids(&g, P1, ZoneKind::Trash).len(), 1, "the first [Trigger] card is trashed; the second waits for the effects to settle");
    let pick = g.decision().options.iter().copied().find(|o| matches!(o, Action::Pick(_))).expect("a card");
    act(&mut g, pick);
    assert_eq!(g.phase(), Phase::Main);
    assert_eq!(ids(&g, P1, ZoneKind::Trash).len(), 3, "both [Trigger] cards and the card trashed");
}

/// With 2 Life the second damage takes the last card, and with 1 Life it finds none: the Leader
/// isn't defeated either way, and the [On Play] resolves after it.
#[test]
fn the_waiting_on_play_resolves_after_the_last_life_is_taken() {
    for life in [&[MIRACLE, FILLER][..], &[MIRACLE][..]] {
        let (mut g, _) = attack(life, &[LINDBERGH, FILLER]);
        play_lindbergh(&mut g);
        assert!(ids(&g, P1, ZoneKind::Life).is_empty(), "{life:?}");
        assert!(g.outcome().is_none(), "{life:?}: not defeated");
        assert_eq!(g.effect().map(|e| e.card), Some(uid(&g, P1, ZoneKind::Characters, LINDBERGH)));
    }
}

/// The first [Trigger] returns the attacker to the hand: the second damage is still dealt (QA), and
/// the table's invariants hold in between.
#[test]
fn the_second_damage_is_dealt_after_the_attacker_left() {
    let (mut g, catarina) = attack(&["BOUNCE", FILLER, FILLER], &[]);
    act(&mut g, button(ButtonKind::Trigger));
    act(&mut g, Action::Pick(catarina));
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 1, "the second damage was dealt");
    assert_eq!(g.phase(), Phase::Main);
    assert!(ids(&g, P0, ZoneKind::Hand).contains(&catarina));

    // The second Life card has a [Trigger]: asked after the attacker left, without breaking the table.
    let (mut g, catarina) = attack(&["BOUNCE", "TRIG", FILLER], &[]);
    act(&mut g, button(ButtonKind::Trigger));
    act(&mut g, Action::Pick(catarina));
    assert_eq!(g.phase(), Phase::LifeTrigger);
    g.assert_invariants();
    act(&mut g, button(ButtonKind::NoTrigger));
    assert_eq!(g.phase(), Phase::Main);
}
