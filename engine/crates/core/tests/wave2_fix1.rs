// Repairs of card wave 2 after its review (C1 to C4, I1, I2, I4): the review's tests, kept as they
// were written, then the tests of this repair. Sim lines are 1.46b `GameplayLogicScript.cs`.


use std::sync::Arc;

use optcg_cards::testing::{set_db, test_db};
fn real_db() -> Arc<CardDb> { set_db("1.46b") }
use optcg_cards::CardDb;
use optcg_core::actions::{Action, ButtonKind, DonSpot};
use optcg_core::events::Event;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};
use serde_json::{Value, json};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const ROCKS: &str = "OP17-039";
const BUGGY: &str = "OP09-042";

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

fn picks(g: &Game) -> Vec<Uid> {
    g.decision()
        .options
        .iter()
        .filter_map(|a| match *a {
            Action::Pick(u) => Some(u),
            _ => None,
        })
        .collect()
}

fn don_picks(g: &Game) -> Vec<DonSpot> {
    g.decision()
        .options
        .iter()
        .filter_map(|a| match *a {
            Action::PickDon(s) => Some(s),
            _ => None,
        })
        .collect()
}

fn has_button(g: &Game, kind: ButtonKind) -> bool {
    g.decision()
        .options
        .iter()
        .any(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind))
}





/// No effect asks anything: the player is back at the Main Phase.
fn done(g: &Game) -> bool {
    g.decision().options.contains(&Action::EndTurn)
}

fn play(g: &mut Game, id: &str) -> Vec<Event> {
    let card = uid(g, P0, ZoneKind::Hand, id);
    act(g, Action::Deploy(card))
}

fn base_for(db: Arc<CardDb>, leaders: [&str; 2], filler: &str) -> Scenario {
    let deck = [filler; 8];
    Scenario::new(db, leaders)
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[filler, filler])
        .life(P1, &[filler, filler])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

fn base() -> Scenario {
    base_for(real_db(), [ROCKS, BUGGY], FILLER)
}

fn step(details: Value, target: Value, effect: Value) -> Value {
    json!({ "details": details, "target": target, "effect": effect })
}

fn line(id: &str, def: Value) -> String {
    format!("{id}\t{}\n", json!({ "cardDefinition": def }))
}

/// Made-up cards: `L1`/`L2` Leaders, `C1` a vanilla Character, `S1` and `S3` Stages of cost 1 and 3,
/// and one card for each effect the tests drive, as [On Play] unless the name says otherwise.
fn made_up() -> Arc<CardDb> {
    let character = |name: &str, cost: u8, actions: Value| {
        json!({ "cardType": 1, "characterName": name, "cardCost": cost, "cardPower": 3000, "actionV3s": actions })
    };
    let stage = |name: &str, cost: u8| json!({ "cardType": 3, "characterName": name, "cardCost": cost });
    let on_play = |s: Value| json!([{ "proc": { "OnPlay": true }, "steps": [s] }]);
    let mut lines = String::new();
    let mut add = |id: &str, def: Value| lines.push_str(&line(id, def));
    add("L1", json!({ "cardType": 0, "characterName": "Leader One", "cardLife": 5, "cardPower": 5000 }));
    add("L2", json!({ "cardType": 0, "characterName": "Leader Two", "cardLife": 5, "cardPower": 5000 }));
    add("C1", character("Plain", 1, json!([])));
    add("S1", stage("Small Stage", 1));
    add("S3", stage("Big Stage", 3));
    add("RUSH", character("Rusher", 1, on_play(step(json!({}), json!([{ "AutoSelf": true }]), json!({ "GainRush": true })))));
    add("HEAL2", character("Healer", 1, on_play(step(json!({}), json!([]), json!({ "Heal": 2 })))));
    add("GAD2", character("Giver", 0, on_play(step(json!({}), json!([]), json!({ "GainActiveDon": 2 })))));
    add(
        "KOSTAGE",
        character(
            "Stage Breaker",
            1,
            on_play(step(
                json!({ "NoCancel": true }),
                json!([{ "TargetCount": 1, "StageCard": true, "CostOrLess": 1 }]),
                json!({ "KOCard": true }),
            )),
        ),
    );
    add(
        "RESTSTAGE",
        character(
            "Stage Rester",
            1,
            on_play(step(
                json!({ "NoCancel": true }),
                json!([{ "TargetCount": 1, "StageCard": true, "EnemyOnly": true }]),
                json!({ "Rest": true }),
            )),
        ),
    );
    add(
        "BOUNCESTAGE",
        character(
            "Stage Bouncer",
            1,
            on_play(step(
                json!({ "NoCancel": true }),
                json!([{ "TargetCount": 1, "StageCard": true }]),
                json!({ "SendToHand": true }),
            )),
        ),
    );
    add(
        "ACTCHAR",
        character(
            "Waker",
            1,
            on_play(step(
                json!({ "NoCancel": true }),
                json!([{ "TargetCount": 2, "DeployedCharacter": true, "StageCard": true, "Leader": true, "FriendlyOnly": true, "RestedOnly": true }]),
                json!({ "Activate": true }),
            )),
        ),
    );
    add(
        "FREEZE",
        character(
            "Freezer",
            1,
            on_play(step(
                json!({ "NoCancel": true }),
                json!([{ "TargetCount": 1, "DeployedCharacter": true, "StageCard": true, "EnemyOnly": true, "RestedOnly": true }]),
                json!({ "Freeze": true }),
            )),
        ),
    );
    let on_play2 = |steps: Vec<Value>| json!([{ "proc": { "OnPlay": true }, "steps": steps }]);
    let don_target = |extra: Value| {
        let mut t = json!({ "DonAreaCard": true });
        t.as_object_mut().expect("an object").extend(extra.as_object().expect("an object").clone());
        json!([t])
    };
    add(
        "RESTDON2",
        character("Don Rester", 1, on_play(step(json!({ "NoCancel": true }), don_target(json!({ "TargetCount": 2, "FriendlyOnly": true, "ActiveOnly": true })), json!({ "Rest": true })))),
    );
    add(
        "RESTOPPDON",
        character("Opp Don Rester", 1, on_play(step(json!({ "NoCancel": true }), don_target(json!({ "TargetCount": 1, "EnemyOnly": true, "ActiveOnly": true })), json!({ "Rest": true })))),
    );
    add(
        "ACTDON",
        character("Don Waker", 1, on_play(step(json!({ "NoCancel": true }), don_target(json!({ "TargetCount": 2, "RestedOnly": true })), json!({ "Activate": true })))),
    );
    add(
        "FREEZEDON",
        character("Don Freezer", 1, on_play(step(json!({ "NoCancel": true }), don_target(json!({ "TargetCount": 1, "EnemyOnly": true, "RestedOnly": true })), json!({ "Freeze": true })))),
    );
    let minus = |n: u8, target: Value| {
        step(json!({ "Required": true, "FullTargetsRequired": [0] }), target, json!({ "DonMinus": n }))
    };
    let any_don = json!([{ "AttachedDon": true, "DonAreaCard": true, "FriendlyOnly": true }]);
    add("MINUS2", character("Minus Two", 1, on_play2(vec![minus(2, any_don.clone()), step(json!({}), json!([]), json!({ "DrawCards": 1 }))])));
    add("MINUS1", character("Minus One", 1, on_play2(vec![minus(1, any_don.clone()), step(json!({}), json!([]), json!({ "DrawCards": 1 }))])));
    add("MINUSACT", character("Minus Active", 1, on_play2(vec![minus(2, json!([{ "DonAreaCard": true, "FriendlyOnly": true, "ActiveOnly": true }])), step(json!({}), json!([]), json!({ "DrawCards": 1 }))])));
    add("MINUSHALF", character("Minus Half", 1, on_play2(vec![
        step(json!({ "Required": true }), any_don, json!({ "DonMinus": 2 })),
        step(json!({}), json!([]), json!({ "DrawCards": 1 })),
    ])));
    add("RLEAD", json!({ "cardType": 0, "characterName": "Returner", "cardLife": 5, "cardPower": 5000,
        "actionV3s": [{ "proc": { "MyDonIsReturned": true, "YourTurn": true, "OncePerTurn": true }, "steps": [step(json!({}), json!([]), json!({ "DrawCards": 1 }))] }] }));
    add("EOT", character("End Drawer", 1, json!([{ "proc": { "EndOfTurn": true }, "steps": [step(json!({}), json!([]), json!({ "DrawCards": 1 }))] }])));
    add("EOT2", character("End Drawer Two", 1, json!([{ "proc": { "EndOfTurn": true }, "steps": [step(json!({}), json!([]), json!({ "DrawCards": 1 }))] }])));
    add(
        "EOTBOUNCE",
        character("End Bouncer", 1, json!([{ "proc": { "EndOfTurn": true }, "steps": [step(json!({ "NoCancel": true }), json!([{ "TargetCount": 1, "DeployedCharacter": true, "FriendlyOnly": true }]), json!({ "SendToHand": true }))] }])),
    );
    add(
        "MINUSASK",
        character("Minus Ask", 1, on_play2(vec![
            step(json!({ "ConfirmAction": true }), json!([]), json!({})),
            minus(2, json!([{ "AttachedDon": true, "DonAreaCard": true, "FriendlyOnly": true }])),
            step(json!({}), json!([]), json!({ "DrawCards": 1 })),
        ])),
    );
    add(
        "PLACER",
        character("Placer", 1, on_play2(vec![
            step(json!({ "NoCancel": true }), json!([{ "TargetCount": 2, "DeployedCharacter": true, "FriendlyOnly": true }]), json!({ "SendToDeckBottom": true })),
            step(json!({ "NoCancel": true }), json!([{ "TargetCount": 1, "DeployedCharacter": true, "EnemyOnly": true }]), json!({ "CantAttack": true })),
        ])),
    );
    add("ANYNUM", character("Any Number", 1, on_play(step(json!({ "NoCancel": true }), don_target(json!({ "TargetCount": 99, "FriendlyOnly": true, "ActiveOnly": true })), json!({ "Rest": true })))));
    add("EOTASK", character("End Asker", 1, json!([{ "proc": { "EndOfTurn": true }, "steps": [step(json!({ "NoCancel": true }), json!([{ "TargetCount": 1, "DeployedCharacter": true, "EnemyOnly": true }]), json!({ "CantAttack": true }))] }])));
    add("RL2", json!({ "cardType": 0, "characterName": "Returner Two", "cardLife": 5, "cardPower": 5000,
        "actionV3s": [{ "proc": { "MyDonIsReturned": true, "OncePerTurn": true }, "steps": [step(json!({}), json!([]), json!({ "DrawCards": 1 }))] }] }));
    add("FORCE1", character("Forcer", 1, on_play2(vec![
        step(json!({}), json!([]), json!({ "ForceOpponent": true })),
        minus(1, json!([{ "AttachedDon": true, "DonAreaCard": true, "FriendlyOnly": true }])),
    ])));
    add("TAP1", character("Tapper", 1, json!([{ "proc": { "ActivateMain": true }, "steps": [
        step(json!({}), json!([]), json!({ "DonTap": 1 })),
        step(json!({}), json!([]), json!({ "DrawCards": 1 })),
    ] }])));
    add("GIVER", character("Giver", 0, on_play(step(
        json!({ "NoCancel": true }),
        json!([{ "TargetCount": 1, "DeployedCharacter": true, "FriendlyOnly": true }]),
        json!({ "AttachRestedDon": true }),
    ))));
    test_db(&lines)
}


fn made() -> Scenario { base_for(made_up(), ["L1", "L2"], "C1") }
fn active(seat: Seat, held: bool) -> DonSpot { DonSpot::Active { seat, held } }
fn rested(seat: Seat, held: bool) -> DonSpot { DonSpot::Rested { seat, held } }
fn started(ev: &[Event]) -> Vec<Uid> { ev.iter().filter_map(|e| if let Event::EffectStarted { uid, .. } = e { Some(*uid) } else { None }).collect() }
fn say(g: &Game, what: &str) { println!("{what}: turn {:?} actor {:?} phase {:?} effect {:?} P0 {:?} held {:?} P1 {:?} held {:?} options {:?}", g.turn_player(), g.decision().actor, g.phase(), g.effect().map(|e| (e.card, e.step)), g.don(P0), g.held_don(P0), g.don(P1), g.held_don(P1), g.decision().options); }

/// P0 uses a card of their hand, pays with the first DON!! offered, and picks `target`.
fn ko_with(g: &mut Game, id: &str, target: Uid) -> Vec<Event> {
    let card = uid(g, P0, ZoneKind::Hand, id);
    let a = g.decision().options.iter().copied().find(|a| matches!(*a, Action::Deploy(u) if u == card) || matches!(*a, Action::Activate { card: c, .. } if c == card)).unwrap_or_else(|| panic!("{id} isn't usable: {:?}", g.decision().options));
    let mut ev = act(g, a);
    for _ in 0..12 {
        if g.decision().actor != P0 || g.zone(P1, ZoneKind::Trash).iter().any(|&(u, _)| u == target) { break; }
        if picks(g).contains(&target) { ev.extend(act(g, Action::Pick(target))); }
        else if let Some(&s) = don_picks(g).first() { ev.extend(act(g, Action::PickDon(s))); }
        else { break; }
    }
    assert!(g.zone(P1, ZoneKind::Trash).iter().any(|&(u, _)| u == target), "the target was K.O.'d: {:?}", g.decision().options);
    ev
}

fn magellan(owner_active: u8, card: &str) -> Game {
    let mut g = base().don(P0, 10, 0, 0).don(P1, owner_active, 0, 10 - owner_active).hand(P0, &["EB01-039"]).field(P1, &[card]).build();
    let t = ids(&g, P1, ZoneKind::Characters)[0];
    ko_with(&mut g, "EB01-039", t);
    say(&g, &format!("{card} K.O.'d, its owner has {owner_active} DON!!"));
    g
}

#[test]
fn rv_01_control_a_kod_magellan_makes_the_opponent_return_four() {
    let g = magellan(10, "OP16-074");
    assert!(!don_picks(&g).is_empty() && g.decision().actor == P0);
}
#[test]
fn rv_02_a_kod_magellan_whose_owner_has_three_don_still_makes_the_opponent_return_four() {
    let g = magellan(3, "OP16-074");
    assert!(!don_picks(&g).is_empty(), "OP16-074 [On K.O.]: the opponent returns 4; its owner's own DON!! don't matter");
}
#[test]
fn rv_03_op14_065_whose_owner_has_no_don_still_makes_the_opponent_return_one() {
    assert!(!don_picks(&magellan(0, "OP14-065")).is_empty());
}
#[test]
fn rv_04_op02_085_whose_owner_has_one_don_still_makes_the_opponent_return_two() {
    assert!(!don_picks(&magellan(1, "OP02-085")).is_empty());
}

/// Sim 17418 passes the player who acts (BeginOpponentV3Action: the other player).
#[test]
fn rv_06_the_returned_dons_owner_gets_the_is_returned_effect_not_the_effects_owner() {
    // P1's Senor Pink is K.O.'d: P0 returns a DON!!. Wire (ST10-014, no turn named) is on both fields.
    let mut g = base().hand(P0, &["EB01-039"]).field(P0, &["ST10-014"]).field(P1, &["OP14-065", "ST10-014"]).build();
    let (mine, pink, theirs) = (ids(&g, P0, ZoneKind::Characters)[0], ids(&g, P1, ZoneKind::Characters)[0], ids(&g, P1, ZoneKind::Characters)[1]);
    let ev = ko_with(&mut g, "EB01-039", pink);
    println!("after the price and the K.O.: started {:?} (mine {mine}, theirs {theirs})", started(&ev));
    // Wire of P0 is once per turn and P0's own price used it: look at P1's, whose DON!! never went back.
    let mut all = started(&ev);
    for _ in 0..8 {
        if g.effect().is_none() && done(&g) { break; }
        let a = don_picks(&g).first().map(|&s| Action::PickDon(s)).unwrap_or(g.decision().options[0]);
        all.extend(started(&act(&mut g, a)));
    }
    println!("all started {all:?}; P1 DON!! {:?}", g.don(P1));
    assert!(!all.contains(&theirs), "no DON!! of P1 went back, yet P1's Wire started");
}
#[test]
fn rv_07_a_forced_return_starts_the_returning_players_wire() {
    let mut g = base().hand(P0, &["OP02-085"]).field(P1, &["ST10-014"]).build();
    let wire = ids(&g, P1, ZoneKind::Characters)[0];
    let mut all = started(&play(&mut g, "OP02-085"));
    for _ in 0..8 {
        if done(&g) { break; }
        say(&g, "Magellan");
        let a = don_picks(&g).first().map(|&s| Action::PickDon(s)).unwrap_or(g.decision().options[0]);
        all.extend(started(&act(&mut g, a)));
    }
    assert_eq!(g.don(P1).deck, 1, "P1 returned one");
    assert!(all.contains(&wire), "ST10-014: \"When a DON!! card on your field is returned to your DON!! deck\": {all:?}");
}

/// OP07-021 sets a DON!! active, then OP04-028 has its "2 or more active DON!!".
#[test]
fn rv_08_an_end_of_turn_condition_met_by_another_end_of_turn_effect() {
    let run = |active_don: u8| {
        let mut g = base().don(P0, active_don, 10 - active_don, 0).rested_field(P0, &["OP04-028", "OP07-021"]).build();
        let diamante = ids(&g, P0, ZoneKind::Characters)[0];
        act(&mut g, Action::AttachDon(diamante));
        act(&mut g, Action::EndTurn);
        for _ in 0..6 {
            if g.turn_player() == P1 { break; }
            say(&g, "end of turn");
            let a = don_picks(&g).first().map(|&s| Action::PickDon(s)).unwrap_or(g.decision().options[0]);
            act(&mut g, a);
        }
        !g.card(diamante).rested
    };
    assert!(run(3), "control: 2 active at the start of the End Phase");
    assert!(run(2), "1 active, Uroge makes it 2: the sim checks again (24959), the rules let the player choose the order");
}

/// A held DON!! that was set active and is paid with is rested and still held (TapDon_Internal 25985).
#[test]
fn rv_09_paying_with_a_held_active_don_keeps_the_hold() {
    let mut g = made().don(P0, 1, 0, 9).held_don(P0, 1, 0).hand(P0, &["C1"]).build();
    play(&mut g, "C1");
    say(&g, "paid with the held one");
    assert_eq!((g.don(P0).rested, g.held_don(P0).rested), (1, 1));
}

#[test]
fn rv_11_the_reaction_takes_what_is_there() {
    let mut g = base().don(P0, 3, 0, 7).hand(P0, &["ST05-016"]).field(P1, &["OP02-085"]).build();
    let t = ids(&g, P1, ZoneKind::Characters)[0];
    ko_with(&mut g, "ST05-016", t);
    say(&g, "one DON!! left, two to return");
    assert_eq!(don_picks(&g).len(), 1);
    let s = don_picks(&g)[0];
    act(&mut g, Action::PickDon(s));
    say(&g, "returned");
    assert_eq!(g.don(P0).deck, 10);
    assert!(done(&g));
    let mut g = base().don(P0, 2, 0, 8).hand(P0, &["OP09-077"]).field(P1, &["OP14-065"]).build();
    let t = ids(&g, P1, ZoneKind::Characters)[0];
    ko_with(&mut g, "OP09-077", t);
    assert!(done(&g), "nothing to return, nothing asked: {:?}", g.decision().options);
}
#[test]
fn rv_12_any_number_of_don_can_be_rested() {
    let mut g = made().don(P0, 5, 0, 5).hand(P0, &["ANYNUM"]).build();
    play(&mut g, "ANYNUM");
    for left in (1..=4u8).rev() {
        assert_eq!(don_picks(&g), [active(P0, false)], "{left} left");
        assert!(g.decision().options.len() > 1, "may stop");
        act(&mut g, Action::PickDon(active(P0, false)));
    }
    say(&g, "all picked");
    while !done(&g) { let b = g.decision().options[0]; act(&mut g, b); }
    assert_eq!((g.don(P0).active, g.don(P0).rested), (0, 5));
}
#[test]
fn rv_14_a_price_of_ten_takes_given_don_and_a_blocker_gained_at_the_end_lasts() {
    let mut g = base().don(P0, 9, 0, 1).field(P0, &["P-099"]).build();
    let c = ids(&g, P0, ZoneKind::Characters)[0];
    act(&mut g, Action::Attack(c));
    let t = leader(&g, P1);
    if picks(&g).contains(&t) { act(&mut g, Action::Pick(t)); }
    assert!(don_picks(&g).is_empty(), "9 don't pay for 10");
    let mut g = base().field(P0, &["P-099"]).build();
    let (c, l) = (ids(&g, P0, ZoneKind::Characters)[0], leader(&g, P0));
    act(&mut g, Action::AttachDon(c));
    act(&mut g, Action::AttachDon(l));
    act(&mut g, Action::Attack(c));
    let before = g.power(c);
    if picks(&g).contains(&t) { act(&mut g, Action::Pick(t)); }
    act(&mut g, Action::PickDon(DonSpot::Given(c)));
    assert_eq!(g.power(c), before - 1000, "the power falls at once");
    for _ in 0..9 { assert!(!has_button(&g, ButtonKind::Cancel)); let s = *don_picks(&g).last().expect("a DON!!"); act(&mut g, Action::PickDon(s)); }
    assert_eq!(g.don(P0).deck, 10);
    assert!(!g.card(c).rested, "set active");

    let mut g = base().rested_field(P0, &["OP16-073"]).build();
    let b = ids(&g, P0, ZoneKind::Characters)[0];
    act(&mut g, Action::EndTurn);
    for _ in 0..2 { let s = don_picks(&g)[0]; act(&mut g, Action::PickDon(s)); }
    assert_eq!(g.turn_player(), P1);
    assert!(!g.card(b).rested && optcg_core::keywords::has_blocker(&g, b), "in the opponent's turn");
    act(&mut g, Action::EndTurn);
    assert!(!optcg_core::keywords::has_blocker(&g, b), "gone after it");
}
#[test]
fn rv_15_a_negated_or_rested_end_of_turn_card() {
    // Bartolomeo P-029 rests himself as the price: rested at the end he isn't asked.
    let mut g = base().rested_field(P0, &["P-029"]).build();
    act(&mut g, Action::EndTurn);
    assert_eq!(g.turn_player(), P1);
    // Shiki hands the choice to the other player at the end of the turn.
    let mut g = base().field(P0, &["OP17-047"]).hand(P1, &[FILLER, FILLER]).build();
    act(&mut g, Action::EndTurn);
    assert_eq!((g.turn_player(), g.decision().actor), (P0, P1));
    let p = picks(&g)[0];
    act(&mut g, Action::Pick(p));
    assert_eq!(g.turn_player(), P1);
}
#[test]
fn rv_16_op06_062_pays_its_price_whole_or_not_at_all() {
    // "DON!! -1, You may trash 2 cards from your hand:" with one card in hand.
    let mut g = base().hand(P0, &["OP06-062", FILLER]).build();
    play(&mut g, "OP06-062");
    say(&g, "Judge with 1 card in hand");
    if let Some(&s) = don_picks(&g).first() { act(&mut g, Action::PickDon(s)); say(&g, "after the DON!!"); }
    assert_eq!(g.don(P0).deck, 0, "a price that can't be paid in full isn't paid (CR 8-3-1-3)");
}



/// P1 attacks or P0 attacks with a Leader that has no effect of its own.
fn plain(turn: u32, seat: Seat) -> Scenario { base_for(real_db(), [BUGGY, BUGGY], FILLER).turn(turn, seat) }

fn attack(g: &mut Game, from: Seat) { let (a, t) = (leader(g, from), leader(g, from.other())); act(g, Action::Attack(a)); if picks(g).contains(&t) { act(g, Action::Pick(t)); } }

#[test]
fn rv2_01_op15_059_is_asked_whatever_its_owners_own_don() {
    let asked = |n: u8| {
        let mut g = plain(3, P0).don(P1, n, 10 - n, 0).field(P1, &["OP15-059"]).build();
        let amazon = ids(&g, P1, ZoneKind::Characters)[0];
        attack(&mut g, P0);
        say(&g, &format!("Amazon's owner has {n} active"));
        g.effect().is_some_and(|e| e.card == amazon)
    };
    assert!(asked(1), "control");
    assert!(asked(0), "the DON!! it names is the opponent's");
}

/// Only real cards: OP07-026 holds a rested DON!!, PRB02-004 sets it active on the attack (the held
/// one first), and P0 pays a [Counter] Event with it. The sim's TapDon keeps the hold, so it stays
/// rested in P0's Refresh Phase.
#[test]
fn rv2_03_a_held_don_that_was_woken_and_paid_with_stays_rested() {
    let mut g = plain(4, P1).don(P0, 0, 1, 9).hand(P1, &["OP07-026"]).field(P0, &["PRB02-004"]).hand(P0, &["ST02-015"]).build();
    let bonney = uid(&g, P1, ZoneKind::Hand, "OP07-026");
    act(&mut g, Action::Deploy(bonney));
    act(&mut g, Action::PickDon(rested(P0, false)));
    say(&g, "held");
    assert_eq!(g.held_don(P0).rested, 1);
    attack(&mut g, P1);
    let card = uid(&g, P0, ZoneKind::Hand, "ST02-015");
    let mut paid = false;
    for _ in 0..14 {
        say(&g, "battle");
        if g.decision().actor == P1 && done(&g) { break; }
        let o = &g.decision().options;
        let a = if let Some(&a) = o.iter().find(|a| matches!(**a, Action::Pick(u) if u == card)) { paid = true; a }
            else if !paid && let Some(&s) = don_picks(&g).first() { Action::PickDon(s) }
            else { *o.iter().find(|a| matches!(a, Action::Button { .. })).unwrap_or(&o[0]) };
        act(&mut g, a);
    }
    assert!(paid, "the Event was paid for");
    say(&g, "after the battle");
    act(&mut g, Action::EndTurn);
    say(&g, "P0's turn");
    assert_eq!((g.turn_player(), g.don(P0).rested), (P0, 1), "the held DON!! stays rested (25985 keeps bSkipNextActive, 8407)");
}

// ---- Tests of this repair -------------------------------------------------------------------

fn hand_len(g: &Game, seat: Seat) -> usize { g.zone(seat, ZoneKind::Hand).len() }

/// Passes through whatever an effect asks until the player is back at the Main Phase, picking the
/// first DON!! or the first option.
fn settle_all(g: &mut Game) {
    for _ in 0..30 {
        if done(g) { return; }
        let a = don_picks(g).first().map(|&s| Action::PickDon(s)).or_else(|| picks(g).first().map(|&u| Action::Pick(u))).unwrap_or(g.decision().options[0]);
        act(g, a);
    }
    panic!("the effects never ended: {:?}", g.decision().options);
}

#[test]
fn c1_amazon_is_asked_from_either_seat_whatever_its_owners_own_don() {
    let asked = |owner: Seat, n: u8| {
        let mut g = plain(if owner == P1 { 3 } else { 4 }, owner.other()).don(owner, n, 10 - n, 0).field(owner, &["OP15-059"]).build();
        let amazon = ids(&g, owner, ZoneKind::Characters)[0];
        attack(&mut g, owner.other());
        g.effect().is_some_and(|e| e.card == amazon)
    };
    for owner in [P0, P1] {
        assert!(asked(owner, 1), "{owner:?}: control");
        assert!(asked(owner, 0), "{owner:?}: the DON!! it names is the opponent's");
    }
}

#[test]
fn c1_what_a_forced_step_asks_is_no_price_of_the_owner_for_any_card() {
    use optcg_core::effects::order::{forced_return, step_seats};
    let db = real_db();
    let mut forced = Vec::new();
    for i in 0..db.len() as u16 {
        let d = db.def(optcg_cards::CardIdx(i));
        for (k, a) in d.actions.iter().enumerate() {
            let seats = step_seats(a);
            assert!(seats.iter().all(|s| *s != [true, true]), "{} ability {k} has a step both players can run", d.id);
            for j in 0..a.steps.len() {
                if forced_return(a, j) { forced.push(format!("{} a{k} s{j}", d.id)); }
            }
        }
    }
    println!("{forced:?}");
    for want in ["OP02-085 a0 s2", "OP02-085 a1 s1", "OP14-065 a0 s1", "OP16-074 a0 s1", "OP16-074 a1 s1", "OP15-059 a0 s7"] {
        assert!(forced.iter().any(|f| f == want), "{want} is a forced return: {forced:?}");
    }
    let amazon = &db.def(db.idx("OP15-059").expect("card")).actions[0];
    assert_eq!(step_seats(amazon)[7], [false, true], "the choice jumps to the DON!! step the opponent runs");
}

/// Both Leaders start when one of their own DON!! goes back, in either player's turn.
fn two_returners() -> Scenario {
    base_for(made_up(), ["RL2", "RL2"], "C1")
}

#[test]
fn c2_a_returned_don_starts_the_effect_of_the_player_it_came_from_from_either_seat() {
    for (turn, me) in [(3, P0), (4, P1)] {
        let other = me.other();
        // The own price: MINUS1 returns the player's own DON!!.
        let mut g = two_returners().turn(turn, me).hand(me, &["MINUS1"]).deck(me, &["C1"; 8]).build();
        let before = (hand_len(&g, me), hand_len(&g, other));
        let card = uid(&g, me, ZoneKind::Hand, "MINUS1");
        act(&mut g, Action::Deploy(card));
        settle_all(&mut g);
        // MINUS1 draws one card itself; RL2 of the returning player draws one more.
        assert_eq!((hand_len(&g, me), hand_len(&g, other)), (before.0 - 1 + 1 + 1, before.1), "{me:?}: its own Leader started, the other one didn't");
        // The forced return: the other player's DON!! goes back, and theirs starts.
        let mut g = two_returners().turn(turn, me).hand(me, &["FORCE1"]).build();
        let before = (hand_len(&g, me), hand_len(&g, other));
        let card = uid(&g, me, ZoneKind::Hand, "FORCE1");
        act(&mut g, Action::Deploy(card));
        settle_all(&mut g);
        assert_eq!(g.don(other).deck, 1, "{other:?} returned one");
        assert_eq!(g.don(me).deck, 0, "{me:?} returned none");
        assert_eq!((hand_len(&g, me), hand_len(&g, other)), (before.0 - 1, before.1 + 1), "{other:?}'s Leader started, {me:?}'s didn't");
    }
}

#[test]
fn c3_end_of_your_turn_effects_without_once_per_turn_each_start_once_and_the_turn_ends() {
    let mut g = made().field(P0, &["EOT", "EOT2"]).build();
    let before = hand_len(&g, P0);
    act(&mut g, Action::EndTurn);
    for _ in 0..8 {
        if g.turn_player() == P1 { break; }
        let a = g.decision().options[0];
        act(&mut g, a);
    }
    assert_eq!(g.turn_player(), P1, "the turn ended");
    assert_eq!(hand_len(&g, P0), before + 2, "each of the two started once");
}

#[test]
fn c3_the_look_again_finds_what_the_first_effect_made_true_whichever_side_the_card_stands() {
    let run = |order: [&str; 2]| {
        let mut g = base().don(P0, 2, 8, 0).rested_field(P0, &order).build();
        let diamante = ids(&g, P0, ZoneKind::Characters)[order.iter().position(|&c| c == "OP04-028").expect("on the field")];
        act(&mut g, Action::AttachDon(diamante));
        act(&mut g, Action::EndTurn);
        for _ in 0..6 {
            if g.turn_player() == P1 { break; }
            let a = don_picks(&g).first().map(|&s| Action::PickDon(s)).unwrap_or(g.decision().options[0]);
            act(&mut g, a);
        }
        assert_eq!(g.turn_player(), P1);
        !g.card(diamante).rested
    };
    assert!(run(["OP04-028", "OP07-021"]));
    assert!(run(["OP07-021", "OP04-028"]));
}

#[test]
fn c4_a_hold_stays_with_its_don_when_it_is_paid_with_by_a_price_in_don() {
    // One DON!! active and held: a Character of cost 1 and an effect with a DonTap price rest it.
    let mut g = made().don(P0, 1, 0, 9).held_don(P0, 1, 0).hand(P0, &["C1"]).build();
    play(&mut g, "C1");
    assert_eq!((g.don(P0).rested, g.held_don(P0).rested, g.held_don(P0).active), (1, 1, 0), "a played card's cost");
    assert!(g.held_within_counts());
    let mut g = made().don(P0, 1, 0, 9).held_don(P0, 1, 0).field(P0, &["TAP1"]).build();
    let c = ids(&g, P0, ZoneKind::Characters)[0];
    act(&mut g, Action::Activate { card: c, choice: 0 });
    settle_all(&mut g);
    assert_eq!((g.don(P0).rested, g.held_don(P0).rested, g.held_don(P0).active), (1, 1, 0), "an effect's DonTap price");
    assert!(g.held_within_counts());
}

#[test]
fn c4_a_hold_takes_the_ones_not_held_first_and_keeps_the_rest() {
    let mut g = made().don(P0, 3, 0, 7).held_don(P0, 2, 0).hand(P0, &["C1"]).build();
    play(&mut g, "C1");
    assert_eq!((g.don(P0).active, g.don(P0).rested), (2, 1));
    assert_eq!((g.held_don(P0).active, g.held_don(P0).rested), (2, 0), "the one that was not held is the one rested");
    let mut g = made().don(P0, 3, 0, 7).held_don(P0, 2, 0).hand(P0, &["C1", "C1", "C1"]).build();
    for _ in 0..3 { play(&mut g, "C1"); }
    assert_eq!((g.don(P0).active, g.don(P0).rested), (0, 3));
    assert_eq!((g.held_don(P0).active, g.held_don(P0).rested), (0, 2), "the two held ones rested last, still held");
    assert!(g.held_within_counts());
}

#[test]
fn c4_a_hold_ends_when_its_don_is_given_or_returned_and_with_the_refresh_phase() {
    // Given: the only active DON!! is held and goes under the Leader.
    let mut g = made().don(P0, 1, 0, 9).held_don(P0, 1, 0).build();
    let l = leader(&g, P0);
    act(&mut g, Action::AttachDon(l));
    assert_eq!((g.held_don(P0).active, g.held_don(P0).rested), (0, 0), "given");
    // Given by an effect: the only rested DON!! is held and goes under a Character.
    let mut g = made().don(P0, 0, 1, 9).held_don(P0, 0, 1).hand(P0, &["GIVER"]).build();
    play(&mut g, "GIVER");
    settle_all(&mut g);
    assert_eq!((g.held_don(P0).active, g.held_don(P0).rested), (0, 0), "given by an effect");
    assert!(g.held_within_counts());
    // Returned: pick the held one.
    let mut g = made().don(P0, 2, 0, 8).held_don(P0, 1, 0).hand(P0, &["MINUS1"]).build();
    play(&mut g, "MINUS1");
    assert!(don_picks(&g).contains(&active(P0, true)), "the held one can be picked");
    act(&mut g, Action::PickDon(active(P0, true)));
    assert_eq!((g.held_don(P0).active, g.held_don(P0).rested), (0, 0), "returned");
    // Refresh: a held active DON!! is released, a held rested one stays rested and is released.
    let mut g = made().turn(4, P1).don(P0, 1, 2, 7).held_don(P0, 1, 1).build();
    act(&mut g, Action::EndTurn);
    assert_eq!(g.turn_player(), P0);
    assert_eq!((g.don(P0).active, g.don(P0).rested), (2 + 2, 1), "the held rested one stayed rested; the DON!! Phase added 2");
    assert_eq!((g.held_don(P0).active, g.held_don(P0).rested), (0, 0), "every hold ended");
}

#[test]
fn c4_a_hold_on_a_don_that_is_not_there_fails_the_check() {
    let g = made().don(P0, 0, 0, 10).held_don(P0, 1, 0).build();
    assert!(!g.held_within_counts());
    let g = made().don(P0, 1, 1, 8).held_don(P0, 1, 1).build();
    assert!(g.held_within_counts());
}

#[test]
fn i4_a_price_of_two_parts_is_paid_whole_or_not_at_all() {
    use optcg_core::effects::order::hand_price;
    let db = real_db();
    let mut shapes = Vec::new();
    for i in 0..db.len() as u16 {
        let d = db.def(optcg_cards::CardIdx(i));
        for (k, a) in d.actions.iter().enumerate() {
            for j in 0..a.steps.len() {
                if hand_price(a, j) > 0 { shapes.push(format!("{} a{k} s{j} trashes {}", d.id, hand_price(a, j))); }
            }
        }
    }
    shapes.sort();
    // Each reads "DON!! -N, you may trash N cards from your hand:" in its text.
    assert_eq!(shapes, ["OP06-062 a0 s1 trashes 2", "OP09-072 a1 s2 trashes 1", "OP09-078 a0 s2 trashes 1", "OP18-070 a0 s1 trashes 1", "ST34-004 a0 s1 trashes 1"]);
    // Judge with one card in hand: neither part. With two: both.
    let mut g = base().hand(P0, &["OP06-062", FILLER]).build();
    play(&mut g, "OP06-062");
    assert!(done(&g) && g.don(P0).deck == 0 && hand_len(&g, P0) == 1, "one card in hand: nothing asked, nothing paid");
    let mut g = base().hand(P0, &["OP06-062", FILLER, FILLER]).build();
    play(&mut g, "OP06-062");
    say(&g, "Judge, two cards in hand");
    settle_all(&mut g);
    assert_eq!((g.don(P0).deck, hand_len(&g, P0)), (1, 0), "two cards in hand: the DON!! is returned and both are trashed");
    // After the DON!! the price has no way out: a Cancel would leave it half paid.
    let mut g = base().hand(P0, &["OP06-062", FILLER, FILLER]).build();
    play(&mut g, "OP06-062");
    act(&mut g, Action::PickDon(active(P0, false)));
    assert!(!has_button(&g, ButtonKind::Cancel), "{:?}", g.decision().options);
}

/// A [Counter] Event whose price is "DON!! -2, you may trash 1 card from your hand:" is offered
/// when the hand holds no other card than itself, as with one more: an Event may be used for nothing
/// (CR 8-5-2; the sim's data for OP09-078 carries `HandXOrMore`, which it reads only after the Event
/// is spent).
#[test]
fn i4_a_counter_event_with_nothing_in_hand_to_trash_is_offered_and_used_for_nothing() {
    let offered = |hand: &[&str]| {
        let mut g = plain(4, P1).don(P0, 4, 0, 6).hand(P0, hand).build();
        attack(&mut g, P1);
        let giant = uid(&g, P0, ZoneKind::Hand, "OP09-078");
        for _ in 0..6 {
            if g.phase().sim_name() == "Attack_WaitOnCounters" {
                break;
            }
            let b = g.decision().options[0];
            act(&mut g, b);
        }
        assert_eq!(g.phase().sim_name(), "Attack_WaitOnCounters", "{:?}", g.decision().options);
        picks(&g).contains(&giant)
    };
    assert!(offered(&["OP09-078"]), "no other card to trash: used for nothing");
    assert!(offered(&["OP09-078", FILLER]), "one other card to trash");
}

// ---- Round 2 -----------------------------------------------------------------------------------

/// B3: OP07-058 Isle of Women rests itself as a price. Its data asks no active card, but a rested
/// Stage can't pay "rest this card" (CR 8-3-1-3), so it isn't offered, active it is.
#[test]
fn b3_a_rested_stage_that_rests_itself_as_its_price_is_not_offered() {
    let offered = |rested: bool| {
        let b = base().hand(P0, &[FILLER]);
        let g = if rested { b.rested_field(P0, &["OP07-058"]) } else { b.field(P0, &["OP07-058"]) }.build();
        let stage = ids(&g, P0, ZoneKind::Stage).first().copied().expect("a Stage");
        g.decision().options.iter().any(|a| matches!(*a, Action::Activate { card, .. } if card == stage))
    };
    assert!(offered(false), "an active Isle of Women is offered");
    assert!(!offered(true), "a rested one can't pay for itself");
}
