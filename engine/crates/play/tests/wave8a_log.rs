//! Review C1, taken over: Zach's log when the bot answers the [Trigger] question of its own Life card, after an
//! attack's damage and inside an effect's. Zach is P0, the bot P1; OP16-119 Teach (a [Trigger] card) is the bot's top
//! Life card. The bot's line must not name a card Zach doesn't know; Zach's own line names his own card.
use optcg_cards::testing::set_db;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Action, ButtonKind, Game, Seat, ZoneKind};
use optcg_play::session::Session;

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const F: &str = "OP02-060";
const TEACH: &str = "OP16-119";

fn go(g: &mut Game, a: Action) {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?}: {e}; offered {:?} {:?}", g.decision().options, g.decision().labels));
}

fn press(g: &mut Game, kind: ButtonKind) {
    let a = g.decision().options.iter().copied().find(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind));
    go(g, a.unwrap_or_else(|| panic!("no {kind:?}: {:?}", g.decision().labels)));
}

fn table(turn: Seat, p0_field: &[&str], p1_field: &[&str]) -> Game {
    Scenario::new(set_db("1.46b"), ["OP17-039", "OP17-039"])
        .turn(4, turn)
        .deck(P0, &[F; 10])
        .deck(P1, &[F; 10])
        .life(P0, &[F; 3])
        .life(P1, &[TEACH, F, F])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .rested_field(P0, p0_field)
        .field(P1, p1_field)
        .build()
}

fn zach_log_after_bot(g: Game, action: Action) -> Vec<String> {
    let mut s = Session::around(g, P0);
    assert!(s.bot_plays(action), "the bot can't play {action:?}");
    s.log().iter().map(|l| l.text.clone()).collect()
}

/// Effect damage: the bot's EB01-041 Crocus K.O.s Zach's rested EB03-055 Robin in the bot's turn, Zach deals the
/// damage, the Teach goes to the bot's hand, and once Robin's effect is over the bot keeps it (the sim's order).
#[test]
fn bot_keeps_an_effect_damage_trigger_card() {
    let mut g = table(P1, &["EB03-055"], &["EB01-041"]);
    let crocus = uid(&g, P1, ZoneKind::Characters, "EB01-041");
    let robin = uid(&g, P0, ZoneKind::Characters, "EB03-055");
    go(&mut g, Action::Attack(crocus));
    go(&mut g, Action::Pick(robin));
    if g.decision().options.iter().any(|a| matches!(a, Action::Button { kind: ButtonKind::NoBlocker, .. })) {
        press(&mut g, ButtonKind::NoBlocker);
    }
    press(&mut g, ButtonKind::ResolveAttack);
    press(&mut g, ButtonKind::UseV3OnPlay);
    let card = g.trigger_chance().expect("the bot is asked once Robin's effect is over (the sim's order)");
    assert!(!g.card(card).known[P0.index()].identity, "Zach doesn't know it");
    let log = zach_log_after_bot(g, Action::Button { kind: ButtonKind::NoTriggerOutOfOrder, choice: -1 });
    assert!(!log.iter().any(|l| l.contains("Teach")), "the card's name in Zach's log: {log:?}");
    assert!(log.iter().any(|l| l == "Bot: Keep the card in its hand"), "{log:?}");
}

/// The same in battle, for comparison: Zach's Crocus hits the bot's Leader, and the bot adds Teach to its hand.
#[test]
fn bot_keeps_a_battle_trigger_card() {
    let mut g = table(P0, &[], &[]);
    let crocus = {
        let mut g2 = Scenario::new(set_db("1.46b"), ["OP17-039", "OP17-039"])
            .turn(4, P0)
            .deck(P0, &[F; 10])
            .deck(P1, &[F; 10])
            .life(P0, &[F; 3])
            .life(P1, &[TEACH, F, F])
            .don(P0, 10, 0, 0)
            .don(P1, 10, 0, 0)
            .field(P0, &["EB01-041"])
            .build();
        std::mem::swap(&mut g, &mut g2);
        uid(&g, P0, ZoneKind::Characters, "EB01-041")
    };
    let them = g.zone(P1, ZoneKind::Leader)[0].0;
    go(&mut g, Action::Attack(crocus));
    go(&mut g, Action::Pick(them));
    press(&mut g, ButtonKind::NoBlocker);
    press(&mut g, ButtonKind::ResolveAttack);
    assert_eq!(g.decision().actor, P1, "{:?}", g.decision().labels);
    let log = zach_log_after_bot(g, Action::Button { kind: ButtonKind::NoTrigger, choice: -1 });
    assert!(!log.iter().any(|l| l.contains("Teach")), "the card's name in Zach's log: {log:?}");
    assert!(log.iter().any(|l| l == "Bot: Add the card to its hand"), "{log:?}");
}

/// Zach's own answer, for the other seat: the bot's Crocus hits Zach's Leader, whose top Life card is Teach; Zach keeps
/// it, and his own line names it.
#[test]
fn zachs_own_trigger_answer_names_his_card() {
    let mut g = Scenario::new(set_db("1.46b"), ["OP17-039", "OP17-039"])
        .turn(4, P1)
        .deck(P0, &[F; 10])
        .deck(P1, &[F; 10])
        .life(P0, &[TEACH, F, F])
        .life(P1, &[F; 3])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .field(P1, &["EB01-041"])
        .build();
    let crocus = uid(&g, P1, ZoneKind::Characters, "EB01-041");
    let them = g.zone(P0, ZoneKind::Leader)[0].0;
    go(&mut g, Action::Attack(crocus));
    go(&mut g, Action::Pick(them));
    press(&mut g, ButtonKind::NoBlocker);
    press(&mut g, ButtonKind::ResolveAttack);
    assert_eq!(g.decision().actor, P0, "{:?}", g.decision().labels);
    let mut s = Session::around(g, P0);
    let at = s.options().iter().position(|o| matches!(o.action, Action::Button { kind: ButtonKind::NoTrigger, .. })).expect("keep it");
    let serial = s.serial();
    s.choose(serial, at).expect("chosen");
    let log: Vec<String> = s.log().iter().map(|l| l.text.clone()).collect();
    assert!(log.iter().any(|l| l.starts_with("You: ") && l.contains("Marshall.D.Teach")), "{log:?}");
}

// Review M3 of fix round 1, taken over (`rv_fix1_log.rs`, renamed without `rv_`): the bot's "use" answers at both
// questions, and Zach's own answer on the effect path.

fn table_with(turn: Seat, p0_field: &[&str], p1_field: &[&str], p0_rested: bool) -> Game {
    let s = Scenario::new(set_db("1.46b"), ["OP17-039", "OP17-039"])
        .turn(4, turn)
        .deck(P0, &[F; 10])
        .deck(P1, &[F; 10])
        .life(P0, &[F; 3])
        .life(P1, &[TEACH, F, F])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .field(P1, p1_field);
    if p0_rested { s.rested_field(P0, p0_field) } else { s.field(P0, p0_field) }.build()
}

fn check_use(log: &[String]) {
    let bot = log.iter().position(|l| l.starts_with("Bot: ")).unwrap_or_else(|| panic!("{log:?}"));
    assert_eq!(log[bot], "Bot: Activate the card's [Trigger]", "{log:?}");
    let named = log.iter().position(|l| l.contains("Teach"));
    let revealed = log.iter().position(|l| l.contains("revealed"));
    assert!(named.is_none_or(|n| revealed.is_some_and(|r| r <= n)), "named before it was revealed: {log:?}");
}

#[test]
fn bot_uses_an_effect_damage_trigger_card() {
    let mut g = table_with(P1, &["EB03-055"], &["EB01-041"], true);
    let crocus = uid(&g, P1, ZoneKind::Characters, "EB01-041");
    let robin = uid(&g, P0, ZoneKind::Characters, "EB03-055");
    go(&mut g, Action::Attack(crocus));
    go(&mut g, Action::Pick(robin));
    if g.decision().options.iter().any(|a| matches!(a, Action::Button { kind: ButtonKind::NoBlocker, .. })) {
        press(&mut g, ButtonKind::NoBlocker);
    }
    press(&mut g, ButtonKind::ResolveAttack);
    press(&mut g, ButtonKind::UseV3OnPlay);
    assert!(g.trigger_chance().is_some());
    check_use(&zach_log_after_bot(g, Action::Button { kind: ButtonKind::TriggerOutOfOrder, choice: -1 }));
}

#[test]
fn bot_uses_a_battle_trigger_card() {
    let mut g = table_with(P0, &["EB01-041"], &[], false);
    let crocus = uid(&g, P0, ZoneKind::Characters, "EB01-041");
    let them = g.zone(P1, ZoneKind::Leader)[0].0;
    go(&mut g, Action::Attack(crocus));
    go(&mut g, Action::Pick(them));
    press(&mut g, ButtonKind::NoBlocker);
    press(&mut g, ButtonKind::ResolveAttack);
    assert_eq!(g.decision().actor, P1, "{:?}", g.decision().labels);
    check_use(&zach_log_after_bot(g, Action::Button { kind: ButtonKind::Trigger, choice: -1 }));
}

/// Zach's own answer on the effect path: his Crocus K.O.s the bot's EB03-055, whose damage meets his top Life card
/// Teach; he keeps it, and his own line names it.
#[test]
fn zachs_own_effect_damage_answer_names_his_card() {
    let mut g = Scenario::new(set_db("1.46b"), ["OP17-039", "OP17-039"])
        .turn(4, P0)
        .deck(P0, &[F; 10])
        .deck(P1, &[F; 10])
        .life(P0, &[TEACH, F, F])
        .life(P1, &[F; 3])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .field(P0, &["EB01-041"])
        .rested_field(P1, &["EB03-055"])
        .build();
    let crocus = uid(&g, P0, ZoneKind::Characters, "EB01-041");
    let robin = uid(&g, P1, ZoneKind::Characters, "EB03-055");
    go(&mut g, Action::Attack(crocus));
    go(&mut g, Action::Pick(robin));
    if g.decision().options.iter().any(|a| matches!(a, Action::Button { kind: ButtonKind::NoBlocker, .. })) {
        press(&mut g, ButtonKind::NoBlocker);
    }
    press(&mut g, ButtonKind::ResolveAttack);
    press(&mut g, ButtonKind::UseV3OnPlay);
    assert_eq!(g.trigger_chance().map(|c| g.card(c).owner), Some(P0), "{:?}", g.decision().labels);
    let mut s = Session::around(g, P0);
    let at = s
        .options()
        .iter()
        .position(|o| matches!(o.action, Action::Button { kind: ButtonKind::NoTriggerOutOfOrder, .. }))
        .expect("keep it");
    let serial = s.serial();
    s.choose(serial, at).expect("chosen");
    let log: Vec<String> = s.log().iter().map(|l| l.text.clone()).collect();
    assert!(log.iter().any(|l| l.starts_with("You: ") && l.contains("Marshall.D.Teach")), "{log:?}");
}
