//! The effect queue and the step flow, on synthetic V3 cards. Rule numbers are from
//! `data/rules/comprehensive_rules.txt` (v1.2.1); sim lines from the 1.45a `GameplayLogicScript.cs`.

use std::sync::Arc;

use optcg_cards::CardDb;
use optcg_cards::testing::test_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::events::Event;
use optcg_core::phase::Phase;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};
use serde_json::{Value, json};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const ORDER: Uid = 1_000_000;

fn button(kind: ButtonKind, choice: i8) -> Action {
    Action::Button { kind, choice }
}

fn cancel() -> Action {
    button(ButtonKind::Cancel, -1)
}

fn step(details: Value, target: Value, effect: Value) -> Value {
    json!({ "details": details, "target": target, "effect": effect })
}

fn draw(n: u8) -> Value {
    step(json!({}), json!([]), json!({ "DrawCards": n }))
}

/// `T-*` cards: leaders `L1`/`L2`, vanilla `C1`, and one card per effect shape under test.
fn db() -> Arc<CardDb> {
    let mut lines = String::new();
    let mut add = |id: &str, def: Value| {
        lines.push_str(&format!("{id}\t{}\n", json!({ "cardDefinition": def })));
    };
    let character = |name: &str, cost: u8, actions: Value| json!({ "cardType": 1, "characterName": name, "cardCost": cost, "cardPower": 3000, "actionV3s": actions });
    add(
        "L1",
        json!({ "cardType": 0, "characterName": "Leader One", "cardLife": 5, "cardPower": 5000, "actionV3s": [
            { "proc": { "OnAttack": true }, "steps": [draw(1)] }
        ] }),
    );
    add(
        "L2",
        json!({ "cardType": 0, "characterName": "Leader Two", "cardLife": 4, "cardPower": 5000 }),
    );
    add("C1", character("Plain", 1, json!([])));
    add(
        "RAISE",
        character(
            "Raiser",
            2,
            json!([{ "proc": { "OnPlay": true }, "steps": [
                step(json!({}), json!([{ "TrashCard": true, "FriendlyOnly": true, "OnlyTypes": [1] }]),
                     json!({ "StartTopDeckFromTrash": true })),
                step(json!({ "NoCancel": true }), json!([{ "TargetCount": 1, "TopDeckCard": true }]),
                     json!({ "DeployCharacter": true }))
            ] }]),
        ),
    );
    add("C2", character("Plain Two", 2, json!([])));
    add(
        "DRAW2",
        character(
            "Draws Two",
            1,
            json!([{ "proc": { "OnPlay": true }, "steps": [draw(2)] }]),
        ),
    );
    // On Play: play up to 1 Character from hand. Then, draw 1.
    add(
        "PLAYER",
        character(
            "Player",
            1,
            json!([{ "proc": { "OnPlay": true }, "steps": [
                step(json!({ "NoCancel": true }),
                     json!([{ "TargetCount": 1, "HandCard": true, "FriendlyOnly": true, "OnlyTypes": [1] }]),
                     json!({ "DeployCharacter": true })),
                draw(1)
            ] }]),
        ),
    );
    // When its Leader attacks: play up to 1 Character from hand.
    add(
        "RALLY",
        character(
            "Rally",
            1,
            json!([{ "proc": { "MyLeaderAttacks": true }, "steps": [
                step(json!({ "NoCancel": true }),
                     json!([{ "TargetCount": 1, "HandCard": true, "FriendlyOnly": true, "OnlyTypes": [1] }]),
                     json!({ "DeployCharacter": true }))
            ] }]),
        ),
    );
    // Draws when its Leader attacks.
    add(
        "CHEER",
        character(
            "Cheer",
            1,
            json!([{ "proc": { "MyLeaderAttacks": true }, "steps": [draw(1)] }]),
        ),
    );
    // On your opponent's attack: up to 1 of your opponent's Characters... rather, draws 1 after
    // an up-to-1 choice of the opponent's Characters, so the step stops and its phase shows.
    let guard = json!([{ "proc": { "OnOpponentAttack": true }, "steps": [
        step(json!({ "NoCancel": true }),
             json!([{ "TargetCount": 1, "DeployedCharacter": true, "EnemyOnly": true }]),
             json!({})),
        draw(1)
    ] }]);
    add("GUARD", character("Guard", 1, guard.clone()));
    add("GUARD2", character("Guard Two", 1, guard));
    // On Play, required: draw 1 only with 2 or more in hand. Then, draw 1.
    add(
        "STRICT",
        character(
            "Strict",
            1,
            json!([{ "proc": { "OnPlay": true }, "steps": [
                step(json!({ "Required": true, "HandXOrMore": 2 }), json!([]), json!({ "DrawCards": 1 })),
                draw(1)
            ] }]),
        ),
    );
    // As STRICT without `Required`: a step that can't run is skipped.
    add(
        "LOOSE",
        character(
            "Loose",
            1,
            json!([{ "proc": { "OnPlay": true }, "steps": [
                step(json!({ "HandXOrMore": 2 }), json!([]), json!({ "DrawCards": 1 })),
                draw(1)
            ] }]),
        ),
    );
    // On Play, required: trash 2 from hand (a Select button is offered). Then, draw 2.
    add(
        "TOLL",
        character(
            "Toll",
            1,
            json!([{ "proc": { "OnPlay": true }, "steps": [
                step(json!({ "Required": true }),
                     json!([{ "TargetCount": 2, "HandCard": true, "FriendlyOnly": true }]),
                     json!({ "TrashCard": true })),
                draw(2)
            ] }]),
        ),
    );
    // On Play: trash up to 1 of your opponent's Characters. Then, draw 1.
    add(
        "SNIPER",
        character(
            "Sniper",
            1,
            json!([{ "proc": { "OnPlay": true }, "steps": [
                step(json!({ "NoCancel": true }),
                     json!([{ "TargetCount": 1, "DeployedCharacter": true, "EnemyOnly": true }]),
                     json!({ "TrashCard": true })),
                draw(1)
            ] }]),
        ),
    );
    // [Activate: Main] [Once Per Turn] Draw 1.
    add(
        "ONCE",
        character(
            "Once",
            1,
            json!([{ "proc": { "ActivateMain": true, "OncePerTurn": true }, "steps": [draw(1)] }]),
        ),
    );
    // [Activate: Main] You may trash 1 card from your hand: draw 2.
    add(
        "PAYER",
        character(
            "Payer",
            1,
            json!([{ "proc": { "ActivateMain": true }, "steps": [
                step(json!({ "Required": true, "FullTargetsRequired": [0] }),
                     json!([{ "TargetCount": 1, "HandCard": true, "FriendlyOnly": true }]),
                     json!({ "TrashCard": true })),
                draw(2)
            ] }]),
        ),
    );
    // [Main] Draw 1. [Counter] Draw 1. The data carries no cost: Event costs are effect settings.
    add(
        "EVT",
        json!({ "cardType": 2, "characterName": "Event", "cardCost": 0, "actionV3s": [
            { "proc": { "ActivateMain": true }, "steps": [draw(1)] },
            { "proc": { "Counter": true }, "steps": [draw(1)] }
        ] }),
    );
    // A choice between drawing 1 (step 1, which ends the effect) and drawing 2 (step 2).
    add(
        "CHOOSER",
        character(
            "Chooser",
            1,
            json!([{ "proc": { "OnPlay": true }, "steps": [
                step(json!({ "NoCancel": true }), json!([]), json!({ "Choices": [
                    { "ButtonText": "one", "JumpToStep": 1 }, { "ButtonText": "two", "JumpToStep": 2 }
                ] })),
                step(json!({ "EndAfterStep": true }), json!([]), json!({ "DrawCards": 1 })),
                draw(2)
            ] }]),
        ),
    );
    // On your opponent's attack: return up to 1 of your opponent's Characters to its owner's hand.
    add(
        "BOUNCER",
        character(
            "Bouncer",
            1,
            json!([{ "proc": { "OnOpponentAttack": true }, "steps": [
                step(json!({ "NoCancel": true }),
                     json!([{ "TargetCount": 1, "DeployedCharacter": true, "EnemyOnly": true }]),
                     json!({ "SendToHand": true }))
            ] }]),
        ),
    );
    // [Trigger] Up to 1 of your opponent's Characters... is chosen and nothing happens to it:
    // the step stops so the card's whereabouts during the effect can be seen.
    add(
        "TRIG",
        character(
            "Trig",
            1,
            json!([{ "proc": { "Trigger": true }, "steps": [
                step(json!({ "NoCancel": true }),
                     json!([{ "TargetCount": 1, "DeployedCharacter": true, "EnemyOnly": true }]),
                     json!({})),
                draw(1)
            ] }]),
        ),
    );
    test_db(&lines)
}

fn base() -> Scenario {
    Scenario::new(db(), ["L1", "L2"])
        .turn(3, P0)
        .deck(P0, &["C1", "C1", "C1", "C1", "C1", "C1"])
        .deck(P1, &["C1", "C1", "C1", "C1", "C1", "C1"])
}

fn act(g: &mut Game, a: Action) -> Vec<Event> {
    let ev = g
        .apply(&a)
        .unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
    g.decision().options.iter().for_each(|o| {
        assert!(g.why_not(o).is_none(), "offered {o:?} is accepted");
    });
    ev
}

fn ids(g: &Game, seat: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone(seat, z).into_iter().map(|(u, _)| u).collect()
}

fn hand_len(g: &Game, seat: Seat) -> usize {
    g.zone(seat, ZoneKind::Hand).len()
}

fn leader(g: &Game, seat: Seat) -> Uid {
    ids(g, seat, ZoneKind::Leader)[0]
}

fn started(ev: &[Event]) -> Vec<Uid> {
    ev.iter()
        .filter_map(|e| match e {
            Event::EffectStarted { uid, .. } => Some(*uid),
            _ => None,
        })
        .collect()
}

/// CR 8-6-3, sim `QueueUpV3ActionDetailed` 10519 and `NextV3ActionStep` 15983: a card played by
/// an effect has its [On Play] queued, and the playing effect finishes its "Then" step first.
#[test]
fn on_play_queues_after_current_effect_finishes() {
    let mut g = base()
        .hand(P0, &["PLAYER", "DRAW2"])
        .don(P0, 1, 0, 9)
        .build();
    let (player, draw2) = (
        uid(&g, P0, ZoneKind::Hand, "PLAYER"),
        uid(&g, P0, ZoneKind::Hand, "DRAW2"),
    );
    let ev = act(&mut g, Action::Deploy(player));
    assert_eq!(started(&ev), [player]);
    assert_eq!(g.decision().actor, P0);
    assert_eq!(
        g.phase(),
        Phase::Main,
        "an On Play resolves in the Main Phase"
    );
    assert!(
        g.decision()
            .options
            .contains(&button(ButtonKind::SelectFriendlyTargets, 0))
    );
    assert!(g.decision().options.contains(&Action::Pick(draw2)));

    let ev = act(&mut g, Action::Pick(draw2));
    let order: Vec<&Event> = ev
        .iter()
        .filter(|e| {
            matches!(
                e,
                Event::Played { .. }
                    | Event::Drew { .. }
                    | Event::EffectStarted { .. }
                    | Event::EffectEnded { .. }
            )
        })
        .collect();
    let drew = |e: &&Event| matches!(e, Event::Drew { seat: P0, .. });
    assert!(matches!(order[0], Event::Played { uid, .. } if *uid == draw2));
    assert!(drew(&order[1]), "PLAYER's Then step draws first: {order:?}");
    assert_eq!(*order[2], Event::EffectEnded { uid: player });
    assert!(matches!(order[3], Event::EffectStarted { uid, .. } if *uid == draw2));
    assert!(drew(&order[4]) && drew(&order[5]));
    assert_eq!(*order[6], Event::EffectEnded { uid: draw2 });
    assert_eq!(hand_len(&g, P0), 3);
    assert_eq!(g.decision().phase, Phase::Main);
    assert!(g.decision().options.contains(&Action::EndTurn));
}

/// CR 8-6-1, sim `CheckPendingActions` 33450 and `CreateActionChoices` 32507: the turn player
/// orders their own effects that wait together, then the other player's resolve.
#[test]
fn two_pending_turn_player_orders() {
    let mut g = base().field(P0, &["CHEER"]).field(P1, &["GUARD"]).build();
    let (cheer, guard) = (
        uid(&g, P0, ZoneKind::Characters, "CHEER"),
        uid(&g, P1, ZoneKind::Characters, "GUARD"),
    );
    let (l1, l2) = (leader(&g, P0), leader(&g, P1));
    act(&mut g, Action::Attack(l1));
    let ev = act(&mut g, Action::Pick(l2));
    assert!(started(&ev).is_empty(), "two effects wait for an order");
    let d = g.decision();
    assert_eq!((d.actor, d.phase), (P0, Phase::Blocker));
    assert_eq!(d.options, [Action::Pick(ORDER), Action::Pick(ORDER + 1)]);
    assert_eq!(g.action_choices(), [l1, cheer]);

    let ev = act(&mut g, Action::Pick(ORDER + 1));
    assert_eq!(
        started(&ev),
        [cheer, l1, guard],
        "the chosen one, the other, then P1's"
    );
    let d = g.decision();
    assert_eq!((d.actor, d.phase), (P1, Phase::Blocker));
    assert_eq!(g.effect().map(|e| e.card), Some(guard));
    act(&mut g, button(ButtonKind::SelectEnemyCharacters, 0));
    let d = g.decision();
    assert_eq!((d.actor, d.phase), (P1, Phase::Blocker));
    assert_eq!(d.options[0], button(ButtonKind::NoBlocker, -1));
    assert_eq!(hand_len(&g, P0), 2);
    assert_eq!(hand_len(&g, P1), 1);
}

/// CR 8-6-1-1, sim `InvalidV3ActionChoice` 21207: an effect that activates while another
/// resolves waits for the ones already waiting, so nothing is asked.
#[test]
fn effect_queued_during_another_waits_for_older_ones() {
    let mut g = base().field(P0, &["RALLY"]).hand(P0, &["DRAW2"]).build();
    let (rally, draw2) = (
        uid(&g, P0, ZoneKind::Characters, "RALLY"),
        uid(&g, P0, ZoneKind::Hand, "DRAW2"),
    );
    let (l1, l2) = (leader(&g, P0), leader(&g, P1));
    act(&mut g, Action::Attack(l1));
    act(&mut g, Action::Pick(l2));
    act(&mut g, Action::Pick(ORDER + 1));
    assert_eq!(g.effect().map(|e| e.card), Some(rally));
    let ev = act(&mut g, Action::Pick(draw2));
    assert_eq!(started(&ev), [l1, draw2], "the older When Attacking first");
    assert_eq!(g.phase(), Phase::Blocker);
}

/// Sim `ResolveAction` 13858-13861: when the attacked player's effect ends with more waiting,
/// the sim's state becomes `Attack_BeforeBlocker`, and the Block Step follows them.
#[test]
fn second_defender_effect_resolves_in_before_blocker() {
    let mut g = base()
        .field(P0, &["C1"])
        .field(P1, &["GUARD", "GUARD2"])
        .build();
    let c1 = uid(&g, P0, ZoneKind::Characters, "C1");
    let (l1, l2) = (leader(&g, P0), leader(&g, P1));
    act(&mut g, Action::Attack(c1));
    act(&mut g, Action::Pick(l2));
    let d = g.decision();
    assert_eq!(
        (d.actor, d.phase),
        (P1, Phase::Blocker),
        "P1 orders its two"
    );
    assert_eq!(d.options.len(), 2);
    act(&mut g, Action::Pick(ORDER));
    assert_eq!(
        g.phase(),
        Phase::Blocker,
        "the first runs as the sim's Attack_WaitOnBlocker"
    );
    act(&mut g, Action::Pick(c1));
    assert_eq!(g.phase(), Phase::BeforeBlocker);
    assert_eq!(g.decision().actor, P1);
    assert_eq!((g.attacker(), g.defender()), (Some(c1), Some(l2)));
    act(&mut g, button(ButtonKind::SelectEnemyCharacters, 0));
    let d = g.decision();
    assert_eq!((d.actor, d.phase), (P1, Phase::Blocker));
    assert!(d.options.contains(&button(ButtonKind::NoBlocker, -1)));
    let _ = l1;
}

/// Sim `DoV3ActionStep` 636-648 and `V3NextStep` 16234: a `Required` step that can't run ends the
/// whole effect; one that isn't is skipped. A `Required` choice left short ends it too.
#[test]
fn required_step_unmet_ends_action() {
    for (card, draws) in [("STRICT", 0), ("LOOSE", 1)] {
        let mut g = base().hand(P0, &[card, "C1"]).don(P0, 1, 0, 9).build();
        let c = uid(&g, P0, ZoneKind::Hand, card);
        let ev = act(&mut g, Action::Deploy(c));
        assert_eq!(hand_len(&g, P0), 1 + draws, "{card}");
        assert!(ev.contains(&Event::EffectEnded { uid: c }));
        assert_eq!(g.decision().phase, Phase::Main);
    }

    let mut g = base()
        .hand(P0, &["TOLL", "C1", "C2"])
        .don(P0, 1, 0, 9)
        .build();
    let toll = uid(&g, P0, ZoneKind::Hand, "TOLL");
    let c1 = uid(&g, P0, ZoneKind::Hand, "C1");
    act(&mut g, Action::Deploy(toll));
    let select = button(ButtonKind::SelectTrashTargets, 0);
    assert!(g.decision().options.contains(&select));
    assert!(g.decision().options.contains(&cancel()));
    act(&mut g, Action::Pick(c1));
    assert_eq!(g.effect().map(|e| e.targets), Some(vec![c1]));
    act(&mut g, select);
    assert_eq!(
        hand_len(&g, P0),
        2,
        "1 of 2 required: nothing trashed, nothing drawn"
    );
    assert!(ids(&g, P0, ZoneKind::Trash).is_empty());
    assert_eq!(g.decision().phase, Phase::Main);
}

/// CR 8-4-4-1, sim `V3FullTargets` 16246: "up to" takes 0 too, and the effect goes on. The sim
/// asks even when nothing can be chosen (`SetupPendingActionTargets` 31840).
#[test]
fn up_to_targets_allow_zero() {
    let mut g = base()
        .hand(P0, &["SNIPER", "SNIPER", "SNIPER"])
        .rested_field(P1, &["C1"])
        .don(P0, 3, 0, 7)
        .build();
    let snipers = ids(&g, P0, ZoneKind::Hand);
    let theirs = uid(&g, P1, ZoneKind::Characters, "C1");
    act(&mut g, Action::Deploy(snipers[0]));
    // `PopulateV3Choice` 31722: a trashing step's button is SelectTrashTargets, whoever's cards.
    let select = button(ButtonKind::SelectTrashTargets, 0);
    assert_eq!(g.decision().options, [select, Action::Pick(theirs)]);
    act(&mut g, select);
    assert_eq!(
        ids(&g, P1, ZoneKind::Characters),
        [theirs],
        "0 chosen: nothing trashed"
    );
    assert_eq!(hand_len(&g, P0), 3, "the Then step drew");

    act(&mut g, Action::Deploy(snipers[1]));
    act(&mut g, Action::Pick(theirs));
    assert_eq!(ids(&g, P1, ZoneKind::Trash), [theirs]);
    act(&mut g, Action::Deploy(snipers[2]));
    assert_eq!(
        g.decision().options,
        [select],
        "nothing to choose, and still asked"
    );
}

/// CR 10-2-13, sim `CanActivateAction` (CardLogicScript.cs:400) and `RefreshCardOncePerTurns`
/// 7230: a [Once Per Turn] ability is offered again only on a later turn.
#[test]
fn once_per_turn_blocks_second_use() {
    let mut g = base().field(P0, &["ONCE"]).build();
    let once = uid(&g, P0, ZoneKind::Characters, "ONCE");
    let use_it = Action::Activate {
        card: once,
        choice: 0,
    };
    assert!(g.decision().options.contains(&use_it));
    act(&mut g, use_it);
    assert_eq!(hand_len(&g, P0), 1);
    assert!(!g.decision().options.contains(&use_it));
    assert_eq!(g.why_not(&use_it).map(|w| w.rule), Some("once_per_turn"));
    act(&mut g, Action::EndTurn);
    act(&mut g, Action::EndTurn);
    assert!(g.decision().options.contains(&use_it), "a new turn");
}

/// CR 8-3-1-4, sim `Cancel` 24518-24560: declining an unpaid "you may" cost ends the effect and
/// the Main Phase offers exactly what it did before.
#[test]
fn cancel_unpaid_optional_returns_to_main() {
    let mut g = base()
        .field(P0, &["PAYER"])
        .hand(P0, &["C1", "C2"])
        .don(P0, 2, 0, 8)
        .build();
    let payer = uid(&g, P0, ZoneKind::Characters, "PAYER");
    let before = g.decision().clone();
    let hand = ids(&g, P0, ZoneKind::Hand);
    act(
        &mut g,
        Action::Activate {
            card: payer,
            choice: 0,
        },
    );
    let mut offered = g.decision().options.clone();
    offered.sort_by_key(|a| format!("{a:?}"));
    let mut want = vec![cancel(), Action::Pick(hand[0]), Action::Pick(hand[1])];
    want.sort_by_key(|a| format!("{a:?}"));
    assert_eq!(
        offered, want,
        "a full-targets cost offers Cancel and no Select"
    );
    let ev = act(&mut g, cancel());
    assert!(ev.contains(&Event::EffectEnded { uid: payer }));
    assert_eq!(*g.decision(), before);
    assert_eq!(ids(&g, P0, ZoneKind::Hand), hand);
}

/// Sim `PopulateV3Choice` and `V3ChoiceStep` 16203: a choice step offers `V3Choice` buttons by
/// index, jumps to its step, and `EndAfterStep` stops there.
#[test]
fn choice_jumps_and_end_after_step_stops() {
    for (choice, draws) in [(0, 1), (1, 2)] {
        let mut g = base().hand(P0, &["CHOOSER"]).don(P0, 1, 0, 9).build();
        let c = uid(&g, P0, ZoneKind::Hand, "CHOOSER");
        act(&mut g, Action::Deploy(c));
        assert_eq!(
            g.decision().options,
            [
                button(ButtonKind::V3Choice, 0),
                button(ButtonKind::V3Choice, 1)
            ]
        );
        act(&mut g, button(ButtonKind::V3Choice, choice));
        assert_eq!(hand_len(&g, P0), draws);
    }
}

/// CR 7-1-3-1-2 and the bridge's `CanCounter`: an Event with [Counter] is activated from hand in
/// the Counter Step, its effect resolves, and the Counter Step goes on. Its [Main] is activated
/// in the Main Phase.
#[test]
fn event_main_and_counter_activate() {
    let mut g = base().hand(P0, &["EVT"]).build();
    let evt = uid(&g, P0, ZoneKind::Hand, "EVT");
    let main = Action::Activate {
        card: evt,
        choice: 0,
    };
    assert!(g.decision().options.contains(&main));
    act(&mut g, main);
    assert_eq!(
        hand_len(&g, P0),
        2,
        "drew 1; the card stays: trashing it is its data's job"
    );

    let mut g = base()
        .turn(4, P1)
        .hand(P0, &["EVT"])
        .field(P1, &["C1"])
        .build();
    let evt = uid(&g, P0, ZoneKind::Hand, "EVT");
    let c1 = uid(&g, P1, ZoneKind::Characters, "C1");
    act(&mut g, Action::Attack(c1));
    let l = leader(&g, P0);
    act(&mut g, Action::Pick(l));
    act(&mut g, button(ButtonKind::NoBlocker, -1));
    assert_eq!(g.phase(), Phase::Counter);
    assert!(g.decision().options.contains(&Action::Pick(evt)));
    let ev = act(&mut g, Action::Pick(evt));
    assert_eq!(started(&ev), [evt]);
    assert_eq!(hand_len(&g, P0), 2);
    let d = g.decision();
    assert_eq!((d.actor, d.phase), (P0, Phase::Counter));
    assert!(d.options.contains(&button(ButtonKind::ResolveAttack, -1)));
}

/// CR 7-1-1-4: an attacker that leaves the field during the Attack Step ends the battle.
#[test]
fn battle_ends_when_the_attacker_leaves_the_field() {
    let mut g = base().field(P0, &["C1"]).field(P1, &["BOUNCER"]).build();
    let c1 = uid(&g, P0, ZoneKind::Characters, "C1");
    act(&mut g, Action::Attack(c1));
    let l = leader(&g, P1);
    act(&mut g, Action::Pick(l));
    assert_eq!(g.decision().actor, P1);
    let ev = act(&mut g, Action::Pick(c1));
    assert!(ids(&g, P0, ZoneKind::Hand).contains(&c1));
    assert!(ev.contains(&Event::BattleEnded));
    assert_eq!((g.decision().actor, g.phase()), (P0, Phase::Main));
    assert_eq!(g.attacker(), None);
}

/// CR 10-1-5-3: a revealed [Trigger] resolves with its card in no area; then the card is trashed
/// and the battle ends.
#[test]
fn trigger_effect_runs_with_the_card_in_no_area() {
    let mut g = base()
        .field(P0, &["C1"])
        .rested_field(P1, &["C2"])
        .life(P1, &["TRIG"])
        .build();
    let (l1, c1) = (leader(&g, P0), uid(&g, P0, ZoneKind::Characters, "C1"));
    let trig = uid(&g, P1, ZoneKind::Life, "TRIG");
    let mine = uid(&g, P1, ZoneKind::Characters, "C2");
    act(&mut g, Action::Attack(l1));
    let l = leader(&g, P1);
    act(&mut g, Action::Pick(l));
    act(&mut g, button(ButtonKind::NoBlocker, -1));
    act(&mut g, button(ButtonKind::ResolveAttack, -1));
    act(&mut g, button(ButtonKind::Trigger, -1));
    assert_eq!(g.phase(), Phase::LifeTrigger);
    assert_eq!(g.effect().map(|e| e.card), Some(trig));
    assert_eq!(
        (g.attacker(), g.defender()),
        (Some(l1), Some(leader(&g, P1)))
    );
    assert!(g.decision().options.contains(&Action::Pick(c1)));
    for z in ZoneKind::ALL {
        assert!(!ids(&g, P1, z).contains(&trig), "in no area, not in {z:?}");
    }
    assert!(
        !g.decision().options.contains(&Action::Pick(mine)),
        "P1's own C2 isn't an enemy"
    );
    act(&mut g, button(ButtonKind::SelectEnemyCharacters, 0));
    assert_eq!(ids(&g, P1, ZoneKind::Trash), [trig]);
    assert_eq!(hand_len(&g, P1), 1, "the Trigger's Then step drew");
    assert_eq!((g.decision().actor, g.phase()), (P0, Phase::Main));
}

/// A seat copy taken mid-effect keeps the effect: same source, step and options for the seat
/// deciding, and the card already picked still names a card in the hand, whichever card the copy
/// dealt there.
#[test]
fn seat_copy_keeps_the_active_effect() {
    let mut g = base()
        .hand(P0, &["TOLL", "C1", "C2"])
        .hand(P1, &["C1", "C2"])
        .don(P0, 1, 0, 9)
        .build();
    let c = uid(&g, P0, ZoneKind::Hand, "TOLL");
    act(&mut g, Action::Deploy(c));
    let c1 = uid(&g, P0, ZoneKind::Hand, "C1");
    act(&mut g, Action::Pick(c1));
    for viewer in Seat::BOTH {
        for seed in 0..20 {
            let mut copy = g.seat_copy(viewer, seed);
            let (e, real) = (copy.effect().unwrap(), g.effect().unwrap());
            assert_eq!((e.card, e.step), (real.card, real.step));
            if viewer == P0 {
                assert_eq!(copy.decision(), g.decision());
                assert_eq!(e.targets, real.targets);
            }
            let picked = e.targets[0];
            assert!(
                ids(&copy, P0, ZoneKind::Hand).contains(&picked),
                "seed {seed}"
            );
            let other = ids(&copy, P0, ZoneKind::Hand)
                .into_iter()
                .find(|&u| u != picked)
                .unwrap();
            act(&mut copy, Action::Pick(other));
            assert_eq!(
                ids(&copy, P0, ZoneKind::Trash).len(),
                2,
                "seed {seed}: both from hand"
            );
            assert_eq!(hand_len(&copy, P0), 2, "then drew 2");
        }
    }
}

/// `Event::Played` names the area the card was played from: a hand, or the trash for an effect.
#[test]
fn played_names_the_area_it_came_from() {
    let mut g = Scenario::new(db(), ["L1", "L2"])
        .deck(P0, &["C1"; 3])
        .deck(P1, &["C1"; 3])
        .hand(P0, &["RAISE"])
        .trash(P0, &["C2"])
        .don(P0, 10, 0, 0)
        .build();
    let raise = uid(&g, P0, ZoneKind::Hand, "RAISE");
    let c2 = uid(&g, P0, ZoneKind::Trash, "C2");
    let ev = act(&mut g, Action::Deploy(raise));
    assert!(ev.contains(&Event::Played {
        uid: raise,
        from: ZoneKind::Hand
    }));
    let ev = act(&mut g, Action::Pick(c2));
    assert!(
        ev.contains(&Event::Played {
            uid: c2,
            from: ZoneKind::Trash
        }),
        "{ev:?}"
    );
}
