//! Wave 8a fix round 4 (review of fix round 3, C1): the bot's order line names no [Trigger] card of its hand that Zach
//! doesn't know, in Zach's log or in the saved file, whichever seat Zach has. The review's probes, taken over without
//! `rv_`.
use optcg_cards::testing::{set_db, test_db};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Action, ButtonKind, Game, Seat, ZoneKind};
use optcg_play::session::Session;
use serde_json::json;

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const F: &str = "OP02-060";
const TEACH: &str = "OP16-119";
const GLORIOSA: &str = "EB05-052";
const ROCKS: &str = "OP17-039";
const ORDER_LINE: &str = "Bot: Resolve the [Trigger] question of a card in its hand first";

/// The real cards the tests use, and a made-up "deal 1 damage twice" [On Play].
fn db() -> std::sync::Arc<optcg_cards::CardDb> {
    let step = |effect: serde_json::Value| json!({ "details": {}, "target": [], "effect": effect });
    let deal2 = json!({ "cardType": 1, "characterName": "Deal Twice", "cardCost": 1, "cardPower": 1000, "actionV3s": [
        { "proc": { "OnPlay": true }, "steps": [step(json!({ "DealDamage": true })), step(json!({ "DealDamage": true }))] }] });
    let file = std::fs::read_to_string(optcg_cards::repo_path("data/1.46b/cards.jsonl")).expect("the card data");
    let mut lines = String::new();
    for line in file.lines() {
        if line.split_once('\t').is_some_and(|(id, _)| [ROCKS, F, TEACH, GLORIOSA].contains(&id)) {
            lines.push_str(line);
            lines.push('\n');
        }
    }
    lines.push_str(&format!("DEAL2\t{}\n", json!({ "cardDefinition": deal2 })));
    test_db(&lines)
}

fn order(g: &Game) -> Vec<Action> {
    g.decision().options.iter().copied().filter(|a| matches!(a, Action::Pick(p) if *p >= optcg_core::effects::ORDER_BASE)).collect()
}

/// Zach's log and the saved file name none of `hidden`.
fn names_none(s: &Session, hidden: &[&str]) {
    let log: Vec<String> = s.log().iter().map(|l| l.text.clone()).collect();
    assert!(!log.iter().any(|l| hidden.iter().any(|h| l.contains(h))), "Zach's log names the bot's hidden card: {log:?}");
    let saved = serde_json::to_string(s.playtest()).expect("the file");
    assert!(!hidden.iter().any(|h| saved.contains(h)), "the saved file names the bot's hidden card");
}

/// Zach (`me`) plays a made-up "deal 1 damage twice" in his turn: the bot's Teach and Gloriosa go to its hand, and the bot
/// orders its two questions. Its line names neither; the line keeps the name of the card it picked, unshown and unsaved.
#[test]
fn bot_orders_its_two_questions() {
    for me in [P0, P1] {
        let bot = me.other();
        let mut g = Scenario::new(db(), [ROCKS, ROCKS])
            .turn(4, me)
            .deck(P0, &[F; 10])
            .deck(P1, &[F; 10])
            .life(me, &[F; 3])
            .life(bot, &[TEACH, GLORIOSA, F])
            .don(P0, 10, 0, 0)
            .don(P1, 10, 0, 0)
            .hand(me, &["DEAL2"])
            .build();
        let deal = uid(&g, me, ZoneKind::Hand, "DEAL2");
        g.apply(&Action::Deploy(deal)).expect("played");
        let two = order(&g);
        assert_eq!((g.decision().actor, two.len()), (bot, 2), "{:?}", g.decision().labels);
        let mut s = Session::around(g, me);
        assert!(s.bot_plays(two[0]), "the order");
        let last = s.log().iter().rev().find(|l| l.text.starts_with("Bot: ")).expect("the bot's line");
        assert_eq!(last.text, ORDER_LINE, "{me:?}");
        assert!(last.hidden.as_deref().is_some_and(|h| h.contains("Teach") || h.contains("Gloriosa")), "{:?}", last.hidden);
        assert!(s.bot_plays(Action::Button { kind: ButtonKind::NoTriggerOutOfOrder, choice: -1 }), "keep");
        let next = order(s.game());
        if let Some(&o) = next.first() {
            assert!(s.bot_plays(o), "the second");
        }
        names_none(&s, &["Teach", "Gloriosa"]);
    }
}

/// Built cards only: in the bot's turn its OP08-119 Kaido & Linlin attacks and K.O.s all other Characters, Zach's two
/// EB03-055 among them; each [On K.O.] puts one of the bot's Teach in its hand. The first question waits behind the
/// second Robin; once Zach's effect ended with more waiting the step is the Block Step's `BeforeBlocker`, where even the
/// turn player clicks a lone waiting effect. Zach's log names no Teach, from either seat.
#[test]
fn bot_question_after_kaido_and_linlin() {
    for me in [P0, P1] {
        let bot = me.other();
        let g = Scenario::new(set_db("1.46b"), [ROCKS, ROCKS])
            .turn(4, bot)
            .deck(P0, &[F; 10])
            .deck(P1, &[F; 10])
            .life(me, &[F; 3])
            .life(bot, &[TEACH, TEACH, F])
            .don(P0, 10, 0, 0)
            .don(P1, 10, 0, 0)
            .field(me, &["EB03-055", "EB03-055"])
            .field(bot, &["OP08-119"])
            .build();
        let kaido = uid(&g, bot, ZoneKind::Characters, "OP08-119");
        let them = g.zone(me, ZoneKind::Leader)[0].0;
        let mut s = Session::around(g, me);
        let mut orders = 0;
        for _ in 0..40 {
            let g = s.game();
            if g.outcome().is_some() || g.turn_player() != bot {
                break;
            }
            let d = g.decision().clone();
            if d.actor == me {
                let options = s.options();
                let pick = options
                    .iter()
                    .position(|o| matches!(o.action, Action::Button { kind: ButtonKind::UseV3OnPlay | ButtonKind::NoBlocker, .. }))
                    .or_else(|| options.iter().position(|o| matches!(o.action, Action::Pick(_))))
                    .unwrap_or(0);
                let serial = s.serial();
                s.choose(serial, pick).expect("Zach's pick");
                continue;
            }
            let a = if d.options.contains(&Action::Attack(kaido)) {
                Action::Attack(kaido)
            } else if d.options.contains(&Action::Pick(them)) {
                Action::Pick(them)
            } else if let Some(&p) = d.options.iter().find(|a| matches!(a, Action::Button { kind: ButtonKind::NoTriggerOutOfOrder, .. })) {
                p
            } else if let Some(&p) = d.options.iter().find(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay, .. })) {
                p
            } else if let Some(&p) = d.options.iter().find(|a| matches!(a, Action::PickDon(_))) {
                p
            } else if let Some(&p) = order(g).first() {
                orders += usize::from(g.trigger_chance().is_none());
                p
            } else if d.options.contains(&Action::EndTurn) {
                break;
            } else {
                d.options[0]
            };
            assert!(s.bot_plays(a), "the bot plays {a:?}");
        }
        let log: Vec<String> = s.log().iter().map(|l| l.text.clone()).collect();
        assert!(orders > 0, "{me:?}: the bot clicked an order: {log:?}");
        assert_eq!(log.iter().filter(|l| *l == "Bot: Keep the card in its hand").count(), 2, "{me:?}: both questions came: {log:?}");
        assert!(log.iter().any(|l| l == ORDER_LINE), "{me:?}: {log:?}");
        names_none(&s, &["Teach"]);
    }
}
