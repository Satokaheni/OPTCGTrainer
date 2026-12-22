//! The words the board uses for the wave 2 effects: the question of a DON!! price, what each DON!!
//! pick does, the piles and holders that take a click, and the log lines of the new deeds.

use optcg_cards::testing::real_db;
use optcg_core::actions::{Action, ButtonKind, DonSpot};
use optcg_core::events::Event;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, ZoneKind};
use optcg_play::board::build_board;
use optcg_play::options::my_options;

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const BUGGY: &str = "OP09-042";

fn scene(leader: &str) -> Scenario {
    let deck = [FILLER; 8];
    Scenario::new(real_db(), [leader, BUGGY])
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 5, 3, 2)
        .don(P1, 6, 3, 1)
}

fn labels(g: &Game) -> Vec<String> {
    my_options(g, P0).into_iter().map(|o| o.label).collect()
}

fn line(g: &Game) -> Option<String> {
    build_board(g, P0, false).step.map(|s| s.text)
}

fn act(g: &mut Game, a: Action) -> Vec<Event> {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}"))
}

fn leader(g: &Game, seat: Seat) -> optcg_core::Uid {
    g.zone(seat, ZoneKind::Leader)[0].0
}

/// OP08-057 King: "DON!! -2". The question says what is returned, each pick says which DON!!, and
/// no key of the sim's data is on the screen.
#[test]
fn a_don_minus_price_is_asked_in_plain_words() {
    let mut g = scene("OP08-057").build();
    let me = leader(&g, P0);
    act(&mut g, Action::AttachDon(me));
    act(&mut g, Action::Activate { card: me, choice: 0 });
    assert_eq!(
        line(&g).as_deref(),
        Some("King's effect, step 1 of 4: choose 2 DON!! to return to your DON!! deck. 2\u{a0}left.")
    );
    assert_eq!(
        labels(&g),
        [
            "Don't use it",
            "Return a DON!! given to King to your DON!! deck",
            "Return an active DON!! to your DON!! deck",
            "Return a rested DON!! to your DON!! deck",
        ]
    );
}

/// The board shows which piles and holders take a click: the DON!! of the cost area by kind, and
/// the Leader that holds one.
#[test]
fn the_board_lists_the_piles_and_holders_that_take_a_click() {
    let mut g = scene("OP08-057").build();
    let me = leader(&g, P0);
    act(&mut g, Action::AttachDon(me));
    act(&mut g, Action::Activate { card: me, choice: 0 });
    let board = build_board(&g, P0, false);
    let spots: Vec<DonSpot> = board.me.don_picks.iter().map(|p| p.spot).collect();
    assert_eq!(
        spots,
        [
            DonSpot::Given(me),
            DonSpot::Active { seat: P0, held: false },
            DonSpot::Rested { seat: P0, held: false },
        ]
    );
    assert!(board.opp.don_picks.is_empty());
    assert_eq!((board.me.don_held_active, board.me.don_held_rested), (0, 0));
    let first = &board.me.don_picks[0];
    assert!(g.decision().options[first.index] == Action::PickDon(first.spot), "the index is the option's");
}

/// OP17-020 Shanks, the DON!! branch: resting a DON!! is asked as a rest, and the DON!! of the
/// opponent's that an effect holds is said to stay rested.
#[test]
fn resting_and_holding_a_don_say_what_they_do() {
    let mut g = scene("OP17-020").build();
    let me = leader(&g, P0);
    act(&mut g, Action::Activate { card: me, choice: 0 });
    act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: 1 });
    assert_eq!(
        line(&g).as_deref(),
        Some("Shanks's effect, step 4 of 5: rest 1 of your active DON!! cards.")
    );
    assert_eq!(labels(&g), ["Don't use it", "Rest an active DON!!"]);
}

/// OP07-026 Jewelry Bonney: a DON!! of the opponent's cost area, rested.
#[test]
fn holding_the_opponents_rested_don_is_said_so() {
    let mut g = scene("OP17-020").hand(P0, &["OP07-026"]).build();
    let bonney = uid(&g, P0, ZoneKind::Hand, "OP07-026");
    act(&mut g, Action::Deploy(bonney));
    assert!(labels(&g).contains(&"Keep a rested DON!! of your opponent's from becoming active".to_owned()), "{:?}", labels(&g));
    let _ = P1;
}

/// The log lines of the new deeds read as sentences.
#[test]
fn the_new_deeds_have_log_lines() {
    let g = scene("OP17-020").build();
    let me = leader(&g, P0);
    for (event, text) in [
        (Event::DonToDeck { spot: DonSpot::Active { seat: P0, held: false } }, "You returned 1 DON!! to the DON!! deck."),
        (Event::DonActivated { seat: P0, n: 1 }, "You set 1 DON!! active."),
        (Event::Activated { uid: me }, "Shanks was set active."),
        (Event::Frozen { uid: me }, "Shanks will not become active in the next Refresh Phase."),
    ] {
        assert_eq!(event.describe(&g, P0), text);
    }
}
