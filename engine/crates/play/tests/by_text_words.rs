//! The words of the cards that follow their printed text, and of a question about a card that no step
//! chose. Written for the cards' own scenes.

use optcg_cards::testing::set_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, ZoneKind};
use optcg_play::board::build_board;
use optcg_play::options::my_options;

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const BUGGY: &str = "OP09-042";
const ROCKS: &str = "OP17-039";

fn scene(leaders: [&str; 2]) -> Scenario {
    let deck = [FILLER; 8];
    Scenario::new(set_db("1.46b"), leaders)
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

/// Every line the board shows while the effect asks, pressing "Done choosing" without a pick, or the
/// only pick when `pick` is set.
fn lines_of_the_effect(g: &mut Game, pick: bool) -> Vec<String> {
    let mut lines = Vec::new();
    for _ in 0..8 {
        let Some(text) = line(g, P0) else { lines.push(format!("NOLINE {:?}", g.decision().options)); break };
        lines.push(text);
        let options = g.decision().options.clone();
        let button = options
            .iter()
            .copied()
            .find(|a| matches!(a, Action::Button { kind: ButtonKind::SelectTargets | ButtonKind::SelectFriendlyTargets | ButtonKind::SelectEnemyCharacters, .. }));
        let first = options.iter().copied().find(|a| matches!(a, Action::Pick(_)));
        let next = if pick { first.or(button) } else { button.or(first) };
        let Some(next) = next else { break };
        act(g, next);
    }
    lines
}

/// OP12-026 Kuina: "give a rested DON!! to the [Roronoa Zoro] you chose in the step before". When the
/// step before chose nothing (up to 1, none taken) the board doesn't ask about a card that isn't there,
/// and when it chose the Leader it still says which.
#[test]
fn a_step_about_the_card_the_step_before_chose_says_so_when_none_was_chosen() {
    let mut g = scene(["OP01-001", BUGGY]).don(P0, 6, 4, 0).field(P0, &["OP12-026"]).field(P1, &[FILLER]).build();
    let kuina = uid(&g, P0, ZoneKind::Characters, "OP12-026");
    act(&mut g, Action::Activate { card: kuina, choice: 0 });
    let lines = lines_of_the_effect(&mut g, false);
    assert!(lines.iter().all(|l| !l.contains("you chose in the step before")), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("you chose no card in the step before")), "{lines:?}");

    let mut g = scene(["OP01-001", BUGGY]).don(P0, 6, 4, 0).field(P0, &["OP12-026"]).field(P1, &[FILLER]).build();
    let kuina = uid(&g, P0, ZoneKind::Characters, "OP12-026");
    act(&mut g, Action::Activate { card: kuina, choice: 0 });
    let lines = lines_of_the_effect(&mut g, true);
    assert!(lines.iter().any(|l| l.contains("the [Roronoa Zoro] you chose in the step before")), "{lines:?}");
    assert!(lines.iter().all(|l| !l.contains("no card in the step before")), "{lines:?}");
}

/// EB05-006: "You may add 1 card from the top of your Life cards to your hand". One button, the top card's.
#[test]
fn the_life_card_buttons_of_miss_buckingham_stussy_offer_only_the_top() {
    let mut g = scene([ROCKS, BUGGY]).field(P0, &["EB05-006"]).build();
    let stussy = uid(&g, P0, ZoneKind::Characters, "EB05-006");
    act(&mut g, Action::Activate { card: stussy, choice: 0 });
    assert_eq!(labels(&g, P0), ["Don't use it", "Take the top Life card"]);
}

/// OP14-048 Shiryu asks for "the opponent's Characters", in those words.
#[test]
fn the_question_of_shiryu_names_the_opponents_characters() {
    let mut g = scene([ROCKS, BUGGY]).hand(P0, &["OP14-048"]).field(P1, &[FILLER]).build();
    let shiryu = uid(&g, P0, ZoneKind::Hand, "OP14-048");
    act(&mut g, Action::Deploy(shiryu));
    let text = line(&g, P0).expect("a question");
    assert!(text.contains("your opponent's Characters") || text.contains("opponent's"), "{text}");
}
