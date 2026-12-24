//! What counts as a use of the wave 7 cards on the tested list (check 1.5): a passive [Unblockable] is used when it
//! kept a ready Blocker from being offered, never by being in force or by an attack nobody could have blocked.

use optcg_cards::testing::set_db;
use optcg_conform::tested::{GameUses, note_passives};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Action, ButtonKind, Game, Seat, ZoneKind};

const FILLER: &str = "OP02-060";
const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const KAROO: &str = "OP18-004";
/// The ability of OP18-004 with [Unblockable] at 7000 power.
const UNBLOCKABLE_ABILITY: u8 = 2;

fn scenario(theirs: &[&str]) -> Game {
    let deck = [FILLER; 6];
    Scenario::new(set_db("1.46b"), ["OP17-039", "OP09-042"])
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &["OP02-061", "OP02-062"])
        .life(P1, &["OP02-063", "OP02-062", "OP02-061"])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .field(P0, &[KAROO])
        .field(P1, theirs)
        .build()
}

/// Karoo with 3 DON!! attacks the Leader; returns whether the engine noted his third ability as used.
fn used_by_the_attack(theirs: &[&str]) -> bool {
    let mut g = scenario(theirs);
    let (karoo, them) = (uid(&g, P0, ZoneKind::Characters, KAROO), uid(&g, P1, ZoneKind::Leader, "OP09-042"));
    g.set_track_acts(true);
    for _ in 0..3 {
        g.apply(&Action::AttachDon(karoo)).expect("a DON!! is given");
    }
    assert_eq!(g.power(karoo), 7000);
    let mut notes = GameUses::new();
    note_passives(&g, &mut notes);
    assert!(notes.get(KAROO).is_none_or(|u| !u.abilities.contains(&UNBLOCKABLE_ABILITY)), "in force alone is no use: {notes:?}");
    for a in [
        Action::Attack(karoo),
        Action::Pick(them),
        Action::Button { kind: ButtonKind::NoBlocker, choice: -1 },
    ] {
        g.apply(&a).unwrap_or_else(|e| panic!("{a:?}: {e}"));
    }
    g.take_acted().iter().any(|a| g.db().def(a.card).id == KAROO && a.action == UNBLOCKABLE_ABILITY)
}

/// OP18-004 Karoo at 7000 power: his [Unblockable] counts when an active Character with [Blocker] was there to be kept
/// out of the Block Step, and an attack that no Blocker could have met is no use. An engine that forgot the keyword
/// would otherwise pass every game in which the opponent has no ready Blocker, and the card would be listed.
#[test]
fn a_passive_unblockable_is_used_only_when_it_kept_a_ready_blocker_out() {
    assert!(!used_by_the_attack(&[FILLER]), "no Blocker anywhere: nothing was kept out");
    assert!(used_by_the_attack(&["OP09-031"]), "an active Doflamingo [Blocker] was kept out");
}

/// A rested [Blocker] can't block anyway: nothing was kept out of the Block Step.
#[test]
fn a_rested_blocker_was_not_kept_out() {
    let mut g = Scenario::new(set_db("1.46b"), ["OP17-039", "OP09-042"])
        .turn(3, P0)
        .deck(P0, &[FILLER; 6])
        .deck(P1, &[FILLER; 6])
        .life(P0, &["OP02-061"])
        .life(P1, &["OP02-063", "OP02-062"])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .field(P0, &[KAROO])
        .rested_field(P1, &["OP09-031"])
        .build();
    let (karoo, them) = (uid(&g, P0, ZoneKind::Characters, KAROO), uid(&g, P1, ZoneKind::Leader, "OP09-042"));
    g.set_track_acts(true);
    for _ in 0..3 {
        g.apply(&Action::AttachDon(karoo)).expect("a DON!! is given");
    }
    for a in [Action::Attack(karoo), Action::Pick(them), Action::Button { kind: ButtonKind::NoBlocker, choice: -1 }] {
        g.apply(&a).unwrap_or_else(|e| panic!("{a:?}: {e}"));
    }
    assert!(!g.take_acted().iter().any(|a| a.action == UNBLOCKABLE_ABILITY));
}
