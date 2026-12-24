//! Wave 3 pieces, each tested with a real card's own words where its data is typed, and with a
//! made-up card where the real ones carry something the borders need. Sim lines are 1.46b
//! `GameplayLogicScript.cs`.

use std::sync::Arc;

use optcg_cards::CardDb;
use optcg_cards::testing::{real_db, test_db};
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::events::Event;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};
use serde_json::{Value, json};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const MR1: &str = "OP02-063";
const NAMI: &str = "OP01-016";
const DOMA: &str = "EB01-005";
const MARCO: &str = "OP01-023";
const YAMA: &str = "EB01-018";
const CROCUS: &str = "EB01-041";
const COMPOTE: &str = "EB01-055";
const ROCKS: &str = "OP17-039";
const BUGGY: &str = "OP09-042";

fn button(kind: ButtonKind) -> Action {
    Action::Button { kind, choice: -1 }
}

fn cancel() -> Action {
    button(ButtonKind::Cancel)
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

fn has_button(g: &Game, kind: ButtonKind) -> bool {
    g.decision()
        .options
        .iter()
        .any(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind))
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

/// Made-up cards: `L1`/`L2` Leaders and a plain Character of each power, plus the cards the
/// borders need. A card's [On Play] is its one step unless the name says otherwise.
fn made_up() -> Arc<CardDb> {
    let character = |name: &str, cost: u8, power: i32, actions: Value| {
        json!({ "cardType": 1, "characterName": name, "cardCost": cost, "cardPower": power, "actionV3s": actions })
    };
    let on_play = |steps: Vec<Value>| json!([{ "proc": { "OnPlay": true }, "steps": steps }]);
    let mut lines = String::new();
    let mut add = |id: &str, def: Value| lines.push_str(&line(id, def));
    add("L1", json!({ "cardType": 0, "characterName": "Leader One", "cardLife": 5, "cardPower": 5000 }));
    add("L2", json!({ "cardType": 0, "characterName": "Leader Two", "cardLife": 5, "cardPower": 5000 }));
    add("C2", character("Plain Two", 1, 2000, json!([])));
    add("C3", character("Plain Three", 1, 3000, json!([])));
    add("C5", character("Plain Five", 1, 5000, json!([])));
    add(
        "GIVER",
        character(
            "Giver",
            1,
            1000,
            on_play(vec![step(
                json!({ "NoCancel": true }),
                json!([{ "TargetCount": 1, "DeployedCharacter": true, "FriendlyOnly": true }]),
                json!({ "BuffPower": 2000 }),
            )]),
        ),
    );
    add(
        "KO2ORIG",
        character(
            "Original Two",
            1,
            1000,
            on_play(vec![step(
                json!({ "NoCancel": true }),
                json!([{ "TargetCount": 1, "DeployedCharacter": true, "OriginalPowerXOrLess": 2000 }]),
                json!({ "KOCard": true }),
            )]),
        ),
    );
    add(
        "KO2NOW",
        character(
            "Current Two",
            1,
            1000,
            on_play(vec![step(
                json!({ "NoCancel": true }),
                json!([{ "TargetCount": 1, "DeployedCharacter": true, "PowerXOrLess": 2000 }]),
                json!({ "KOCard": true }),
            )]),
        ),
    );
    add(
        "KOMORE",
        character(
            "More Three",
            1,
            1000,
            on_play(vec![step(
                json!({ "NoCancel": true }),
                json!([{ "TargetCount": 1, "DeployedCharacter": true, "PowerXOrMore": 3000 }]),
                json!({ "KOCard": true }),
            )]),
        ),
    );
    let plain_trigger = json!([{ "proc": { "Trigger": true }, "steps": [step(json!({}), json!([]), json!({ "DrawCards": 1 }))] }]);
    add("TRIGC", character("Trigger Two", 1, 2000, plain_trigger));
    add(
        "NEG",
        character(
            "Negator",
            1,
            1000,
            on_play(vec![step(
                json!({ "NoCancel": true }),
                json!([{ "TargetCount": 1, "DeployedCharacter": true, "EnemyOnly": true }]),
                json!({ "Silence": true }),
            )]),
        ),
    );
    add(
        "NEGF",
        character(
            "Own Negator",
            1,
            1000,
            on_play(vec![step(
                json!({ "NoCancel": true }),
                json!([{ "TargetCount": 1, "DeployedCharacter": true, "FriendlyOnly": true }]),
                json!({ "Silence": true }),
            )]),
        ),
    );
    add(
        "BTRIG",
        character(
            "Bounce Trigger",
            1,
            1000,
            on_play(vec![step(
                json!({ "NoCancel": true }),
                json!([{ "TargetCount": 1, "DeployedCharacter": true, "EnemyOnly": true, "HasTrigger": true }]),
                json!({ "SendToHand": true }),
            )]),
        ),
    );
    // OP09-072 Franky's shape: a DON!! price that also asks for 2 on the field in the same step.
    add(
        "FRANKY",
        character(
            "Franky Clone",
            4,
            5000,
            on_play(vec![
                step(json!({ "ConfirmAction": true }), json!([]), json!({})),
                step(
                    json!({ "Required": true, "NoCancel": true, "FullTargetsRequired": [0], "HandXOrMore": 1, "DonXOrMore": 2 }),
                    json!([{ "AttachedDon": true, "DonAreaCard": true, "FriendlyOnly": true }]),
                    json!({ "DonMinus": 2 }),
                ),
                step(
                    json!({ "Required": true, "NoCancel": true, "FullTargetsRequired": [0] }),
                    json!([{ "TargetCount": 1, "HandCard": true, "FriendlyOnly": true }]),
                    json!({ "TrashCard": true }),
                ),
                step(json!({}), json!([]), json!({ "DrawCards": 2 })),
            ]),
        ),
    );
    let passive = |effect: Value| json!([{ "proc": { "Passive": true }, "steps": [step(json!({}), json!([]), effect)] }]);
    add("RUSHER", character("Rusher", 1, 3000, passive(json!({ "Rush": true }))));
    add("RUSHCHAR", character("Character Rusher", 1, 3000, passive(json!({ "RushCharacters": true }))));
    let trigger_to_opp_end = |effect: Value| {
        json!([{ "proc": { "Trigger": true }, "steps": [step(
            json!({ "NoCancel": true }),
            json!([{ "TargetCount": 1, "Leader": true, "FriendlyOnly": true }]),
            effect,
        )] }])
    };
    add("TRIGPOW", character("Trigger Power", 1, 2000, trigger_to_opp_end(json!({ "BuffPowerToOppEnd": 1000 }))));
    add("TRIGBLK", character("Trigger Blocker", 1, 2000, trigger_to_opp_end(json!({ "GainBlockerToOppEnd": true }))));
    add(
        "SELFPOW",
        character(
            "Self Power",
            1,
            3000,
            on_play(vec![step(
                json!({}),
                json!([{ "AutoSelf": true }]),
                json!({ "BuffPowerToOppEnd": 2000 }),
            )]),
        ),
    );
    add(
        "LEADPOW",
        character(
            "Leader Power",
            1,
            1000,
            on_play(vec![step(
                json!({ "NoCancel": true }),
                json!([{ "TargetCount": 1, "Leader": true, "FriendlyOnly": true }]),
                json!({ "BuffPowerToOppEnd": 1000 }),
            )]),
        ),
    );
    add(
        "BOUNCE",
        character(
            "Bouncer",
            1,
            1000,
            on_play(vec![step(
                json!({ "NoCancel": true }),
                json!([{ "TargetCount": 1, "DeployedCharacter": true, "FriendlyOnly": true }]),
                json!({ "SendToHand": true }),
            )]),
        ),
    );
    add(
        "BASE7",
        character(
            "Base Seven",
            1,
            1000,
            on_play(vec![step(
                json!({ "NoCancel": true }),
                json!([{ "TargetCount": 1, "DeployedCharacter": true, "FriendlyOnly": true }]),
                json!({ "SetBasePower": 7000 }),
            )]),
        ),
    );
    add(
        "SELFREQ",
        character(
            "Self Requires",
            1,
            1000,
            on_play(vec![
                step(json!({}), json!([]), json!({})),
                step(
                    json!({ "Required": true }),
                    json!([{ "RequirePreviousTargets": true, "AutoSelf": true }]),
                    json!({ "SendToDeckBottom": true }),
                ),
            ]),
        ),
    );
    add(
        "PLAYER",
        character(
            "Free Player",
            1,
            1000,
            on_play(vec![step(
                json!({ "NoCancel": true }),
                json!([{ "TargetCount": 1, "HandCard": true, "FriendlyOnly": true, "OnlyTypes": [1] }]),
                json!({ "DeployCharacter": true }),
            )]),
        ),
    );
    test_db(&lines)
}

fn made() -> Scenario {
    base_for(made_up(), ["L1", "L2"], "C3")
}

// OriginalPowerXOrLess ------------------------------------------------------------------------

/// `data/card_text_1.46b.jsonl`, OP16-011 Vista: "[DON!! x1] [When Attacking] K.O. up to 2 of your
/// opponent's Characters with 2000 base power or less." The printed power decides (sim 4462,
/// `GetCardOriginalPower` 29868): 2000 and 1000 are in, 3000 is out, whatever they carry.
#[test]
fn card_op16_011_may_ko_only_characters_with_2000_base_power_or_less() {
    let mut g = base()
        .field(P0, &["OP16-011"])
        .field(P1, &[DOMA, NAMI, MR1, MARCO])
        .build();
    let theirs = ids(&g, P1, ZoneKind::Characters);
    let (vista, them) = (uid(&g, P0, ZoneKind::Characters, "OP16-011"), leader(&g, P1));
    act(&mut g, Action::AttachDon(vista));
    act(&mut g, Action::Attack(vista));
    act(&mut g, Action::Pick(them));
    assert_eq!(picks(&g), [theirs[1], theirs[2]], "Nami 2000 and Mr.1 1000, not Doma 3000 or Marco 5000");
    assert!(refused(&mut g, Action::Pick(theirs[0])));
    act(&mut g, Action::Pick(theirs[1]));
    act(&mut g, Action::Pick(theirs[2]));
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&theirs[1]) && ids(&g, P1, ZoneKind::Trash).contains(&theirs[2]));
    assert_eq!(ids(&g, P1, ZoneKind::Characters), [theirs[0], theirs[3]]);
}

/// The border: a Character of 2000 base power with +2000 this turn still passes "2000 base power or
/// less" (the base ignores other effects, sim 29868), and is out for "2000 power or less".
#[test]
fn original_power_ignores_a_power_buff_that_current_power_counts() {
    let pick_list = |taker: &str| {
        let mut g = made().hand(P0, &["GIVER", taker]).field(P0, &["C2", "C3"]).build();
        let (c2, c3) = (uid(&g, P0, ZoneKind::Characters, "C2"), uid(&g, P0, ZoneKind::Characters, "C3"));
        play(&mut g, "GIVER");
        act(&mut g, Action::Pick(c2));
        assert_eq!(g.power(c2), 4000);
        play(&mut g, taker);
        let list = picks(&g);
        assert!(!list.contains(&c3), "3000 is over 2000 either way");
        list.contains(&c2)
    };
    assert!(pick_list("KO2ORIG"), "base 2000");
    assert!(!pick_list("KO2NOW"), "power 4000 now");
}

// PowerXOrMore --------------------------------------------------------------------------------

/// `data/card_text_1.46b.jsonl`, OP16-002 Izou: "[On Play] You may reveal 1 Character card with 8000
/// power from your hand: Draw 1 card." The data says 8000 or less and 8000 or more (sim 4409, 4498):
/// 7000 and 9000 are refused, and the price has no Select button.
#[test]
fn card_op16_002_asks_for_a_character_of_exactly_8000_power() {
    let mut g = base()
        .hand(P0, &["OP16-002", YAMA, CROCUS, COMPOTE, MR1])
        .build();
    let crocus = uid(&g, P0, ZoneKind::Hand, CROCUS);
    play(&mut g, "OP16-002");
    assert_eq!(picks(&g), [crocus], "not 7000, not 9000");
    assert!(has_button(&g, ButtonKind::Cancel));
    let compote = uid(&g, P0, ZoneKind::Hand, COMPOTE);
    assert!(refused(&mut g, Action::Pick(compote)));
}

/// `data/card_text_1.46b.jsonl`, OP06-015 Lily Carnation: "[Activate: Main] [Once Per Turn] You may
/// trash 1 of your Characters with 6000 power or more: ..." The power now, DON!! given counted in
/// its owner's turn (sim 26865): a 5000 Character with 1 DON!! is 6000.
#[test]
fn card_op06_015_counts_the_don_given_to_a_character_in_its_owners_turn() {
    let mut g = base().field(P0, &["OP06-015", MARCO, YAMA, DOMA]).build();
    let (lily, marco, yama) = (
        uid(&g, P0, ZoneKind::Characters, "OP06-015"),
        uid(&g, P0, ZoneKind::Characters, MARCO),
        uid(&g, P0, ZoneKind::Characters, YAMA),
    );
    act(&mut g, Action::AttachDon(marco));
    act(&mut g, Action::Activate { card: lily, choice: 0 });
    assert_eq!(picks(&g), [marco, yama], "5000 + 1 DON!! and 7000; not 3000 and not Lily's 0");
}

/// The border: "6000 power or more" reads the power now, not the printed one, and a given DON!! of
/// the other player's Character counts for nothing in the turn that isn't its owner's.
#[test]
fn power_x_or_more_reads_the_power_now() {
    let list = |buffed: bool| {
        let mut g = made().hand(P0, &["GIVER", "KOMORE"]).field(P0, &["C2"]).build();
        let c2 = uid(&g, P0, ZoneKind::Characters, "C2");
        if buffed {
            play(&mut g, "GIVER");
            act(&mut g, Action::Pick(c2));
        }
        play(&mut g, "KOMORE");
        picks(&g).contains(&c2)
    };
    assert!(!list(false), "2000 is under 3000");
    assert!(list(true), "2000 and +2000 is over");
    let mut g = made().turn(4, P1).hand(P1, &["KOMORE"]).field(P1, &["C2"]).field(P0, &["C2"]).build();
    let (mine, theirs) = (uid(&g, P1, ZoneKind::Characters, "C2"), uid(&g, P0, ZoneKind::Characters, "C2"));
    act(&mut g, Action::AttachDon(mine));
    assert_eq!(g.power(mine), 3000);
    let komore = uid(&g, P1, ZoneKind::Hand, "KOMORE");
    act(&mut g, Action::Deploy(komore));
    assert_eq!(picks(&g), [mine], "their 2000 Character has no DON!!, and mine has 3000 in my turn");
    let _ = theirs;
}

// HasTrigger ----------------------------------------------------------------------------------

/// `data/card_text_1.46b.jsonl`, OP17-105 Charlotte Chiffon: "[On Play] You may trash 1 card with a
/// [Trigger] from your hand: Return up to 1 of your opponent's Characters with a [Trigger] to the
/// owner's hand." Printed data: a card whose text only mentions [Trigger] has none (sim 16793).
#[test]
fn card_op17_105_trashes_a_card_with_a_trigger_and_returns_a_character_with_one() {
    let mut g = base()
        .hand(P0, &["OP17-105", "EB02-055", MR1, "OP01-026"])
        .field(P1, &["EB02-055", MR1])
        .build();
    let (jinbe, theirs) = (uid(&g, P0, ZoneKind::Hand, "EB02-055"), uid(&g, P1, ZoneKind::Characters, "EB02-055"));
    play(&mut g, "OP17-105");
    assert_eq!(picks(&g), [jinbe], "the hand card with a [Trigger]");
    act(&mut g, Action::Pick(jinbe));
    assert_eq!(picks(&g), [theirs], "their Character with a [Trigger]");
    act(&mut g, Action::Pick(theirs));
    assert!(ids(&g, P1, ZoneKind::Hand).contains(&theirs));
}

/// The price is asked with no [Trigger] card in the hand too, with Cancel as the only way: a
/// skipped question would tell the opponent what the hand lacks.
#[test]
fn a_price_that_needs_a_trigger_card_is_asked_when_the_hand_has_none() {
    let mut g = base().hand(P0, &["OP17-105", MR1, "OP01-026"]).field(P1, &["EB02-055"]).build();
    play(&mut g, "OP17-105");
    assert!(picks(&g).is_empty());
    assert_eq!(g.decision().options, [cancel()], "only Cancel");
    act(&mut g, cancel());
    assert_eq!(ids(&g, P1, ZoneKind::Characters).len(), 1);
    assert!(done(&g));
}

/// The negation belongs to the target check: a negated Character has no [Trigger] to name (sim
/// 16793), while the card's data, which a [Trigger] from Life reads, is unchanged.
#[test]
fn a_negated_character_has_no_trigger_to_choose() {
    let list = |negate: bool| {
        let mut g = made().hand(P0, &["NEG", "BTRIG"]).field(P1, &["TRIGC", "C2"]).build();
        let trigc = uid(&g, P1, ZoneKind::Characters, "TRIGC");
        if negate {
            play(&mut g, "NEG");
            act(&mut g, Action::Pick(trigc));
            assert!(g.card(trigc).silenced);
            assert!(optcg_core::keywords::has_trigger(&g, trigc), "the data still has it");
        }
        play(&mut g, "BTRIG");
        picks(&g)
    };
    let trigc = {
        let g = made().field(P1, &["TRIGC", "C2"]).build();
        uid(&g, P1, ZoneKind::Characters, "TRIGC")
    };
    assert_eq!(list(false), [trigc]);
    assert!(list(true).is_empty());
}

/// `data/card_text_1.46b.jsonl`, OP09-115 Ice Block: Partisan: "[Main] K.O. up to 1 of your
/// opponent's Characters with a cost of 3 or less and a [Trigger]."
#[test]
fn card_op09_115_needs_both_the_cost_and_the_trigger() {
    let mut g = base()
        .hand(P0, &["OP09-115"])
        .field(P1, &["EB05-054", "EB02-055", MR1])
        .build();
    let (brulee, event) = (uid(&g, P1, ZoneKind::Characters, "EB05-054"), uid(&g, P0, ZoneKind::Hand, "OP09-115"));
    act(&mut g, Action::Activate { card: event, choice: 0 });
    assert_eq!(picks(&g), [brulee], "cost 3 with a [Trigger]; Jinbe costs 4, Mr.1 has none");
}

/// `data/card_text_1.46b.jsonl`, EB04-027 Boa Hancock: "[Trigger] Play up to 1 Character card with
/// 5000 power or less and a [Trigger] from your hand."
#[test]
fn card_eb04_027_trigger_plays_a_small_character_with_a_trigger() {
    let mut g = base()
        .turn(4, P1)
        .life(P0, &["EB04-027", FILLER])
        .hand(P0, &["OP07-099", "EB02-055", MARCO, "OP07-102"])
        .field(P1, &[MARCO])
        .build();
    let hand = ids(&g, P0, ZoneKind::Hand);
    let (mine, theirs) = (leader(&g, P1), leader(&g, P0));
    let attacker = ids(&g, P1, ZoneKind::Characters)[0];
    let _ = mine;
    act(&mut g, Action::Attack(attacker));
    act(&mut g, Action::Pick(theirs));
    act(&mut g, button(ButtonKind::NoBlocker));
    act(&mut g, button(ButtonKind::ResolveAttack));
    act(&mut g, button(ButtonKind::Trigger));
    assert_eq!(picks(&g), [hand[0], hand[1]], "2000 and 5000 with a [Trigger]; not Marco, not the 6000 one");
}

// NotSelf -------------------------------------------------------------------------------------

/// `data/card_text_1.46b.jsonl`, OP05-087 Hakuba: "[DON!! x1] [When Attacking] You may K.O. 1 of
/// your Characters other than this Character: Give up to 1 of your opponent's Characters -5 cost."
/// Alone, nothing can pay: only Cancel, and nothing is K.O.'d (sim 4256).
#[test]
fn card_op05_087_cannot_pay_with_itself() {
    let attack = |others: &[&str]| {
        let mut g = base().field(P0, &[&["OP05-087"], others].concat()).field(P1, &[DOMA]).build();
        let hakuba = uid(&g, P0, ZoneKind::Characters, "OP05-087");
        act(&mut g, Action::AttachDon(hakuba));
        act(&mut g, Action::Attack(hakuba));
        let them = leader(&g, P1);
        act(&mut g, Action::Pick(them));
        (g, hakuba)
    };
    let (mut g, hakuba) = attack(&[]);
    assert!(picks(&g).is_empty(), "itself is not offered");
    assert_eq!(g.decision().options, [cancel()]);
    act(&mut g, cancel());
    assert!(ids(&g, P0, ZoneKind::Characters).contains(&hakuba), "nothing was K.O.'d");
    let (g, hakuba) = attack(&[MR1]);
    let mr1 = uid(&g, P0, ZoneKind::Characters, MR1);
    assert_eq!(picks(&g), [mr1]);
    assert!(!picks(&g).contains(&hakuba));
}

// NameOverrides -------------------------------------------------------------------------------

/// `data/card_text_1.46b.jsonl`, OP12-018 Conqueror's Haki: "[Counter] Up to 1 of your Characters or
/// [Silvers Rayleigh] gains +2000 power during this battle." The Leader [Silvers Rayleigh] is no
/// Character, but its name passes the check of the type (sim 4370); another Leader does not.
#[test]
fn card_op12_018_may_name_a_leader_called_silvers_rayleigh() {
    let counter_picks = |leader_id: &str| {
        let mut g = base_for(real_db(), [leader_id, BUGGY], FILLER)
            .turn(4, P1)
            .hand(P0, &["OP12-018"])
            .field(P0, &[MR1])
            .field(P1, &[MARCO])
            .build();
        let attacker = ids(&g, P1, ZoneKind::Characters)[0];
        let theirs = leader(&g, P0);
        act(&mut g, Action::Attack(attacker));
        act(&mut g, Action::Pick(theirs));
        act(&mut g, button(ButtonKind::NoBlocker));
        let event = uid(&g, P0, ZoneKind::Hand, "OP12-018");
        act(&mut g, Action::Pick(event));
        (picks(&g), theirs, uid(&g, P0, ZoneKind::Characters, MR1))
    };
    let (list, rayleigh, mr1) = counter_picks("OP12-001");
    assert_eq!(list, [rayleigh, mr1], "the Leader by its name, and the Character");
    let (list, _, mr1) = counter_picks(ROCKS);
    assert_eq!(list, [mr1], "another Leader is not a Character");
}

/// `data/card_text_1.46b.jsonl`, EB04-029: "[Main] If your Leader is [Sanji], look at 3 cards from
/// the top of your deck; reveal up to 1 [Sanji] or Event card and add it to your hand." The [Sanji]
/// Character is no Event, but its name passes the check of the type.
#[test]
fn card_eb04_029_takes_a_sanji_or_an_event() {
    let mut g = base_for(real_db(), ["OP02-026", BUGGY], FILLER)
        .deck(P0, &["OP04-007", "OP01-026", MR1, FILLER, FILLER])
        .hand(P0, &["EB04-029"])
        .build();
    let (sanji, event) = (uid(&g, P0, ZoneKind::Deck, "OP04-007"), uid(&g, P0, ZoneKind::Deck, "OP01-026"));
    let main = uid(&g, P0, ZoneKind::Hand, "EB04-029");
    act(&mut g, Action::Activate { card: main, choice: 0 });
    assert_eq!(picks(&g), [sanji, event], "[Sanji] by its name, the Event by its type; not Mr.1");
}

// RequirePreviousTargets ----------------------------------------------------------------------

/// `data/card_text_1.46b.jsonl`, OP07-015 Monkey D. Dragon: "[On Play] Give up to 2 rested DON!!
/// cards to your Leader or 1 of your Characters." The second step may only name what the first one
/// chose (sim 4286): both DON!! go to one card.
#[test]
fn card_op07_015_gives_both_don_to_the_card_the_first_step_chose() {
    let mut g = base().don(P0, 8, 2, 0).hand(P0, &["OP07-015"]).field(P0, &[MARCO]).build();
    let marco = uid(&g, P0, ZoneKind::Characters, MARCO);
    play(&mut g, "OP07-015");
    assert!(picks(&g).contains(&marco) && picks(&g).contains(&leader(&g, P0)));
    act(&mut g, Action::Pick(marco));
    assert_eq!(picks(&g), [marco], "only the card the first step chose");
    act(&mut g, Action::Pick(marco));
    assert_eq!(g.card(marco).don, 2);
    assert!(done(&g));
}

// DonXOrMore ----------------------------------------------------------------------------------

/// `data/card_text_1.46b.jsonl`, EB05-034 Sugar: "[On Play] DON!! -2: If you have 7 or more DON!!
/// cards on your field, give up to 1 of your opponent's Characters -4000 power during this turn."
/// The count is read after the price is paid (the Q&A: with 7 or 8 before, no).
#[test]
fn card_eb05_034_counts_the_don_left_after_the_price() {
    let run = |on_field: u8| {
        let mut g = base().don(P0, on_field, 0, 10 - on_field).hand(P0, &["EB05-034"]).field(P1, &[MARCO]).build();
        let marco = uid(&g, P1, ZoneKind::Characters, MARCO);
        play(&mut g, "EB05-034");
        for _ in 0..2 {
            let spot = g
                .decision()
                .options
                .iter()
                .find_map(|a| match *a {
                    Action::PickDon(s) => Some(s),
                    _ => None,
                })
                .expect("a DON!! to return");
            act(&mut g, Action::PickDon(spot));
        }
        (g.don(P0).deck, picks(&g) == [marco])
    };
    assert_eq!(run(9), (3, true), "9 before, 7 after: the step runs");
    assert_eq!(run(8), (4, false), "8 before, 6 after: the price is paid, nothing follows");
}

/// `data/card_text_1.46b.jsonl`, OP13-071 Nekomamushi: "[On Play] If you have 8 or more DON!! cards
/// on your field, K.O. up to 1 of your opponent's Characters with 3000 base power or less." DON!!
/// given and rested count; the played card's own cost leaves them on the field (rested).
#[test]
fn card_op13_071_needs_8_don_on_the_field_whatever_their_state() {
    let run = |active: u8, rested: u8| {
        let mut g = base()
            .don(P0, active, rested, 10 - active - rested)
            .hand(P0, &["OP13-071"])
            .field(P1, &[DOMA])
            .build();
        play(&mut g, "OP13-071");
        picks(&g).len()
    };
    assert_eq!(run(8, 0), 1, "8 on the field: the K.O. is asked");
    assert_eq!(run(3, 5), 1, "rested ones count");
    assert_eq!(run(7, 0), 0, "7 do not");
    assert_eq!(run(3, 4), 0);
}

// LessOrEqDon ---------------------------------------------------------------------------------

/// `data/card_text_1.46b.jsonl`, EB02-037 Franky: "[On Play]/[When Attacking] If your Leader has the
/// {Straw Hat Crew} type and the number of DON!! cards on your field is equal to or less than the
/// number on your opponent's field, add up to 1 DON!! card from your DON!! deck and rest it." Equal
/// passes, one more does not (sim 3975).
#[test]
fn card_eb02_037_compares_the_two_counts() {
    let run = |mine: u8, theirs: u8| {
        let mut g = base_for(real_db(), ["OP01-003", BUGGY], FILLER)
            .don(P0, mine, 0, 10 - mine)
            .don(P1, theirs, 0, 10 - theirs)
            .hand(P0, &["EB02-037"])
            .build();
        play(&mut g, "EB02-037");
        let asked = !done(&g);
        (asked, g.don(P0).deck)
    };
    assert!(run(10, 10).0, "10 and 10 pass");
    assert!(!run(10, 9).0, "10 against 9 does not");
    assert!(run(5, 9).0, "5 against 9 passes");
    assert!(!run(9, 5).0);
}

/// The count of DON!! on the field is what is not in the DON!! deck: the cost area, rested or not,
/// and the cards DON!! are given to.
#[test]
fn the_count_of_don_on_the_field_is_ten_less_the_deck() {
    let mut g = base().don(P0, 6, 2, 2).field(P0, &[MARCO]).build();
    let marco = uid(&g, P0, ZoneKind::Characters, MARCO);
    act(&mut g, Action::AttachDon(marco));
    let given: u8 = [leader(&g, P0), marco].iter().map(|&u| g.card(u).don).sum();
    assert_eq!(g.don_on_field(P0), 8);
    assert_eq!(g.don_on_field(P0), g.don(P0).active + g.don(P0).rested + given);
    assert_eq!(g.don_on_field(P1), 10);
}

/// OP09-072 Franky's price is "DON!! -2" with `DonXOrMore: 2` in the same step. The sim asks the
/// count again after each DON!! goes back and once more when the step runs, so it needs 4 there: the
/// text names no such limit, and the engine asks once, before the first one goes (D037). Played by
/// another effect, the card has 2, 3 or 4 on the field, and each time the price is paid and he draws.
#[test]
fn a_don_minus_price_asks_its_count_once_before_the_first_don_goes() {
    for on_field in [2u8, 3, 4] {
        let mut g = made().don(P0, on_field, 0, 10 - on_field).hand(P0, &["PLAYER", "FRANKY", "C2"]).build();
        play(&mut g, "PLAYER");
        let franky = uid(&g, P0, ZoneKind::Hand, "FRANKY");
        act(&mut g, Action::Pick(franky));
        press(&mut g, ButtonKind::UseV3OnPlay);
        for _ in 0..2 {
            let spot = g
                .decision()
                .options
                .iter()
                .find_map(|a| match *a {
                    Action::PickDon(s) => Some(s),
                    _ => None,
                })
                .expect("a DON!! to return");
            act(&mut g, Action::PickDon(spot));
        }
        let c2 = uid(&g, P0, ZoneKind::Hand, "C2");
        assert_eq!(picks(&g), [c2], "{on_field} DON!! on the field: the second part of the price");
        act(&mut g, Action::Pick(c2));
        assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 2, "{on_field}: the 2 cards are drawn");
        assert_eq!(g.don(P0).deck, 10 - on_field + 2);
    }
}

// Rush ----------------------------------------------------------------------------------------

fn attack_targets_of(g: &Game, attacker: Uid) -> Option<Vec<Uid>> {
    g.decision().options.contains(&Action::Attack(attacker)).then(|| g.attack_targets(attacker))
}

/// `data/card_text_1.46b.jsonl`, OP08-013 Robson: "[DON!! x2] This Character gains [Rush]." The
/// passive is in force only with 2 DON!! given to it (sim 3245); then it attacks the turn it is
/// played, the Leader included (sim 9393, 10478), and loses it with the DON!!.
#[test]
fn card_op08_013_gains_rush_with_two_don() {
    let mut g = base().hand(P0, &["OP08-013"]).field(P1, &[DOMA]).build();
    let robson_in_hand = uid(&g, P0, ZoneKind::Hand, "OP08-013");
    play(&mut g, "OP08-013");
    let robson = uid(&g, P0, ZoneKind::Characters, "OP08-013");
    let _ = robson_in_hand;
    let them = leader(&g, P1);
    assert_eq!(attack_targets_of(&g, robson), None, "no DON!! given: it was just played");
    act(&mut g, Action::AttachDon(robson));
    assert_eq!(attack_targets_of(&g, robson), None, "1 DON!! is not 2");
    act(&mut g, Action::AttachDon(robson));
    assert_eq!(attack_targets_of(&g, robson), Some(vec![them]), "2 DON!!: Rush, and the Leader is a target");
    act(&mut g, Action::Attack(robson));
    assert_eq!(picks(&g), [them]);
}

/// [Rush] and [Rush: Character] are two things (CR 10-1-6): the second can't attack the Leader the
/// turn it is played, the first can; and a negated card has neither.
#[test]
fn full_rush_reaches_the_leader_and_rush_character_does_not() {
    let mut g = made().hand(P0, &["RUSHER", "RUSHCHAR"]).field(P1, &["C2"]).rested_field(P1, &["C3"]).build();
    play(&mut g, "RUSHER");
    play(&mut g, "RUSHCHAR");
    let (rusher, rushchar) = (uid(&g, P0, ZoneKind::Characters, "RUSHER"), uid(&g, P0, ZoneKind::Characters, "RUSHCHAR"));
    let (leader1, rested) = (leader(&g, P1), uid(&g, P1, ZoneKind::Characters, "C3"));
    assert_eq!(attack_targets_of(&g, rusher), Some(vec![leader1, rested]));
    assert_eq!(attack_targets_of(&g, rushchar), Some(vec![rested]), "no Leader for [Rush: Character]");
    act(&mut g, Action::Attack(rushchar));
    assert_eq!(picks(&g), [rested]);
}

/// A negated card has no passive keyword effect (sim 3241): its Rush goes with it, and the card is
/// "just played" again.
#[test]
fn a_negated_character_has_no_rush() {
    let mut g = made().hand(P0, &["RUSHER", "NEGF"]).field(P1, &["C2"]).build();
    play(&mut g, "RUSHER");
    let rusher = uid(&g, P0, ZoneKind::Characters, "RUSHER");
    assert!(attack_targets_of(&g, rusher).is_some());
    play(&mut g, "NEGF");
    act(&mut g, Action::Pick(rusher));
    assert!(g.card(rusher).silenced);
    assert_eq!(attack_targets_of(&g, rusher), None);
}

/// `data/card_text_1.46b.jsonl`, OP07-015 Monkey D. Dragon: "[Rush] ... [On Play] Give up to 2 rested
/// DON!! ..." attacks the Leader the turn it is played, after its On Play effect, and nothing
/// lets anyone attack on the first turns of the game.
#[test]
fn card_op07_015_attacks_the_leader_the_turn_it_is_played() {
    let mut g = base().don(P0, 8, 2, 0).hand(P0, &["OP07-015"]).build();
    play(&mut g, "OP07-015");
    let leader0 = leader(&g, P0);
    act(&mut g, Action::Pick(leader0));
    act(&mut g, Action::Pick(leader0));
    let dragon = uid(&g, P0, ZoneKind::Characters, "OP07-015");
    assert_eq!(attack_targets_of(&g, dragon), Some(vec![leader(&g, P1)]));
    let mut early = base().turn(2, P0).don(P0, 8, 2, 0).hand(P0, &["OP07-015"]).build();
    play(&mut early, "OP07-015");
    act(&mut early, Action::Pick(leader0));
    act(&mut early, Action::Pick(leader0));
    let dragon = uid(&early, P0, ZoneKind::Characters, "OP07-015");
    assert_eq!(attack_targets_of(&early, dragon), None, "no battle on a player's first turn (CR 6-5-6-1)");
}

// BuffPowerToOppEnd ---------------------------------------------------------------------------

fn end_turn(g: &mut Game) {
    act(g, Action::EndTurn);
}

/// `data/card_text_1.46b.jsonl`, OP09-013 Yasopp: "[On Play] Up to 1 of your Leader gains +1000
/// power until the end of your opponent's next turn." Played in its owner's turn it lasts through
/// the opponent's one and is gone when their turn ends (sim 24804, 24828).
#[test]
fn card_op09_013_gives_the_leader_power_through_the_opponents_next_turn() {
    let mut g = base().hand(P0, &["OP09-013"]).build();
    let me = leader(&g, P0);
    play(&mut g, "OP09-013");
    act(&mut g, Action::Pick(me));
    assert_eq!(g.power(me), 6000);
    end_turn(&mut g);
    assert_eq!(g.turn_player(), P1);
    assert_eq!(g.power(me), 6000, "their turn: still there");
    end_turn(&mut g);
    assert_eq!(g.turn_player(), P0);
    assert_eq!(g.power(me), 5000, "gone when their turn ended");
}

/// `data/card_text_1.46b.jsonl`, OP08-014 Wapol: "[DON!! x1] [When Attacking] Give up to 1 of your
/// opponent's Characters -2000 power during this turn. Then, this Character gains +2000 power until
/// the end of your opponent's next turn." The power is in `power` wherever the card is asked: the
/// battle the opponent starts counts it, and the original power does not.
#[test]
fn card_op08_014_keeps_its_power_into_the_opponents_battle() {
    let mut g = base().field(P0, &["OP08-014"]).field(P1, &[MARCO]).rested_field(P1, &[DOMA]).build();
    let (wapol, doma, marco) = (
        uid(&g, P0, ZoneKind::Characters, "OP08-014"),
        uid(&g, P1, ZoneKind::Characters, DOMA),
        uid(&g, P1, ZoneKind::Characters, MARCO),
    );
    act(&mut g, Action::AttachDon(wapol));
    act(&mut g, Action::Attack(wapol));
    act(&mut g, Action::Pick(doma));
    act(&mut g, Action::Pick(marco));
    assert_eq!(g.power(marco), 3000, "-2000 during this turn");
    assert_eq!(g.power(wapol), 9000, "6000 and 1 DON!! and +2000");
    press(&mut g, ButtonKind::NoBlocker);
    press(&mut g, ButtonKind::ResolveAttack);
    while !done(&g) {
        let first = g.decision().options[0];
        act(&mut g, first);
    }
    end_turn(&mut g);
    assert_eq!(g.power(wapol), 8000, "their turn: the DON!! count for nothing, the +2000 stays");
    assert_eq!(g.power(marco), 5000, "the -2000 of this turn is over");
    end_turn(&mut g);
    assert_eq!(g.power(wapol), 6000, "gone at the end of their turn");
}

/// Two buffs on one card add up and go together; a card that leaves the field and comes back is a
/// new card with none (sim 12228).
#[test]
fn power_to_the_opponents_next_turn_adds_up_and_goes_with_the_card() {
    let mut g = made().hand(P0, &["LEADPOW", "LEADPOW", "SELFPOW", "BOUNCE"]).build();
    let me = leader(&g, P0);
    play(&mut g, "LEADPOW");
    act(&mut g, Action::Pick(me));
    play(&mut g, "LEADPOW");
    act(&mut g, Action::Pick(me));
    assert_eq!(g.power(me), 7000);
    end_turn(&mut g);
    assert_eq!(g.power(me), 7000, "both are still there in their turn");
    end_turn(&mut g);
    assert_eq!(g.power(me), 5000, "and both go together");

    play(&mut g, "SELFPOW");
    let selfpow = uid(&g, P0, ZoneKind::Characters, "SELFPOW");
    assert_eq!(g.power(selfpow), 5000);
    play(&mut g, "BOUNCE");
    act(&mut g, Action::Pick(selfpow));
    assert!(ids(&g, P0, ZoneKind::Hand).contains(&selfpow));
    play(&mut g, "SELFPOW");
    assert_eq!(g.power(selfpow), 5000, "it left and came back: one buff, not two");
}

/// "Until the end of your opponent's next End Phase" given in the opponent's own turn (a [Trigger]
/// when they attack) ends with the End Phase that comes first, that very turn: a made-up card is
/// worded that way (it isn't on the list of the cards that say "next turn"), power and [Blocker]
/// alike (D036).
#[test]
fn a_gift_until_the_next_end_phase_made_in_the_opponents_turn_ends_with_that_turn() {
    for card in ["TRIGPOW", "TRIGBLK"] {
        let mut g = made().turn(4, P1).life(P0, &[card, "C3"]).field(P1, &["C5"]).build();
        let me = leader(&g, P0);
        let attacker = ids(&g, P1, ZoneKind::Characters)[0];
        act(&mut g, Action::Attack(attacker));
        act(&mut g, Action::Pick(me));
        press(&mut g, ButtonKind::NoBlocker);
        press(&mut g, ButtonKind::ResolveAttack);
        press(&mut g, ButtonKind::Trigger);
        act(&mut g, Action::Pick(me));
        let given = |g: &Game| {
            if card == "TRIGPOW" {
                g.power(me) == 6000
            } else {
                optcg_core::keywords::has_blocker(g, me)
            }
        };
        while !g.decision().options.contains(&Action::EndTurn) {
            let first = g.decision().options[0];
            act(&mut g, first);
        }
        assert!(given(&g), "{card}: at once, in turn 4");
        end_turn(&mut g);
        assert_eq!((g.turn(), g.turn_player()), (5, P0));
        assert!(!given(&g), "{card}: gone with that End Phase");
    }
}

/// A gift made in one's own turn lasts through the opponent's turn and no longer, and the one made
/// in the opponent's turn ends with that turn, whether the card says "next End Phase" or "next
/// turn" (D036; the official answer on ST21-015 and OP09-013 Yasopp). EB05-004 Baby 5 is K.O.'d in
/// P1's turn 6 and plays the card; the Leader's (or the card's) power is read in turns 6 to 9.
#[test]
fn a_gift_made_in_the_opponents_turn_ends_as_the_card_that_made_it_says() {
    let run = |id: &str, extra: &[&str]| -> Vec<i32> {
        let mut hand = vec![id];
        hand.extend(extra);
        let mut g = base_for(optcg_cards::testing::set_db("1.46b"), [ROCKS, BUGGY], FILLER).turn(6, P1).hand(P0, &hand).rested_field(P0, &["EB05-004"]).field(P1, &[YAMA]).build();
        let (baby, attacker, card) = (
            uid(&g, P0, ZoneKind::Characters, "EB05-004"),
            uid(&g, P1, ZoneKind::Characters, YAMA),
            uid(&g, P0, ZoneKind::Hand, id),
        );
        let me = leader(&g, P0);
        act(&mut g, Action::Attack(attacker));
        act(&mut g, Action::Pick(baby));
        for _ in 0..25 {
            let o = g.decision().options.clone();
            if o.contains(&Action::EndTurn) {
                break;
            }
            let next = if o.contains(&Action::Pick(card)) && g.effect().is_some() {
                Action::Pick(card)
            } else if o.contains(&button(ButtonKind::NoBlocker)) {
                button(ButtonKind::NoBlocker)
            } else if o.contains(&button(ButtonKind::ResolveAttack)) {
                button(ButtonKind::ResolveAttack)
            } else {
                o.iter().copied().find(|a| matches!(a, Action::Pick(_))).unwrap_or(*o.last().unwrap())
            };
            act(&mut g, next);
        }
        let mut seen = Vec::new();
        for turn in 0..4 {
            seen.push(if id == "OP12-009" || id == "OP16-009" || id == "EB03-037" { g.power(card) } else { g.power(me) });
            if turn < 3 {
                end_turn(&mut g);
                while !g.decision().options.contains(&Action::EndTurn) {
                    let first = g.decision().options[0];
                    act(&mut g, first);
                }
            }
        }
        seen
    };
    assert_eq!(run("OP09-013", &[FILLER]), [6000, 5000, 5000, 5000], "Yasopp says \"next turn\": the ruling on ST21-015 ends it with the turn it was given in");
    assert_eq!(run("EB03-037", &[FILLER]), [6000, 5000, 5000, 5000], "Lim says \"next End Phase\": with that turn, on the card itself (the Leader has no {{ODYSSEY}} type: the card follows its words, D069)");
    assert_eq!(run("OP16-009", &[FILLER, CROCUS]), [7000, 5000, 5000, 5000], "Speed Jil: the same, on the card itself");
    assert_eq!(run("OP12-009", &[FILLER, EVENT_A, EVENT_A]), [5000, 4000, 4000, 4000], "Jinbe: the same, on the card itself");
}

// RevealCard ----------------------------------------------------------------------------------

const EVENT_A: &str = "OP01-026";
const EVENT_B: &str = "OP01-027";

fn opp_knows(g: &Game, seat: Seat) -> usize {
    g.view(seat).opp_known_hand.values().map(|&n| usize::from(n)).sum()
}

fn confirm_choice() -> Action {
    Action::Button { kind: ButtonKind::V3Choice, choice: 0 }
}

/// `data/card_text_1.46b.jsonl`, OP12-004 Kouzuki Oden: "[Activate: Main] [Once Per Turn] You may
/// reveal 2 Events from your hand: This Character gains +2000 power during this turn." The price is
/// 2 of the Events or Cancel (sim 1602); both are shown at the second pick, the other player
/// presses the one button of "Confirm the reveal", and then the effect goes on.
#[test]
fn card_op12_004_shows_two_events_and_waits_for_the_opponent_to_confirm() {
    let mut g = base().field(P0, &["OP12-004"]).hand(P0, &[EVENT_A, EVENT_B, MR1]).build();
    let (oden, a, b) = (
        uid(&g, P0, ZoneKind::Characters, "OP12-004"),
        uid(&g, P0, ZoneKind::Hand, EVENT_A),
        uid(&g, P0, ZoneKind::Hand, EVENT_B),
    );
    act(&mut g, Action::Activate { card: oden, choice: 0 });
    assert_eq!(picks(&g), [a, b], "the Events, not Mr.1");
    assert!(has_button(&g, ButtonKind::Cancel) && !has_button(&g, ButtonKind::SelectFriendlyTargets), "all 2 or Cancel");
    act(&mut g, Action::Pick(a));
    assert_eq!(opp_knows(&g, P1), 0, "one pick shows nothing");
    let ev = act(&mut g, Action::Pick(b));
    assert!(ev.contains(&Event::Revealed { uid: a }) && ev.contains(&Event::Revealed { uid: b }));
    assert_eq!(g.decision().actor, P1, "the opponent confirms");
    assert_eq!(g.decision().options, [confirm_choice()], "with one button");
    assert_eq!(opp_knows(&g, P1), 2, "they have seen both");
    assert_eq!(g.power(oden), 3000, "nothing yet");
    act(&mut g, confirm_choice());
    assert_eq!(g.decision().actor, P0);
    assert_eq!(g.power(oden), 5000, "and the effect goes on");
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 3, "nothing moved");
    assert_eq!(opp_knows(&g, P1), 2, "they still know the cards (CR 11-2-2)");
}

/// With one Event, with none, or when the player cancels after the first pick, the question is the
/// same and shows nothing: a skipped question would tell the opponent what the hand lacks, and
/// Cancel leaves [Once Per Turn] unused.
#[test]
fn the_reveal_is_asked_whatever_the_hand_holds_and_cancel_shows_nothing() {
    for hand in [vec![MR1], vec![EVENT_A, MR1], vec![EVENT_A, EVENT_B, MR1]] {
        let mut g = base().field(P0, &["OP12-004"]).hand(P0, &hand).build();
        let oden = uid(&g, P0, ZoneKind::Characters, "OP12-004");
        act(&mut g, Action::Activate { card: oden, choice: 0 });
        let events = picks(&g);
        assert_eq!(events.len(), hand.len() - 1, "{hand:?}");
        if events.len() < 2 {
            assert_eq!(g.decision().options.len(), events.len() + 1, "the Event, if any, and Cancel: {hand:?}");
        }
        if let Some(&first) = events.first() {
            act(&mut g, Action::Pick(first));
        }
        act(&mut g, cancel());
        assert_eq!(opp_knows(&g, P1), 0, "nothing was shown: {hand:?}");
        assert!(done(&g) && g.decision().options.contains(&Action::Activate { card: oden, choice: 0 }), "not used up: {hand:?}");
        assert_eq!(g.power(oden), 3000);
    }
}

/// `data/card_text_1.46b.jsonl`, OP08-044 Kingdew: "[Activate: Main] [Once Per Turn] You may reveal 2
/// cards with a type including "Whitebeard Pirates" from your hand: This Character gains +2000
/// power during this turn." Its data has no confirm step: the effect goes on at once.
#[test]
fn card_op08_044_has_no_confirm() {
    let mut g = base().field(P0, &["OP08-044"]).hand(P0, &["OP08-047", "OP08-047", MR1]).build();
    let king = uid(&g, P0, ZoneKind::Characters, "OP08-044");
    let jozu = ids(&g, P0, ZoneKind::Hand);
    act(&mut g, Action::Activate { card: king, choice: 0 });
    assert_eq!(picks(&g), [jozu[0], jozu[1]], "the Whitebeard Pirates cards, not Mr.1");
    act(&mut g, Action::Pick(jozu[0]));
    act(&mut g, Action::Pick(jozu[1]));
    assert_eq!(g.decision().actor, P0, "no confirm: the effect goes on");
    assert_eq!(g.power(king), 6000);
    assert_eq!(opp_knows(&g, P1), 2);
}

/// The opponent can only know of at least one copy: a card X revealed this turn and another X
/// revealed a turn later leaves one X known, not two (the rule of `show_hand_cards`); the seat
/// that sees them can't tell the two copies apart (CR 3-1-8).
#[test]
fn a_copy_revealed_a_turn_later_does_not_make_two_known_copies() {
    let mut g = base().field(P0, &["OP12-004"]).hand(P0, &[EVENT_A, EVENT_A, EVENT_B]).build();
    let oden = uid(&g, P0, ZoneKind::Characters, "OP12-004");
    let hand = ids(&g, P0, ZoneKind::Hand);
    for (turn, pair) in [[hand[0], hand[2]], [hand[1], hand[2]]].into_iter().enumerate() {
        act(&mut g, Action::Activate { card: oden, choice: 0 });
        act(&mut g, Action::Pick(pair[0]));
        act(&mut g, Action::Pick(pair[1]));
        act(&mut g, confirm_choice());
        let idx_a = g.card(hand[0]).card;
        assert_eq!(g.view(P1).opp_known_hand.get(&idx_a), Some(&1), "turn {turn}: one copy of the first Event");
        assert_eq!(opp_knows(&g, P1), 2, "turn {turn}: and one of the second");
        end_turn(&mut g);
        end_turn(&mut g);
    }
}

// The three Leaders ---------------------------------------------------------------------------

fn first_don_pick(g: &Game) -> Action {
    g.decision()
        .options
        .iter()
        .copied()
        .find(|a| matches!(a, Action::PickDon(_)))
        .expect("a DON!! to pick")
}

/// `data/card_text_1.46b.jsonl`, OP12-001 Silvers Rayleigh (Leader): "[Activate: Main] [Once Per
/// Turn] You may reveal 2 Events from your hand: Up to 1 of your Characters with 4000 base power or
/// less gains +2000 power during this turn." The reveal, the opponent's confirm, then the pick by
/// base power (sim 4462): Doma (3000) and not Marco (5000).
#[test]
fn leader_op12_001_reveals_two_events_and_buffs_a_small_character() {
    let mut g = base_for(real_db(), ["OP12-001", BUGGY], FILLER)
        .field(P0, &[DOMA, MARCO])
        .hand(P0, &[EVENT_A, EVENT_B])
        .build();
    let (me, doma) = (leader(&g, P0), uid(&g, P0, ZoneKind::Characters, DOMA));
    let hand = ids(&g, P0, ZoneKind::Hand);
    act(&mut g, Action::Activate { card: me, choice: 0 });
    act(&mut g, Action::Pick(hand[0]));
    act(&mut g, Action::Pick(hand[1]));
    assert_eq!(g.decision().actor, P1);
    act(&mut g, confirm_choice());
    assert_eq!(picks(&g), [doma], "4000 base power or less");
    act(&mut g, Action::Pick(doma));
    assert_eq!(g.power(doma), 5000);
    assert!(!g.decision().options.contains(&Action::Activate { card: me, choice: 0 }), "once per turn");
}

/// `data/card_text_1.46b.jsonl`, OP14-040 Jinbe (Leader): "[Activate: Main] You may trash 1 card from
/// your hand: Give up to 2 rested DON!! cards to 1 of your {Fish-Man} or {Merfolk} type Leader or
/// Character cards." The second DON!! goes to the card the first one went to (sim 4286); a Character
/// of another type is not offered at all.
#[test]
fn leader_op14_040_gives_both_rested_don_to_one_fish_man() {
    let mut g = base_for(real_db(), ["OP14-040", BUGGY], FILLER)
        .don(P0, 8, 2, 0)
        .field(P0, &["OP01-037", DOMA])
        .hand(P0, &[MR1])
        .build();
    let (me, kawamatsu) = (leader(&g, P0), uid(&g, P0, ZoneKind::Characters, "OP01-037"));
    act(&mut g, Action::Activate { card: me, choice: 0 });
    let mr1 = uid(&g, P0, ZoneKind::Hand, MR1);
    act(&mut g, Action::Pick(mr1));
    assert_eq!(picks(&g), [me, kawamatsu], "the Fish-Man Leader and Character, not Doma");
    act(&mut g, Action::Pick(kawamatsu));
    assert_eq!(picks(&g), [kawamatsu], "the second DON!! goes to the same card");
    act(&mut g, Action::Pick(kawamatsu));
    assert_eq!(g.card(kawamatsu).don, 2);
    assert!(done(&g));
}

/// `data/card_text_1.46b.jsonl`, P-086 Trafalgar Law (Leader, no printed text in our files): its
/// [Activate: Main] has a required first step with `DonXOrMore: 3`, so it is not offered with 2
/// DON!! on the field; with 3 it takes a Character of 3000 power or more (sim 4498) to the bottom of
/// the deck, returns 3 DON!!, and plays a {Heart Pirates} Character of cost 4 or less.
#[test]
fn leader_p_086_needs_3_don_and_a_character_with_3000_power() {
    let scene = |on_field: u8| {
        base_for(real_db(), ["P-086", BUGGY], FILLER)
            .don(P0, on_field, 0, 10 - on_field)
            .field(P0, &[MARCO, DOMA, NAMI])
            .hand(P0, &["OP01-044", MR1])
            .build()
    };
    let g = scene(2);
    let me = leader(&g, P0);
    assert!(!g.decision().options.contains(&Action::Activate { card: me, choice: 0 }), "2 DON!!: not offered");
    assert!(g.why_not(&Action::Activate { card: me, choice: 0 }).is_some());
    let mut g = scene(3);
    act(&mut g, Action::Activate { card: me, choice: 0 });
    let (marco, doma) = (uid(&g, P0, ZoneKind::Characters, MARCO), uid(&g, P0, ZoneKind::Characters, DOMA));
    assert_eq!(picks(&g), [marco, doma], "5000 and 3000; not Nami's 2000");
    act(&mut g, Action::Pick(doma));
    assert_eq!(ids(&g, P0, ZoneKind::Deck).last(), Some(&doma));
    for _ in 0..3 {
        let pick = first_don_pick(&g);
        act(&mut g, pick);
    }
    assert_eq!(g.don(P0).deck, 10);
    let shachi = uid(&g, P0, ZoneKind::Hand, "OP01-044");
    assert_eq!(picks(&g), [shachi], "a Heart Pirates Character of cost 4 or less");
    act(&mut g, Action::Pick(shachi));
    assert!(ids(&g, P0, ZoneKind::Characters).contains(&shachi));
}

// Events whose price can't be paid --------------------------------------------------------------

/// The Event's activation, as the board offers it: a [Main] from the hand, or a [Counter] when the
/// opponent's attack waits for one.
fn offered(g: &Game, event: Uid, counter: bool) -> bool {
    if counter {
        g.decision().options.contains(&Action::Pick(event))
    } else {
        g.decision().options.contains(&Action::Activate { card: event, choice: 0 })
    }
}

/// A [Counter] Event of P0's is offered in the Counter Step of an attack by P1's Marco on P0's Leader.
fn to_counter(s: Scenario) -> Game {
    let mut g = s.turn(4, P1).field(P1, &[MARCO]).build();
    let attacker = ids(&g, P1, ZoneKind::Characters)[0];
    let target = leader(&g, P0);
    act(&mut g, Action::Attack(attacker));
    act(&mut g, Action::Pick(target));
    press(&mut g, ButtonKind::NoBlocker);
    assert_eq!(g.phase(), optcg_core::Phase::Counter);
    g
}

/// The seven Events of wave 3 whose price names cards of their owner. Whether an Event may be used
/// when its price can't be paid isn't settled by the rules, and where they are silent the engine
/// does what the sim does: the Event is offered, its question is asked, and with nothing to pay
/// with Cancel is the only answer, which spends the Event (it was trashed as its cost was paid).
#[test]
fn an_event_whose_price_cannot_be_paid_is_offered_and_asks_for_nothing_but_cancel() {
    let spent = |mut g: Game, id: &str, counter: bool| {
        let event = uid(&g, P0, ZoneKind::Hand, id);
        assert!(offered(&g, event, counter), "{id}: offered all the same");
        if counter {
            act(&mut g, Action::Pick(event));
        } else {
            act(&mut g, Action::Activate { card: event, choice: 0 });
        }
        assert!(g.decision().options.contains(&cancel()), "{id}: Cancel is the way out");
        assert!(!g.decision().options.iter().any(|a| matches!(a, Action::Button { kind, .. } if *kind != ButtonKind::Cancel)), "{id}: nothing else ends it");
        act(&mut g, cancel());
        assert!(ids(&g, P0, ZoneKind::Trash).contains(&event), "{id}: the Event is spent");
        g
    };
    let main = |hand: &[&str]| base().hand(P0, hand).build();
    let g = spent(main(&["OP16-020", YAMA, COMPOTE, MR1]), "OP16-020", false);
    assert!(done(&g), "no 8000 Character: 7000 and 9000 don't pay");
    spent(main(&["ST22-017", "OP08-047", MR1]), "ST22-017", false);
    spent(main(&["OP16-117", MR1, EVENT_A]), "OP16-117", false);
    for id in ["EB04-029", "OP16-020"] {
        spent(to_counter(base().hand(P0, &[id])), id, true);
    }
    let rest_scene = |id: &str, active: u8, counter: bool| {
        let s = base().don(P0, active, 10 - active, 0).hand(P0, &[id]).rest_leader(P0);
        let g = if counter { to_counter(s) } else { s.build() };
        spent(g, id, counter);
    };
    rest_scene("OP14-036", 1, true);
    rest_scene("OP14-038", 2, false);
    rest_scene("OP14-037", 2, false);
    // With 0 active DON!! the 8000 price (it also rests 1 DON!!) has no question: its step can't run
    // and the effect ends, the Event spent (sim 737).
    let mut g = base().don(P0, 0, 10, 0).hand(P0, &["OP16-020", CROCUS]).build();
    let event = uid(&g, P0, ZoneKind::Hand, "OP16-020");
    assert!(offered(&g, event, false));
    act(&mut g, Action::Activate { card: event, choice: 0 });
    assert!(done(&g) && ids(&g, P0, ZoneKind::Trash).contains(&event));
}

/// And paid, the same Events work: exactly enough pays.
#[test]
fn an_event_whose_price_can_be_paid_asks_for_it() {
    let mut g = base().hand(P0, &["OP16-117", MR1, "EB02-055"]).field(P1, &[DOMA]).build();
    let (event, trig) = (uid(&g, P0, ZoneKind::Hand, "OP16-117"), uid(&g, P0, ZoneKind::Hand, "EB02-055"));
    act(&mut g, Action::Activate { card: event, choice: 0 });
    assert_eq!(picks(&g), [trig], "the card with a [Trigger]");
    act(&mut g, Action::Pick(trig));
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&trig));
}

// More borders -------------------------------------------------------------------------------

/// The base power of a card an effect moved to 7000 is 7000 (sim 29868): "2000 base power or less"
/// no longer takes it, and the printed power under it doesn't count.
#[test]
fn original_power_follows_a_base_set_by_an_effect() {
    let mut g = made().hand(P0, &["BASE7", "KO2ORIG"]).field(P0, &["C2"]).build();
    let c2 = uid(&g, P0, ZoneKind::Characters, "C2");
    play(&mut g, "BASE7");
    act(&mut g, Action::Pick(c2));
    assert_eq!(g.power(c2), 7000);
    play(&mut g, "KO2ORIG");
    assert!(!picks(&g).contains(&c2), "7000 base power");
}

/// `RequirePreviousTargets` on a card that picks itself is dead (sim 31959, OP10-026 Kin'emon's
/// shape): with nothing chosen before, the card still goes to the bottom of the deck.
#[test]
fn a_card_that_picks_itself_ignores_require_previous_targets() {
    let mut g = made().hand(P0, &["SELFREQ"]).build();
    play(&mut g, "SELFREQ");
    let card = g.zone(P0, ZoneKind::Deck).last().map(|&(u, _)| u).expect("a deck");
    assert!(g.zone(P0, ZoneKind::Characters).is_empty(), "it was placed at the bottom of the deck");
    assert!(g.card(card).owner == P0 && ids(&g, P0, ZoneKind::Deck).len() == 9);
}

/// OP07-015 Dragon's second step has nothing to name when the first one named nothing (sim 4286):
/// the chain stops with no DON!! given, and the question left is a Select with no card.
#[test]
fn a_second_step_that_needs_the_first_ones_card_gives_nothing_when_it_chose_none() {
    let mut g = base().don(P0, 8, 2, 0).hand(P0, &["OP07-015"]).field(P0, &[MARCO]).build();
    let marco = uid(&g, P0, ZoneKind::Characters, MARCO);
    play(&mut g, "OP07-015");
    press(&mut g, ButtonKind::SelectFriendlyTargets);
    assert!(picks(&g).is_empty(), "nothing was chosen before");
    while !done(&g) {
        let first = g.decision().options[0];
        act(&mut g, first);
    }
    assert_eq!(g.card(marco).don + g.card(leader(&g, P0)).don, 0, "no DON!! was given");
}

/// `data/card_text_1.46b.jsonl`, OP12-026 Kuina: "...Then, give up to 3 rested DON!! cards to your
/// [Roronoa Zoro] Leader." Three steps in a chain, each naming only what the one before chose: all
/// three go to the Leader, and a chain broken in the middle gives no more.
#[test]
fn card_op12_026_chains_three_rested_don_onto_the_leader() {
    let scene = || {
        base_for(real_db(), ["OP01-001", BUGGY], FILLER)
            .don(P0, 4, 6, 0)
            .field(P0, &["OP12-026"])
            .field(P1, &[DOMA])
            .build()
    };
    let mut g = scene();
    let (kuina, me, doma) = (uid(&g, P0, ZoneKind::Characters, "OP12-026"), leader(&g, P0), uid(&g, P1, ZoneKind::Characters, DOMA));
    act(&mut g, Action::Activate { card: kuina, choice: 0 });
    act(&mut g, Action::Pick(doma));
    for _ in 0..3 {
        assert_eq!(picks(&g), [me]);
        act(&mut g, Action::Pick(me));
    }
    assert_eq!(g.card(me).don, 3);
    let mut g = scene();
    act(&mut g, Action::Activate { card: kuina, choice: 0 });
    act(&mut g, Action::Pick(doma));
    act(&mut g, Action::Pick(me));
    press(&mut g, ButtonKind::SelectFriendlyTargets);
    assert!(picks(&g).is_empty() || picks(&g) == [me]);
    while !done(&g) {
        let first = g.decision().options[0];
        act(&mut g, first);
    }
    assert!(g.card(me).don <= 2, "a chain that stopped gives no more");
}

/// Never skip a question because of what a hidden card is: every [On Play] that reveals cards of
/// the hand is asked with a hand that has none of them, with Cancel as the only way, so the
/// opponent can't tell what the hand lacks.
#[test]
fn every_on_play_reveal_is_asked_when_the_hand_has_nothing_to_show() {
    for id in ["EB05-004", "OP12-009", "OP16-002", "OP16-007", "OP16-010", "OP16-011", "OP17-042", "OP17-111", "ST22-011", "ST30-004"] {
        let mut g = base().hand(P0, &[id, MR1]).build();
        play(&mut g, id);
        assert_eq!(g.decision().options, [cancel()], "{id}: asked, with Cancel as the only way");
        act(&mut g, cancel());
        assert!(done(&g), "{id}: Cancel ends it, nothing was shown");
        assert_eq!(opp_knows(&g, P1), 0, "{id}");
    }
}

/// OP12-003 Crocus's [On K.O.] in the opponent's turn: the question is asked of its owner with no
/// Event in the hand, and with two the opponent confirms before the owner plays the Character.
#[test]
fn card_op12_003_asks_in_the_opponents_turn_and_the_opponent_confirms() {
    let scene = |hand: &[&str]| {
        let mut g = base().turn(4, P1).rested_field(P0, &["OP12-003"]).hand(P0, hand).field(P1, &[COMPOTE]).build();
        let (crocus, attacker) = (uid(&g, P0, ZoneKind::Characters, "OP12-003"), ids(&g, P1, ZoneKind::Characters)[0]);
        act(&mut g, Action::Attack(attacker));
        act(&mut g, Action::Pick(crocus));
        press(&mut g, ButtonKind::NoBlocker);
        press(&mut g, ButtonKind::ResolveAttack);
        g
    };
    let mut g = scene(&[MR1]);
    assert_eq!(g.decision().actor, P0);
    assert_eq!(g.decision().options, [cancel()], "no Event in the hand: asked all the same");
    act(&mut g, cancel());
    let mut g = scene(&[EVENT_A, EVENT_B, "OP02-063"]);
    let (a, b) = (uid(&g, P0, ZoneKind::Hand, EVENT_A), uid(&g, P0, ZoneKind::Hand, EVENT_B));
    act(&mut g, Action::Pick(a));
    act(&mut g, Action::Pick(b));
    assert_eq!(g.decision().actor, P1, "the opponent confirms, in their own turn");
    assert_eq!(g.decision().options, [confirm_choice()]);
    act(&mut g, confirm_choice());
    assert_eq!(g.decision().actor, P0, "then the owner goes on");
}

/// `data/card_text_1.46b.jsonl`, OP06-074 Zephyr: "[On Play] DON!! -1: Negate the effect of up to 1 of
/// your opponent's Characters during this turn. Then, if that Character has 5000 power or less,
/// K.O. it." The third step keeps only the card the second one chose (`AutoAllMatchingTargets` with
/// `RequirePreviousTargets`, sim 4286): another small Character is left alone.
#[test]
fn card_op06_074_ko_only_the_character_it_negated_and_only_if_small() {
    let run = |pick: &str| {
        let mut g = base().hand(P0, &["OP06-074"]).field(P1, &[DOMA, MARCO, COMPOTE]).build();
        let target = uid(&g, P1, ZoneKind::Characters, pick);
        play(&mut g, "OP06-074");
        let spot = g
            .decision()
            .options
            .iter()
            .find_map(|a| match *a {
                Action::PickDon(s) => Some(s),
                _ => None,
            })
            .expect("a DON!! to return");
        act(&mut g, Action::PickDon(spot));
        act(&mut g, Action::Pick(target));
        (g.card(target).silenced, ids(&g, P1, ZoneKind::Characters).len(), ids(&g, P1, ZoneKind::Trash).contains(&target))
    };
    assert_eq!(run(MARCO), (false, 2, true), "5000 after the negation: K.O.'d (and the negation went with the card), Doma beside it stays");
    assert_eq!(run(COMPOTE), (true, 3, false), "9000: negated, not K.O.'d");
}

/// The data has one field for "until the end of your opponent's next turn" and for "... next End
/// Phase", so the cards that say "turn" are named (`GIFT_UNTIL_NEXT_TURN`). This compares the list
/// with the texts of every card that gives power, cost or [Blocker], or stops a rest, that way,
/// playable or not (wave 4 added the cost and the rest), so a card the list lacks, or one it names
/// by mistake, fails here.
#[test]
fn the_cards_that_say_next_turn_are_exactly_the_named_ones() {
    let db = optcg_cards::CardDb::load_old(
        &optcg_cards::repo_path("data/1.46b/cards.jsonl"),
        &optcg_cards::repo_path("data/card_text_1.46b.jsonl"),
        "",
    )
    .expect("the 1.46b cards and their text load");
    let (mut turn, mut phase) = (Vec::new(), 0);
    for i in 0..db.len() {
        let def = db.def(optcg_cards::CardIdx(u16::try_from(i).expect("few cards")));
        let gives = def.actions.iter().any(|a| a.steps.iter().any(|s| s.effect.buff_power_to_opp_end != 0 || s.effect.gain_blocker_to_opp_end || s.effect.change_cost_to_opp_end != 0 || s.effect.cant_rest));
        let Some(text) = def.text.as_ref().filter(|_| gives) else { continue };
        let said = format!("{} {}", text.effect, text.trigger);
        let says_turn = said.contains("until the end of your opponent's next turn");
        let says_phase = said.contains("until the end of your opponent's next End Phase");
        assert!(!(says_turn && says_phase), "{} says both", def.id);
        if says_turn {
            turn.push(def.id.clone());
        }
        phase += usize::from(says_phase);
    }
    turn.sort();
    turn.dedup();
    let mut named: Vec<String> = optcg_core::effects::GIFT_UNTIL_NEXT_TURN.iter().map(|s| (*s).to_owned()).collect();
    named.sort();
    assert_eq!(turn, named);
    assert!(phase > 15, "{phase} cards say End Phase");
}

/// Given in one's own turn, a gift of either wording lasts through the opponent's turn and is gone
/// in the next (OP16-009 Speed Jil says "next End Phase", OP09-013 Yasopp "next turn").
#[test]
fn a_gift_made_in_ones_own_turn_lasts_through_the_opponents_turn_whatever_it_says() {
    let mut g = base_for(optcg_cards::testing::set_db("1.46b"), [ROCKS, BUGGY], FILLER)
        .turn(5, P0)
        .hand(P0, &["OP16-009", CROCUS])
        .build();
    let (jil, crocus) = (uid(&g, P0, ZoneKind::Hand, "OP16-009"), uid(&g, P0, ZoneKind::Hand, CROCUS));
    act(&mut g, Action::Deploy(jil));
    act(&mut g, Action::Pick(crocus));
    assert_eq!(g.power(jil), 7000);
    end_turn(&mut g);
    assert_eq!((g.turn(), g.power(jil)), (6, 7000), "their turn");
    end_turn(&mut g);
    assert_eq!((g.turn(), g.power(jil)), (7, 5000), "gone in the next");
}
