//! The three facts the board's symbols show (ruling R26): can't attack, effects negated, and
//! [Blocker].

use optcg_cards::testing::real_db;
use optcg_core::actions::Action;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, ZoneKind};
use optcg_play::board::{Board, CardBox, build_board};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
/// Mohji, a vanilla cost-1 Character.
const FILLER: &str = "OP02-060";
const GLORIOSA: &str = "OP17-046";

fn act(g: &mut Game, a: Action) {
    g.apply(&a)
        .unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
}

fn box_of(board: &Board, g: &Game, seat: Seat, z: ZoneKind, id: &str) -> CardBox {
    let u = uid(g, seat, z, id);
    board.find(u).cloned().expect("the board draws it")
}

/// (can't attack, negated, Blocker)
fn facts(b: &CardBox) -> (bool, bool, bool) {
    (b.cant_attack, b.silenced, b.blocker)
}

#[test]
fn statuses_show_cant_attack_negated_and_blocker() {
    // EB05-021 Alvida: "[When Attacking] Negate the effect of up to 1 of your opponent's
    // Characters during this turn." P-084 Buggy: "This Character cannot attack. If your Leader
    // is [Buggy], all Characters with a cost of 3 or 4 cannot attack." My Leader isn't Buggy.
    let mut g = Scenario::new(real_db(), ["OP17-039", "OP09-042"])
        .turn(3, P0)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .don(P0, 10, 0, 0)
        .field(P0, &["EB05-021", "P-084"])
        .rested_field(P0, &[FILLER])
        .field(P1, &[GLORIOSA, FILLER])
        .hand(P0, &[GLORIOSA])
        .build();
    let board = build_board(&g, P0, false);
    let mine = |id| box_of(&board, &g, P0, ZoneKind::Characters, id);
    let theirs = |id| box_of(&board, &g, P1, ZoneKind::Characters, id);
    assert_eq!(
        facts(&theirs(GLORIOSA)),
        (false, false, true),
        "printed [Blocker]"
    );
    assert_eq!(facts(&theirs(FILLER)), (false, false, false));
    assert_eq!(
        facts(&mine("P-084")),
        (true, false, false),
        "its own passive"
    );
    assert_eq!(
        facts(&mine(FILLER)),
        (false, false, false),
        "rested is not this"
    );
    assert_eq!(
        facts(&box_of(&board, &g, P0, ZoneKind::Hand, GLORIOSA)),
        (false, false, true),
        "[Blocker] in my hand"
    );

    let alvida = uid(&g, P0, ZoneKind::Characters, "EB05-021");
    let gloriosa = uid(&g, P1, ZoneKind::Characters, GLORIOSA);
    act(&mut g, Action::Attack(alvida));
    let their_leader = g.zone(P1, ZoneKind::Leader)[0].0;
    act(&mut g, Action::Pick(their_leader));
    act(&mut g, Action::Pick(gloriosa));
    for (seat, side) in [(P0, "the bot's"), (P1, "my")] {
        let board = build_board(&g, seat, false);
        let b = board.find(gloriosa).expect("Gloriosa is drawn");
        assert_eq!(
            facts(b),
            (false, true, false),
            "{side} negated Gloriosa has no [Blocker]"
        );
    }

    // OP17-054 Miss Buckingham Stussy: "[On Play] Up to 1 of your opponent's Characters with a
    // base cost of 6 or less cannot attack until the end of your opponent's next End Phase."
    let mut g = Scenario::new(real_db(), ["OP17-039", "OP09-042"])
        .turn(3, P0)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .don(P0, 10, 0, 0)
        .hand(P0, &["OP17-054"])
        .field(P1, &[FILLER])
        .build();
    let stussy = uid(&g, P0, ZoneKind::Hand, "OP17-054");
    let mohji = uid(&g, P1, ZoneKind::Characters, FILLER);
    act(&mut g, Action::Deploy(stussy));
    act(&mut g, Action::Pick(mohji));
    let board = build_board(&g, P1, false);
    let b = board.find(mohji).expect("Mohji is drawn");
    assert_eq!(
        facts(b),
        (true, false, false),
        "the bot's Stussy on my Mohji"
    );
    let b = board.find(stussy).expect("Stussy is drawn");
    assert!(b.sick && !b.cant_attack, "just played is not this");
}
