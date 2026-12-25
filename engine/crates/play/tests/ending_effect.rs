//! The line that ends an effect names its card, whatever I know of that card by then: everybody saw
//! whose effect it was. Until 2026-12-20 it said "A card's effect ended." when the card had gone back
//! to the bot's hand and the bot had trashed the copy I had seen, so it told that the bot still held
//! another one (OP16-050 Miss Olive).

use optcg_cards::testing::set_db;
use optcg_core::testing::Scenario;
use optcg_core::{Action, Seat, ZoneKind};
use optcg_play::session::{Session, Waiting};

const FILLER: &str = "OP02-060";

/// The bot plays Miss Olive ("You may return 1 of your Characters to the hand: draw 2 cards, then trash
/// 1"), returns herself, and trashes her or the Miss Olive I never saw. My log.
fn log_when_the_bot_trashes(the_one_i_saw: bool) -> Vec<String> {
    let olive = "OP16-050";
    let g = Scenario::new(set_db("1.46b"), ["OP09-042", "OP17-039"])
        .turn(6, Seat::P1)
        .deck(Seat::P0, &[FILLER; 10])
        .deck(Seat::P1, &[FILLER; 10])
        .life(Seat::P0, &[FILLER; 3])
        .life(Seat::P1, &[FILLER; 3])
        .hand(Seat::P1, &[olive, olive, FILLER])
        .don(Seat::P0, 5, 0, 5)
        .don(Seat::P1, 10, 0, 0)
        .build();
    let hand = g.zone(Seat::P1, ZoneKind::Hand);
    let (played, unseen) = (hand[0].0, hand[1].0);
    let mut s = Session::around(g, Seat::P0);
    assert!(s.bot_plays(Action::Deploy(played)));
    let mut trashed = false;
    for _ in 0..12 {
        let options = s.game().decision().options.clone();
        if !matches!(s.waiting(), Waiting::Bot) || options.contains(&Action::EndTurn) {
            break;
        }
        let back = s.game().zone(Seat::P1, ZoneKind::Hand).iter().any(|&(u, _)| u == played);
        let want = Action::Pick(if back && !the_one_i_saw { unseen } else { played });
        trashed |= back && options.contains(&want);
        assert!(s.bot_plays(if options.contains(&want) { want } else { options[0] }));
    }
    assert!(trashed, "the bot trashed the Miss Olive this is about");
    s.log().iter().map(|l| l.text.clone()).collect()
}

#[test]
fn the_end_of_an_effect_does_not_tell_which_like_card_was_trashed() {
    let (seen, unseen) = (log_when_the_bot_trashes(true), log_when_the_bot_trashes(false));
    assert_eq!(seen, unseen);
    assert!(seen.contains(&"Miss Olive's effect ended.".to_owned()), "{seen:?}");
}
