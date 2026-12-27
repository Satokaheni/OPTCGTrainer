//! The order effect settings run in, effect plays into a full field, deck-out during an effect, and
//! what each player knows after a look or a reveal. Rule numbers are from
//! `data/rules/comprehensive_rules.txt` (v1.2.1); sim lines from the 1.45a `GameplayLogicScript.cs`.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

use optcg_cards::CardDb;
use optcg_cards::testing::{real_db, test_db};
use optcg_core::EndReason;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::effects::order::FLAG_ORDER;
use optcg_core::events::Event;
use optcg_core::knowledge::Knowledge;
use optcg_core::phase::Phase;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};
use serde_json::{Value, json};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const ORDER: Uid = 1_000_000;
const FILLER: &str = "OP02-060";

fn button(kind: ButtonKind, choice: i8) -> Action {
    Action::Button { kind, choice }
}

fn finalize() -> Action {
    button(ButtonKind::FinalizeTopDeck, -1)
}

fn act(g: &mut Game, a: Action) -> Vec<Event> {
    let ev = g
        .apply(&a)
        .unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
    for o in &g.decision().options {
        assert!(g.why_not(o).is_none(), "offered {o:?} is accepted");
    }
    ev
}

fn ids(g: &Game, seat: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone(seat, z).into_iter().map(|(u, _)| u).collect()
}

fn leader(g: &Game, seat: Seat) -> Uid {
    ids(g, seat, ZoneKind::Leader)[0]
}

/// (flag, line in `DoV3ActionStep`, the text on that line).
const SIM_FLAGS: [(&str, usize, &str); 58] = [
    ("EndCombat", 691, "effect.EndCombat)"),
    ("StartTopDeck", 695, "effect.StartTopDeck > 0"),
    (
        "StartTopDeckFromTrash",
        715,
        "effect.StartTopDeckFromTrash)",
    ),
    ("DonTap", 731, "V3ActionDonToTap(acaAction) > 0"),
    ("OppNoOnPlayToTurnEnd", 746, "effect.OppNoOnPlayToTurnEnd)"),
    ("DrawCards", 756, "effect.DrawCards > 0"),
    ("MillDeck", 768, "effect.MillDeck > 0"),
    ("CleanUpTopDeck", 819, "effect.CleanUpTopDeck)"),
    ("Heal", 837, "effect.Heal > 0"),
    ("TrashTopLife", 842, "effect.TrashTopLife)"),
    ("TrashOppLife", 894, "effect.TrashOppLife > 0"),
    ("FlipTopLifeUp", 903, "effect.FlipTopLifeUp > 0"),
    ("GainActiveDon", 943, "effect.GainActiveDon > 0"),
    ("GainRestedDon", 956, "effect.GainRestedDon > 0"),
    ("TakeTopLife", 1004, "effect.TakeTopLife &&"),
    ("DealDamage", 1023, "effect.DealDamage)"),
    ("TakeBottomLife", 1074, "effect.TakeBottomLife &&"),
    ("TrashTopDeck", 1107, "effect.TrashTopDeck)"),
    (
        "CantPlayAnyCharactersToField",
        1135,
        "effect.CantPlayAnyCharactersToField)",
    ),
    ("TrashSelf", 1155, "effect.TrashSelf && !acaAction.bFree"),
    ("RestSelf", 1177, "effect.RestSelf)"),
    ("DeploySelf", 1211, "effect.DeploySelf)"),
    ("DeployCharacter", 1288, "effect.DeployCharacter &&"),
    ("AttachRestedDon", 1380, "effect.AttachRestedDon)"),
    ("BecomeDefenderCharacter", 1416, "effect.BecomeDefenderCharacter)"),
    ("Rest", 1429, "effect.Rest)"),
    ("RevealCard", 1489, "effect.RevealCard)"),
    ("Activate", 1501, "effect.Activate)"),
    ("CantAttack", 1541, "effect.CantAttack)"),
    ("CantRest", 1584, "effect.CantRest)"),
    ("ChangeCost", 1600, "effect.ChangeCost != 0"),
    ("ChangeCostToOppEnd", 1629, "effect.ChangeCostToOppEnd != 0"),
    ("BuffPower", 1639, "effect.BuffPower != 0"),
    ("BuffPowerToOwnersEnd", 1655, "effect.BuffPowerToOwnersEnd != 0"),
    ("BuffPowerToOppEnd", 1687, "effect.BuffPowerToOppEnd != 0"),
    ("BuffCombatPower", 1703, "effect.BuffCombatPower != 0"),
    ("BuffCombatXPerPrevTargets", 1719, "effect.BuffCombatXPerPrevTargets != 0"),
    ("SetBasePower", 1780, "effect.SetBasePower != 0"),
    ("GainBanish", 1820, "effect.GainBanish)"),
    ("GainBlockerToOppEnd", 1838, "effect.GainBlockerToOppEnd)"),
    ("LoseBlocker", 1847, "effect.LoseBlocker)"),
    ("GainRush", 1934, "effect.GainRush)"),
    ("GainUnblockable", 1974, "effect.GainUnblockable)"),
    ("GainCanAttackActive", 1983, "effect.GainCanAttackActive)"),
    ("GainDoubleAttack", 2013, "effect.GainDoubleAttack)"),
    ("Freeze", 2022, "effect.Freeze)"),
    ("Silence", 2062, "effect.Silence)"),
    ("SilenceToOwnersEnd", 2072, "effect.SilenceToOwnersEnd)"),
    ("TrashCard", 2082, "effect.TrashCard)"),
    ("KOCard", 2144, "effect.KOCard)"),
    ("KOIfCostXOrLess", 2183, "effect.KOIfCostXOrLess > 0"),
    ("SendToHand", 2213, "effect.SendToHand)"),
    ("SendToTopLife", 2299, "effect.SendToTopLife)"),
    ("SendToBottomLife", 2420, "effect.SendToBottomLife)"),
    ("SendToDeckBottom", 2466, "effect.SendToDeckBottom)"),
    ("SendToDeckTop", 2561, "effect.SendToDeckTop)"),
    ("ForceOpponent", 2609, "effect.ForceOpponent)"),
    ("QueueUpEndOfTurnAction", 2621, "effect.QueueUpEndOfTurnAction != 0"),
];

/// `FLAG_ORDER` is the order of the implemented flags in 1.45a `DoV3ActionStep` (634-2627). The
/// line numbers are checked against the decompiled file, so a wrong one fails here.
#[test]
fn flag_order_matches_sim() {
    let names: Vec<&str> = SIM_FLAGS.iter().map(|&(n, _, _)| n).collect();
    assert_eq!(FLAG_ORDER, names);
    let home = std::env::var("HOME").expect("HOME is set");
    let path: PathBuf = [
        home.as_str(),
        "Work/optcg-recon/decompiled-1.45a/GameplayLogicScript.cs",
    ]
    .iter()
    .collect();
    let Ok(file) = std::fs::read_to_string(&path) else {
        println!("skipped the line check: no decompiled sim at {}", path.display());
        return;
    };
    let lines: Vec<&str> = file.lines().collect();
    assert!(lines[633].contains("private void DoV3ActionStep"));
    let mut last = 0;
    for (flag, line, text) in SIM_FLAGS {
        assert!(
            lines[line - 1].contains(text),
            "{flag}: line {line} is {:?}",
            lines[line - 1]
        );
        assert!(line > last, "{flag} comes after the flag before it");
        last = line;
    }
}

fn step(details: Value, target: Value, effect: Value) -> Value {
    json!({ "details": details, "target": target, "effect": effect })
}

/// `L1`/`L2` leaders, vanilla `C1`, and the synthetic effect cards these tests need.
fn db() -> Arc<CardDb> {
    let mut lines = String::new();
    let mut add = |id: &str, def: Value| {
        lines.push_str(&format!("{id}\t{}\n", json!({ "cardDefinition": def })));
    };
    let character = |name: &str, cost: u8, actions: Value| json!({ "cardType": 1, "characterName": name, "cardCost": cost, "cardPower": 3000, "actionV3s": actions });
    add(
        "L1",
        json!({ "cardType": 0, "characterName": "Leader One", "cardLife": 5, "cardPower": 5000 }),
    );
    add(
        "L2",
        json!({ "cardType": 0, "characterName": "Leader Two", "cardLife": 4, "cardPower": 5000 }),
    );
    add("C1", character("Plain", 1, json!([])));
    add("C3", character("Plain Three", 3, json!([])));
    add("C5", character("Plain Five", 5, json!([])));
    // On Play: trash up to 1 card from your hand and draw 1, in one step.
    add(
        "SWAP",
        character(
            "Swap",
            1,
            json!([{ "proc": { "OnPlay": true }, "steps": [
                step(json!({ "NoCancel": true }),
                     json!([{ "TargetCount": 1, "HandCard": true, "FriendlyOnly": true }]),
                     json!({ "TrashCard": true, "DrawCards": 1 }))
            ] }]),
        ),
    );
    // Two [When Attacking] effects: trash this card, and draw 1.
    add(
        "LEAVER",
        character(
            "Leaver",
            1,
            json!([
                { "proc": { "OnAttack": true }, "steps": [step(json!({}), json!([]), json!({ "TrashSelf": true }))] },
                { "proc": { "OnAttack": true }, "steps": [step(json!({}), json!([]), json!({ "DrawCards": 1 }))] }
            ]),
        ),
    );
    // While on the field, Characters of cost 3 or 4 can't attack.
    add(
        "WARDEN",
        character(
            "Warden",
            1,
            json!([{ "proc": { "Passive": true }, "steps": [
                step(json!({}), json!([{ "DeployedCharacter": true, "CostOrLess": 4, "CostOrMore": 3 }]),
                     json!({ "FieldCantAttack": true }))
            ] }]),
        ),
    );
    let named = |name: &str, cost: u8| json!({ "cardType": 1, "characterName": name, "cardCost": cost, "cardPower": 3000 });
    add("TWIN", named("Twin", 1));
    add("TWIN2", named("Twin", 2));
    let up_to_1 = |extra: Value| {
        let mut t = json!({ "TargetCount": 1 });
        t.as_object_mut()
            .expect("an object")
            .extend(extra.as_object().expect("an object").clone());
        json!([t])
    };
    let from_hand = json!({ "HandCard": true, "FriendlyOnly": true, "OnlyTypes": [1] });
    // [Activate: Main] Play up to 1 Character from hand. Then, play up to 1 more with another name.
    add(
        "PAIR",
        character(
            "Pair",
            1,
            json!([{ "proc": { "ActivateMain": true }, "steps": [
                step(json!({ "NoCancel": true }), up_to_1(from_hand.clone()), json!({ "DeployCharacter": true })),
                step(json!({ "NoCancel": true, "HasPreviousTargets": true }),
                     up_to_1(json!({ "HandCard": true, "FriendlyOnly": true, "OnlyTypes": [1], "NoDuplicateNames": true })),
                     json!({ "DeployCharacter": true }))
            ] }]),
        ),
    );
    // On Play: negate up to 1 of your opponent's Characters.
    add(
        "HUSH",
        character(
            "Hush",
            1,
            json!([{ "proc": { "OnPlay": true }, "steps": [
                step(json!({ "NoCancel": true }), up_to_1(json!({ "DeployedCharacter": true, "EnemyOnly": true })),
                     json!({ "Silence": true }))
            ] }]),
        ),
    );
    add(
        "KOER",
        character(
            "Koer",
            1,
            json!([{ "proc": { "OnKO": true }, "steps": [step(json!({}), json!([]), json!({ "DrawCards": 1 }))] }]),
        ),
    );
    add(
        "DRAWER",
        character(
            "Drawer",
            1,
            json!([{ "proc": { "OnPlay": true }, "steps": [step(json!({}), json!([]), json!({ "DrawCards": 1 }))] }]),
        ),
    );
    // On Play: play up to 1 Character from hand, then return up to 1 of your Characters to hand.
    add(
        "RECALL",
        character(
            "Recall",
            1,
            json!([{ "proc": { "OnPlay": true }, "steps": [
                step(json!({ "NoCancel": true }), up_to_1(from_hand), json!({ "DeployCharacter": true })),
                step(json!({ "NoCancel": true }), up_to_1(json!({ "DeployedCharacter": true, "FriendlyOnly": true })),
                     json!({ "SendToHand": true }))
            ] }]),
        ),
    );
    // On Play: trash up to 1 card from a hand, and play up to 1 Character from a hand; either
    // player's hand may be chosen.
    add(
        "GRABBY",
        character(
            "Grabby",
            1,
            json!([{ "proc": { "OnPlay": true }, "steps": [
                step(json!({ "NoCancel": true }), up_to_1(json!({ "HandCard": true })), json!({ "TrashCard": true })),
                step(json!({ "NoCancel": true }), up_to_1(json!({ "HandCard": true, "OnlyTypes": [1] })),
                     json!({ "DeployCharacter": true }))
            ] }]),
        ),
    );
    test_db(&lines)
}

fn synthetic() -> Scenario {
    Scenario::new(db(), ["L1", "L2"])
        .turn(3, P0)
        .deck(P0, &["C1", "C1", "C1", "C1"])
        .deck(P1, &["C1", "C1", "C1", "C1"])
}

/// Sim `DoV3ActionStep` 756 and 2082: in one step, `DrawCards` runs before `TrashCard`, whatever
/// the card text's order.
#[test]
fn two_flags_one_step_run_in_sim_order() {
    let mut g = synthetic()
        .hand(P0, &["SWAP", "C3"])
        .don(P0, 1, 0, 9)
        .build();
    let (swap, c3) = (
        uid(&g, P0, ZoneKind::Hand, "SWAP"),
        uid(&g, P0, ZoneKind::Hand, "C3"),
    );
    act(&mut g, Action::Deploy(swap));
    let ev = act(&mut g, Action::Pick(c3));
    let drew = ev
        .iter()
        .position(|e| matches!(e, Event::Drew { .. }))
        .expect("drew");
    let trashed = ev
        .iter()
        .position(|e| matches!(e, Event::Moved { uid, to: ZoneKind::Trash, .. } if *uid == c3))
        .expect("trashed");
    assert!(drew < trashed, "{ev:?}");
}

/// CR 8-1-3-1-3 (D012): a [When Attacking] effect still waiting when its attacker leaves the field
/// is not activated. The sim's `ClearInvalidV3` 33236 keeps it; the engine drops it.
#[test]
fn when_attacking_dropped_once_the_attacker_left() {
    let mut g = synthetic().field(P0, &["LEAVER"]).build();
    let leaver = uid(&g, P0, ZoneKind::Characters, "LEAVER");
    act(&mut g, Action::Attack(leaver));
    let l2 = leader(&g, P1);
    act(&mut g, Action::Pick(l2));
    assert_eq!(
        g.decision().options,
        [Action::Pick(ORDER), Action::Pick(ORDER + 1)]
    );
    let ev = act(&mut g, Action::Pick(ORDER));
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&leaver));
    assert!(
        !ev.iter().any(|e| matches!(e, Event::Drew { .. })),
        "the draw effect is dropped: {ev:?}"
    );
    assert!(ev.contains(&Event::BattleEnded));
    assert_eq!(g.phase(), Phase::Main);
}

/// Sim `FieldPreventsAttacking` 8336: a passive `FieldCantAttack` stops every Character that
/// matches its target, on both sides, from attacking.
#[test]
fn field_cant_attack_stops_matching_characters() {
    let mut g = synthetic()
        .field(P0, &["WARDEN", "C3", "C5"])
        .field(P1, &["C3"])
        .build();
    let (c3, c5) = (
        uid(&g, P0, ZoneKind::Characters, "C3"),
        uid(&g, P0, ZoneKind::Characters, "C5"),
    );
    let d = g.decision().options.clone();
    assert!(!d.contains(&Action::Attack(c3)));
    assert!(d.contains(&Action::Attack(c5)));
    assert_eq!(
        g.why_not(&Action::Attack(c3)).map(|w| w.rule),
        Some("cant_attack")
    );
    act(&mut g, Action::EndTurn);
    let theirs = uid(&g, P1, ZoneKind::Characters, "C3");
    assert!(!g.decision().options.contains(&Action::Attack(theirs)));
}

fn real() -> Scenario {
    let deck = [FILLER; 8];
    Scenario::new(real_db(), ["OP09-042", "OP17-039"])
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
}

/// Review Focus 3, CR 3-7-6-1 and sim `ActionV3StepNeedsToDeploySwap` 30619: an effect that plays a
/// 6th Character asks which Character to trash, as a play from hand does. The trash is rule
/// processing: no K.O. (CR 3-7-6-1-1).
#[test]
fn effect_deploy_into_full_field_asks_for_swap() {
    let mut g = real()
        .hand(P0, &["OP16-051", FILLER])
        .field(P0, &[FILLER, FILLER, FILLER, FILLER, FILLER])
        .don(P0, 5, 0, 5)
        .build();
    let (l, mohji) = (leader(&g, P0), uid(&g, P0, ZoneKind::Hand, "OP16-051"));
    let cost = ids(&g, P0, ZoneKind::Hand)[1];
    act(&mut g, Action::Activate { card: l, choice: 0 });
    act(&mut g, Action::Pick(cost));
    assert_eq!(g.don(P0).active, 0, "5 DON!! rested");
    act(&mut g, Action::Pick(mohji));
    let field = ids(&g, P0, ZoneKind::Characters);
    let want: Vec<Action> = field.iter().map(|&u| Action::Pick(u)).collect();
    assert_eq!(
        g.decision().options,
        want,
        "only the Character to trash, no Cancel"
    );
    assert_eq!(g.card(mohji).known, [Knowledge::FULL; 2], "revealed first");
    assert_eq!(g.phase(), Phase::Main);
    let ev = act(&mut g, Action::Pick(field[2]));
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&field[2]));
    assert!(!ev.iter().any(|e| matches!(e, Event::KOd { .. })));
    assert!(ids(&g, P0, ZoneKind::Characters).contains(&mohji));
    assert_eq!(ids(&g, P0, ZoneKind::Characters).len(), 5);
    assert!(
        ev.iter()
            .any(|e| matches!(e, Event::EffectStarted { uid, .. } if *uid == mohji)),
        "the played card's [On Play] resolves next"
    );
}

/// Review Focus 2, CR 1-2-2 and D005: a draw-2 effect on a 1-card deck takes the card and finishes;
/// the loss lands at the rule check after the move, never halfway through the step.
#[test]
fn deck_out_during_effect_ends_at_rule_check() {
    let mut g = real()
        .hand(P0, &["OP16-051"])
        .deck(P0, &[FILLER])
        .don(P0, 6, 0, 4)
        .build();
    let mohji = uid(&g, P0, ZoneKind::Hand, "OP16-051");
    let top = ids(&g, P0, ZoneKind::Deck)[0];
    let ev = act(&mut g, Action::Deploy(mohji));
    let drew: Vec<&Event> = ev
        .iter()
        .filter(|e| matches!(e, Event::Drew { .. }))
        .collect();
    assert_eq!(drew, [&Event::Drew { seat: P0, uid: top }]);
    let ended = ev
        .iter()
        .position(|e| *e == Event::EffectEnded { uid: mohji })
        .expect("the effect finished");
    let over = ev
        .iter()
        .position(|e| matches!(e, Event::GameOver(_)))
        .expect("the game ended");
    assert!(ended < over);
    let outcome = g.outcome().expect("over");
    assert_eq!(
        (outcome.winner, outcome.reason),
        (Some(P1), EndReason::DeckOut)
    );

    // Alvida's draw 2 then asks what to play: the loss comes at that rule check, with the card
    // drawn in hand.
    let mut g = real()
        .hand(P0, &["EB05-021"])
        .deck(P0, &[FILLER])
        .don(P0, 9, 0, 1)
        .build();
    let alvida = uid(&g, P0, ZoneKind::Hand, "EB05-021");
    act(&mut g, Action::Deploy(alvida));
    assert_eq!(ids(&g, P0, ZoneKind::Hand), [top]);
    assert_eq!(g.outcome().map(|o| o.reason), Some(EndReason::DeckOut));
}

/// CR 11-3-2 with OP09-056's "reveal": the card added to hand is known to both players, so the
/// opponent's view lists it until it leaves the hand.
#[test]
fn revealed_pick_known_to_opponent() {
    let mut g = real()
        .hand(P0, &["OP09-056"])
        .deck(P0, &[FILLER, "OP16-051", FILLER, FILLER, FILLER])
        .don(P0, 1, 0, 9)
        .build();
    let mr3 = uid(&g, P0, ZoneKind::Hand, "OP09-056");
    let mohji = uid(&g, P0, ZoneKind::Deck, "OP16-051");
    act(&mut g, Action::Deploy(mr3));
    act(&mut g, Action::Pick(mohji));
    let idx = g.card(mohji).card;
    assert_eq!(g.view(P1).opp_known_hand.get(&idx), Some(&1));
    assert_eq!(g.card(mohji).known, [Knowledge::FULL; 2]);
}

/// CR 11-3-1: the cards OP17-050 looks at are known to its owner, in place, and to nobody else.
/// The looker's seat copies keep them; the opponent's copies re-deal them.
#[test]
fn looked_cards_known_only_to_looker() {
    let mut g = real()
        .hand(P0, &["OP17-050"])
        .deck(
            P0,
            &["OP16-051", "OP09-056", FILLER, "EB05-021", "OP09-048"],
        )
        .don(P0, 1, 0, 9)
        .build();
    let streusen = uid(&g, P0, ZoneKind::Hand, "OP17-050");
    let top2: Vec<Uid> = ids(&g, P0, ZoneKind::Deck)[..2].to_vec();
    act(&mut g, Action::Deploy(streusen));
    assert_eq!(g.shown(), top2);
    for &u in &top2 {
        assert_eq!(g.card(u).known, [Knowledge::FULL, Knowledge::NONE]);
    }
    let mut opp_saw = BTreeSet::new();
    for seed in 0..40 {
        let mine = g.seat_copy(P0, seed);
        assert_eq!(ids(&mine, P0, ZoneKind::Deck)[..2], top2[..], "seed {seed}");
        for &u in &top2 {
            assert_eq!(mine.card(u), g.card(u));
        }
        let theirs = g.seat_copy(P1, seed);
        opp_saw.insert(ids(&theirs, P0, ZoneKind::Deck)[..2].to_vec());
    }
    assert!(opp_saw.len() > 1, "the opponent's copies re-deal the top 2");
}

/// CR 3-1-7, 3-1-8 and the OP06 Q&A: Characters placed at the bottom of their owner's deck
/// together are ordered by their owner, even when the opponent used the Event, and the opponent
/// knows which cards they are but not their order. The opponent's seat copies re-deal the two among
/// their own two places only; the owner's keep them.
#[test]
fn opponent_knows_bottom_cards_not_order() {
    let mut g = real()
        .hand(P0, &["OP06-058"])
        .field(P1, &["OP16-051", "OP09-048", FILLER])
        .don(P0, 7, 0, 3)
        .build();
    let tiger = uid(&g, P0, ZoneKind::Hand, "OP06-058");
    let (a, b) = (
        uid(&g, P1, ZoneKind::Characters, "OP16-051"),
        uid(&g, P1, ZoneKind::Characters, "OP09-048"),
    );
    act(
        &mut g,
        Action::Activate {
            card: tiger,
            choice: 0,
        },
    );
    assert_eq!(g.don(P0).active, 0, "7 DON!! rested");
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&tiger));
    act(&mut g, Action::Pick(a));
    act(&mut g, Action::Pick(b));
    let d = g.decision().clone();
    assert_eq!(d.actor, P1, "the owner orders them");
    let mut opts = d.options.clone();
    opts.sort_by_key(|o| format!("{o:?}"));
    let mut want = vec![finalize(), Action::Pick(a), Action::Pick(b)];
    want.sort_by_key(|o| format!("{o:?}"));
    assert_eq!(opts, want);
    act(&mut g, Action::Pick(b));
    let deck = ids(&g, P1, ZoneKind::Deck);
    assert_eq!(
        deck[deck.len() - 2..],
        [b, a],
        "b above a; the last card placed itself"
    );
    assert_eq!(g.phase(), Phase::Main);
    assert_eq!(g.decision().actor, P0);
    let hidden_order = Knowledge {
        identity: true,
        position: false,
    };
    for u in [a, b] {
        assert_eq!(g.card(u).known, [hidden_order, Knowledge::FULL]);
    }
    let mut orders = BTreeSet::new();
    for seed in 0..40 {
        let c = g.seat_copy(P0, seed);
        let deck = ids(&c, P1, ZoneKind::Deck);
        let bottom = deck[deck.len() - 2..].to_vec();
        let mut sorted = bottom.clone();
        sorted.sort_unstable();
        let mut ab = vec![a, b];
        ab.sort_unstable();
        assert_eq!(sorted, ab, "seed {seed}: the two stay in their own places");
        orders.insert(bottom);
        let own = g.seat_copy(P1, seed);
        let deck = ids(&own, P1, ZoneKind::Deck);
        assert_eq!(deck[deck.len() - 2..], [b, a], "the owner knows the order");
    }
    assert_eq!(orders.len(), 2, "the opponent's copies use both orders");
}

/// Sim `DoV3ActionStep` 1297: the Character trashed to make room is dropped from the chosen cards,
/// so it is never a previous target. Here it would otherwise rule out the other "Twin" by name.
#[test]
fn deploy_swap_victim_is_not_a_previous_target() {
    let mut g = synthetic()
        .field(P0, &["PAIR", "C1", "C1", "C1", "TWIN"])
        .hand(P0, &["C3", "TWIN2"])
        .build();
    let pair = uid(&g, P0, ZoneKind::Characters, "PAIR");
    let twin = uid(&g, P0, ZoneKind::Characters, "TWIN");
    let (c3, twin2) = (
        uid(&g, P0, ZoneKind::Hand, "C3"),
        uid(&g, P0, ZoneKind::Hand, "TWIN2"),
    );
    act(
        &mut g,
        Action::Activate {
            card: pair,
            choice: 0,
        },
    );
    act(&mut g, Action::Pick(c3));
    act(&mut g, Action::Pick(twin));
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&twin));
    assert_eq!(g.effect().map(|e| e.targets), Some(vec![c3]));
    assert!(
        g.decision().options.contains(&Action::Pick(twin2)),
        "{:?}",
        g.decision().options
    );
}

/// Sim `QueueUpOnKOActions` 26312 runs before the K.O.'d card moves: a negated Character's
/// [On K.O.] doesn't activate (CR 10-2-1, sim `CanUseV3Action` 2633).
#[test]
fn negated_character_activates_no_on_ko() {
    let mut g = synthetic()
        .hand(P0, &["HUSH"])
        .field(P0, &["C5"])
        .rested_field(P1, &["KOER"])
        .don(P0, 1, 0, 9)
        .build();
    let hush = uid(&g, P0, ZoneKind::Hand, "HUSH");
    let (c5, koer) = (
        uid(&g, P0, ZoneKind::Characters, "C5"),
        uid(&g, P1, ZoneKind::Characters, "KOER"),
    );
    act(&mut g, Action::Deploy(hush));
    act(&mut g, Action::Pick(koer));
    assert!(g.card(koer).silenced);
    act(&mut g, Action::Attack(c5));
    act(&mut g, Action::Pick(koer));
    act(&mut g, button(ButtonKind::NoBlocker, -1));
    let ev = act(&mut g, button(ButtonKind::ResolveAttack, -1));
    assert!(ev.contains(&Event::KOd { uid: koer }));
    assert!(
        !ev.iter().any(|e| matches!(e, Event::EffectStarted { .. })),
        "{ev:?}"
    );
    assert!(ids(&g, P1, ZoneKind::Hand).is_empty());
}

/// Sim `ClearInvalidV3`: an [On Play] still waiting when its Character has left the field is
/// dropped.
#[test]
fn pending_on_play_dropped_once_its_character_left() {
    let mut g = synthetic()
        .hand(P0, &["RECALL", "DRAWER"])
        .don(P0, 1, 0, 9)
        .build();
    let recall = uid(&g, P0, ZoneKind::Hand, "RECALL");
    let drawer = uid(&g, P0, ZoneKind::Hand, "DRAWER");
    act(&mut g, Action::Deploy(recall));
    act(&mut g, Action::Pick(drawer));
    assert!(ids(&g, P0, ZoneKind::Characters).contains(&drawer));
    let ev = act(&mut g, Action::Pick(drawer));
    assert_eq!(ids(&g, P0, ZoneKind::Hand), [drawer]);
    assert!(
        !ev.iter()
            .any(|e| matches!(e, Event::EffectStarted { uid, .. } if *uid == drawer)),
        "{ev:?}"
    );
    assert_eq!(g.phase(), Phase::Main);
}

/// Sim `DoV3ActionStep` 2086 and 1300: trashing from hand and playing from hand only ever take the
/// resolving player's own cards, whatever the target allows.
#[test]
fn hand_effects_only_take_the_resolving_players_cards() {
    let mut g = synthetic()
        .hand(P0, &["GRABBY"])
        .hand(P1, &["C1", "C3"])
        .don(P0, 1, 0, 9)
        .build();
    let grabby = uid(&g, P0, ZoneKind::Hand, "GRABBY");
    let theirs = ids(&g, P1, ZoneKind::Hand);
    act(&mut g, Action::Deploy(grabby));
    act(&mut g, Action::Pick(theirs[0]));
    act(&mut g, Action::Pick(theirs[1]));
    assert_eq!(
        ids(&g, P1, ZoneKind::Hand),
        theirs,
        "neither trashed nor played"
    );
    assert_eq!(ids(&g, P0, ZoneKind::Characters), [grabby]);
}
