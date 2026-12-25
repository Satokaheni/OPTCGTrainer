//! Wave 2 pieces: `StageCard`, `GainRush`, `Heal`, `GainActiveDon`, `Freeze`, `Activate` first, then
//! picking a DON!! (`DonAreaCard`, `AttachedDon`, `DonMinus`), `MyDonIsReturned` and `EndOfTurn`.
//! Cards of the real set are used where their data is typed; a made-up card stands in where the
//! real ones carry other settings the engine still lacks. Sim lines are 1.46b
//! `GameplayLogicScript.cs`.

use std::sync::Arc;

use optcg_cards::testing::{real_db, test_db};
use optcg_cards::CardDb;
use optcg_core::actions::{Action, ButtonKind, DonSpot};
use optcg_core::events::Event;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};
use serde_json::{Value, json};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const MR1: &str = "OP02-063";
const MARCO: &str = "OP01-023";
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

fn press(g: &mut Game, kind: ButtonKind) {
    let b = g
        .decision()
        .options
        .iter()
        .copied()
        .find(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind))
        .unwrap_or_else(|| panic!("no {kind:?} button in {:?}", g.decision().options));
    act(g, b);
}

fn refused(g: &mut Game, a: Action) -> bool {
    g.clone().apply(&a).is_err()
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
    add("GAD2", character("Giver", 1, on_play(step(json!({}), json!([]), json!({ "GainActiveDon": 2 })))));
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
    add("EOTASK", character("End Asker", 1, json!([{ "proc": { "EndOfTurn": true }, "steps": [step(json!({ "NoCancel": true }), json!([{ "TargetCount": 1, "DeployedCharacter": true, "EnemyOnly": true }]), json!({ "CantAttack": true }))] }])));
    test_db(&lines)
}

fn made() -> Scenario {
    base_for(made_up(), ["L1", "L2"], "C1")
}

// StageCard ------------------------------------------------------------------------------------

/// Sim `RemainingValidV3Targets` 4730: a Stage is a target of either player's, and the cost filter
/// reads the Stage's cost. Sim 2266: a K.O. on a Stage sends it straight to the trash, with no
/// "can't be K.O.'d" asked, even of the player's own.
#[test]
fn a_ko_takes_a_stage_of_cost_one_or_less_to_the_trash() {
    let mut g = made().hand(P0, &["KOSTAGE"]).field(P0, &["S1"]).field(P1, &["S3"]).build();
    let (mine, theirs) = (ids(&g, P0, ZoneKind::Stage)[0], ids(&g, P1, ZoneKind::Stage)[0]);
    play(&mut g, "KOSTAGE");
    assert_eq!(picks(&g), [mine], "the cost-3 Stage is too dear; one's own Stage counts too");
    assert!(refused(&mut g, Action::Pick(theirs)));
    let ev = act(&mut g, Action::Pick(mine));
    assert!(ids(&g, P0, ZoneKind::Stage).is_empty());
    assert_eq!(ids(&g, P0, ZoneKind::Trash), [mine]);
    assert!(!ev.iter().any(|e| matches!(e, Event::KOd { .. })), "a Stage is not K.O.'d as a Character is");
    assert!(done(&g));
}

#[test]
fn a_stage_can_be_rested_and_bounced_by_an_effect() {
    let mut g = made().hand(P0, &["RESTSTAGE", "BOUNCESTAGE"]).field(P1, &["S3"]).build();
    let theirs = ids(&g, P1, ZoneKind::Stage)[0];
    play(&mut g, "RESTSTAGE");
    assert_eq!(picks(&g), [theirs]);
    act(&mut g, Action::Pick(theirs));
    assert!(g.card(theirs).rested, "the Stage is rested");
    play(&mut g, "BOUNCESTAGE");
    act(&mut g, Action::Pick(theirs));
    assert_eq!(ids(&g, P1, ZoneKind::Hand), [theirs], "it goes to its owner's hand");
    assert!(!g.card(theirs).rested);
}

/// Sim 4425 and the K.O. step 2266 skip a Character that can't be removed; a Stage has no such
/// mark, so a Stage is taken though a Character beside it couldn't be.
#[test]
fn a_stage_goes_to_the_trash_with_no_effect_of_its_own_asked() {
    let mut g = made().hand(P0, &["KOSTAGE"]).field(P1, &["S1"]).build();
    let theirs = ids(&g, P1, ZoneKind::Stage)[0];
    play(&mut g, "KOSTAGE");
    act(&mut g, Action::Pick(theirs));
    assert_eq!(ids(&g, P1, ZoneKind::Trash), [theirs]);
}

// GainRush -------------------------------------------------------------------------------------

/// Sim 2047: a Character that gains Rush stops being "just played" (`bSummonSick = false`), so it
/// attacks this turn; one that didn't gain it can't.
#[test]
fn a_character_that_gains_rush_attacks_the_turn_it_is_played() {
    let mut g = made().hand(P0, &["RUSH", "C1"]).build();
    play(&mut g, "RUSH");
    let rusher = ids(&g, P0, ZoneKind::Characters)[0];
    assert!(g.decision().options.contains(&Action::Attack(rusher)));
    play(&mut g, "C1");
    let plain = ids(&g, P0, ZoneKind::Characters)[1];
    assert!(!g.decision().options.contains(&Action::Attack(plain)), "a vanilla Character can't");
    assert!(g.card(rusher).first_turn, "it was still played this turn");
}

// Heal -----------------------------------------------------------------------------------------

/// Sim 944: the top cards of the deck go to the top of Life face down, one by one; nobody knows
/// them afterwards, their owner included.
#[test]
fn heal_puts_the_top_cards_of_the_deck_on_the_life() {
    let mut g = made().hand(P0, &["HEAL2"]).build();
    let deck = ids(&g, P0, ZoneKind::Deck);
    let life = ids(&g, P0, ZoneKind::Life);
    play(&mut g, "HEAL2");
    let now = ids(&g, P0, ZoneKind::Life);
    assert_eq!(now.len(), life.len() + 2);
    assert_eq!(now[..2], [deck[1], deck[0]], "the second card is on top: they go one by one");
    for u in &now[..2] {
        assert_eq!(g.card(*u).known, [optcg_core::knowledge::Knowledge::NONE; 2]);
        assert!(!g.card(*u).face_up);
    }
    assert_eq!(ids(&g, P0, ZoneKind::Deck).len(), deck.len() - 2);
}

/// The sim doesn't look for an empty deck (it would fail); the engine stops there.
#[test]
fn heal_stops_when_the_deck_runs_out() {
    let mut g = made().deck(P0, &["C1"]).hand(P0, &["HEAL2"]).build();
    play(&mut g, "HEAL2");
    assert_eq!(ids(&g, P0, ZoneKind::Life).len(), 3, "2 Life and the one card");
    assert!(g.outcome().is_some(), "the deck is out at the next rule check, as ever");
}

// GainActiveDon --------------------------------------------------------------------------------

/// Sim 1050: the effect's player takes up to that many DON!! from the DON!! deck, active.
#[test]
fn gain_active_don_takes_active_don_from_the_deck_up_to_what_is_left() {
    let mut g = made().don(P0, 4, 0, 6).hand(P0, &["GAD2"]).build();
    play(&mut g, "GAD2");
    assert_eq!((g.don(P0).active, g.don(P0).deck), (4 - 1 + 2, 4), "cost 1 paid, 2 taken");
    let mut g = made().don(P0, 4, 5, 1).hand(P0, &["GAD2"]).build();
    play(&mut g, "GAD2");
    assert_eq!((g.don(P0).active, g.don(P0).deck), (4 - 1 + 1, 0), "only one was left");
    let mut g = made().don(P0, 4, 6, 0).hand(P0, &["GAD2"]).build();
    play(&mut g, "GAD2");
    assert_eq!(g.don(P0).active, 3, "an empty DON!! deck gives nothing");
}

// Freeze ---------------------------------------------------------------------------------------

/// `data/card_text_1.46b.jsonl`, EB05-018 Rebecca: "[On Play] Up to 1 of your opponent's rested
/// Characters with a cost of 6 or less will not become active in your opponent's next Refresh Phase."
/// Sim 2144; the Refresh Phase 8369: the card stays as it is, and the mark ends there.
#[test]
fn card_eb05_018_keeps_a_rested_character_rested_through_its_next_refresh() {
    let mut g = base()
        .hand(P0, &["EB05-018"])
        .rested_field(P1, &[MR1, MARCO, "EB01-055"])
        .field(P1, &["EB01-005"])
        .build();
    let (mr1, marco) = (uid(&g, P1, ZoneKind::Characters, MR1), uid(&g, P1, ZoneKind::Characters, MARCO));
    let theirs = [mr1, marco];
    play(&mut g, "EB05-018");
    assert_eq!(
        picks(&g),
        [mr1, marco],
        "rested ones of cost 6 or less: not the active Doma, not the cost-7 Compote"
    );
    act(&mut g, Action::Pick(theirs[0]));
    assert!(g.card(theirs[0]).frozen);
    assert!(done(&g));
    act(&mut g, Action::EndTurn);
    assert_eq!(g.turn_player(), P1);
    assert!(g.card(theirs[0]).rested, "it stays rested in its owner's Refresh Phase");
    assert!(!g.card(theirs[0]).frozen, "and the mark ends");
    assert!(!g.card(theirs[1]).rested, "the other one stood up");
    act(&mut g, Action::EndTurn);
    act(&mut g, Action::EndTurn);
    assert!(!g.card(theirs[0]).rested, "the turn after, it stands up as usual");
}

/// A frozen card that is active when its Refresh Phase comes just loses the mark (sim 8393), and a
/// Stage is frozen like a Character.
#[test]
fn a_frozen_stage_that_is_active_loses_the_mark_in_its_refresh() {
    let mut g = made().hand(P0, &["FREEZE"]).rested_field(P1, &["C1", "S3"]).build();
    let (c, s) = (ids(&g, P1, ZoneKind::Characters)[0], ids(&g, P1, ZoneKind::Stage)[0]);
    play(&mut g, "FREEZE");
    assert_eq!(picks(&g), [c, s], "Characters and Stages");
    act(&mut g, Action::Pick(s));
    assert!(g.card(s).frozen);
    act(&mut g, Action::EndTurn);
    assert!(g.card(s).rested && !g.card(s).frozen, "a rested Stage stays rested");
    assert!(!g.card(c).rested);
}

/// The mark goes when the card leaves the area (sim 12225).
#[test]
fn a_frozen_stage_that_leaves_the_area_loses_the_mark() {
    let mut g = made().hand(P0, &["FREEZE", "BOUNCESTAGE"]).rested_field(P1, &["S3"]).build();
    let s = ids(&g, P1, ZoneKind::Stage)[0];
    play(&mut g, "FREEZE");
    act(&mut g, Action::Pick(s));
    assert!(g.card(s).frozen);
    play(&mut g, "BOUNCESTAGE");
    act(&mut g, Action::Pick(s));
    assert!(!g.card(s).frozen && !g.card(s).rested);
}

// Activate -------------------------------------------------------------------------------------

/// Sim 1614: each chosen Leader, Character or Stage is set active, picked from either kind in one
/// step; a card that is active already stays so.
#[test]
fn activate_sets_leaders_characters_and_stages_active() {
    let mut g = made()
        .hand(P0, &["ACTCHAR"])
        .rested_field(P0, &["C1", "S1"])
        .field(P0, &["C1"])
        .rest_leader(P0)
        .build();
    let (chars, stage, lead) = (ids(&g, P0, ZoneKind::Characters), ids(&g, P0, ZoneKind::Stage)[0], leader(&g, P0));
    play(&mut g, "ACTCHAR");
    let rested_char = chars.iter().copied().find(|&u| g.card(u).rested).expect("a rested Character");
    assert_eq!(picks(&g), [lead, rested_char, stage], "only rested cards of one's own");
    act(&mut g, Action::Pick(stage));
    act(&mut g, Action::Pick(lead));
    assert!(!g.card(stage).rested && !g.card(lead).rested);
    assert!(g.card(rested_char).rested, "not chosen, so not set active");
}

// Picking DON!! ----------------------------------------------------------------------------------

fn active(seat: Seat, held: bool) -> DonSpot {
    DonSpot::Active { seat, held }
}

fn rested(seat: Seat, held: bool) -> DonSpot {
    DonSpot::Rested { seat, held }
}

fn hand_size(g: &Game, seat: Seat) -> usize {
    ids(g, seat, ZoneKind::Hand).len()
}

/// Sim 1542, 25985: each DON!! chosen is rested, a DON!! that is held last. The pick names the
/// kind; each kind is offered while one of it is left.
#[test]
fn resting_own_don_offers_each_kind_while_one_is_left() {
    let mut g = made().don(P0, 4, 0, 6).held_don(P0, 1, 0).hand(P0, &["RESTDON2"]).build();
    play(&mut g, "RESTDON2");
    assert_eq!(don_picks(&g), [active(P0, false), active(P0, true)], "3 active, 1 of them held");
    assert!(has_button(&g, ButtonKind::SelectFriendlyTargets), "up to 2");
    act(&mut g, Action::PickDon(active(P0, true)));
    assert_eq!(don_picks(&g), [active(P0, false)], "the held one is picked");
    act(&mut g, Action::PickDon(active(P0, false)));
    assert!(done(&g));
    assert_eq!((g.don(P0).active, g.don(P0).rested), (1, 3));
    assert_eq!(g.held_don(P0).active, 1, "two that weren't held were rested, the held one stayed active");
}

#[test]
fn resting_the_opponents_don_takes_their_active_don() {
    let mut g = made().hand(P0, &["RESTOPPDON"]).build();
    play(&mut g, "RESTOPPDON");
    assert_eq!(don_picks(&g), [active(P1, false)]);
    act(&mut g, Action::PickDon(active(P1, false)));
    assert_eq!((g.don(P1).active, g.don(P1).rested), (9, 1));
}

/// Sim 1619 sets one's own DON!! active whichever DON!! was clicked, so the other player's DON!!
/// can't be chosen (D028). A held DON!! goes first and stays held (25947).
#[test]
fn activating_don_takes_only_ones_own_rested_don_and_the_held_first() {
    let mut g = made().don(P0, 5, 3, 2).don(P1, 5, 3, 2).held_don(P0, 0, 1).hand(P0, &["ACTDON"]).build();
    play(&mut g, "ACTDON");
    assert_eq!(don_picks(&g), [rested(P0, false), rested(P0, true)]);
    act(&mut g, Action::PickDon(rested(P0, false)));
    act(&mut g, Action::PickDon(rested(P0, true)));
    assert_eq!((g.don(P0).active, g.don(P0).rested), (4 + 2, 3 + 1 - 2));
    assert_eq!((g.held_don(P0).active, g.held_don(P0).rested), (1, 0), "the held DON!! is active and still held");
}

/// Sim 2144, 13888; Refresh 8404: a rested DON!! is held, stays rested in its owner's next Refresh
/// Phase, and the hold ends.
#[test]
fn a_frozen_rested_don_stays_rested_through_its_owners_refresh() {
    let mut g = made().don(P1, 5, 3, 2).hand(P0, &["FREEZEDON"]).build();
    play(&mut g, "FREEZEDON");
    assert_eq!(don_picks(&g), [rested(P1, false)]);
    act(&mut g, Action::PickDon(rested(P1, false)));
    assert_eq!(g.held_don(P1).rested, 1);
    act(&mut g, Action::EndTurn);
    assert_eq!(g.turn_player(), P1);
    assert_eq!((g.don(P1).rested, g.held_don(P1).rested), (1, 0));
    assert_eq!(g.don(P1).active, 5 + 2 + 2, "two stood up, and two came from the DON!! deck");
}

/// Sim 17410, 32989: a DON!! pick returns the DON!! at once, there is Cancel before the first and
/// none after, and no Select button: the price is paid in full (D028).
#[test]
fn a_don_minus_price_returns_each_don_at_once_and_has_no_way_out_after_the_first() {
    let mut g = made().don(P0, 5, 1, 4).hand(P0, &["MINUS2"]).build();
    let me = leader(&g, P0);
    act(&mut g, Action::AttachDon(me));
    let before = hand_size(&g, P0);
    let ev = play(&mut g, "MINUS2");
    assert!(!ev.iter().any(|e| matches!(e, Event::DonToDeck { .. })), "nothing is returned before a pick");
    assert_eq!(
        don_picks(&g),
        [DonSpot::Given(me), active(P0, false), rested(P0, false)],
        "the Leader's DON!!, the active ones, the rested ones"
    );
    assert!(has_button(&g, ButtonKind::Cancel), "before the first pick");
    assert!(!has_button(&g, ButtonKind::SelectFriendlyTargets));
    let deck = g.don(P0).deck;
    act(&mut g, Action::PickDon(DonSpot::Given(me)));
    assert_eq!((g.card(me).don, g.don(P0).deck), (0, deck + 1), "returned at once");
    assert!(!has_button(&g, ButtonKind::Cancel), "no way out after the first");
    assert!(g.decision().options.iter().all(|a| matches!(a, Action::PickDon(_))));
    act(&mut g, Action::PickDon(rested(P0, false)));
    assert_eq!(g.don(P0).deck, deck + 2);
    assert!(done(&g));
    assert_eq!(hand_size(&g, P0), before - 1 + 1, "the price was paid, so the rest of the effect drew");
}

#[test]
fn cancelling_before_the_first_pick_pays_nothing() {
    let mut g = made().don(P0, 5, 1, 4).hand(P0, &["MINUS2"]).build();
    let before = hand_size(&g, P0);
    play(&mut g, "MINUS2");
    press(&mut g, ButtonKind::Cancel);
    assert_eq!(g.don(P0).deck, 4);
    assert_eq!(hand_size(&g, P0), before - 1, "nothing drawn");
}

/// CR 8-3-1-3 (D028): a price that can't be paid in full isn't paid. With 1 DON!! on the field
/// "DON!! -2" is not asked at all, where the sim asks and ends the effect at its step.
#[test]
fn a_don_minus_price_the_player_cannot_pay_is_not_offered() {
    let mut g = made().don(P0, 1, 0, 9).hand(P0, &["MINUS2"]).build();
    let before = hand_size(&g, P0);
    play(&mut g, "MINUS2");
    assert!(done(&g), "nothing is asked");
    assert_eq!(hand_size(&g, P0), before - 1);
    assert_eq!(g.don(P0).deck, 9);
}

/// A price behind a "use this?" question: the sim asks the question and ends the effect at the price
/// (OP10-062 Viola, OP10-071), the engine doesn't ask when the price can't be paid (D025).
#[test]
fn a_don_price_behind_a_question_is_not_asked_when_it_cannot_be_paid() {
    let mut g = made().don(P0, 1, 0, 9).hand(P0, &["MINUSASK"]).build();
    play(&mut g, "MINUSASK");
    assert!(done(&g), "nothing is asked");
    let mut g = made().don(P0, 5, 0, 5).hand(P0, &["MINUSASK"]).build();
    play(&mut g, "MINUSASK");
    assert!(has_button(&g, ButtonKind::UseV3OnPlay), "with DON!! to pay, the question is asked");
}

/// The sim counts the DON!! on the field whatever their kind (3903), so a price in active DON!!
/// (OP16-060, EB05-040) is asked with none active and then only offers Cancel (D028).
#[test]
fn a_price_in_active_don_needs_that_many_active_don() {
    let mut g = made().don(P0, 2, 6, 2).hand(P0, &["MINUSACT"]).build();
    let before = hand_size(&g, P0);
    play(&mut g, "MINUSACT");
    assert!(done(&g), "1 active DON!! is left after the cost; two are needed");
    assert_eq!(hand_size(&g, P0), before - 1);
    let mut g = made().don(P0, 4, 4, 2).hand(P0, &["MINUSACT"]).build();
    play(&mut g, "MINUSACT");
    assert_eq!(don_picks(&g), [active(P0, false)], "only active DON!! can be chosen");
}

/// OP18-075's price is `Required` without full targets: the sim shows a Select button after the
/// first DON!!, which ends the effect with one returned (33152). Here the price is paid in full.
#[test]
fn a_required_price_without_full_targets_still_has_no_select_button() {
    let mut g = made().don(P0, 5, 1, 4).hand(P0, &["MINUSHALF"]).build();
    play(&mut g, "MINUSHALF");
    act(&mut g, Action::PickDon(active(P0, false)));
    assert!(g.decision().options.iter().all(|a| matches!(a, Action::PickDon(_))), "{:?}", g.decision().options);
    act(&mut g, Action::PickDon(active(P0, false)));
    assert!(done(&g));
}

/// `data/card_text_1.46b.jsonl`, OP06-042 Vinsmoke Reiju: "[Your Turn] [Once Per Turn] When a DON!!
/// card on your field is returned to your DON!! deck, draw 1 card." ST04-006 Sasaki: "[On Play]
/// DON!! -1: Draw 1 card." Sim 15264, 17418: the effect is queued by the pick, waits for Sasaki's to
/// end, and counts once.
#[test]
fn card_op06_042_draws_when_a_don_goes_back_to_the_deck() {
    let play_sasaki = |leader: &str, twice: bool| {
        let mut g = base_for(real_db(), [leader, BUGGY], FILLER).hand(P0, &["ST04-006", "ST04-006"]).build();
        let start = hand_size(&g, P0);
        let mut started = Vec::new();
        for _ in 0..if twice { 2 } else { 1 } {
            play(&mut g, "ST04-006");
            let ev = act(&mut g, Action::PickDon(active(P0, false)));
            started.extend(ev.iter().filter_map(|e| match e {
                Event::EffectStarted { uid, .. } => Some(*uid),
                _ => None,
            }));
        }
        assert!(done(&g));
        (hand_size(&g, P0) as i32 - start as i32, started, g)
    };
    let (delta, started, g) = play_sasaki("OP06-042", false);
    assert_eq!(delta, 1, "played one, drew from Sasaki and from Reiju");
    assert_eq!(started, [leader(&g, P0)], "Reiju's effect starts after Sasaki's ended");
    let (delta, ..) = play_sasaki("OP06-042", true);
    assert_eq!(delta, 1, "played two, drew two from Sasaki, one from Reiju");
    let (delta, ..) = play_sasaki(ROCKS, false);
    assert_eq!(delta, -1 + 1, "another Leader draws nothing");
}

/// `data/card_text_1.46b.jsonl`, OP08-057 King: "[Activate: Main] [Once Per Turn] DON!! -2: Choose one:
/// If you have 5 or less cards in your hand, draw 1 card. / Give up to 1 of your opponent's
/// Characters -2 cost during this turn."
#[test]
fn card_op08_057_pays_two_don_then_draws() {
    let mut g = base_for(real_db(), ["OP08-057", BUGGY], FILLER).don(P0, 5, 3, 2).hand(P0, &[FILLER; 3]).build();
    let me = leader(&g, P0);
    act(&mut g, Action::Activate { card: me, choice: 0 });
    assert!(has_button(&g, ButtonKind::Cancel));
    assert_eq!(don_picks(&g), [active(P0, false), rested(P0, false)]);
    act(&mut g, Action::PickDon(rested(P0, false)));
    act(&mut g, Action::PickDon(active(P0, false)));
    assert_eq!((g.don(P0).active, g.don(P0).rested, g.don(P0).deck), (4, 2, 4));
    assert!(g.decision().options.iter().all(|a| matches!(a, Action::Button { kind: ButtonKind::V3Choice, .. })));
    act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: 0 });
    assert_eq!(hand_size(&g, P0), 4);
    assert!(!g.decision().options.iter().any(|a| matches!(a, Action::Activate { .. })), "once per turn");
}

// EndOfTurn -----------------------------------------------------------------------------------

fn effects_started(ev: &[Event]) -> Vec<Uid> {
    ev.iter()
        .filter_map(|e| match e {
            Event::EffectStarted { uid, .. } => Some(*uid),
            _ => None,
        })
        .collect()
}

/// Sim 24965, 24698: the turn player's Leader, then their Characters from the last to the first, and
/// when several wait the player orders them (CR 6-6-1-1-3); the turn ends when nothing waits.
#[test]
fn end_of_turn_effects_run_before_the_turn_ends_and_the_player_orders_them() {
    let mut g = made().field(P0, &["EOT", "EOT2"]).build();
    let (a, b) = (ids(&g, P0, ZoneKind::Characters)[0], ids(&g, P0, ZoneKind::Characters)[1]);
    let before = hand_size(&g, P0);
    let ev = act(&mut g, Action::EndTurn);
    assert!(effects_started(&ev).is_empty(), "two wait: they are asked in what order");
    assert_eq!(g.turn_player(), P0, "the turn has not ended");
    assert_eq!(g.action_choices(), [b, a], "the last Character is first");
    let ev = act(&mut g, Action::Pick(1_000_000));
    assert_eq!(effects_started(&ev), [b, a], "the first one picked, then the one left");
    assert_eq!(g.turn_player(), P1, "nothing waits any more");
    assert_eq!(hand_size(&g, P0), before + 2);
}

/// Sim 33452: one effect waiting starts by itself, asks its question, and the turn ends after.
#[test]
fn an_end_of_turn_effect_that_asks_holds_the_turn_until_it_is_answered() {
    let mut g = made().field(P0, &["EOTASK"]).field(P1, &["C1"]).build();
    let theirs = ids(&g, P1, ZoneKind::Characters)[0];
    act(&mut g, Action::EndTurn);
    assert_eq!(g.turn_player(), P0);
    assert_eq!(picks(&g), [theirs]);
    act(&mut g, Action::Pick(theirs));
    assert_eq!(g.turn_player(), P1);
    assert!(g.card(theirs).cant_attack, "it lasts to the end of their next turn");
}

/// CR 8-1-3-1-3 (D028): an [End of Your Turn] whose Character has left the field before it starts is
/// dropped, as `ClearInvalidV3` drops the others. The sim misses this one.
#[test]
fn an_end_of_turn_effect_of_a_character_that_left_is_dropped() {
    let mut g = made().field(P0, &["EOTBOUNCE", "EOT"]).build();
    let (bouncer, drawer) = (ids(&g, P0, ZoneKind::Characters)[0], ids(&g, P0, ZoneKind::Characters)[1]);
    let before = hand_size(&g, P0);
    act(&mut g, Action::EndTurn);
    assert_eq!(g.action_choices(), [drawer, bouncer]);
    act(&mut g, Action::Pick(1_000_000 + 1));
    act(&mut g, Action::Pick(drawer));
    assert_eq!(g.turn_player(), P1);
    assert_eq!(hand_size(&g, P0), before + 1, "only the bounced card came back; its draw was dropped");
}

/// `data/card_text_1.46b.jsonl`, OP11-021 Jinbe: "[End of Your Turn] If you have 6 or less cards in your
/// hand, set up to 1 of your {Fish-Man} or {Merfolk} type Characters and up to 1 of your DON!! cards
/// as active."
#[test]
fn card_op11_021_sets_a_fish_man_and_a_don_active_at_the_end_of_the_turn() {
    let mut g = base_for(real_db(), ["OP11-021", BUGGY], FILLER)
        .don(P0, 4, 6, 0)
        .rested_field(P0, &["OP01-037", FILLER])
        .build();
    let (fish, other) = (ids(&g, P0, ZoneKind::Characters)[0], ids(&g, P0, ZoneKind::Characters)[1]);
    act(&mut g, Action::EndTurn);
    assert_eq!(picks(&g), [fish], "a Fish-Man, not Mohji");
    act(&mut g, Action::Pick(fish));
    assert_eq!(don_picks(&g), [rested(P0, false)]);
    act(&mut g, Action::PickDon(rested(P0, false)));
    assert!(!g.card(fish).rested && g.card(other).rested);
    assert_eq!(g.turn_player(), P1);
    assert_eq!(g.don(P0).active, 5);
}

// Real Leaders and cards of the wave -----------------------------------------------------------

fn attack_leader(g: &mut Game) {
    let (me, them) = (leader(g, g.turn_player()), leader(g, g.turn_player().other()));
    act(g, Action::Attack(me));
    act(g, Action::Pick(them));
}

/// `data/card_text_1.46b.jsonl`, EB01-021 Hannyabal: "[End of Your Turn] You may return 1 of your
/// {Impel Down} type Characters with a cost of 2 or more to the owner's hand: Add up to 1 DON!! card
/// from your DON!! deck and set it as active."
#[test]
fn card_eb01_021_returns_a_character_for_an_active_don_at_the_end_of_the_turn() {
    let mut g = base_for(real_db(), ["EB01-021", BUGGY], FILLER).don(P0, 5, 0, 5).field(P0, &["OP02-088", "OP02-084"]).build();
    let (sphinx, blugori) = (ids(&g, P0, ZoneKind::Characters)[0], ids(&g, P0, ZoneKind::Characters)[1]);
    act(&mut g, Action::EndTurn);
    assert_eq!(picks(&g), [sphinx], "cost 4; Blugori has cost 1");
    act(&mut g, Action::Pick(sphinx));
    assert!(ids(&g, P0, ZoneKind::Hand).contains(&sphinx));
    let one = g
        .decision()
        .options
        .iter()
        .copied()
        .find(|a| matches!(a, Action::Button { kind: ButtonKind::V3Choice, choice: 1 }))
        .expect("the choice of 1 DON!!");
    act(&mut g, one);
    assert_eq!((g.don(P0).active, g.don(P0).deck), (6, 4));
    assert_eq!(g.turn_player(), P1);
    let _ = blugori;
}

/// `data/card_text_1.46b.jsonl`, OP14-080 Gecko Moria: "[When Attacking] You may trash 3 cards from
/// your hand: Add up to 1 card from the top of your deck to the top of your Life cards."
#[test]
fn card_op14_080_trashes_three_cards_then_adds_a_card_to_life() {
    let mut g = base_for(real_db(), ["OP14-080", BUGGY], FILLER).hand(P0, &[FILLER; 4]).build();
    let (life, hand) = (ids(&g, P0, ZoneKind::Life).len(), ids(&g, P0, ZoneKind::Hand));
    attack_leader(&mut g);
    for &c in &hand[..3] {
        act(&mut g, Action::Pick(c));
    }
    let heal = g
        .decision()
        .options
        .iter()
        .copied()
        .find(|a| matches!(a, Action::Button { kind: ButtonKind::V3Choice, choice: 1 }))
        .expect("the Life choice");
    act(&mut g, heal);
    assert_eq!(ids(&g, P0, ZoneKind::Life).len(), life + 1);
    assert_eq!(ids(&g, P0, ZoneKind::Trash).len(), 3);
}

/// `data/card_text_1.46b.jsonl`, OP16-060 Sengoku: "[Activate: Main] You may return 8 of your active
/// DON!! cards to your DON!! deck: Play up to 3 {Admiral} type Character cards ..." Sim 3903 counts
/// the DON!! on the field whatever their kind, so it offers the ability with 7 active; here it needs 8.
#[test]
fn card_op16_060_needs_eight_active_don() {
    let g = base_for(real_db(), ["OP16-060", BUGGY], FILLER).don(P0, 7, 3, 0).build();
    let me = leader(&g, P0);
    assert!(!g.decision().options.contains(&Action::Activate { card: me, choice: 0 }), "7 active, 3 rested");
    let mut g = base_for(real_db(), ["OP16-060", BUGGY], FILLER).don(P0, 8, 2, 0).build();
    act(&mut g, Action::Activate { card: me, choice: 0 });
    assert_eq!(don_picks(&g), [active(P0, false)], "only active DON!!");
    for n in 1..=8 {
        act(&mut g, Action::PickDon(active(P0, false)));
        assert_eq!(g.don(P0).deck, n);
    }
    assert_eq!(g.don(P0).active, 0, "the price is paid; no Admiral is in hand to play");
}

/// `data/card_text_1.46b.jsonl`, OP17-020 Shanks: "[Activate: Main] [Once Per Turn] You may trash 1 card
/// from your hand or rest 1 of your DON!! cards: Up to 1 of your opponent's rested Characters will not
/// become active in your opponent's next Refresh Phase."
#[test]
fn card_op17_020_rests_a_don_to_freeze_a_rested_character() {
    let mut g = base_for(real_db(), ["OP17-020", BUGGY], FILLER).rested_field(P1, &[MR1]).field(P1, &[MARCO]).build();
    let (me, mr1) = (leader(&g, P0), uid(&g, P1, ZoneKind::Characters, MR1));
    act(&mut g, Action::Activate { card: me, choice: 0 });
    act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: 1 });
    assert_eq!(don_picks(&g), [active(P0, false)]);
    act(&mut g, Action::PickDon(active(P0, false)));
    assert_eq!(g.don(P0).rested, 1);
    assert_eq!(picks(&g), [mr1], "rested ones only");
    act(&mut g, Action::Pick(mr1));
    assert!(g.card(mr1).frozen && done(&g));
}

/// `data/card_text_1.46b.jsonl`, OP17-058 Kaido: "[When Attacking] [Once Per Turn] DON!! -1: Give up
/// to 1 of your opponent's Characters -2000 power during this turn."
#[test]
fn card_op17_058_returns_a_don_given_to_it_to_weaken_a_character() {
    let mut g = base_for(real_db(), ["OP17-058", BUGGY], FILLER).field(P1, &[MARCO]).build();
    let (me, marco) = (leader(&g, P0), ids(&g, P1, ZoneKind::Characters)[0]);
    act(&mut g, Action::AttachDon(me));
    attack_leader(&mut g);
    assert_eq!(don_picks(&g), [DonSpot::Given(me), active(P0, false)]);
    act(&mut g, Action::PickDon(DonSpot::Given(me)));
    assert_eq!(g.card(me).don, 0);
    act(&mut g, Action::Pick(marco));
    assert_eq!(g.power(marco), 5000 - 2000);
}

/// `data/card_text_1.46b.jsonl`, EB01-037 Mr. 9: "[On Your Opponent's Attack] [Once Per Turn] DON!! -1:
/// K.O. up to 1 of your opponent's Characters ..." In the opponent's turn the DON!! that go back are
/// the effect's owner's.
#[test]
fn card_eb01_037_returns_its_owners_don_in_the_opponents_turn() {
    let mut g = base().turn(4, P1).field(P0, &["EB01-037"]).build();
    attack_leader(&mut g);
    assert_eq!(g.decision().actor, P0);
    assert_eq!(don_picks(&g), [active(P0, false)]);
    act(&mut g, Action::PickDon(active(P0, false)));
    assert_eq!((g.don(P0).deck, g.don(P1).deck), (1, 0));
}

/// `data/card_text_1.46b.jsonl`, OP06-075 Earl Battler: "[On Play] DON!! -1: Rest up to 2 of your
/// opponent's Characters ..."
#[test]
fn card_op06_075_pays_a_don_then_rests_characters() {
    let mut g = base().hand(P0, &["OP06-075"]).field(P1, &[MR1, FILLER, MARCO]).build();
    play(&mut g, "OP06-075");
    act(&mut g, Action::PickDon(active(P0, false)));
    let theirs = ids(&g, P1, ZoneKind::Characters);
    assert_eq!(picks(&g), [theirs[0], theirs[1]], "cost 2 or less, not Marco");
    for t in &theirs[..2] {
        act(&mut g, Action::Pick(*t));
    }
    assert!(theirs[..2].iter().all(|&t| g.card(t).rested) && !g.card(theirs[2]).rested);
}

/// `data/card_text_1.46b.jsonl`, OP18-022 Monkey.D.Luffy: "[DON!! x3] [When Attacking] [Once Per Turn]
/// You may set this Leader as active. If you do, this Leader will not become active in your next
/// Refresh Phase."
#[test]
fn card_op18_022_sets_itself_active_and_will_not_become_active_next_turn() {
    let mut g = base_for(real_db(), ["OP18-022", BUGGY], FILLER).build();
    let me = leader(&g, P0);
    for _ in 0..3 {
        act(&mut g, Action::AttachDon(me));
    }
    attack_leader(&mut g);
    assert_eq!(picks(&g), [me], "the rested Leader");
    act(&mut g, Action::Pick(me));
    assert!(!g.card(me).rested && g.card(me).frozen);
    press(&mut g, ButtonKind::NoBlocker);
    press(&mut g, ButtonKind::ResolveAttack);
    act(&mut g, Action::EndTurn);
    act(&mut g, Action::EndTurn);
    assert!(!g.card(me).frozen, "the mark ended in its owner's Refresh Phase");
}

/// `data/card_text_1.46b.jsonl`, ST12-001 Roronoa Zoro & Sanji: "[DON!! x1] [When Attacking] [Once Per
/// Turn] You may return 1 of your Characters with a cost of 2 or more to the owner's hand: Set up to 1
/// of your Characters with 7000 power or less as active."
#[test]
fn card_st12_001_returns_a_character_and_sets_another_active() {
    let mut g = base_for(real_db(), ["ST12-001", BUGGY], FILLER).field(P0, &["OP01-037"]).rested_field(P0, &[FILLER]).build();
    let me = leader(&g, P0);
    let (kawamatsu, marco) = (ids(&g, P0, ZoneKind::Characters)[0], ids(&g, P0, ZoneKind::Characters)[1]);
    act(&mut g, Action::AttachDon(me));
    attack_leader(&mut g);
    assert_eq!(picks(&g), [kawamatsu], "cost 2 or more");
    act(&mut g, Action::Pick(kawamatsu));
    assert_eq!(picks(&g), [marco], "rested, 7000 or less");
    act(&mut g, Action::Pick(marco));
    assert!(!g.card(marco).rested);
}

/// `data/card_text_1.46b.jsonl`, OP18-079 Spandam: "[Activate: Main] You may rest 2 of your DON!! cards
/// and this Leader and trash 1 card with a type including "CP" from your hand: Add up to 1 card from
/// the top of your deck to the top of your Life cards."
#[test]
fn card_op18_079_pays_with_don_leader_and_a_cp_card_then_adds_to_life() {
    let mut g = base_for(real_db(), ["OP18-079", BUGGY], FILLER).hand(P0, &["OP07-089", FILLER]).build();
    let (me, maha) = (leader(&g, P0), ids(&g, P0, ZoneKind::Hand)[0]);
    let life = ids(&g, P0, ZoneKind::Life).len();
    act(&mut g, Action::Activate { card: me, choice: 0 });
    assert_eq!(picks(&g), [maha], "the CP card only");
    act(&mut g, Action::Pick(maha));
    assert!(g.card(me).rested);
    assert_eq!(g.don(P0).rested, 2);
    act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: 1 });
    assert_eq!(ids(&g, P0, ZoneKind::Life).len(), life + 1);
}

/// `data/card_text_1.46b.jsonl`, OP07-026 Jewelry Bonney: "[On Play] Select up to 1 of your opponent's
/// rested Characters or DON!! cards. The selected card will not become active in your opponent's next
/// Refresh Phase."
#[test]
fn card_op07_026_may_hold_a_rested_don() {
    let mut g = base().don(P1, 6, 3, 1).hand(P0, &["OP07-026"]).rested_field(P1, &[MR1]).build();
    play(&mut g, "OP07-026");
    assert_eq!(don_picks(&g), [rested(P1, false)]);
    assert_eq!(picks(&g).len(), 1);
    act(&mut g, Action::PickDon(rested(P1, false)));
    assert_eq!(g.held_don(P1).rested, 1);
}

// Seat copies -----------------------------------------------------------------------------------

/// An effect names its card by place, so a card of the effect that has gone to the bottom of its
/// owner's deck with another (the other player knows which cards they are, not their order) is not
/// traded for another card in the other player's copy (OP08-094 does this to itself).
#[test]
fn a_seat_copy_keeps_the_card_whose_effect_is_resolving_where_it_is() {
    let mut g = made().hand(P0, &["PLACER"]).field(P0, &["C1"]).field(P1, &["C1"]).build();
    play(&mut g, "PLACER");
    let me = ids(&g, P0, ZoneKind::Characters);
    for u in &me {
        act(&mut g, Action::Pick(*u));
    }
    assert_eq!(g.effect().map(|e| e.step), Some(1), "the cards are placed and the effect asks for its next target");
    let source = g.effect().expect("effect").card;
    assert!(ids(&g, P0, ZoneKind::Deck).contains(&source), "its own card is in the deck now");
    for seed in 0..20 {
        for seat in [P0, P1] {
            let copy = g.seat_copy(seat, seed);
            assert_eq!(copy.effect().map(|e| e.card), Some(source), "{seat:?}, seed {seed}");
            assert_eq!(copy.decision().options, g.decision().options, "{seat:?}, seed {seed}");
        }
    }
}
