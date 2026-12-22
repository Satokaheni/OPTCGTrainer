//! [Trigger] "add this card to your hand" (ST09-002, ST09-009, OP07-102, OP12-109, OP12-113): the
//! card is in no area while its effect resolves, and the step must still put it in the hand.

use optcg_cards::testing::set_db;
use optcg_core::testing::Scenario;
use optcg_core::{Action, Event, Game, Seat, Uid, ZoneKind};

const F: &str = "OP02-060";
const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;

/// P0 hits P1's Life card `id` with the Leader and activates its [Trigger], answering every
/// question with the first target. Returns the game, the card and the events its moves told.
fn use_trigger(id: &str, target: bool) -> (Game, Uid, Vec<Event>) {
    let db = set_db("1.46b");
    let mut g = Scenario::new(db.clone(), ["OP09-042", "OP17-039"])
        .turn(6, P0)
        .deck(P0, &[F; 10])
        .deck(P1, &[F; 10])
        .life(P0, &[F; 3])
        .life(P1, &[id, F, F])
        .field(P0, if target { &[F] } else { &[] })
        .don(P0, 10, 0, 0)
        .don(P1, 5, 0, 5)
        .build();
    let card = g.zone(P1, ZoneKind::Life).into_iter().find(|(_, c)| db.def(*c).id == id).expect("the card").0;
    let leader = g.zone(P0, ZoneKind::Leader)[0].0;
    for _ in 0..5 {
        g.apply(&Action::AttachDon(leader)).expect("a DON!! is given");
    }
    g.apply(&Action::Attack(leader)).expect("the Leader attacks");
    let (mut events, mut used) = (Vec::new(), false);
    for _ in 0..30 {
        if g.decision().options.contains(&Action::EndTurn) {
            break;
        }
        let d = g.decision().clone();
        let at = |f: &dyn Fn(&str) -> bool| d.labels.iter().position(|l| f(l));
        let i = at(&|l| l.contains("Activate the [Trigger]"))
            .or(at(&|l| l.starts_with("Attack ")))
            .or(d.options.iter().position(|o| matches!(o, Action::Pick(_))))
            .unwrap_or(0);
        used |= d.labels[i].contains("[Trigger]");
        events.extend(g.apply(&d.options[i]).expect("an offered move"));
    }
    assert!(used, "{id}: the [Trigger] was used");
    (g, card, events)
}

fn place(g: &Game, seat: Seat, uid: Uid) -> Option<ZoneKind> {
    ZoneKind::ALL.into_iter().find(|&z| g.zone(seat, z).iter().any(|x| x.0 == uid))
}

#[test]
fn a_trigger_that_adds_its_own_card_to_the_hand_does_so() {
    for id in ["ST09-009", "ST09-002", "OP07-102", "OP12-109", "OP12-113"] {
        for target in [true, false] {
            let (g, card, events) = use_trigger(id, target);
            assert_eq!(place(&g, P1, card), Some(ZoneKind::Hand), "{id} target={target}: the card goes to the hand");
            assert_eq!(g.card(card).known, [optcg_core::knowledge::Knowledge::FULL; 2], "{id}: both players saw it");
            assert!(
                events.iter().any(|e| matches!(e, Event::Moved { uid, to: ZoneKind::Hand, visible_to: [true, true], .. } if *uid == card)),
                "{id}: its move to the hand is told to both"
            );
            assert!(
                !events.iter().any(|e| matches!(e, Event::Moved { uid, to: ZoneKind::Trash, .. } if *uid == card)),
                "{id}: it is not trashed"
            );
            assert_eq!(g.view(P0).opp_known_hand.values().sum::<u8>(), 1, "{id}: P0 sees the card in P1's hand");
        }
    }
}

/// The other step of a [Trigger] that acts on its own card (every [Trigger] of the 1.46b data was
/// read: only `SendToHand` and `DeploySelf` name the card, besides the `TrashSelf` of the price,
/// which the engine does when the effect ends): the card plays itself.
#[test]
fn a_trigger_that_plays_its_own_card_does_so_and_is_not_trashed() {
    let (g, card, events) = use_trigger("OP15-103", false);
    assert_eq!(place(&g, P1, card), Some(ZoneKind::Characters));
    assert!(!events.iter().any(|e| matches!(e, Event::Moved { uid, to: ZoneKind::Trash, .. } if *uid == card)));
}

/// A [Trigger] with only a price and an effect on other cards is trashed after it resolves.
#[test]
fn a_trigger_that_does_nothing_with_its_own_card_is_trashed() {
    let (g, card, _) = use_trigger("EB01-051", false);
    assert_eq!(place(&g, P1, card), Some(ZoneKind::Trash));
}
