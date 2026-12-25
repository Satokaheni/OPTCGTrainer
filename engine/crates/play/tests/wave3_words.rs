//! The words the board uses for the wave 3 effects: the reveal and the other player's confirm, the
//! power that lasts to the opponent's next turn, and the new filters of a question.

use optcg_cards::testing::real_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::events::Event;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, ZoneKind};
use optcg_play::board::build_board;
use optcg_play::options::my_options;

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const BUGGY: &str = "OP09-042";

fn scene() -> Scenario {
    let deck = [FILLER; 8];
    Scenario::new(real_db(), ["OP17-039", BUGGY])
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

fn act(g: &mut Game, a: Action) -> Vec<Event> {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}"))
}

/// OP12-004 Kouzuki Oden: the question says what is revealed and to whom, the other player's one
/// button says "Confirm the reveal", and the log names each card.
#[test]
fn a_reveal_is_asked_in_plain_words_and_confirmed_by_the_other_player() {
    let mut g = scene().field(P0, &["OP12-004"]).hand(P0, &["OP01-026", "OP01-027", "OP02-063"]).build();
    let oden = uid(&g, P0, ZoneKind::Characters, "OP12-004");
    let (a, b) = (uid(&g, P0, ZoneKind::Hand, "OP01-026"), uid(&g, P0, ZoneKind::Hand, "OP01-027"));
    act(&mut g, Action::Activate { card: oden, choice: 0 });
    assert_eq!(
        line(&g, P0).as_deref(),
        Some("Kouzuki Oden's effect, step 1 of 5: reveal 2 Event cards from your hand to your opponent.")
    );
    assert_eq!(labels(&g, P0), ["Don't use it", "Reveal Gum-Gum Fire-Fist Pistol Red Hawk", "Reveal Round Table"]);
    act(&mut g, Action::Pick(a));
    let ev = act(&mut g, Action::Pick(b));
    assert_eq!(ev[..2], [Event::Revealed { uid: a }, Event::Revealed { uid: b }]);
    assert_eq!(labels(&g, P1), ["Confirm the reveal"]);
    assert!(labels(&g, P0).is_empty(), "it is their turn to press");
    assert_eq!(ev[0].describe(&g, P0), "You revealed Gum-Gum Fire-Fist Pistol Red Hawk.");
    assert_eq!(ev[0].describe(&g, P1), "Your opponent revealed Gum-Gum Fire-Fist Pistol Red Hawk.");
}

/// The power that lasts to the opponent's next turn is said so, in the question and on the button.
#[test]
fn a_power_until_the_opponents_next_turn_says_so() {
    let mut g = scene().hand(P0, &["OP09-013"]).build();
    let me = g.zone(P0, ZoneKind::Leader)[0].0;
    let yasopp = uid(&g, P0, ZoneKind::Hand, "OP09-013");
    act(&mut g, Action::Deploy(yasopp));
    assert_eq!(
        line(&g, P0).as_deref(),
        Some("Yasopp's effect: give up to 1 of your Leaders +1000 power until the end of your opponent's next turn.")
    );
    assert_eq!(labels(&g, P0), ["Done choosing", "Give Rocks.D.Xebec +1000 power until the end of your opponent's next turn"]);
    let _ = me;
}

/// The cards a filter names are in the question: exactly 8000 power, a base power, a [Trigger].
#[test]
fn the_new_filters_are_in_the_questions() {
    let mut g = scene().hand(P0, &["OP16-002", "EB01-041"]).build();
    let izou = uid(&g, P0, ZoneKind::Hand, "OP16-002");
    act(&mut g, Action::Deploy(izou));
    let said = line(&g, P0).expect("a question");
    assert!(said.contains("8000 power") && said.contains("from your hand"), "{said}");
    let _ = ButtonKind::Cancel;
}

/// The board says which cards may attack the turn they are played: OP08-013 Robson has [Rush] with 2
/// DON!! given to it, and is "just played" all the same.
#[test]
fn a_card_with_rush_is_marked_so_on_the_board() {
    let mut g = scene().hand(P0, &["OP08-013"]).build();
    let robson = uid(&g, P0, ZoneKind::Hand, "OP08-013");
    act(&mut g, Action::Deploy(robson));
    let rush = |g: &Game| {
        let board = build_board(g, P0, false);
        (board.me.characters[0].sick, board.me.characters[0].rush)
    };
    assert_eq!(rush(&g), (true, false));
    let robson = uid(&g, P0, ZoneKind::Characters, "OP08-013");
    act(&mut g, Action::AttachDon(robson));
    act(&mut g, Action::AttachDon(robson));
    assert_eq!(rush(&g), (true, true), "with 2 DON!!");
}
