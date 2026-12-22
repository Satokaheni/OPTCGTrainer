//! The words the board uses for the wave 1 effects: what a step asks, the buttons of a choice (no
//! key such as `Choice.1RestedDon` on the screen) and the log lines of the new deeds.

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
const MR1: &str = "OP02-063";
const BUGGY: &str = "OP09-042";
const ROCKS: &str = "OP17-039";

fn scene(leader: &str) -> Scenario {
    let deck = [FILLER; 8];
    Scenario::new(real_db(), [leader, BUGGY])
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 7, 0, 3)
        .don(P1, 10, 0, 0)
}

fn labels(g: &Game) -> Vec<String> {
    my_options(g, P0).into_iter().map(|o| o.label).collect()
}

fn line(g: &Game) -> Option<String> {
    build_board(g, P0, false).step.map(|s| s.text)
}

fn act(g: &mut Game, a: Action) -> Vec<Event> {
    g.apply(&a)
        .unwrap_or_else(|e| panic!("{a:?} was refused: {e}"))
}

fn leader(g: &Game, seat: Seat) -> optcg_core::Uid {
    g.zone(seat, ZoneKind::Leader)[0].0
}

#[test]
fn utas_two_choices_say_what_they_add() {
    let mut g = scene("OP06-001")
        .hand(P0, &["OP01-005"])
        .field(P1, &[MR1])
        .build();
    let (me, them) = (leader(&g, P0), leader(&g, P1));
    let film = uid(&g, P0, ZoneKind::Hand, "OP01-005");
    let mr1 = uid(&g, P1, ZoneKind::Characters, MR1);
    act(&mut g, Action::Attack(me));
    act(&mut g, Action::Pick(them));
    act(&mut g, Action::Pick(film));
    act(&mut g, Action::Pick(mr1));
    assert_eq!(labels(&g), ["Don't add a DON!!", "Add 1 DON!! and rest it"]);
}

#[test]
fn peronas_two_choices_say_what_they_do() {
    let mut g = scene("OP06-021").field(P1, &[MR1]).build();
    let me = leader(&g, P0);
    act(&mut g, Action::Activate { card: me, choice: 0 });
    assert_eq!(
        labels(&g),
        [
            "Don't use it",
            "Rest a Character with a cost of 4 or less",
            "Give a Character -1 cost"
        ]
    );
    act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: 0 });
    assert_eq!(
        line(&g).as_deref(),
        Some(
            "Perona's effect, step 2 of 3: rest up to 1 of your opponent's active Characters with a cost \
             of 4 or less."
        )
    );
    assert!(labels(&g).contains(&"Rest Mr. 1 (Daz Bonez)".to_owned()), "{:?}", labels(&g));
}

#[test]
fn a_rested_don_is_given_in_words() {
    let mut g = scene(ROCKS).field(P0, &["EB01-007"]).don(P0, 5, 3, 2).build();
    let yamato = uid(&g, P0, ZoneKind::Characters, "EB01-007");
    let ev = act(&mut g, Action::Activate { card: yamato, choice: 0 });
    assert_eq!(
        line(&g).as_deref(),
        Some("Yamato's effect: give up to 1 of your Leader or Characters a rested DON!!.")
    );
    assert!(labels(&g).contains(&"Give Yamato a rested DON!!".to_owned()), "{:?}", labels(&g));
    let ev: Vec<Event> = ev.into_iter().chain(act(&mut g, Action::Pick(yamato))).collect();
    let said: Vec<String> = ev.iter().map(|e| e.describe(&g, P0)).collect();
    assert!(said.contains(&"You gave 1 rested DON!! to Yamato.".to_owned()), "{said:?}");
}

#[test]
fn the_other_new_deeds_are_in_words() {
    let g = scene(ROCKS).field(P0, &[MR1]).build();
    let mr1 = uid(&g, P0, ZoneKind::Characters, MR1);
    let said = [
        Event::RestedDonAdded { seat: P0, n: 2 },
        Event::RestedDonAdded { seat: P1, n: 1 },
        Event::RestedByEffect { uid: mr1 },
    ]
    .map(|e| e.describe(&g, P0));
    assert_eq!(
        said,
        [
            "You added 2 rested DON!! to the cost area.",
            "Your opponent added 1 rested DON!! to the cost area.",
            "Mr. 1 (Daz Bonez) was rested."
        ]
    );
}

#[test]
fn a_card_that_plays_itself_into_a_full_field_asks_which_to_trash() {
    let mut g = scene(ROCKS)
        .turn(4, P1)
        .life(P0, &["OP07-008", FILLER])
        .field(P0, &[MR1, MR1, MR1, MR1, MR1])
        .field(P1, &["OP01-094"])
        .build();
    let (a, d) = (leader(&g, P1), leader(&g, P0));
    act(&mut g, Action::Attack(a));
    act(&mut g, Action::Pick(d));
    act(&mut g, Action::Button { kind: ButtonKind::NoBlocker, choice: -1 });
    act(&mut g, Action::Button { kind: ButtonKind::ResolveAttack, choice: -1 });
    act(&mut g, Action::Button { kind: ButtonKind::Trigger, choice: -1 });
    assert_eq!(
        line(&g).as_deref(),
        Some("Tanaka-San's effect: your Character area is full, so trash 1 of your Characters to make room.")
    );
    let l = labels(&g);
    assert_eq!(l[0], "Don't use it");
    assert!(l[1..].iter().all(|x| x == "Trash Mr. 1 (Daz Bonez) to make room"), "{l:?}");
}
