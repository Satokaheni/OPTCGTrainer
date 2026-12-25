//! Wave 7, fix round 1: required test 19 with real cards (taken over from the review's probes), test 12's Nola part,
//! test 17 after a "no", and the words of TrashOppLife's log.
use optcg_cards::testing::set_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::events::Event;
use optcg_core::keywords::has_blocker;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const ROCKS: &str = "OP17-039";
const REIJU: &str = "OP06-042";
const COSETTE: &str = "OP06-072";

fn base(leaders: [&str; 2], don0: u8, don1: u8) -> Scenario {
    Scenario::new(set_db("1.46b"), leaders)
        .turn(3, P0)
        .deck(P0, &[FILLER; 12])
        .deck(P1, &[FILLER; 12])
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, don0, 0, 10 - don0)
        .don(P1, don1, 0, 10 - don1)
}

fn act(g: &mut Game, a: Action) -> Vec<Event> {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}"))
}

fn at_block_step(g: &Game) -> bool {
    g.decision().options.contains(&Action::Button { kind: ButtonKind::NoBlocker, choice: -1 })
}

/// Answers every question until the Block Step: `pay` takes a DON!! (or says yes), else the way out; picks nothing.
fn to_block_step(g: &mut Game, pay: bool, log: &mut Vec<String>) {
    for _ in 0..20 {
        if at_block_step(g) {
            return;
        }
        let o = g.decision().options.clone();
        log.push(format!("{:?}: {o:?}", g.decision().actor));
        let pick = if pay {
            o.iter().copied().find(|a| matches!(a, Action::PickDon(_)))
                .or_else(|| o.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay, .. })))
        } else {
            o.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::Cancel, .. }))
        };
        let a = pick
            .or_else(|| o.iter().copied().find(|a| matches!(a, Action::Button { .. })))
            .unwrap_or(o[0]);
        act(g, a);
    }
    panic!("no Block Step: {log:#?}");
}

fn blockers(g: &Game) -> Vec<Uid> {
    g.decision().options.iter().filter_map(|a| if let Action::Pick(u) = *a { Some(u) } else { None }).collect()
}

/// Required test 19 with real cards. OP17-058 Kaido (Leader): "[When Attacking]/[On Your Opponent's Attack] [Once Per
/// Turn] DON!! −1: Give up to 1 of your opponent's Characters −2000 power during this turn." Kaido attacks with 7 DON!!
/// on his side against 5: Cosette has [Blocker] at the declaration (2 less). Paying DON!! −1 in the Attack Step leaves
/// 6 against 5: at the Block Step she has none (the official answer on OP06-072).
#[test]
fn test19_kaidos_don_minus_in_the_attack_step_takes_cosettes_blocker() {
    for pay in [false, true] {
        let mut g = base(["OP17-058", REIJU], 7, 5).field(P1, &[COSETTE]).build();
        let cosette = uid(&g, P1, ZoneKind::Characters, COSETTE);
        assert!(has_blocker(&g, cosette), "at the declaration: 5 against 7");
        let (kaido, them) = (uid(&g, P0, ZoneKind::Leader, "OP17-058"), uid(&g, P1, ZoneKind::Leader, REIJU));
        act(&mut g, Action::Attack(kaido));
        act(&mut g, Action::Pick(them));
        let mut log = Vec::new();
        to_block_step(&mut g, pay, &mut log);
        let don = g.don_on_field(P0);
        println!("test19 Kaido pay={pay}: P0 DON!! on the field {don}, Cosette offered {}; {log:?}", blockers(&g).contains(&cosette));
        assert_eq!(blockers(&g).contains(&cosette), !pay, "pay={pay}");
    }
}

/// Required test 19, the other way: EB01-037 Mr. 9 "[On Your Opponent's Attack] [Once Per Turn] DON!! −1: K.O. up to 1 of
/// your opponent's Characters with a cost of 2 or less." Cosette's owner has 6 against 7 (1 less: no [Blocker]) when the
/// attack is declared and pays DON!! −1 before the Block Step: 5 against 7, so Cosette blocks.
#[test]
fn test19_mr9s_don_minus_on_the_opponents_attack_gives_cosette_blocker() {
    for pay in [false, true] {
        let mut g = base([ROCKS, REIJU], 7, 6).field(P1, &[COSETTE, "EB01-037"]).build();
        let cosette = uid(&g, P1, ZoneKind::Characters, COSETTE);
        assert!(!has_blocker(&g, cosette), "at the declaration: 6 against 7");
        let (rocks, them) = (uid(&g, P0, ZoneKind::Leader, ROCKS), uid(&g, P1, ZoneKind::Leader, REIJU));
        act(&mut g, Action::Attack(rocks));
        act(&mut g, Action::Pick(them));
        let mut log = Vec::new();
        to_block_step(&mut g, pay, &mut log);
        println!("test19 Mr. 9 pay={pay}: P1 DON!! {} Cosette offered {}; {log:?}", g.don_on_field(P1), blockers(&g).contains(&cosette));
        assert_eq!(blockers(&g).contains(&cosette), pay, "pay={pay}");
    }
}

/// OP05-069 Law at the exact border: "[When Attacking] If your opponent has more DON!! cards on their field than you":
/// 6 against 7 starts it, 7 against 7 doesn't.
#[test]
fn law_at_the_exact_border() {
    for (own, theirs, starts) in [(6u8, 7u8, true), (7, 7, false)] {
        let mut g = base([ROCKS, ROCKS], own, theirs).field(P0, &["OP05-069"]).deck(P0, &["OP05-069"; 12]).build();
        let (law, them) = (uid(&g, P0, ZoneKind::Characters, "OP05-069"), uid(&g, P1, ZoneKind::Leader, ROCKS));
        act(&mut g, Action::Attack(law));
        let ev = act(&mut g, Action::Pick(them));
        let started = ev.iter().any(|e| matches!(e, Event::EffectStarted { uid, .. } if *uid == law)) || !g.shown().is_empty() || !at_block_step(&g);
        assert_eq!(started, starts, "{own} against {theirs}: {:?}", g.decision().options);
    }
}

fn mixed_db(ids: &[&str], extra: &[(&str, serde_json::Value)]) -> std::sync::Arc<optcg_cards::CardDb> {
    let file = std::fs::read_to_string(optcg_cards::repo_path("data/1.46b/cards.jsonl")).expect("the card data");
    let mut lines = String::new();
    for line in file.lines() {
        if let Some((id, _)) = line.split_once('\t')
            && ids.contains(&id)
        {
            lines.push_str(line);
            lines.push('\n');
        }
    }
    for (id, def) in extra {
        lines.push_str(&format!("{id}\t{}\n", serde_json::json!({ "cardDefinition": def })));
    }
    optcg_cards::testing::test_db(&lines)
}

fn vanilla(name: &str, power: i32) -> serde_json::Value {
    serde_json::json!({ "cardType": 1, "characterName": name, "cardCost": 1, "cardPower": power })
}

/// Required test 12's Nola part: OP15-114 Wyper gives all of the opponent's Characters -2000 and K.O.s all at 0 or less;
/// OP15-069 Nola ("If your Character with 7000 base power or less would be removed from the field by your opponent's
/// effect, you may return 1 DON!! card from your field to your DON!! deck instead") stands beside them with `dons` DON!!.
/// As for ST29-008 Nami (required test 16: "asked once, one flip"), one answer covers every Character the one effect
/// K.O.s together: with a DON!! all three at 0 or less (Nola herself among them) are saved for one DON!!, without one all go.
#[test]
fn test12_wyper_with_nola_beside_them() {
    let db = mixed_db(&[ROCKS, FILLER, "OP15-114", "OP15-069"], &[("V1000", vanilla("One Thousand", 1000)), ("V2000", vanilla("Two Thousand", 2000))]);
    for dons in [0u8, 1, 2, 3] {
        let mut g = Scenario::new(db.clone(), [ROCKS, ROCKS]).turn(3, P0).deck(P0, &[FILLER; 12]).deck(P1, &[FILLER; 12])
            .life(P0, &[FILLER, FILLER]).life(P1, &[FILLER, FILLER]).don(P0, 10, 0, 0).don(P1, dons, 0, 10 - dons)
            .hand(P0, &["OP15-114"]).field(P1, &["OP15-069", "V1000", "V2000", FILLER]).build();
        let wyper = uid(&g, P0, ZoneKind::Hand, "OP15-114");
        let three: Vec<Uid> = ["OP15-069", "V1000", "V2000"].iter().map(|id| uid(&g, P1, ZoneKind::Characters, id)).collect();
        act(&mut g, Action::Deploy(wyper));
        let mut log = Vec::new();
        for _ in 0..30 {
            let o = g.decision().options.clone();
            if o.contains(&Action::EndTurn) && g.decision().actor == P0 && g.effect().is_none() {
                break;
            }
            log.push(format!("{:?}: {o:?}", g.decision().actor));
            let a = o.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay, .. }))
                .or_else(|| o.iter().copied().find(|a| matches!(a, Action::PickDon(_))))
                .or_else(|| o.iter().copied().find(|a| matches!(a, Action::Pick(_))))
                .unwrap_or(o[0]);
            act(&mut g, a);
        }
        let kept = three.iter().filter(|&&u| g.zone(P1, ZoneKind::Characters).iter().any(|&(x, _)| x == u)).count();
        println!("test12 Nola with {dons} DON!!: kept {kept} of 3, DON!! left {}; {log:?}", g.don_on_field(P1));
        assert_eq!((kept, g.don_on_field(P1)), (if dons > 0 { 3 } else { 0 }, dons.saturating_sub(1)), "{dons} DON!!: {log:#?}");
    }
}

/// Test 17 after the answer: OP08-106 Nami played with a [Trigger] card in the hand or without one, the owner says no.
/// The opponent's view and the words of the log are the same in both games, at the question and after the answer.
#[test]
fn test17_op08_106_the_same_after_a_no() {
    let mut seen = Vec::new();
    for (hand, deck) in [(["OP08-106", "OP08-106"], vec![FILLER; 12]), (["OP08-106", FILLER], [vec![FILLER; 11], vec!["OP08-106"]].concat())] {
        let mut g = base([ROCKS, ROCKS], 10, 10).deck(P0, &deck).hand(P0, &hand).field(P1, &[FILLER]).build();
        let nami = uid(&g, P0, ZoneKind::Hand, "OP08-106");
        let ev = act(&mut g, Action::Deploy(nami));
        let mut words: Vec<String> = ev.iter().map(|e| e.describe(&g, P1)).collect();
        let at_question = (g.view(P1), g.decision().actor);
        let options = g.decision().options.clone();
        let no = options.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::Cancel, .. })).unwrap_or_else(|| panic!("{options:?}"));
        let ev = act(&mut g, no);
        words.extend(ev.iter().map(|e| e.describe(&g, P1)));
        println!("test17 {hand:?}: options {options:?} words {words:?}");
        seen.push((at_question, g.view(P1), words));
    }
    assert_eq!(seen[0], seen[1]);
}

/// The log line of TrashOppLife, for both seats: ST04-001 Kaido trashes the top card of the opponent's Life.
#[test]
fn trash_opp_life_log_words() {
    let mut g = base(["ST04-001", ROCKS], 10, 10).build();
    let lead = uid(&g, P0, ZoneKind::Leader, "ST04-001");
    act(&mut g, Action::Activate { card: lead, choice: 0 });
    while let Some(a) = g.decision().options.iter().copied().find(|a| matches!(a, Action::PickDon(_))) {
        act(&mut g, a);
    }
    let ev = act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: 1 });
    let said = |s: Seat| ev.iter().map(|e| e.describe(&g, s)).collect::<Vec<_>>();
    assert!(said(P0).iter().any(|l| l == "Kaido's effect trashed the top card of your opponent's Life cards."), "{:?}", said(P0));
    assert!(said(P1).iter().any(|l| l == "Kaido's effect trashed the top card of your Life cards."), "{:?}", said(P1));
}
