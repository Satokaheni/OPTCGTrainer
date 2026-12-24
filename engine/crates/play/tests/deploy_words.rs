//! While one of my Characters must make room, the board says which card is being played.

use optcg_cards::testing::real_db;
use optcg_core::testing::Scenario;
use optcg_core::{Action, Phase, Seat};
use optcg_play::session::Session;

const FILLER: &str = "OP17-045";

#[test]
fn the_status_names_the_card_waiting_for_room() {
    let db = real_db();
    let game = Scenario::new(db, ["OP17-039", "OP09-042"])
        .deck(Seat::P0, &[FILLER; 10])
        .deck(Seat::P1, &[FILLER; 10])
        .turn(5, Seat::P0)
        .field(Seat::P0, &[FILLER; 5])
        .hand(Seat::P0, &["OP17-046"])
        .don(Seat::P0, 10, 0, 0)
        .build();
    let mut session = Session::around(game, Seat::P0);
    let play = session
        .options()
        .iter()
        .find(|o| matches!(o.action, Action::Deploy(_)))
        .expect("the Character in my hand can be played")
        .index;
    let before = session.board(false).status;
    assert!(!before.contains("make room"), "{before}");
    let serial = session.serial();
    session.choose(serial, play).expect("plays it");
    assert_eq!(session.game().phase(), Phase::DeploySwap, "my area is full");
    let status = session.board(false).status;
    let name = session.board(false).me.hand.first().map(|b| b.name.clone()).expect("the card is still in my hand");
    assert!(status.contains("make room for") && status.contains(&name), "{status}");
    // Once a Character is trashed, the words are gone.
    let trash = session.options().iter().position(|o| matches!(o.action, Action::Pick(_))).expect("a Character to trash");
    let serial = session.serial();
    session.choose(serial, trash).expect("trashes it");
    assert!(!session.board(false).status.contains("make room"));
}
