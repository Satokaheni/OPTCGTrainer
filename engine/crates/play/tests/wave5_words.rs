//! The words the board uses for the wave 5 effects: a card added to the Life cards face up or
//! down, a card shown and added, a Character set active and given [Blocker], and the buttons of the
//! choices that take a Life card. Written for the cards' own steps, in the cards' own scenes.

use optcg_cards::testing::set_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, ZoneKind};
use optcg_play::board::build_board;
use optcg_play::log::event_text;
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
        .life(P0, &["OP02-061", "OP02-062", "OP02-063"])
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

/// OP10-103 Capone: the choice names the end of the Life cards, and the card added goes "face up".
#[test]
fn a_card_added_to_the_life_cards_says_face_up_or_face_down() {
    let mut g = scene([ROCKS, BUGGY]).hand(P0, &["OP10-103", "OP02-043"]).build();
    let capone = uid(&g, P0, ZoneKind::Hand, "OP10-103");
    act(&mut g, Action::Deploy(capone));
    assert_eq!(labels(&g, P0), ["Don't use it", "Take the bottom Life card", "Take the top Life card"]);
    act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: 1 });
    assert_eq!(
        line(&g, P0).as_deref(),
        Some("Capone \"Gang\" Bege's effect, step 5 of 5: add up to 1 {Supernovas} type Character card from your hand to the top of your Life cards face up.")
    );
    assert_eq!(labels(&g, P0), ["Done choosing", "Add Roronoa Zoro to the top of your Life cards face up"]);

    let mut g = scene([ROCKS, BUGGY]).hand(P0, &["OP10-119", "OP02-043"]).build();
    let law = uid(&g, P0, ZoneKind::Hand, "OP10-119");
    act(&mut g, Action::Deploy(law));
    assert_eq!(
        line(&g, P0).as_deref(),
        Some("Trafalgar Law's effect, step 1 of 2: reveal up to 1 {Supernovas} type Character card from your hand to your opponent and add it to the top of your Life cards face down.")
    );
    assert_eq!(labels(&g, P0), ["Done choosing", "Reveal Roronoa Zoro and add it to the top of your Life cards face down"]);
}

/// OP10-099 Kid sets a Character active and gives it [Blocker] in one step; OP07-097 Vegapunk asks
/// "play or add" and EB04-001 Bonney "take or not", each button in plain words.
#[test]
fn a_step_that_does_two_things_and_the_choices_of_the_life_cards_have_words() {
    let mut g = scene(["OP10-099", BUGGY]).rested_field(P0, &["OP02-043"]).build();
    act(&mut g, Action::EndTurn);
    assert_eq!(labels(&g, P0), ["Don't use it", "Use Eustass \"Captain\" Kid's effect"]);
    act(&mut g, Action::Button { kind: ButtonKind::UseV3OnPlay, choice: -1 });
    assert_eq!(labels(&g, P0), ["Done choosing", "Set Roronoa Zoro active and give it [Blocker] until the end of your opponent's next turn"]);

    let mut g = scene(["OP07-097", BUGGY]).hand(P0, &["OP12-104"]).build();
    let me = g.zone(P0, ZoneKind::Leader)[0].0;
    act(&mut g, Action::Activate { card: me, choice: 1 });
    assert_eq!(labels(&g, P0), ["Play it", "Add it to the top of your Life cards face up"]);

    let mut g = scene(["EB04-001", BUGGY]).field(P1, &[FILLER]).build();
    let me = g.zone(P0, ZoneKind::Leader)[0].0;
    act(&mut g, Action::Activate { card: me, choice: 1 });
    let victim = g.zone(P1, ZoneKind::Characters)[0].0;
    act(&mut g, Action::Pick(victim));
    assert_eq!(labels(&g, P0), ["Don't add a Life card to your hand", "Take the top Life card"]);
    let _ = P1;
}

/// The words of a take and a flip, from both seats (review I1): "your" for the reader's own Life cards,
/// "their" for the other's, in plain English. The simple log drops the move of the taken card, so
/// its line names the card when the reader knows it (a face-up card, Law's) and never otherwise.
#[test]
fn a_take_and_a_flip_read_in_plain_english_from_both_seats() {
    let lines = |g: &mut Game, a: Action| -> Vec<[String; 2]> {
        let ev = g.apply(&a).unwrap_or_else(|e| panic!("{a:?}: {e}"));
        ev.iter().map(|e| [P0, P1].map(|me| event_text(e, &ev, g, me))).collect()
    };
    let mut g = scene(["EB01-040", BUGGY]).build();
    let kyros = g.zone(P0, ZoneKind::Leader)[0].0;
    let said = lines(&mut g, Action::Activate { card: kyros, choice: 0 });
    let flip = said.iter().find(|l| l[0].contains("face up")).expect("the flip line");
    assert_eq!(flip[0], "You turned Morley, one of your Life cards, face up.");
    assert_eq!(flip[1], "Your opponent turned Morley, one of their Life cards, face up.");

    // The taker knows the card it added; the other seat does only when it lay face up.
    for (top, face_up, mine, theirs) in [
        (true, false, "You added Morley, the top card of your Life cards, to your hand.", "Your opponent added the top card of their Life cards to their hand."),
        (false, false, "You added Morley, the bottom card of your Life cards, to your hand.", "Your opponent added the bottom card of their Life cards to their hand."),
        (true, true, "You added Morley, the top card of your Life cards, to your hand.", "Your opponent added Morley, the top card of their Life cards, to their hand."),
    ] {
        let mut g = scene([ROCKS, BUGGY]).hand(P0, &["OP07-110"]).life_face_up(P0, if face_up { &[0] } else { &[] }).build();
        if !top {
            g = scene([ROCKS, BUGGY]).hand(P0, &["OP07-110"]).life(P0, &["OP02-061"]).build();
        }
        let york = uid(&g, P0, ZoneKind::Hand, "OP07-110");
        act(&mut g, Action::Deploy(york));
        let said = lines(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: i8::from(top) });
        let take = said.iter().find(|l| l[0].contains("Life cards")).expect("the take line");
        assert_eq!(take[0], mine);
        assert_eq!(take[1], theirs);
    }
}

/// EB04-060 Hawk Gatling: the data's cost is 0 and the first step rests 2 DON!!, so the why-not line
/// says what is needed (review M3).
#[test]
fn a_card_that_rests_don_as_its_price_says_how_many_it_needs() {
    let g = scene([ROCKS, BUGGY]).hand(P0, &["EB04-060"]).don(P0, 1, 9, 0).build();
    let event = uid(&g, P0, ZoneKind::Hand, "EB04-060");
    let why = g.why_not(&Action::Activate { card: event, choice: 0 }).expect("refused");
    assert_eq!(why.text, "Gum-Gum Hawk Gatling needs 2 active DON!! and you have 1.");
}

/// ST01-011 Brook: "[On Play] Give up to 2 rested DON!! cards to your Leader or 1 of your Characters."
/// The second step gives the card of the first one another: the question says so in plain words, not
/// "the same card as in the step before" glued to the end of the noun.
#[test]
fn a_second_rested_don_for_the_card_of_the_step_before_asks_in_plain_words() {
    let mut g = scene([ROCKS, BUGGY]).hand(P0, &["ST01-011"]).don(P0, 5, 5, 0).build();
    let brook = uid(&g, P0, ZoneKind::Hand, "ST01-011");
    act(&mut g, Action::Deploy(brook));
    let me = g.zone(P0, ZoneKind::Leader)[0].0;
    act(&mut g, Action::Pick(me));
    assert_eq!(
        line(&g, P0).as_deref(),
        Some("Brook's effect, step 2 of 2: give a rested DON!! to the card you chose in the step before.")
    );
}
