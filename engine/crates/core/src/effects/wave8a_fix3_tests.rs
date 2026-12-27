//! Wave 8a fix round 3, part 2: the review of fix round 2 (`reports/wave8a-fix2-review.md`). Its probes are taken over,
//! renamed without `rv_`; the tests of items 1, 4 and 6 of `briefs/wave8a-fix3b.md`.

use optcg_cards::testing::{set_db, test_db};
use serde_json::json;

use crate::actions::{Action, ButtonKind};
use crate::events::Event;
use crate::ids::{Seat, Uid, ZoneKind};
use crate::state::Game;
use crate::testing::{Scenario, uid};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const ROCKS: &str = "OP17-039";
const KUZAN: &str = "OP16-063";

fn ids(g: &Game, seat: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone_uids(seat, z).to_vec()
}

fn has(g: &Game, kind: ButtonKind) -> bool {
    g.decision().options.iter().any(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind))
}

fn press(g: &mut Game, kind: ButtonKind) -> Vec<Event> {
    let a = g
        .decision()
        .options
        .iter()
        .copied()
        .find(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind))
        .unwrap_or_else(|| panic!("no {kind:?} in {:?} {:?}", g.decision().options, g.decision().labels));
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?}: {e}"))
}

fn go(g: &mut Game, a: Action) -> Vec<Event> {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?}: {e}"))
}

fn started(ev: &[Event], card: Uid) -> Option<usize> {
    ev.iter().position(|e| matches!(e, Event::EffectStarted { uid, .. } if *uid == card))
}

fn ended(ev: &[Event], card: Uid) -> Option<usize> {
    ev.iter().position(|e| matches!(e, Event::EffectEnded { uid } if *uid == card))
}

fn base(leaders: [&str; 2]) -> Scenario {
    let deck = [FILLER; 12];
    Scenario::new(set_db("1.46b"), leaders)
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

fn pick_order(g: &mut Game, card: Uid) -> Vec<Event> {
    let at = g.choice_list().iter().position(|&i| g.effects.pending[i].source == card).expect("listed");
    go(g, Action::Pick(crate::effects::ORDER_BASE + at as Uid))
}

/// The lines of the 1.46b data for `wanted`, plus made-up cards.
fn db_with(wanted: &[&str], made_up: &[(&str, serde_json::Value)]) -> std::sync::Arc<optcg_cards::CardDb> {
    let file = std::fs::read_to_string(optcg_cards::repo_path("data/1.46b/cards.jsonl")).expect("the card data");
    let mut lines = String::new();
    for line in file.lines() {
        if line.split_once('\t').is_some_and(|(id, _)| wanted.contains(&id)) {
            lines.push_str(line);
            lines.push('\n');
        }
    }
    for (id, def) in made_up {
        lines.push_str(&format!("{id}\t{}\n", json!({ "cardDefinition": def })));
    }
    test_db(&lines)
}

fn don_minus_step() -> serde_json::Value {
    json!({ "details": { "Required": true, "FullTargetsRequired": [0] },
        "target": [{ "AttachedDon": true, "DonAreaCard": true, "FriendlyOnly": true }], "effect": { "DonMinus": 1 } })
}

// ---- Items 1, 4 and 6 ----------------------------------------------------------------------------

/// A made-up [Activate: Main] "use this?", then a required "DON!! -1", then draw 1, with no DON!! on the field. Its
/// first step runs, so only the price check of `can_use_action` keeps it off the options: the guard the brief asks
/// for ([Activate: Main] keeps the full check), which `an_unpayable_activate_main_is_not_offered` doesn't make.
#[test]
fn activate_main_whose_price_is_its_second_step_is_not_offered() {
    let act = json!({ "cardType": 1, "characterName": "Late Price", "cardCost": 1, "cardPower": 1000, "actionV3s": [
        { "proc": { "ActivateMain": true, "OncePerTurn": true },
          "steps": [{ "details": { "ConfirmAction": true }, "target": [], "effect": {} }, don_minus_step(),
                    { "details": {}, "target": [], "effect": { "DrawCards": 1 } }] }
    ] });
    let db = db_with(&[ROCKS, FILLER], &[("LATE1", act)]);
    let deck = [FILLER; 8];
    let g = Scenario::new(db, [ROCKS, ROCKS])
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[FILLER])
        .life(P1, &[FILLER])
        .don(P0, 0, 0, 10)
        .don(P1, 10, 0, 0)
        .field(P0, &["LATE1"])
        .build();
    let late = uid(&g, P0, ZoneKind::Characters, "LATE1");
    assert!(
        !g.decision().options.iter().any(|a| matches!(a, Action::Activate { card, .. } if *card == late)),
        "offered with its price unpaid: {:?}",
        g.decision().labels
    );
}

/// The battle path's log: before ruling 14, OP17-076's [Trigger] used with no DON!! on the field reached its "DON!! -1"
/// and said "its price can't be paid, so nothing happens" (`Event::PriceUnpaid`, an Event's card). Does it still?
#[test]
fn event_trigger_with_an_unpaid_price_says_so() {
    let mut g = base([ROCKS, ROCKS]).field(P0, &["EB01-041"]).life(P1, &["OP17-076", FILLER]).don(P1, 0, 0, 10).build();
    let crocus = uid(&g, P0, ZoneKind::Characters, "EB01-041");
    let card = ids(&g, P1, ZoneKind::Life)[0];
    let them = ids(&g, P1, ZoneKind::Leader)[0];
    go(&mut g, Action::Attack(crocus));
    go(&mut g, Action::Pick(them));
    if has(&g, ButtonKind::NoBlocker) {
        press(&mut g, ButtonKind::NoBlocker);
    }
    press(&mut g, ButtonKind::ResolveAttack);
    let ev = press(&mut g, ButtonKind::Trigger);
    assert!(ev.iter().any(|e| matches!(e, Event::PriceUnpaid { uid } if *uid == card)), "{ev:?}");
}

/// A made-up [On Play] that K.O.s twice in two steps, then draws 1, waits with Kuzan's [On Play]. Each K.O. meets the
/// K.O.'d card's own replacement (OP14-092 Mr.3, OP12-053 Borsalino), which P1 declines. By CR 8-6-1-1 and 8-1-3-4 the
/// first effect resolves in full, its replacements included, before Kuzan's starts. Its second step-aside comes after it
/// resumed once: the C1 fix renumbers this second replacement from the effect's own number too.
#[test]
fn second_replacement_after_a_resume_keeps_the_effect_ahead() {
    let ko = |cost: u8| json!({ "details": { "NoCancel": true },
        "target": [{ "TargetCount": 1, "DeployedCharacter": true, "EnemyOnly": true, "CostOrLess": cost }],
        "effect": { "KOCard": true } });
    let ko2 = json!({ "cardType": 1, "characterName": "Two Strikes", "cardCost": 1, "cardPower": 1000, "actionV3s": [
        { "proc": { "OnPlay": true }, "steps": [ko(9), ko(9), { "details": {}, "target": [], "effect": { "DrawCards": 1 } }] }
    ] });
    let db = db_with(&[ROCKS, FILLER, KUZAN, "OP14-092", "OP12-053"], &[("KO2", ko2)]);
    let deck = [FILLER; 12];
    let mut g = Scenario::new(db, [ROCKS, ROCKS])
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .field(P0, &["KO2", KUZAN])
        .field(P1, &["OP14-092", "OP12-053"])
        .trash(P1, &[FILLER, FILLER, FILLER])
        .hand(P1, &[FILLER, FILLER])
        .build();
    let ko2 = uid(&g, P0, ZoneKind::Characters, "KO2");
    let kuzan = uid(&g, P0, ZoneKind::Characters, KUZAN);
    let targets = [uid(&g, P1, ZoneKind::Characters, "OP14-092"), uid(&g, P1, ZoneKind::Characters, "OP12-053")];
    g.queue_on_play(ko2);
    g.queue_on_play(kuzan);
    let mut all = Vec::new();
    g.run_effects(&mut all);
    g.decision = g.decide();
    all.extend(pick_order(&mut g, ko2));
    let mut cancels = 0;
    let mut highest = 0u32;
    for _ in 0..40 {
        highest = highest.max(g.effects.pending.iter().map(|p| p.stack).max().unwrap_or(0));
        let d = g.decision().clone();
        if d.options.contains(&Action::EndTurn) && g.effects.active.is_none() && g.effects.pending.is_empty() {
            break;
        }
        let order = d.options.iter().copied().find(|a| matches!(a, Action::Pick(p) if *p >= crate::effects::ORDER_BASE));
        let a = if d.actor == P1 && has(&g, ButtonKind::Cancel) {
            cancels += 1;
            Action::Button { kind: ButtonKind::Cancel, choice: -1 }
        } else if let Some(p) = order.filter(|_| d.actor == P1) {
            p
        } else if let Some(&t) = targets.iter().find(|t| d.options.contains(&Action::Pick(**t))) {
            Action::Pick(t)
        } else {
            d.options[0]
        };
        all.extend(go(&mut g, a));
    }
    assert_eq!(cancels, 2, "both replacements asked: {all:?}");
    assert!(targets.iter().all(|t| ids(&g, P1, ZoneKind::Trash).contains(t)), "both K.O.'d: {all:?}");
    let (e, s) = (ended(&all, ko2), started(&all, kuzan));
    assert!(e.is_some() && s.is_some() && e < s, "the effect ended {e:?}, Kuzan's started {s:?}: {all:?}");
    assert!(highest < 1_000_000, "a stack number wrapped: {highest}");
}

/// Item 1: a replacement's offer keeps its price check (`offer_save`, `can_use_action`). A made-up "If you would take damage,
/// you may rest this Character: draw 1 card instead", its price behind a "use this?" step, so that its first step runs
/// (`can_carry_out` reads only that one) and only the full price check sees that the card can't be rested (CR 8-3-1-3).
/// It is asked while the card can be rested; once it can't, it isn't offered at all (no question, and nothing for
/// `start_effect` to drop, which would say "its price can't be paid"), and P1's EB03-055 deals the damage at once.
#[test]
fn a_replacement_whose_price_cant_be_paid_is_not_offered() {
    let guarded = |cant_rest: bool| {
        let saver = json!({ "cardType": 1, "characterName": "Priced Guard", "cardCost": 1, "cardPower": 1000, "actionV3s": [
            { "proc": { "PreTakeDamage": true }, "steps": [
                { "details": { "Required": true, "ConfirmAction": true }, "target": [], "effect": {} },
                { "details": {}, "target": [], "effect": { "RestSelf": true } },
                { "details": {}, "target": [], "effect": { "DrawCards": 1, "EndCombat": true } }
            ] }
        ] });
        let db = db_with(&[ROCKS, FILLER, "EB03-055"], &[("GUARD", saver)]);
        let deck = [FILLER; 8];
        let mut g = Scenario::new(db, [ROCKS, ROCKS])
            .turn(3, P0)
            .deck(P0, &deck)
            .deck(P1, &deck)
            .life(P0, &[FILLER, FILLER])
            .life(P1, &[FILLER])
            .don(P0, 10, 0, 0)
            .don(P1, 10, 0, 0)
            .field(P0, &["GUARD"])
            .field(P1, &["EB03-055"])
            .build();
        let guard = uid(&g, P0, ZoneKind::Characters, "GUARD");
        g.card_mut(guard).cant_rest = cant_rest;
        let robin = uid(&g, P1, ZoneKind::Characters, "EB03-055");
        g.queue_effect(robin, 1, P1);
        let mut ev = Vec::new();
        g.run_effects(&mut ev);
        g.decision = g.decide();
        let ev = press(&mut g, ButtonKind::UseV3OnPlay);
        (g, ev)
    };
    let (g, _) = guarded(false);
    assert!(g.decision().actor == P0 && has(&g, ButtonKind::Cancel), "it can be paid: asked: {:?}", g.decision().labels);
    let (g, ev) = guarded(true);
    assert_eq!(ids(&g, P0, ZoneKind::Life).len(), 1, "the damage is dealt: {:?}", g.decision().labels);
    assert!(g.effects.saves.is_empty() && g.effects.pending.is_empty(), "nothing waits");
    assert!(!ev.iter().any(|e| matches!(e, Event::PriceUnpaid { .. })), "never offered: {ev:?}");
}

/// Item 4, the effect-damage chance: a card used from the hand whose [Trigger] can't be paid says so, after the reveal (the
/// line names the card only once both seats have seen it). A made-up [Trigger] "DON!! -1: draw 1" with no DON!! on the
/// owner's field.
#[test]
fn a_trigger_used_from_the_hand_with_an_unpaid_price_says_so() {
    let trig = json!({ "cardType": 1, "characterName": "Priced Trigger", "cardCost": 1, "cardPower": 1000, "actionV3s": [
        { "proc": { "Trigger": true }, "steps": [don_minus_step(), { "details": {}, "target": [], "effect": { "DrawCards": 1 } }] }
    ] });
    let db = db_with(&[ROCKS, FILLER, "EB03-055"], &[("PTRIG", trig)]);
    let deck = [FILLER; 8];
    let mut g = Scenario::new(db, [ROCKS, ROCKS])
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &["PTRIG", FILLER])
        .life(P1, &[FILLER])
        .don(P0, 0, 0, 10)
        .don(P1, 10, 0, 0)
        .field(P1, &["EB03-055"])
        .build();
    let robin = uid(&g, P1, ZoneKind::Characters, "EB03-055");
    g.queue_effect(robin, 1, P1);
    let mut ev = Vec::new();
    g.run_effects(&mut ev);
    g.decision = g.decide();
    press(&mut g, ButtonKind::UseV3OnPlay);
    let card = g.trigger_chance().expect("asked");
    let ev = press(&mut g, ButtonKind::TriggerOutOfOrder);
    let shown = ev.iter().position(|e| matches!(e, Event::Revealed { uid } if *uid == card)).expect("revealed");
    let said = ev.iter().position(|e| matches!(e, Event::PriceUnpaid { uid } if *uid == card)).unwrap_or_else(|| panic!("{ev:?}"));
    assert!(shown < said, "{ev:?}");
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&card), "trashed");
}
