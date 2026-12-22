//! Repairs after the review of the new cards (sim 1.46b): what a seat is shown of the other seat's
//! look list, and a step that must be done in full with fewer cards than it asks for.

use optcg_cards::testing::set_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Event, Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";

fn base(leaders: [&str; 2]) -> Scenario {
    Scenario::new(set_db("1.46b"), leaders)
        .turn(3, P0)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .life(P0, &[FILLER; 2])
        .life(P1, &[FILLER; 2])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

fn act(g: &mut Game, a: Action) -> Vec<Event> {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?}: {e}; offered {:?}", g.decision().labels))
}

fn picks(g: &Game) -> Vec<Uid> {
    g.decision().options.iter().filter_map(|a| if let Action::Pick(u) = *a { Some(u) } else { None }).collect()
}

fn ids(g: &Game, s: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone(s, z).into_iter().map(|(u, _)| u).collect()
}

fn names(g: &Game, uids: &[Uid]) -> Vec<String> {
    uids.iter().map(|&u| g.db().def(g.card(u).card).name.clone()).collect()
}

const BROOK_TRASH: [&str; 3] = ["OP02-061", "OP02-062", "OP02-063"];

/// P0 plays OP06-092 Brook: P1 puts 3 cards of its trash at the bottom of its deck in an order P0
/// doesn't know (CR 3-1-8). On its turn P1 plays OP06-050 Tashigi, which looks at 5 cards. Returns
/// the game at the start of that look, Brook's three cards (P0 knew them by name until P1's draw
/// on its turn: it knows nothing of them now) and the events up to there.
fn p1_looks_at_cards_p0_knows_by_name() -> (Game, Vec<Uid>, Vec<Event>) {
    let mut g = base(["OP17-039", "OP09-042"])
        .deck(P1, &[FILLER; 4])
        .hand(P0, &["OP06-092"])
        .hand(P1, &["OP06-050"])
        .trash(P1, &BROOK_TRASH)
        .build();
    let brook = uid(&g, P0, ZoneKind::Hand, "OP06-092");
    act(&mut g, Action::Deploy(brook));
    let second = g.decision().options.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::V3Choice, choice: 1 })).expect("the second choice");
    act(&mut g, second);
    let mut placed = Vec::new();
    while g.effect().is_some() {
        let p = *picks(&g).last().expect("a card to place");
        placed.push(p);
        act(&mut g, Action::Pick(p));
    }
    act(&mut g, Action::EndTurn);
    for _ in 0..6 {
        if g.decision().actor == P1 && g.decision().options.contains(&Action::EndTurn) {
            break;
        }
        let a = g.decision().options[0];
        act(&mut g, a);
    }
    let tashigi = uid(&g, P1, ZoneKind::Hand, "OP06-050");
    let ev = act(&mut g, Action::Deploy(tashigi));
    assert_eq!(g.shown().len(), 5);
    assert!(g.shown().iter().filter(|u| placed.contains(u)).count() >= 2, "some of Brook's cards are among the five");
    // P1 drew a card on its turn: P0 can't tell whether it was one of the three, so it no longer
    // knows the name of any of them (what a seat knows by name only is lost, one copy of each
    // identity, whenever a card leaves that deck unseen).
    for &u in &placed {
        let k = g.card(u).known[0];
        assert!(!k.identity && !k.position, "P0 knows nothing of it after the draw: {k:?}");
    }
    (g, placed, ev)
}

#[test]
fn the_other_player_is_shown_no_card_of_a_look_it_knows_by_name_only() {
    let (g, _, _) = p1_looks_at_cards_p0_knows_by_name();
    assert!(g.shown_to(P0).is_empty());
    assert_eq!(g.shown_to(P1), g.shown());
}

#[test]
fn the_other_player_reads_no_name_of_those_cards_in_the_log() {
    let (mut g, placed, mut events) = p1_looks_at_cards_p0_knows_by_name();
    for _ in 0..12 {
        if g.effect().is_none() {
            break;
        }
        let a = *g.decision().options.iter().find(|a| matches!(a, Action::Button { .. })).unwrap_or(&g.decision().options[0]);
        events.extend(act(&mut g, a));
    }
    assert!(g.effect().is_none(), "the look is over");
    let secret = names(&g, &placed);
    let mut moved = 0;
    for e in &events {
        let line = e.describe(&g, P0);
        if matches!(e, Event::Moved { from: ZoneKind::Deck, .. }) {
            moved += 1;
        }
        for n in &secret {
            assert!(!line.contains(n.as_str()), "{line}");
        }
    }
    assert!(moved >= 4, "the cards left the deck: {moved}");
}

/// ST12-013 Zeff reveals the top card in his [When Attacking] effect: both players know it.
#[test]
fn zeffs_attack_reveals_the_top_card_to_both() {
    let mut g = base(["OP17-039", "OP09-042"]).field(P0, &["ST12-013"]).build();
    let zeff = ids(&g, P0, ZoneKind::Characters)[0];
    let top = ids(&g, P0, ZoneKind::Deck)[0];
    act(&mut g, Action::Attack(zeff));
    let target = ids(&g, P1, ZoneKind::Leader)[0];
    act(&mut g, Action::Pick(target));
    for _ in 0..6 {
        if g.shown() == [top] {
            break;
        }
        let b = g.decision().options.iter().copied().find(|a| matches!(a, Action::Button { .. })).expect("a button");
        act(&mut g, b);
    }
    assert_eq!(g.shown(), [top], "{:?}", g.decision().labels);
    assert!(g.card(top).known[1].identity);
    assert_eq!(g.shown_to(P1), [top]);
}

/// OP12-046 Zephyr and OP11-083 Caribou: "[On Play] Trash 2 cards from your hand". With one other
/// card in the hand it is trashed (CR 1-3-2), and with more the two chosen are.
#[test]
fn a_step_that_must_be_done_in_full_takes_the_cards_there_are() {
    for card in ["OP12-046", "OP11-083"] {
        for in_hand in [1usize, 2, 3] {
            let mut g = base(["OP17-039", "OP09-042"]).hand(P0, &[card]).hand(P0, &[card, FILLER, FILLER, FILLER][..=in_hand]).build();
            let c = uid(&g, P0, ZoneKind::Hand, card);
            act(&mut g, Action::Deploy(c));
            let mut taken = 0;
            while g.effect().is_some() {
                let step = match picks(&g).first() {
                    Some(&p) if taken < 2 => {
                        taken += 1;
                        Action::Pick(p)
                    }
                    _ => g.decision().options.iter().copied().find(|a| matches!(a, Action::Button { .. })).expect("Done choosing"),
                };
                act(&mut g, step);
            }
            let left = ids(&g, P0, ZoneKind::Hand).len();
            assert_eq!(left, in_hand - in_hand.min(2), "{card} with {in_hand} other cards in the hand");
            assert_eq!(ids(&g, P0, ZoneKind::Trash).len(), in_hand.min(2), "{card}");
        }
    }
}

/// The steps that take the cards there are: the data marks them required, with no Cancel, and asks
/// 2 or more cards. "Done choosing" is offered at them only when no card is left to choose (they
/// all have FullTargetsRequired), and the only two that follow the action's "use this?" are the
/// prices of OP17-077 and OP17-078 ("You may rest ... DON!! cards and trash 2 cards from your
/// hand: ..."), which stay all or nothing.
#[test]
fn the_steps_that_take_the_cards_there_are_are_no_prices_but_two() {
    let db = set_db("1.46b");
    let (mut steps, mut prices) = (0, Vec::new());
    for i in 0..db.len() {
        let def = db.def(optcg_cards::CardIdx(i as u16));
        for action in &def.actions {
            for (k, step) in action.steps.iter().enumerate() {
                let Some(t) = step.targets.first() else { continue };
                let asks_many = t.target_count >= 2 && !t.auto_self && !t.auto_all_matching_targets && !t.auto_copy_previous_targets;
                if !(step.details.required && step.details.no_cancel && asks_many) {
                    continue;
                }
                steps += 1;
                assert_eq!(step.details.full_targets_required.first(), Some(&0), "{} step {k}", def.id);
                if action.steps[..k].iter().any(|s| s.details.confirm_action) {
                    prices.push(def.id.clone());
                }
            }
        }
    }
    prices.sort();
    assert_eq!(prices, ["OP17-077", "OP17-078"]);
    assert!(steps > 40, "{steps}");
}
