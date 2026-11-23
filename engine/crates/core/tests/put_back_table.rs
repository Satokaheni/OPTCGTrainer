//! A put-back of the cards looked at keeps them where they are until Finalize, as the sim does:
//! a pick moves that card to just after the cards already placed in `shown`, and the deck changes
//! only at Finalize (D003). The scenario of `screen_reads.rs` for OP09-056 (bottom), and a
//! Streusen (OP17-050) that looks at 4 cards instead of 2, for the top.

use optcg_cards::CardDb;
use optcg_cards::repo_path;
use optcg_cards::testing::{real_db, test_db};
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::events::Event;
use optcg_core::knowledge::Knowledge;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};
use std::sync::Arc;

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";

fn act(g: &mut Game, a: Action) -> Vec<Event> {
    g.apply(&a)
        .unwrap_or_else(|e| panic!("{a:?} was refused: {e}"))
}

fn deck_uids(g: &Game, seat: Seat) -> Vec<Uid> {
    g.zone(seat, ZoneKind::Deck)
        .into_iter()
        .map(|(u, _)| u)
        .collect()
}

fn finalize() -> Action {
    Action::Button {
        kind: ButtonKind::FinalizeTopDeck,
        choice: -1,
    }
}

fn moved(ev: &[Event]) -> Vec<Uid> {
    ev.iter()
        .filter_map(|e| match e {
            Event::Moved {
                uid,
                from: ZoneKind::Deck,
                to: ZoneKind::Deck,
                ..
            } => Some(*uid),
            _ => None,
        })
        .collect()
}

/// OP09-056 looks at 4 and takes the fourth into hand, so the other three are put back at the
/// bottom. Returns the game and the three, in look order.
fn bottom_put_back() -> (Game, [Uid; 3]) {
    let deck = [
        FILLER, "OP02-053", "OP16-056", "EB05-021", FILLER, FILLER, FILLER,
    ];
    let mut g = Scenario::new(real_db(), ["OP09-042", "OP17-039"])
        .turn(3, P0)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .hand(P0, &["OP09-056"])
        .deck(P0, &deck)
        .don(P0, 10, 0, 0)
        .build();
    let mr3 = uid(&g, P0, ZoneKind::Hand, "OP09-056");
    let look = deck_uids(&g, P0);
    act(&mut g, Action::Deploy(mr3));
    act(&mut g, Action::Pick(look[3]));
    (g, [look[0], look[1], look[2]])
}

#[test]
fn a_bottom_pick_leaves_the_deck_and_moves_the_card_first_in_shown() {
    let (mut g, [a, b, c]) = bottom_put_back();
    let before = deck_uids(&g, P0);
    assert_eq!(g.shown(), [a, b, c]);

    let ev = act(&mut g, Action::Pick(b));
    assert_eq!(deck_uids(&g, P0), before, "the deck is untouched by a pick");
    assert_eq!(
        g.shown(),
        [b, a, c],
        "the placed card first, the rest as laid out"
    );
    assert!(moved(&ev).is_empty(), "nothing moves before Finalize");

    act(&mut g, Action::Pick(c));
    assert!(g.shown().is_empty(), "one card left: every card is placed");
}

#[test]
fn a_bottom_put_back_ends_in_the_order_picked_then_the_rest() {
    // The end order is what the engine gave before picks were deferred.
    let (mut g, [a, b, c]) = bottom_put_back();
    let rest = deck_uids(&g, P0)[3..].to_vec();
    let mut events = act(&mut g, Action::Pick(b));
    events.extend(act(&mut g, finalize()));
    assert_eq!(deck_uids(&g, P0), [rest.clone(), vec![b, a, c]].concat());
    assert_eq!(
        moved(&events),
        [b, a, c],
        "each card moved once, in that order"
    );
    for u in [a, b, c] {
        assert_eq!(g.card(u).known[0], Knowledge::FULL);
        assert_eq!(g.card(u).known[1], Knowledge::NONE);
    }

    let (mut g, [a, b, c]) = bottom_put_back();
    act(&mut g, Action::Pick(c));
    act(&mut g, Action::Pick(a));
    assert_eq!(deck_uids(&g, P0), [rest, vec![c, a, b]].concat());
}

/// OP17-050 with its look raised to 4 (`ZZ-050`), optionally revealing what it looks at.
fn streusen_db(reveal: bool) -> Arc<CardDb> {
    let dump =
        std::fs::read_to_string(repo_path("data/cards_dump.jsonl")).expect("card data reads");
    let line = dump
        .lines()
        .find(|l| l.starts_with("OP17-050\t"))
        .expect("Streusen is in the dump");
    let mut line = line
        .replace("OP17-050", "ZZ-050")
        .replace("\"StartTopDeck\":2", "\"StartTopDeck\":4");
    if reveal {
        let at = line.find("\"StartTopDeck\":4").expect("the look");
        let flag = "\"RevealTopDeckToOpponent\":false";
        let from = at + line[at..].find(flag).expect("its reveal flag");
        line.replace_range(from..from + flag.len(), "\"RevealTopDeckToOpponent\":true");
    }
    let mut lines = dump
        .lines()
        .filter(|l| {
            l.starts_with("OP09-042\t")
                || l.starts_with("OP17-039\t")
                || l.starts_with("OP02-060\t")
        })
        .collect::<Vec<_>>()
        .join("\n");
    lines.push('\n');
    lines.push_str(&line);
    test_db(&lines)
}

/// The four cards looked at, put back on top with the second choice. Returns the game and the cards
/// in look order, and the deck below them.
fn top_put_back(reveal: bool) -> (Game, [Uid; 4], Vec<Uid>) {
    let mut g = Scenario::new(streusen_db(reveal), ["OP09-042", "OP17-039"])
        .turn(3, P0)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .hand(P0, &["ZZ-050"])
        .don(P0, 10, 0, 0)
        .build();
    let streusen = uid(&g, P0, ZoneKind::Hand, "ZZ-050");
    let deck = deck_uids(&g, P0);
    act(&mut g, Action::Deploy(streusen));
    act(
        &mut g,
        Action::Button {
            kind: ButtonKind::V3Choice,
            choice: 1,
        },
    );
    (g, [deck[0], deck[1], deck[2], deck[3]], deck[4..].to_vec())
}

#[test]
fn a_top_pick_leaves_the_deck_and_moves_the_card_first_in_shown() {
    let (mut g, [a, b, c, d], _) = top_put_back(false);
    let before = deck_uids(&g, P0);
    assert_eq!(g.shown(), [a, b, c, d]);

    act(&mut g, Action::Pick(c));
    assert_eq!(deck_uids(&g, P0), before);
    assert_eq!(g.shown(), [c, a, b, d]);
    act(&mut g, Action::Pick(d));
    assert_eq!(deck_uids(&g, P0), before);
    assert_eq!(g.shown(), [c, d, a, b]);
}

#[test]
fn a_top_put_back_ends_in_the_order_picked_then_the_rest() {
    let (mut g, [a, b, c, d], rest) = top_put_back(false);
    act(&mut g, Action::Pick(c));
    act(&mut g, Action::Pick(d));
    act(&mut g, finalize());
    // Streusen then draws the card on top, which is the first one placed.
    assert_eq!(g.zone(P0, ZoneKind::Hand).len(), 1);
    assert_eq!(g.zone(P0, ZoneKind::Hand)[0].0, c);
    assert_eq!(deck_uids(&g, P0), [vec![d, a, b], rest].concat());
}

#[test]
fn a_top_put_back_with_no_pick_keeps_the_look_order() {
    let (mut g, [a, b, c, d], rest) = top_put_back(false);
    act(&mut g, finalize());
    assert_eq!(g.zone(P0, ZoneKind::Hand)[0].0, a);
    assert_eq!(deck_uids(&g, P0), [vec![b, c, d], rest].concat());
}

/// What the other seat can read while P0 arranges: its view, what it sees of the look list, and
/// its seat copy, as text.
fn other_seat_reads(g: &Game) -> String {
    let copy = g.seat_copy(P1, 99);
    let zones: Vec<_> = [P0, P1]
        .into_iter()
        .flat_map(|s| ZoneKind::ALL.iter().map(move |&z| (s, z)))
        .map(|(s, z)| copy.zone(s, z))
        .collect();
    format!(
        "{:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{:?}",
        g.view(P1),
        g.shown_to(P1),
        copy.put_back_table(),
        copy.shown_to(P0),
        copy.arranging(P0),
        copy.shown(),
        copy.effect(),
        copy.decision(),
        zones,
    )
}

#[test]
fn the_other_seat_cannot_tell_which_card_was_picked_first() {
    for reveal in [false, true] {
        let (mut x, [a, b, ..], _) = top_put_back(reveal);
        let (mut y, ..) = top_put_back(reveal);
        let (none, ..) = top_put_back(reveal);
        act(&mut x, Action::Pick(a));
        act(&mut y, Action::Pick(b));
        assert_ne!(x.shown(), y.shown(), "the looking seat's own list differs");
        let reads = other_seat_reads(&x);
        assert_eq!(reads, other_seat_reads(&y), "reveal: {reveal}");
        assert_eq!(reads, other_seat_reads(&none), "no pick shows: {reveal}");
    }
    let (mut x, [a, b, _]) = bottom_put_back();
    let (mut y, ..) = bottom_put_back();
    let (none, ..) = bottom_put_back();
    act(&mut x, Action::Pick(a));
    act(&mut y, Action::Pick(b));
    let reads = other_seat_reads(&x);
    assert_eq!(reads, other_seat_reads(&y));
    assert_eq!(reads, other_seat_reads(&none), "no pick shows");
}

#[test]
fn the_table_counts_the_placed_cards_only_while_arranging() {
    use optcg_core::effects::PutBackTable;
    let (mut g, [a, b, _]) = bottom_put_back();
    assert_eq!(
        g.put_back_table(),
        Some(PutBackTable {
            placed: 0,
            to_top: false
        })
    );
    act(&mut g, Action::Pick(b));
    assert_eq!(
        g.put_back_table(),
        Some(PutBackTable {
            placed: 1,
            to_top: false
        })
    );
    act(&mut g, Action::Pick(a));
    assert_eq!(g.put_back_table(), None, "one card left: all are placed");
    assert_eq!(g.zone(P0, ZoneKind::Hand).len(), 1);

    let (mut g, [a, ..], _) = top_put_back(false);
    assert_eq!(
        g.put_back_table(),
        Some(PutBackTable {
            placed: 0,
            to_top: true
        })
    );
    act(&mut g, Action::Pick(a));
    assert_eq!(
        g.put_back_table(),
        Some(PutBackTable {
            placed: 1,
            to_top: true
        })
    );
    act(&mut g, finalize());
    assert_eq!(g.put_back_table(), None);
}

/// The sim keeps the put-back open with one card left and asks for Finalize (the bridge sends it
/// as a forced decision). A game told to do the same stays at that prompt with the same table.
#[test]
fn a_game_that_waits_for_finalize_keeps_the_last_card_open() {
    use optcg_core::effects::PutBackTable;
    let (mut g, [a, b, c]) = bottom_put_back();
    let rest = deck_uids(&g, P0)[3..].to_vec();
    g.set_wait_for_finalize(true);
    act(&mut g, Action::Pick(c));
    act(&mut g, Action::Pick(a));
    assert_eq!(g.shown(), [c, a, b]);
    assert_eq!(
        g.put_back_table(),
        Some(PutBackTable {
            placed: 2,
            to_top: false
        })
    );
    assert_eq!(g.decision().options, [finalize()], "nothing left to choose");
    assert_eq!(deck_uids(&g, P0)[3..], rest[..], "the deck waits");
    act(&mut g, finalize());
    assert_eq!(deck_uids(&g, P0), [rest, vec![c, a, b]].concat());
    assert_eq!(g.put_back_table(), None);
}

/// A copy keeps the setting: it waits for Finalize as the game it was copied from does.
#[test]
fn a_copy_of_a_game_that_waits_for_finalize_still_waits() {
    let (mut g, [a, _, c]) = bottom_put_back();
    g.set_wait_for_finalize(true);
    for mut copy in [g.full_copy(), g.seat_copy(P0, 7)] {
        act(&mut copy, Action::Pick(c));
        act(&mut copy, Action::Pick(a));
        assert_eq!(copy.decision().options, [finalize()]);
        assert_eq!(copy.put_back_table().map(|t| t.placed), Some(2));
    }
}
