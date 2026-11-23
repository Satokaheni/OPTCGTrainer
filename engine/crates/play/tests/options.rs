//! `my_options` and `option_card`: the decision as one seat's buttons.

mod common;

use optcg_cards::testing::real_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::effects::ORDER_BASE;
use optcg_core::testing::Scenario;
use optcg_core::{Seat, ZoneKind};
use optcg_play::board::build_board;
use optcg_play::options::{my_options, option_card};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;

#[test]
fn my_options_mirror_the_decision() {
    let g = common::fresh_game(P0, 1);
    assert_eq!(g.decision().actor, P0);
    let mine = my_options(&g, P0);
    let labels: Vec<&str> = mine.iter().map(|o| o.label.as_str()).collect();
    assert_eq!(labels, ["Keep this hand", "Mulligan"]);
    assert!(mine.iter().all(|o| o.card.is_none()));
    assert_eq!(
        mine.iter().map(|o| o.index).collect::<Vec<_>>(),
        [0, 1],
        "indices count the engine's options"
    );
    assert!(my_options(&g, P1).is_empty(), "the other seat has no say");
}

#[test]
fn option_card_names_the_card() {
    let button = |kind| Action::Button { kind, choice: -1 };
    assert_eq!(option_card(&Action::Deploy(10)), Some(10));
    assert_eq!(option_card(&Action::Attack(1)), Some(1));
    assert_eq!(option_card(&Action::AttachDon(20)), Some(20));
    assert_eq!(
        option_card(&Action::Activate {
            card: 30,
            choice: 0
        }),
        Some(30)
    );
    assert_eq!(option_card(&Action::Pick(-40)), Some(-40));
    assert_eq!(option_card(&Action::Pick(ORDER_BASE + 1)), None);
    assert_eq!(option_card(&Action::EndTurn), None);
    for kind in ButtonKind::ALL {
        assert_eq!(option_card(&button(kind)), None, "{kind:?}");
    }
}

/// Review Focus 3: two copies of one Character offer the same label, and each button acts on
/// its own card.
#[test]
fn twin_cards_keep_their_own_options() {
    let g = Scenario::new(real_db(), ["OP09-042", "OP17-039"])
        .turn(3, P0)
        .field(P0, &["OP08-051", "OP08-051"])
        .deck(P0, &["OP02-060"; 5])
        .deck(P1, &["OP02-060"; 5])
        .don(P0, 1, 0, 9)
        .build();
    let twins: Vec<_> = g
        .zone(P0, ZoneKind::Characters)
        .into_iter()
        .map(|(uid, _)| uid)
        .collect();
    assert_eq!(twins.len(), 2);

    let options = my_options(&g, P0);
    let attach: Vec<_> = options
        .iter()
        .filter(
            |o| matches!(g.decision().options[o.index], Action::AttachDon(u) if twins.contains(&u)),
        )
        .collect();
    assert_eq!(attach.len(), 2, "one DON!! option per twin");
    assert_eq!(
        attach[0].label, attach[1].label,
        "the labels can't tell them apart"
    );
    assert_ne!(attach[0].card, attach[1].card);
    assert!(
        attach
            .iter()
            .all(|o| o.card.is_some_and(|u| twins.contains(&u)))
    );

    let board = build_board(&g, P0, false);
    for o in attach {
        let uid = o.card.expect("names its card");
        let b = board
            .me
            .characters
            .iter()
            .find(|b| b.uid == Some(uid))
            .expect("the twin has its own box");
        assert!(b.actionable, "the box of {uid} lights up");
    }
}
