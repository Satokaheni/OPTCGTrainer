//! The question the board doesn't ask again (ruling R73): an effect the game raised that Zach
//! already used this turn, when using it again would change nothing but the cost. The cards are
//! Yamato (EB05-046, "[On Your Opponent's Attack] You may trash 1 card from your hand: If you have
//! 10 or more cards in your trash, your Leader's base power becomes 7000 during this turn."),
//! Teach's Leader ability, and invented cards for the readings no card shows alone.

mod common;

use std::sync::{Arc, OnceLock};

use optcg_cards::testing::test_db;
use optcg_cards::{CardDb, repo_path};
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::effects::ORDER_BASE;
use optcg_core::rng::Rng;
use optcg_core::testing::Scenario;
use optcg_core::{Seat, Uid, ZoneKind};
use optcg_play::decks::DeckFile;
use optcg_play::playtest::Playtest;
use optcg_play::replay::Replay;
use optcg_play::session::{AtOnce, First, GameSetup, Session, Waiting};
use serde_json::{Value, json};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
/// Marshall D. Teach, a Blackbeard leader: 5000 power, and an [Activate: Main] that trashes a card.
const TEACH: &str = "OP09-081";
const ROCKS: &str = "OP17-039";
/// Mohji, a vanilla cost-1 Character, and Vergo, a vanilla 7000 power Character.
const FILLER: &str = "OP02-060";
const VERGO: &str = "OP01-065";
const YAMATO: &str = "EB05-046";
/// "+1000 power for every 4 cards in your trash" under a {Blackbeard Pirates} Leader.
const BURGESS: &str = "OP09-086";
const SKIP: &str = "Yamato's effect wasn't used again: it would change nothing.";

fn button(kind: ButtonKind) -> Action {
    Action::Button { kind, choice: -1 }
}

/// An invented Character of cost 1 and 6000 power with the one action given.
fn invented(id: &str, action: Value) -> String {
    let def = json!({ "cardType": 1, "characterName": id, "cardCost": 1, "cardPower": 6000,
        "actionV3s": [action] });
    format!("{id}\t{}\n", json!({ "cardDefinition": def }))
}

fn step(details: Value, target: Value, effect: Value) -> Value {
    json!({ "details": details, "target": target, "effect": effect })
}

/// "You may trash 1 card from your hand:", the cost both Yamato and the invented cards pay.
fn trash_a_card() -> Value {
    step(
        json!({ "Required": true, "FullTargetsRequired": [0] }),
        json!([{ "TargetCount": 1, "HandCard": true, "FriendlyOnly": true }]),
        json!({ "TrashCard": true }),
    )
}

fn on_opponent_attack(steps: Vec<Value>) -> Value {
    json!({ "proc": { "OnOpponentAttack": true }, "steps": steps })
}

/// The real cards and the invented ones every test draws from.
fn db() -> Arc<CardDb> {
    static DB: OnceLock<Arc<CardDb>> = OnceLock::new();
    DB.get_or_init(|| {
        let ids = [TEACH, ROCKS, FILLER, VERGO, YAMATO, BURGESS];
        let dump = std::fs::read_to_string(repo_path("data/cards_dump.jsonl")).expect("the dump");
        let mut lines: String = dump
            .lines()
            .map(|l| l.trim_start_matches('\u{feff}'))
            .filter(|l| l.split_once('\t').is_some_and(|(id, _)| ids.contains(&id)))
            .map(|l| format!("{l}\n"))
            .collect();
        // An effect that does its work again at each attack: +2000 power for the battle.
        lines.push_str(&invented(
            "BUFFER",
            on_opponent_attack(vec![
                trash_a_card(),
                step(
                    json!({}),
                    json!([{ "AutoAllMatchingTargets": true, "Leader": true, "FriendlyOnly": true }]),
                    json!({ "BuffCombatPower": 2000 }),
                ),
            ]),
        ));
        // A cost, then a choice of two Characters that does nothing: many answers, none matters.
        lines.push_str(&invented(
            "WIDE",
            on_opponent_attack(vec![
                trash_a_card(),
                step(
                    json!({}),
                    json!([{ "TargetCount": 2, "DeployedCharacter": true, "FriendlyOnly": true }]),
                    json!({}),
                ),
            ]),
        ));
        // Yamato's second step behind other prices, and Yamato's two steps in other places.
        let base_7000 = || {
            step(
                json!({ "TrashXOrMore": 10 }),
                json!([{ "AutoAllMatchingTargets": true, "Leader": true, "FriendlyOnly": true }]),
                json!({ "SetBasePower": 7000 }),
            )
        };
        let yamato = || vec![trash_a_card(), base_7000()];
        lines.push_str(&invented("TRIG", json!({ "proc": { "Trigger": true }, "steps": yamato() })));
        lines.push_str(&invented("ONPLAY", json!({ "proc": { "OnPlay": true }, "steps": yamato() })));
        lines.push_str(&invented(
            "OPT",
            json!({ "proc": { "OnOpponentAttack": true, "OncePerTurn": true }, "steps": yamato() }),
        ));
        let price = |details: Value, target: Value, effect: Value| {
            on_opponent_attack(vec![step(details, target, effect), base_7000()])
        };
        // Prices: a Character back to the hand, a DON!! rested, the card itself rested.
        lines.push_str(&invented(
            "BOUNCE",
            price(
                json!({ "Required": true, "FullTargetsRequired": [0] }),
                json!([{ "TargetCount": 1, "DeployedCharacter": true, "FriendlyOnly": true }]),
                json!({ "SendToHand": true }),
            ),
        ));
        lines.push_str(&invented(
            "RESTDON",
            price(json!({ "Required": true, "ConfirmAction": true }), json!([]), json!({ "DonTap": 1 })),
        ));
        lines.push_str(&invented(
            "RESTSELF",
            price(json!({ "Required": true, "ConfirmAction": true }), json!([]), json!({ "RestSelf": true })),
        ));
        // The bot's: trashes every cost-1 Character of Zach's.
        lines.push_str(&invented(
            "SWEEPER",
            json!({ "proc": { "OnPlay": true }, "steps": [step(
                json!({}),
                json!([{ "AutoAllMatchingTargets": true, "DeployedCharacter": true,
                    "EnemyOnly": true, "CostOrLess": 1 }]),
                json!({ "TrashCard": true }),
            )] }),
        ));
        // An effect behind that needs no answer, and one that ends by itself, doing nothing.
        let buff = |details: Value, effect: Value| {
            step(
                details,
                json!([{ "AutoAllMatchingTargets": true, "Leader": true, "FriendlyOnly": true }]),
                effect,
            )
        };
        lines.push_str(&invented(
            "AUTO",
            on_opponent_attack(vec![buff(json!({}), json!({ "BuffCombatPower": 1000 }))]),
        ));
        lines.push_str(&invented(
            "FIZZ",
            on_opponent_attack(vec![buff(json!({ "TrashXOrMore": 40 }), json!({ "BuffCombatPower": 1000 }))]),
        ));
        // A Leader with Yamato's two steps, and a Character that waits for a hand card trashed by
        // the Leader's effect.
        let leader_def = json!({ "cardType": 0, "characterName": "LEADR", "cardLife": 5,
            "cardPower": 5000, "cardColors": [1], "actionV3s": [on_opponent_attack(yamato())] });
        lines.push_str(&format!("LEADR\t{}\n", json!({ "cardDefinition": leader_def })));
        lines.push_str(&invented(
            "CHEER",
            json!({ "proc": { "HandSentToTrashMyLeaderEffect": true }, "steps": [
                step(json!({ "ConfirmAction": true }), json!([]), json!({})),
                buff(json!({}), json!({ "BuffCombatPower": 2000 })),
            ] }),
        ));
        // A price in steps: a Character trashed, then a card from the hand, then Yamato's effect.
        lines.push_str(&invented(
            "KOTHEN",
            on_opponent_attack(vec![
                step(
                    json!({ "Required": true, "FullTargetsRequired": [0] }),
                    json!([{ "TargetCount": 1, "DeployedCharacter": true, "FriendlyOnly": true }]),
                    json!({ "TrashCard": true }),
                ),
                trash_a_card(),
                base_7000(),
            ]),
        ));
        lines.push_str(&invented(
            "PAIR",
            on_opponent_attack(vec![trash_a_card(), trash_a_card(), base_7000()]),
        ));
        test_db(&lines)
    })
    .clone()
}

/// Zach's side (P0, Teach) holds `mine` on the field, `rested` rested beside them, four cards in
/// hand and `trash` cards in the trash, with `deck` as its deck; the bot (P1, Rocks) has `attackers`
/// Vergos and `hand` in its hand. It is the bot's turn, before its first attack.
fn game(
    mine: &[&str],
    rested: &[&str],
    trash: usize,
    attackers: usize,
    hand: &[&str],
    deck: &[&str],
) -> Session {
    let g = Scenario::new(db(), [TEACH, ROCKS])
        .turn(4, P1)
        .deck(P0, deck)
        .deck(P1, &[FILLER; 8])
        .life(P0, &[FILLER; 5])
        .life(P1, &[FILLER; 5])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .field(P0, mine)
        .rested_field(P0, rested)
        .hand(P0, &[FILLER; 4])
        .trash(P0, &vec![FILLER; trash])
        .field(P1, &vec![VERGO; attackers])
        .hand(P1, hand)
        .build();
    Session::around(g, P0)
}

fn yamato_game(trash: usize, attackers: usize) -> Session {
    game(&[YAMATO], &[], trash, attackers, &[], &[FILLER; 8])
}

fn on_field(s: &Session, seat: Seat) -> Vec<Uid> {
    s.game()
        .zone(seat, ZoneKind::Characters)
        .into_iter()
        .map(|(uid, _)| uid)
        .collect()
}

fn leader(s: &Session) -> Uid {
    s.game().zone(P0, ZoneKind::Leader)[0].0
}

fn bot_attacks(s: &mut Session, attacker: Uid, target: Uid) {
    assert!(s.bot_plays(Action::Attack(attacker)), "the bot attacks");
    assert!(s.bot_plays(Action::Pick(target)), "at the target");
}

fn play(s: &mut Session, action: Action) {
    let option = s
        .options()
        .into_iter()
        .find(|o| o.action == action)
        .unwrap_or_else(|| panic!("{action:?} is offered: {:?}", s.options()));
    s.choose(s.serial(), option.index).expect("plays");
}

/// Pays the cost of the question I'm at with the first card it offers.
fn pay(s: &mut Session) {
    let pick = s
        .options()
        .into_iter()
        .find(|o| matches!(o.action, Action::Pick(_)))
        .unwrap_or_else(|| panic!("a card to pay with: {:?}", s.options()));
    s.choose(s.serial(), pick.index).expect("pays");
}

/// Goes on until the bot decides: the board plays what it plays at once, I have no Blocker and no
/// Counter, and when the effects of my cards wait I take them in the order offered. A question
/// the board asks is paid when `pay_questions` says so, and otherwise stops the test.
fn settle(s: &mut Session, pay_questions: bool) {
    for _ in 0..60 {
        if s.waiting() != Waiting::Me {
            return;
        }
        if s.at_once().is_some() {
            assert!(s.play_at_once());
            continue;
        }
        if pay_questions && s.game().optional_use(P0).is_some() {
            pay(s);
            continue;
        }
        let options = s.options();
        let next = options
            .iter()
            .find(|o| match o.action {
                Action::Button { kind, .. } => {
                    kind == ButtonKind::NoBlocker || kind == ButtonKind::ResolveAttack
                }
                Action::Pick(uid) => uid >= ORDER_BASE,
                _ => false,
            })
            .unwrap_or_else(|| panic!("an unexpected question: {options:?}"));
        s.choose(s.serial(), next.index).expect("plays");
    }
    panic!("the battle didn't settle");
}

fn skipped(s: &Session) -> bool {
    matches!(s.at_once(), Some(AtOnce::Repeat(_)))
}

fn lines_since(s: &Session, from: usize) -> Vec<String> {
    s.log()[from..].iter().map(|l| l.text.clone()).collect()
}

/// The first use is asked, paid and settled; the next attack comes. Returns the two Vergos.
fn after_the_first_use(s: &mut Session) -> Vec<Uid> {
    let vergos = on_field(s, P1);
    let first = leader(s);
    bot_attacks(s, vergos[0], first);
    assert_eq!(s.waiting(), Waiting::Me);
    assert_eq!(s.at_once(), None, "the first use is asked");
    pay(s);
    settle(s, false);
    assert_eq!(s.waiting(), Waiting::Bot);
    vergos
}

/// 12 cards in the trash, used once: the Leader is at 7000, and the next attack brings no
/// question. The board answers no, with its own line, and the game goes on.
#[test]
fn a_second_use_that_changes_nothing_isnt_asked() {
    let mut s = yamato_game(12, 2);
    let target = leader(&s);
    let vergos = after_the_first_use(&mut s);
    assert_eq!(s.game().power(target), 7000, "the first use worked");
    bot_attacks(&mut s, vergos[1], target);
    assert!(skipped(&s), "{:?}", s.options());
    assert!(
        s.options().iter().any(|o| o.label == "Don't use it"),
        "the question had a no: {:?}",
        s.options()
    );
    let from = s.log().len();
    assert!(s.play_at_once());
    assert_eq!(lines_since(&s, from)[0], SKIP);
    assert_eq!(s.game().zone(P0, ZoneKind::Trash).len(), 13, "nothing was paid again");
    settle(&mut s, false);
}

/// The first question is asked even when answering it would do nothing, and so is every question
/// of an effect that wasn't used yet this turn.
#[test]
fn the_first_use_is_always_asked() {
    let mut s = yamato_game(0, 1);
    let (vergo, target) = (on_field(&s, P1)[0], leader(&s));
    bot_attacks(&mut s, vergo, target);
    assert!(s.game().optional_use(P0).is_some());
    assert_eq!(s.at_once(), None);
    assert!(!s.play_at_once());
}

/// A second Yamato counts as the first one: the effect is the card number's, not the card's. With
/// two in play and the Leader at 7000 after the first, the second isn't asked either.
#[test]
fn a_second_yamato_isnt_asked_once_the_leader_is_at_7000() {
    let mut s = game(&[YAMATO, YAMATO], &[], 12, 1, &[], &[FILLER; 8]);
    let (vergo, target) = (on_field(&s, P1)[0], leader(&s));
    bot_attacks(&mut s, vergo, target);
    let first = s
        .options()
        .into_iter()
        .find(|o| matches!(o.action, Action::Pick(uid) if uid >= ORDER_BASE))
        .expect("the two effects are ordered");
    s.choose(s.serial(), first.index).expect("plays");
    assert_eq!(s.at_once(), None, "the first Yamato is asked");
    pay(&mut s);
    assert!(skipped(&s), "the second one is not: {:?}", s.options());
    let from = s.log().len();
    assert!(s.play_at_once());
    assert_eq!(lines_since(&s, from)[0], SKIP);
}

/// The same when the Yamato that was used is gone: the one that was resting is K.O.'d by the next
/// attack, and the third attack, on the Leader, reaches the other with no question.
#[test]
fn a_second_yamato_isnt_asked_also_when_the_first_one_has_left_the_field() {
    let mut s = game(&[YAMATO], &[YAMATO], 12, 3, &[], &[FILLER; 8]);
    let (vergos, target) = (on_field(&s, P1), leader(&s));
    let yamatos = on_field(&s, P0);
    bot_attacks(&mut s, vergos[0], target);
    let order = s
        .options()
        .into_iter()
        .find(|o| matches!(o.action, Action::Pick(uid) if uid >= ORDER_BASE))
        .expect("the two effects are ordered");
    s.choose(s.serial(), order.index).expect("plays");
    pay(&mut s);
    settle(&mut s, false);
    bot_attacks(&mut s, vergos[1], yamatos[1]);
    settle(&mut s, false);
    assert_eq!(
        on_field(&s, P0),
        vec![yamatos[0]],
        "the resting Yamato was K.O.'d"
    );
    bot_attacks(&mut s, vergos[2], target);
    assert!(skipped(&s), "{:?}", s.options());
    assert!(s.play_at_once());
}

/// With 8 cards in the trash, paying makes 9 and the effect still does nothing. At the next attack
/// paying makes 10, which turns the effect on: the board asks.
#[test]
fn asks_when_the_cost_itself_turns_the_effect_on() {
    let mut s = yamato_game(8, 2);
    let target = leader(&s);
    let vergos = after_the_first_use(&mut s);
    assert_eq!(s.game().power(target), 5000, "9 in the trash: nothing happened");
    bot_attacks(&mut s, vergos[1], target);
    assert!(s.game().optional_use(P0).is_some());
    assert_eq!(s.at_once(), None, "{:?}", s.options());
    pay(&mut s);
    assert_eq!(s.game().power(target), 7000, "and it does work now");
}

/// What the cost itself changes brings no question. With Burgess in play, +1000 power for every
/// 4 cards in the trash: the trash is at 11 after the first use, and paying again makes 12, which
/// gives Burgess 1000 more. The Leader is at 7000 already, so the effect adds nothing.
#[test]
fn what_the_cost_changes_brings_no_question() {
    let mut s = game(&[YAMATO, BURGESS], &[], 10, 2, &[], &[FILLER; 8]);
    let target = leader(&s);
    let vergos = after_the_first_use(&mut s);
    let burgess = on_field(&s, P0)[1];
    assert_eq!(s.game().zone(P0, ZoneKind::Trash).len(), 11);
    assert_eq!(s.game().power(burgess), 5000 + 2000, "two groups of 4 cards: +2000");
    bot_attacks(&mut s, vergos[1], target);
    assert!(skipped(&s), "{:?}", s.options());
}

/// The trash grew since the first use, which did nothing: the effect would work now, so the board
/// asks. The bot's Sweeper puts four Mohjis of Zach's into the trash.
#[test]
fn asks_when_something_changed_since() {
    let mut s = game(&[YAMATO, FILLER, FILLER, FILLER, FILLER], &[], 6, 2, &["SWEEPER"], &[FILLER; 8]);
    let target = leader(&s);
    let vergos = on_field(&s, P1);
    bot_attacks(&mut s, vergos[0], target);
    pay(&mut s);
    settle(&mut s, false);
    assert_eq!(s.game().zone(P0, ZoneKind::Trash).len(), 7);
    let sweeper = s.game().zone(P1, ZoneKind::Hand)[0].0;
    assert!(s.bot_plays(Action::Deploy(sweeper)), "the bot plays Sweeper");
    assert_eq!(s.game().zone(P0, ZoneKind::Trash).len(), 11, "four cards went to the trash");
    bot_attacks(&mut s, vergos[1], target);
    assert_eq!(s.at_once(), None, "{:?}", s.options());
    assert!(s.game().optional_use(P0).is_some());
}

/// An effect that gives power for the battle works again at each attack: asked at each.
#[test]
fn asks_when_the_effect_works_again() {
    let mut s = game(&["BUFFER"], &[], 0, 3, &[], &[FILLER; 8]);
    let target = leader(&s);
    let vergos = on_field(&s, P1);
    for attacker in &vergos[..3] {
        bot_attacks(&mut s, *attacker, target);
        assert_eq!(s.at_once(), None, "{:?}", s.options());
        assert!(s.game().optional_use(P0).is_some());
        pay(&mut s);
        settle(&mut s, false);
    }
}

/// An effect Zach started with Activate is never answered for them, used twice in a turn or not:
/// Teach's own [Activate: Main] asks its question again each time.
#[test]
fn an_effect_zach_activated_is_never_answered() {
    let g = Scenario::new(db(), [TEACH, ROCKS])
        .turn(3, P0)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .hand(P0, &[FILLER; 4])
        .don(P0, 10, 0, 0)
        .build();
    let mut s = Session::around(g, P0);
    let card = leader(&s);
    for time in 1..=2 {
        let activate = s
            .options()
            .into_iter()
            .find(|o| matches!(o.action, Action::Activate { card: c, .. } if c == card))
            .unwrap_or_else(|| panic!("Teach can be activated: {:?}", s.options()));
        s.choose(s.serial(), activate.index).expect("activates");
        assert_eq!(s.game().optional_use(P0), None, "use {time}: Zach's own click");
        assert_eq!(s.at_once(), None, "use {time}");
        assert!(
            s.options().iter().any(|o| o.label == "Don't use it"),
            "use {time}: {:?}",
            s.options()
        );
        pay(&mut s);
        assert!(!s.can_ask_again(card), "nothing was noted for a click of Zach's");
    }
}

/// Two games that differ only in cards Zach can't see (the bot's hand, Zach's deck) give the same
/// answer, whether the answer is to skip or to ask.
#[test]
fn nothing_hidden_changes_the_answer() {
    let second_attack = |trash: usize, hand: &[&str], deck: &[&str]| {
        let mut s = game(&[YAMATO], &[], trash, 2, hand, deck);
        let target = leader(&s);
        let vergos = after_the_first_use(&mut s);
        bot_attacks(&mut s, vergos[1], target);
        s.at_once()
    };
    for trash in [12, 8] {
        let plain = second_attack(trash, &[FILLER; 3], &[FILLER; 8]);
        let other = second_attack(trash, &[VERGO, YAMATO, BURGESS], &[BURGESS; 8]);
        assert_eq!(
            matches!(plain, Some(AtOnce::Repeat(_))),
            matches!(other, Some(AtOnce::Repeat(_))),
            "{trash} in the trash"
        );
        assert_eq!(plain.is_some(), trash == 12);
    }
}

/// The bot's own Yamato is never answered for it: the question comes to it at each attack.
#[test]
fn the_bots_questions_are_never_skipped() {
    let g = Scenario::new(db(), [TEACH, ROCKS])
        .turn(3, P0)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .life(P0, &[FILLER; 5])
        .life(P1, &[FILLER; 5])
        .don(P0, 10, 0, 0)
        .field(P0, &[VERGO, VERGO])
        .field(P1, &[YAMATO])
        .hand(P1, &[FILLER; 4])
        .trash(P1, &[FILLER; 12])
        .build();
    let mut s = Session::around(g, P0);
    let their_leader = s.game().zone(P1, ZoneKind::Leader)[0].0;
    let mut asked = 0;
    for vergo in on_field(&s, P0) {
        play(&mut s, Action::Attack(vergo));
        play(&mut s, Action::Pick(their_leader));
        for _ in 0..30 {
            if s.waiting() != Waiting::Bot {
                break;
            }
            if s.game().optional_use(P1).is_some() {
                asked += 1;
                assert_eq!(s.at_once(), None, "the bot's decision");
                assert!(!s.play_at_once());
            }
            assert!(s.bot_move());
        }
        assert_eq!(s.waiting(), Waiting::Me, "Zach's Main Phase again");
    }
    assert_eq!(asked, 2, "the bot was asked at both attacks");
    assert!(
        s.log().iter().all(|l| !l.text.contains("wasn't used again")),
        "{:?}",
        s.log().iter().map(|l| &l.text).collect::<Vec<_>>()
    );
}

/// Ask me again: the board asks at that card's next chance this turn, once.
#[test]
fn ask_me_again_asks_once() {
    let mut s = yamato_game(12, 3);
    let target = leader(&s);
    let yamato = on_field(&s, P0)[0];
    assert!(!s.can_ask_again(yamato), "nothing used yet");
    let vergos = after_the_first_use(&mut s);
    assert!(s.can_ask_again(yamato), "used this turn");
    assert!(!s.can_ask_again(target), "the Leader has no such effect");
    s.ask_again(yamato);
    assert!(s.asks_again(yamato));
    assert!(!s.can_ask_again(yamato), "asked for already");

    bot_attacks(&mut s, vergos[1], target);
    assert_eq!(s.at_once(), None, "asked, though it changes nothing");
    pay(&mut s);
    settle(&mut s, false);
    assert!(!s.asks_again(yamato), "once");
    assert!(s.can_ask_again(yamato));

    bot_attacks(&mut s, vergos[2], target);
    assert!(skipped(&s), "and the next question is skipped again");
}

/// Ask me again isn't saved, and its turn ends it: next turn the effect is unused again.
#[test]
fn it_ends_with_the_turn() {
    let mut s = yamato_game(12, 2);
    let yamato = on_field(&s, P0)[0];
    after_the_first_use(&mut s);
    s.ask_again(yamato);
    assert!(s.asks_again(yamato));
    assert!(s.bot_plays(Action::EndTurn), "the bot ends its turn");
    assert!(!s.asks_again(yamato), "the turn ended");
    assert!(!s.can_ask_again(yamato), "and so did the use");
}

/// After 200 tried moves the board gives up and asks. WIDE's second step chooses two of its
/// Characters, doing nothing: a hand of two has one way left to pay at the second attack, a hand of
/// seven different cards six. Cards of the same kind in a hand are tried once.
#[test]
fn after_200_tried_moves_the_board_asks() {
    let run = |hand: &[&str]| {
        let g = Scenario::new(db(), [TEACH, ROCKS])
            .turn(4, P1)
            .deck(P0, &[FILLER; 8])
            .deck(P1, &[FILLER; 8])
            .life(P0, &[FILLER; 2])
            .life(P1, &[FILLER; 2])
            .don(P0, 10, 0, 0)
            .field(P0, &["WIDE", FILLER, FILLER, FILLER, FILLER, FILLER])
            .hand(P0, hand)
            .field(P1, &[VERGO, VERGO])
            .build();
        let mut s = Session::around(g, P0);
        let target = leader(&s);
        let vergos = on_field(&s, P1);
        bot_attacks(&mut s, vergos[0], target);
        pay(&mut s);
        for _ in 0..40 {
            if s.waiting() != Waiting::Me {
                break;
            }
            let options = s.options();
            let next = options
                .iter()
                .find(|o| {
                    matches!(o.action, Action::Button { kind: ButtonKind::NoBlocker | ButtonKind::ResolveAttack, .. })
                })
                .or_else(|| options.iter().find(|o| matches!(o.action, Action::Button { kind: ButtonKind::Cancel, .. })))
                .unwrap_or(&options[0]);
            s.choose(s.serial(), next.index).expect("plays");
        }
        assert_eq!(s.waiting(), Waiting::Bot);
        bot_attacks(&mut s, vergos[1], target);
        s.at_once()
    };
    let many = [FILLER, VERGO, BURGESS, "AUTO", "FIZZ", "PAIR", "OPT"];
    assert!(matches!(run(&many[..2]), Some(AtOnce::Repeat(_))), "one way left to pay: skipped");
    assert_eq!(run(&many), None, "six ways left to pay, too many to try: asked");
    assert!(matches!(run(&[FILLER; 7]), Some(AtOnce::Repeat(_))), "six of one kind: tried once");
}

// Files: a game with a skip continues and replays whole.

/// The cards of the set 1.45b with every card of the two decks on its tested list, so a real game
/// with Yamato can be dealt.
fn full_db() -> Arc<CardDb> {
    static DB: OnceLock<Arc<CardDb>> = OnceLock::new();
    DB.get_or_init(|| {
        let rocks = rocks();
        let tested: String = [BLACKBEARD, rocks.as_str()]
            .iter()
            .flat_map(|text| text.lines())
            .filter_map(|line| line.split_once('x').map(|(_, id)| format!("{id}\n")))
            .collect();
        let db = CardDb::load_set(
            "1.45b",
            &repo_path("data/1.45b/cards.jsonl"),
            &repo_path("data/1.45b/rules.json"),
            &tested,
        )
        .expect("the set 1.45b loads");
        Arc::new(db)
    })
    .clone()
}

const BLACKBEARD: &str = "1xOP09-081\n4xOP09-089\n4xOP09-095\n4xOP11-083\n2xOP17-095\n4xEB05-046\n4xOP09-086\n4xOP18-080\n\
1xPRB02-015\n1xOP09-084\n4xOP10-082\n3xST27-003\n3xOP09-093\n4xOP09-096\n1xOP09-097\n3xOP09-098\n4xOP09-099\n";

fn rocks() -> String {
    common::deck_file("rocks").text
}

fn setup(seed: u64) -> GameSetup {
    GameSetup {
        mine: DeckFile {
            name: "blackbeard".to_owned(),
            text: BLACKBEARD.to_owned(),
        },
        bots: common::deck_file("rocks"),
        me: P0,
        first: First::Me,
        seed,
    }
}

/// A real game, played with random moves of mine that pay every question and play Yamato first,
/// until the board is about to skip a question. The position is returned with its move not yet
/// played.
fn game_at_a_skip() -> Session {
    game_at(skipped)
}

/// The same, until `want` holds of the position.
fn game_at(want: impl Fn(&Session) -> bool) -> Session {
    for seed in 1..=80 {
        let mut s = Session::start(full_db(), &setup(seed), common::STARTED).expect("deals");
        let mut rng = Rng::new(seed ^ 0xA5);
        for _ in 0..1500 {
            match s.waiting() {
                Waiting::Over(_) => break,
                Waiting::Bot => assert!(s.bot_move()),
                Waiting::Me => {
                    if want(&s) {
                        // Some Blackbeard games stop replaying at a card that has nothing to do
                        // with this ruling; only a game that replays up to here will do.
                        let to_here = Replay::open(full_db(), s.playtest().clone()).expect("deals");
                        if to_here.fits() == to_here.moves() {
                            return s;
                        }
                        break;
                    }
                    let options = s.options();
                    let asked = s.game().optional_use(P0).is_some();
                    let choice = options
                        .iter()
                        .find(|o| asked && matches!(o.action, Action::Pick(_)))
                        .or_else(|| {
                            options
                                .iter()
                                .find(|o| matches!(o.action, Action::Deploy(_)) && o.label.contains("Yamato"))
                        })
                        .map_or_else(
                            || rng.below(options.len() as u32) as usize,
                            |o| o.index,
                        );
                    s.choose(s.serial(), choice).expect("an offered option plays");
                }
            }
        }
    }
    panic!("no game of 80 reached the position");
}

fn texts(s: &Session) -> Vec<String> {
    s.log().iter().map(|l| l.text.clone()).collect()
}

/// A game whose file holds the board's skip resumes with the same log and the same moves, goes on,
/// and replays whole, line by line.
#[test]
fn a_game_with_a_skip_continues_and_replays_whole() {
    let mut s = game_at_a_skip();
    assert!(s.play_at_once());
    assert_eq!(texts(&s).iter().filter(|t| t.ends_with("it would change nothing.")).count(), 1);
    let mut resumed = Session::resume(full_db(), s.playtest().clone()).expect("resumes");
    assert_eq!(texts(&resumed), texts(&s), "the same lines");
    assert_eq!(resumed.serial(), s.serial());
    let mut rng = Rng::new(7);
    for _ in 0..12 {
        if !common::step(&mut resumed, &mut rng) {
            break;
        }
    }
    assert!(resumed.serial() > s.serial(), "it went on");
    let replay = Replay::open(full_db(), resumed.playtest().clone()).expect("the game deals");
    assert!(
        replay.fits() > s.serial() as usize,
        "it replays through the skip and past it: {} of {}",
        replay.fits(),
        replay.moves()
    );
}

/// Zach pressed Ask me again, so the board asked, and they said no. The board's own skip and
/// this no are one line, live, in the file and in the resumed game, and the file replays whole.
#[test]
fn saying_no_after_ask_me_again_replays_whole() {
    let at_the_skip = game_at_a_skip();
    let mut by_board = Session::resume(full_db(), at_the_skip.playtest().clone()).expect("resumes");
    let ask = match at_the_skip.at_once() {
        Some(AtOnce::Repeat(ask)) => ask,
        other => panic!("the board is about to skip: {other:?}"),
    };
    let mut by_hand = at_the_skip;
    by_hand.ask_again(ask.source);
    assert_eq!(by_hand.at_once(), None, "the question stays");
    play(&mut by_hand, button(ButtonKind::Cancel));
    assert!(by_board.play_at_once());
    assert_eq!(texts(&by_hand), texts(&by_board), "live: the board's words, whoever said no");
    assert_eq!(by_hand.playtest().log, by_board.playtest().log, "and the file's");

    let saved: Playtest = by_hand.playtest().clone();
    let replay = Replay::open(full_db(), saved.clone()).expect("the game deals");
    assert_eq!(replay.fits(), replay.moves(), "the file replays whole");
    let resumed = Session::resume(full_db(), saved).expect("resumes");
    assert_eq!(resumed.serial(), by_hand.serial());
    assert_eq!(texts(&resumed), texts(&by_board), "and the resumed game's");
}

// Fix round 1.

/// Plays the order question's first option, whichever effect it names.
fn first_in_order(s: &mut Session) {
    let first = s
        .options()
        .into_iter()
        .find(|o| matches!(o.action, Action::Pick(uid) if uid >= ORDER_BASE))
        .unwrap_or_else(|| panic!("an order question: {:?}", s.options()));
    s.choose(s.serial(), first.index).expect("plays");
}

/// Uses the effect the question I'm at offers, paying nothing but its confirmation.
fn confirm(s: &mut Session) {
    let use_it = s
        .options()
        .into_iter()
        .find(|o| o.label.starts_with("Use "))
        .unwrap_or_else(|| panic!("a confirmation: {:?}", s.options()));
    s.choose(s.serial(), use_it.index).expect("plays");
}

/// A price that takes a Character off the field is something: the question is asked each time,
/// though the second use changes nothing else. The first use returns one of three Mohjis.
#[test]
fn a_price_that_takes_a_card_off_the_field_is_always_asked() {
    let mut s = game(&[FILLER, FILLER, FILLER, "BOUNCE"], &[], 12, 2, &[], &[FILLER; 8]);
    let target = leader(&s);
    let vergos = on_field(&s, P1);
    bot_attacks(&mut s, vergos[0], target);
    assert_eq!(s.at_once(), None, "the first use is asked");
    pay(&mut s);
    settle(&mut s, false);
    assert_eq!(s.game().power(target), 7000, "the first use worked");
    bot_attacks(&mut s, vergos[1], target);
    assert!(s.game().optional_use(P0).is_some());
    assert_eq!(s.at_once(), None, "the price moves a Character: {:?}", s.options());
}

/// The prices the board may skip: DON!! rested, and the card itself rested. Used twice, the
/// second question is skipped as Yamato's is.
#[test]
fn a_rested_don_or_a_rested_card_is_a_price_the_board_skips() {
    let mut s = game(&["RESTDON"], &[], 12, 2, &[], &[FILLER; 8]);
    let (target, vergos) = (leader(&s), on_field(&s, P1));
    bot_attacks(&mut s, vergos[0], target);
    assert_eq!(s.at_once(), None, "the first use is asked");
    confirm(&mut s);
    settle(&mut s, false);
    assert_eq!(s.game().power(target), 7000, "the first use worked");
    bot_attacks(&mut s, vergos[1], target);
    assert!(skipped(&s), "a DON!! rested: {:?}", s.options());

    let mut s = game(&["RESTSELF", "RESTSELF"], &[], 12, 1, &[], &[FILLER; 8]);
    let (target, vergo) = (leader(&s), on_field(&s, P1)[0]);
    bot_attacks(&mut s, vergo, target);
    first_in_order(&mut s);
    assert_eq!(s.at_once(), None, "the first copy is asked");
    confirm(&mut s);
    assert!(skipped(&s), "the second copy rests itself: {:?}", s.options());
}

/// A [Trigger] Zach pressed is a question of theirs: the board never answers it, at each hit.
#[test]
fn a_trigger_zach_pressed_is_never_answered() {
    let g = Scenario::new(db(), [TEACH, ROCKS])
        .turn(4, P1)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .life(P0, &["TRIG", "TRIG", "TRIG"])
        .life(P1, &[FILLER; 5])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .hand(P0, &[FILLER; 4])
        .trash(P0, &[FILLER; 12])
        .field(P1, &[VERGO; 3])
        .build();
    let mut s = Session::around(g, P0);
    let (vergos, target) = (on_field(&s, P1), leader(&s));
    let mut asked = 0;
    for vergo in &vergos[..2] {
        bot_attacks(&mut s, *vergo, target);
        for _ in 0..12 {
            if s.waiting() != Waiting::Me {
                break;
            }
            assert!(!skipped(&s), "a [Trigger] answered for Zach: {:?}", s.options());
            if s.at_once().is_some() {
                assert!(s.play_at_once());
            } else if s.game().resolving_for(P0).is_some() {
                assert_eq!(s.game().optional_use(P0), None, "it is Zach's click, not a question");
                asked += 1;
                pay(&mut s);
            } else {
                let options = s.options();
                let next = options
                    .iter()
                    .find(|o| {
                        matches!(
                            o.action,
                            Action::Button {
                                kind: ButtonKind::Trigger | ButtonKind::NoBlocker | ButtonKind::ResolveAttack,
                                ..
                            }
                        )
                    })
                    .unwrap_or(&options[0]);
                s.choose(s.serial(), next.index).expect("plays");
            }
        }
    }
    assert_eq!(asked, 2, "the [Trigger]'s question came at both hits");
}

/// The first use isn't asked about again, and the "no" is the same line whoever says it.
#[test]
fn a_no_after_ask_me_again_says_what_the_board_says() {
    let mut s = yamato_game(12, 3);
    let (target, yamato) = (leader(&s), on_field(&s, P0)[0]);
    let vergos = after_the_first_use(&mut s);
    s.ask_again(yamato);
    bot_attacks(&mut s, vergos[1], target);
    assert_eq!(s.at_once(), None, "asked, since Zach pressed Ask me again");
    let from = s.log().len();
    play(&mut s, button(ButtonKind::Cancel));
    assert_eq!(lines_since(&s, from)[0], SKIP, "live");
    assert_eq!(s.playtest().log[from], SKIP, "and in the file");
    settle(&mut s, false);

    // A no to a question the board would have asked keeps Zach's own words.
    let mut s = yamato_game(0, 1);
    let (vergo, target) = (on_field(&s, P1)[0], leader(&s));
    bot_attacks(&mut s, vergo, target);
    let from = s.log().len();
    play(&mut s, button(ButtonKind::Cancel));
    assert_eq!(lines_since(&s, from)[0], "You: Don't use it");
}

/// Ask me again is for an effect that can come up again this turn: not a [Once Per Turn] one that
/// is used up,
#[test]
fn ask_me_again_isnt_offered_for_a_once_per_turn_effect_that_is_used_up() {
    let mut s = game(&["OPT"], &[], 12, 2, &[], &[FILLER; 8]);
    let card = on_field(&s, P0)[0];
    let vergos = after_the_first_use(&mut s);
    assert!(!s.can_ask_again(card), "[Once Per Turn], used up");
    s.ask_again(card);
    assert!(!s.asks_again(card), "pressing it does nothing");
    let target = leader(&s);
    bot_attacks(&mut s, vergos[1], target);
    assert_eq!(s.game().optional_use(P0), None, "and no question comes");
}

/// not an [On Play] one,
#[test]
fn ask_me_again_isnt_offered_for_an_on_play_effect() {
    let g = Scenario::new(db(), [ROCKS, ROCKS])
        .turn(5, P0)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .life(P0, &[FILLER; 4])
        .life(P1, &[FILLER; 4])
        .don(P0, 10, 0, 0)
        .hand(P0, &["ONPLAY", FILLER, FILLER])
        .trash(P0, &[FILLER; 12])
        .build();
    let mut s = Session::around(g, P0);
    let play_it = s.options().into_iter().find(|o| o.label.contains("ONPLAY")).expect("playable");
    s.choose(s.serial(), play_it.index).expect("plays");
    let card = on_field(&s, P0)[0];
    pay(&mut s);
    assert!(!s.can_ask_again(card), "[On Play]");
}

/// and not a card that left the field.
#[test]
fn ask_me_again_isnt_offered_for_a_card_that_left_the_field() {
    let mut s = game(&[YAMATO], &[YAMATO], 12, 3, &[], &[FILLER; 8]);
    let (vergos, target, yamatos) = (on_field(&s, P1), leader(&s), on_field(&s, P0));
    bot_attacks(&mut s, vergos[0], target);
    first_in_order(&mut s);
    pay(&mut s);
    settle(&mut s, false);
    assert!(s.can_ask_again(yamatos[0]), "a Yamato on the field can be asked again");
    bot_attacks(&mut s, vergos[1], yamatos[1]);
    settle(&mut s, false);
    assert!(!s.can_ask_again(yamatos[1]), "the one that was K.O.'d can't");
}

/// Two Yamatos waiting, both used already and both skipped at their own questions: the board
/// takes the first by itself, and each skipped effect has its line.
#[test]
fn no_order_question_between_effects_that_would_all_be_skipped() {
    let mut s = game(&[YAMATO, YAMATO], &[], 12, 2, &[], &[FILLER; 8]);
    let (vergos, target) = (on_field(&s, P1), leader(&s));
    bot_attacks(&mut s, vergos[0], target);
    assert_eq!(s.at_once(), None, "nothing is used yet: the order is asked");
    first_in_order(&mut s);
    pay(&mut s);
    assert!(skipped(&s), "the second Yamato is skipped");
    assert!(s.play_at_once());
    settle(&mut s, false);

    let from = s.log().len();
    bot_attacks(&mut s, vergos[1], target);
    assert!(s.at_once().is_some(), "both are skipped: {:?}", s.options());
    for _ in 0..8 {
        if s.at_once().is_none() {
            break;
        }
        assert!(s.play_at_once());
    }
    settle(&mut s, false);
    let lines = lines_since(&s, from);
    assert_eq!(lines.iter().filter(|l| *l == SKIP).count(), 2, "{lines:?}");
    assert!(lines.iter().all(|l| !l.starts_with("You: Resolve Yamato")), "{lines:?}");
    assert_eq!(lines.iter().filter(|l| l.contains("goes first")).count(), 1, "{lines:?}");
}

/// One Yamato beside an effect that does something: the order is still asked.
#[test]
fn the_order_is_asked_when_one_of_the_effects_would_do_something() {
    let mut s = game(&[YAMATO, "BUFFER"], &[], 12, 2, &[], &[FILLER; 8]);
    let (vergos, target) = (on_field(&s, P1), leader(&s));
    bot_attacks(&mut s, vergos[0], target);
    assert_eq!(s.at_once(), None, "nothing is used yet");
    first_in_order(&mut s);
    pay(&mut s);
    assert_eq!(s.at_once(), None, "the second effect is new");
    pay(&mut s);
    settle(&mut s, false);
    bot_attacks(&mut s, vergos[1], target);
    assert_eq!(s.at_once(), None, "BUFFER does something: {:?}", s.options());
    let orders = s
        .options()
        .iter()
        .filter(|o| matches!(o.action, Action::Pick(uid) if uid >= ORDER_BASE))
        .count();
    assert_eq!(orders, 2, "both effects wait for their order");
}

/// A game whose file holds the board's own choice of the first waiting effect resumes with the
/// same log, goes on and replays whole, line by line.
#[test]
fn a_game_with_an_order_skip_continues_and_replays_whole() {
    let mut s = game_at(|s| matches!(s.at_once(), Some(AtOnce::Order(_))));
    assert!(s.play_at_once());
    assert_eq!(texts(&s).iter().filter(|t| t.contains("effect goes first")).count(), 1);
    let mut resumed = Session::resume(full_db(), s.playtest().clone()).expect("resumes");
    assert_eq!(texts(&resumed), texts(&s), "the same lines");
    let mut rng = Rng::new(11);
    for _ in 0..12 {
        if !common::step(&mut resumed, &mut rng) {
            break;
        }
    }
    let replay = Replay::open(full_db(), resumed.playtest().clone()).expect("the game deals");
    assert!(
        replay.fits() > s.serial() as usize,
        "it replays through the order and past it: {} of {}",
        replay.fits(),
        replay.moves()
    );
}

// Fix round 2.

fn say_no(s: &mut Session) {
    let no = s
        .options()
        .into_iter()
        .find(|o| o.label == "Don't use it")
        .unwrap_or_else(|| panic!("a no: {:?}", s.options()));
    s.choose(s.serial(), no.index).expect("plays");
}

fn picks_in_order(s: &Session) -> usize {
    s.options()
        .iter()
        .filter(|o| matches!(o.action, Action::Pick(uid) if uid >= ORDER_BASE))
        .count()
}

fn pick_first(s: &mut Session, name: &str) {
    let label = format!("Resolve {name}'s effect first");
    let option = s
        .options()
        .into_iter()
        .find(|o| o.label == label)
        .unwrap_or_else(|| panic!("{label}: {:?}", s.options()));
    s.choose(s.serial(), option.index).expect("plays");
}

/// Two Yamatos, `trash` cards in the trash, the first attack answered (the order, one use paid,
/// the other one skipped), the second attack come. Zach is at the order of the two.
fn two_yamatos_at_the_second_attack(trash: usize, attackers: usize) -> Session {
    let mut s = game(&[YAMATO, YAMATO], &[], trash, attackers, &[], &[FILLER; 8]);
    let (vergos, target) = (on_field(&s, P1), leader(&s));
    bot_attacks(&mut s, vergos[0], target);
    first_in_order(&mut s);
    pay(&mut s);
    settle(&mut s, false);
    bot_attacks(&mut s, vergos[1], target);
    s
}

/// With 8 cards in the trash one use makes 9 and does nothing, but two make 10 and turn the effect
/// on. So the board asks for both, and for the order. After a no to the first, the second alone
/// would do nothing, and it isn't asked.
#[test]
fn two_yamatos_that_work_together_are_both_asked() {
    let mut s = two_yamatos_at_the_second_attack(7, 2);
    let target = leader(&s);
    assert_eq!(s.game().zone(P0, ZoneKind::Trash).len(), 8);
    assert_eq!(s.at_once(), None, "the order is asked: {:?}", s.options());
    assert_eq!(picks_in_order(&s), 2);
    first_in_order(&mut s);
    assert_eq!(s.at_once(), None, "the first one is asked: {:?}", s.options());
    pay(&mut s);
    assert_eq!(s.at_once(), None, "so is the second: {:?}", s.options());
    pay(&mut s);
    assert_eq!(s.game().power(target), 7000, "both together do work");

    let mut s = two_yamatos_at_the_second_attack(7, 2);
    first_in_order(&mut s);
    say_no(&mut s);
    assert!(skipped(&s), "alone, the second one does nothing: {:?}", s.options());
}

/// With 7 cards in the trash, using both makes 9: neither is asked, nor is the order.
#[test]
fn two_yamatos_that_cant_work_together_are_not_asked() {
    let mut s = two_yamatos_at_the_second_attack(6, 2);
    let (target, from) = (leader(&s), s.log().len());
    assert_eq!(s.game().zone(P0, ZoneKind::Trash).len(), 7);
    assert!(matches!(s.at_once(), Some(AtOnce::Order(_))), "{:?}", s.options());
    for _ in 0..8 {
        if s.at_once().is_none() {
            break;
        }
        assert!(s.play_at_once());
    }
    settle(&mut s, false);
    let lines = lines_since(&s, from);
    assert_eq!(lines.iter().filter(|l| *l == SKIP).count(), 2, "{lines:?}");
    assert_eq!(s.game().zone(P0, ZoneKind::Trash).len(), 7, "nothing was paid");
    assert_eq!(s.game().power(target), 5000);
}

/// With the Leader at 7000 already, no use changes anything: neither is ever asked.
#[test]
fn two_yamatos_with_the_leader_at_7000_are_never_asked() {
    let mut s = two_yamatos_at_the_second_attack(12, 2);
    let (target, from) = (leader(&s), s.log().len());
    assert_eq!(s.game().power(target), 7000);
    assert!(matches!(s.at_once(), Some(AtOnce::Order(_))), "{:?}", s.options());
    for _ in 0..8 {
        if s.at_once().is_none() {
            break;
        }
        assert!(s.play_at_once());
    }
    settle(&mut s, false);
    let lines = lines_since(&s, from);
    assert_eq!(lines.iter().filter(|l| *l == SKIP).count(), 2, "{lines:?}");
}

fn field_of_four(extra: &str, hand: usize) -> Session {
    let g = Scenario::new(db(), [TEACH, ROCKS])
        .turn(4, P1)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .life(P0, &[FILLER; 5])
        .life(P1, &[FILLER; 5])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .field(P0, &[FILLER, FILLER, FILLER, extra])
        .hand(P0, &vec![FILLER; hand])
        .trash(P0, &[FILLER; 12])
        .field(P1, &[FILLER; 2])
        .build();
    Session::around(g, P0)
}

/// A price in steps: a Character trashed, then a card from the hand. At the second attack the hand
/// is empty, so the second step can't be paid, but using it still takes a Character off the field.
/// The board asks.
#[test]
fn a_price_in_steps_counts_every_step_even_when_a_later_one_cant_be_paid() {
    let mut s = field_of_four("KOTHEN", 1);
    let (vergos, target) = (on_field(&s, P1), leader(&s));
    bot_attacks(&mut s, vergos[0], target);
    assert_eq!(s.at_once(), None, "the first use is asked");
    pay(&mut s);
    pay(&mut s);
    settle(&mut s, false);
    assert!(s.game().zone(P0, ZoneKind::Hand).is_empty());
    bot_attacks(&mut s, vergos[1], target);
    assert!(s.game().optional_use(P0).is_some());
    assert_eq!(s.at_once(), None, "a Character would leave: {:?}", s.options());
}

/// The same with a price whose steps are both plain: the hand has one card left, the first step
/// takes it, the second can't be paid, and what is taken is only a card from the hand. Skipped.
#[test]
fn a_price_in_steps_that_is_plain_is_skipped_even_when_a_later_step_cant_be_paid() {
    let mut s = field_of_four("PAIR", 3);
    let (vergos, target) = (on_field(&s, P1), leader(&s));
    bot_attacks(&mut s, vergos[0], target);
    pay(&mut s);
    pay(&mut s);
    settle(&mut s, false);
    assert_eq!(s.game().zone(P0, ZoneKind::Hand).len(), 1);
    bot_attacks(&mut s, vergos[1], target);
    assert!(skipped(&s), "{:?}", s.options());
}

/// Yamato beside an effect that waits behind it and needs no answer: it changes the table the same
/// way whether Yamato is used or not, so it doesn't make the second question worth asking.
#[test]
fn an_effect_behind_that_needs_no_answer_brings_no_question() {
    for first in ["Yamato", "AUTO"] {
        let mut s = game(&[YAMATO, "AUTO"], &[], 12, 2, &[], &[FILLER; 8]);
        let (vergos, target) = (on_field(&s, P1), leader(&s));
        bot_attacks(&mut s, vergos[0], target);
        pick_first(&mut s, "Yamato");
        pay(&mut s);
        settle(&mut s, false);
        bot_attacks(&mut s, vergos[1], target);
        pick_first(&mut s, first);
        assert!(skipped(&s), "{first} first: {:?}", s.options());
    }
}

/// A price that sets off another card's effect: the Leader trashes a hand card, and CHEER waits
/// for exactly that. Saying no sets it off nowhere, so using the price is something, whether CHEER
/// was used at the first attack (then it is a repeat that waits) or not.
#[test]
fn a_price_that_sets_off_another_effect_is_asked() {
    for cheer_used in [true, false] {
        let g = Scenario::new(db(), ["LEADR", ROCKS])
            .turn(4, P1)
            .deck(P0, &[FILLER; 8])
            .deck(P1, &[FILLER; 8])
            .life(P0, &[FILLER; 5])
            .life(P1, &[FILLER; 5])
            .don(P0, 10, 0, 0)
            .don(P1, 10, 0, 0)
            .field(P0, &["CHEER"])
            .hand(P0, &[FILLER; 5])
            .trash(P0, &[FILLER; 12])
            .field(P1, &[VERGO; 2])
            .build();
        let mut s = Session::around(g, P0);
        let (vergos, target) = (on_field(&s, P1), leader(&s));
        bot_attacks(&mut s, vergos[0], target);
        assert_eq!(s.at_once(), None, "the first use is asked");
        pay(&mut s);
        if cheer_used {
            confirm(&mut s);
        } else {
            say_no(&mut s);
        }
        settle(&mut s, false);
        bot_attacks(&mut s, vergos[1], target);
        assert!(s.game().optional_use(P0).is_some());
        assert_eq!(
            s.at_once(),
            None,
            "CHEER used {cheer_used}: it would wait for it: {:?}",
            s.options()
        );
    }
}

/// Ask me again at the order: the question stays, and the pick is a line of Zach's own. The board
/// doesn't say that none would be used again, though the effect is asked and used.
#[test]
fn the_order_line_is_true_after_ask_me_again() {
    let mut s = two_yamatos_at_the_second_attack(12, 3);
    assert!(matches!(s.at_once(), Some(AtOnce::Order(_))));
    let yamato = on_field(&s, P0)[0];
    s.ask_again(yamato);
    assert_eq!(s.at_once(), None, "the order is asked");
    let from = s.log().len();
    first_in_order(&mut s);
    assert!(s.game().optional_use(P0).is_some(), "the effect is asked");
    pay(&mut s);
    let lines = lines_since(&s, from);
    assert!(lines.iter().all(|l| !l.contains("none would be used again")), "{lines:?}");
    assert_eq!(lines[0], "You: Resolve Yamato's effect first", "{lines:?}");
}

/// An effect that ends by itself, doing nothing, is not a skipped effect: with FIZZ beside Yamato
/// the order is asked, and the board doesn't say that none would be used.
#[test]
fn an_effect_that_ends_by_itself_is_not_a_skipped_one() {
    for other in ["FIZZ", "AUTO"] {
        let mut s = game(&[YAMATO, other], &[], 12, 2, &[], &[FILLER; 8]);
        let (vergos, target) = (on_field(&s, P1), leader(&s));
        bot_attacks(&mut s, vergos[0], target);
        pick_first(&mut s, "Yamato");
        pay(&mut s);
        settle(&mut s, false);
        let from = s.log().len();
        bot_attacks(&mut s, vergos[1], target);
        assert_eq!(s.at_once(), None, "{other}: {:?}", s.options());
        assert_eq!(picks_in_order(&s), 2);
        assert!(lines_since(&s, from).iter().all(|l| !l.contains("goes first")));
    }
}

/// A real game with Ask me again at the order: Zach's pick keeps its own line in the live log, the
/// file, a continued game and a replay, whichever effect is picked.
#[test]
fn a_pick_after_ask_me_again_is_zachs_own_line_everywhere() {
    for second in [false, true] {
        let mut s = game_at(|s| {
            matches!(s.at_once(), Some(AtOnce::Order(_))) && !s.game().zone(P0, ZoneKind::Hand).is_empty()
        });
        let yamato = s.game().action_choices()[0];
        s.ask_again(yamato);
        let from = s.log().len();
        let option = s.options()[usize::from(second)].index;
        s.choose(s.serial(), option).expect("plays");
        let line = s.log()[from].text.clone();
        assert_eq!(line, "You: Resolve Yamato's effect first");
        assert_eq!(texts(&s), s.playtest().log, "live and file");
        let resumed = Session::resume(full_db(), s.playtest().clone()).expect("resumes");
        assert_eq!(texts(&resumed), texts(&s), "live and continued: second {second}");
        let replay = Replay::open(full_db(), s.playtest().clone()).expect("deals");
        assert_eq!(replay.fits(), replay.moves(), "replays whole: second {second}");
    }
}
