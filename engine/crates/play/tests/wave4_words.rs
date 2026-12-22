//! The words the board uses for the wave 4 effects: a card put on top of the deck, a mark that stops
//! a rest, a cost that lasts to the opponent's next turn, the target an attack is moved to, and the
//! mark on the card. Written for the cards' own steps, in the cards' own scenes.

use optcg_cards::testing::set_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, ZoneKind};
use optcg_play::board::build_board;
use optcg_play::options::my_options;

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const ROCKS: &str = "OP17-039";
const BUGGY: &str = "OP09-042";

fn scene() -> Scenario {
    let deck = [FILLER; 8];
    Scenario::new(set_db("1.46b"), [ROCKS, BUGGY])
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

fn labels(g: &Game, seat: Seat) -> Vec<String> {
    my_options(g, seat).into_iter().map(|o| o.label).collect()
}

fn line(g: &Game, seat: Seat) -> Option<String> {
    build_board(g, seat, false).step.map(|s| s.text)
}

fn act(g: &mut Game, a: Action) {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
}

fn leader_scene(leader: &str, turn: u32, turn_player: Seat) -> Scenario {
    Scenario::new(set_db("1.46b"), [leader, BUGGY])
        .turn(turn, turn_player)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .life(P0, &[FILLER])
        .life(P1, &[FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

/// EB03-034 Charlotte Linlin ("place 1 card from your hand at the top of your deck") and ST17-005
/// Marshall D. Teach ("You may place 1 card from your hand at the top of your deck:"): the cards a
/// pick puts on top are named, and the price can be refused.
#[test]
fn a_card_put_on_top_of_the_deck_is_asked_in_plain_words() {
    let mut g = scene().hand(P0, &["EB03-034", "EB01-041"]).build();
    let linlin = uid(&g, P0, ZoneKind::Hand, "EB03-034");
    act(&mut g, Action::Deploy(linlin));
    assert_eq!(
        line(&g, P0).as_deref(),
        Some("Charlotte Linlin's effect, step 2 of 5: place 1 card at the top of your deck from your hand.")
    );
    assert_eq!(labels(&g, P0), ["Place Crocus at the top of your deck", "Place Mohji at the top of your deck"]);

    let mut g = scene().field(P0, &["ST17-005"]).hand(P0, &["EB01-041"]).build();
    let teach = uid(&g, P0, ZoneKind::Characters, "ST17-005");
    act(&mut g, Action::Activate { card: teach, choice: 0 });
    assert_eq!(
        line(&g, P0).as_deref(),
        Some("Marshall D. Teach's effect, step 1 of 3: place 1 card at the top of your deck from your hand.")
    );
    assert_eq!(labels(&g, P0), ["Don't use it", "Place Crocus at the top of your deck"]);
}

/// OP14-033 Perona and OP08-088 Duval: what the mark and the gift last for is in the question and on
/// the button.
#[test]
fn a_mark_that_stops_a_rest_and_a_cost_that_lasts_say_so() {
    let mut g = scene().hand(P0, &["OP14-033"]).field(P1, &["OP01-004", "OP01-013"]).build();
    let perona = uid(&g, P0, ZoneKind::Hand, "OP14-033");
    act(&mut g, Action::Deploy(perona));
    assert_eq!(
        line(&g, P0).as_deref(),
        Some("Perona's effect: stop up to 2 of your opponent's Characters with a cost of 5 or less from being rested until the end of your opponent's next End Phase.")
    );
    assert_eq!(labels(&g, P0), ["Done choosing", "Stop Usopp from being rested", "Stop Sanji from being rested"]);

    let mut g = scene().hand(P0, &["OP08-088"]).build();
    let duval = uid(&g, P0, ZoneKind::Hand, "OP08-088");
    act(&mut g, Action::Deploy(duval));
    assert_eq!(
        line(&g, P0).as_deref(),
        Some("Duval's effect: give up to 1 of your Characters +1 cost until the end of your opponent's next turn.")
    );
    assert_eq!(labels(&g, P0), ["Done choosing", "Give Duval +1 cost until the end of your opponent's next turn"]);
}

/// OP14-060 Donquixote Doflamingo: the price, then the card the attack goes to, with no way out.
#[test]
fn a_redirect_asks_for_the_new_target() {
    let mut g = leader_scene("OP14-060", 4, P1).field(P0, &["OP01-082"]).field(P1, &["EB01-018"]).build();
    let (attacker, me) = (uid(&g, P1, ZoneKind::Characters, "EB01-018"), g.zone(P0, ZoneKind::Leader)[0].0);
    act(&mut g, Action::Attack(attacker));
    act(&mut g, Action::Pick(me));
    assert_eq!(labels(&g, P0), ["Don't use it", "Return an active DON!! to your DON!! deck"]);
    let spot = g.decision().options.iter().find_map(|a| if let Action::PickDon(s) = a { Some(*s) } else { None }).expect("a DON!!");
    act(&mut g, Action::PickDon(spot));
    assert_eq!(
        line(&g, P0).as_deref(),
        Some("Donquixote Doflamingo's effect, step 2 of 2: make 1 of your {Donquixote Pirates} type Leader or Characters the target of the attack.")
    );
    assert_eq!(labels(&g, P0), ["Make Donquixote Doflamingo the target of the attack", "Make Monet the target of the attack"]);
}

/// OP14-069 Donquixote Doflamingo's two branches, OP08-002 Marco's top or bottom: no key of the sim's
/// data on a button.
#[test]
fn the_buttons_of_the_new_choices_have_words() {
    let mut g = scene().hand(P0, &["OP14-069"]).build();
    let doflamingo = uid(&g, P0, ZoneKind::Hand, "OP14-069");
    act(&mut g, Action::Deploy(doflamingo));
    for _ in 0..3 {
        let spot = g.decision().options.iter().find_map(|a| if let Action::PickDon(s) = a { Some(*s) } else { None }).expect("a DON!!");
        act(&mut g, Action::PickDon(spot));
    }
    assert_eq!(labels(&g, P0), ["K.O. a Character with a cost of 8 or less", "Up to 3 Characters with a cost of 7 or less can't be rested"]);

    let mut g = leader_scene("OP08-002", 3, P0).hand(P0, &["EB01-041"]).build();
    let me = g.zone(P0, ZoneKind::Leader)[0].0;
    act(&mut g, Action::AttachDon(me));
    act(&mut g, Action::Activate { card: me, choice: 0 });
    assert_eq!(labels(&g, P0), ["Place at the bottom of the deck", "Place at the top of the deck"]);
}

/// A Character that can't be rested has its own mark on the board, apart from "can't attack", and
/// the board's why-not lines say what it can't do.
#[test]
fn a_marked_character_shows_its_mark_and_says_why_it_cannot_act() {
    let mut g = leader_scene("OP03-022", 4, P1).hand(P1, &["OP14-033"]).field(P0, &["OP11-034"]).field(P1, &["EB01-018"]).build();
    let (perona, hatchan) = (uid(&g, P1, ZoneKind::Hand, "OP14-033"), uid(&g, P0, ZoneKind::Characters, "OP11-034"));
    act(&mut g, Action::Deploy(perona));
    act(&mut g, Action::Pick(hatchan));
    let select = g.decision().options.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::SelectEnemyCharacters, .. }));
    if let Some(select) = select {
        act(&mut g, select);
    }
    act(&mut g, Action::EndTurn);
    let board = build_board(&g, P0, false);
    let shown = board.me.characters.iter().find(|c| c.uid == Some(hatchan)).expect("Hatchan");
    assert!(shown.cant_rest && !shown.cant_attack, "its own mark, not the 'can't attack' one");
    let lines = optcg_play::whynot::why_not_lines(&g, P0, hatchan, false);
    assert!(lines.iter().any(|l| l == "Attack: Hatchan can't be rested, so it can't attack."), "{lines:?}");
    assert!(lines.iter().any(|l| l == "Use: Hatchan can't be rested, so its effect can't be paid."), "{lines:?}");
}

/// A mark that says "End Phase" is said so, whoever's turn it is given in: Perona K.O.'d in their turn
/// plays OP15-029 Kuma ("until the end of your opponent's next End Phase"), whose mark ends with that
/// very turn. OP11-034 Hatchan says "next turn", and so does the question.
#[test]
fn a_mark_given_in_their_turn_says_end_phase_when_the_card_does() {
    let mut g = leader_scene(ROCKS, 6, P1).hand(P0, &["OP15-029"]).rested_field(P0, &["OP14-033"]).field(P1, &["EB01-018"]).build();
    let (attacker, perona) = (uid(&g, P1, ZoneKind::Characters, "EB01-018"), uid(&g, P0, ZoneKind::Characters, "OP14-033"));
    act(&mut g, Action::Attack(attacker));
    act(&mut g, Action::Pick(perona));
    act(&mut g, Action::Button { kind: ButtonKind::NoBlocker, choice: -1 });
    act(&mut g, Action::Button { kind: ButtonKind::ResolveAttack, choice: -1 });
    let mut lines = Vec::new();
    for _ in 0..8 {
        if let Some(l) = line(&g, P0) {
            lines.push(l);
        }
        if g.decision().options.contains(&Action::EndTurn) {
            break;
        }
        let a = g.decision().options.iter().copied().find(|a| matches!(a, Action::Pick(_) | Action::PickDon(_))).unwrap_or(g.decision().options[0]);
        act(&mut g, a);
    }
    let kuma: Vec<&String> = lines.iter().filter(|l| l.starts_with("Bartholomew Kuma")).collect();
    assert_eq!(kuma.len(), 1, "{lines:?}");
    assert!(kuma[0].ends_with("from being rested until the end of your opponent's next End Phase."), "{kuma:?}");

    let mut g = leader_scene("OP11-021", 3, P0).field(P0, &["OP11-034"]).field(P1, &["OP01-004"]).build();
    let hatchan = uid(&g, P0, ZoneKind::Characters, "OP11-034");
    act(&mut g, Action::Activate { card: hatchan, choice: 0 });
    assert_eq!(
        line(&g, P0).as_deref(),
        Some("Hatchan's effect, step 2 of 2: stop up to 1 of your opponent's Characters with a cost of 3 or less from being rested until the end of your opponent's next turn.")
    );
}
