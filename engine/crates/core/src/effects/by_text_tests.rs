//! Cards that follow their printed text (`engine/cards/by-text.jsonl`, D068, D069, D074), where a test needs
//! a mark or a cost that no card of ours gives in a short game, so it sets the card's state itself.

use optcg_cards::testing::set_db;

use crate::actions::{Action, ButtonKind};
use crate::ids::{Seat, ZoneKind};
use crate::state::Game;
use crate::testing::{Scenario, uid};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const YAMA: &str = "EB01-018";

fn act(g: &mut Game, a: Action) {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}; offered {:?}", g.decision().labels));
}

fn press(g: &mut Game, kind: ButtonKind) {
    let a = g
        .decision()
        .options
        .iter()
        .copied()
        .find(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind))
        .unwrap_or_else(|| panic!("no {kind:?} button in {:?}", g.decision().labels));
    act(g, a);
}

fn picks(g: &Game) -> Vec<crate::ids::Uid> {
    g.decision()
        .options
        .iter()
        .filter_map(|a| match *a {
            Action::Pick(u) => Some(u),
            _ => None,
        })
        .collect()
}

fn leader(g: &Game, seat: Seat) -> crate::ids::Uid {
    g.zone(seat, ZoneKind::Leader)[0].0
}

/// OP06-013 Monkey.D.Luffy and EB05-025 Domino: "[Trigger] Activate this card's [On Play] effect." With
/// the owner's [On Play] effects negated (the mark OP09-081's effect leaves on a Leader), nothing happens:
/// the official answer on OP09-081 with OP08-106 Nami, whose words are the same.
#[test]
fn a_trigger_that_activates_the_on_play_does_nothing_while_on_plays_are_negated() {
    for id in ["OP06-013", "EB05-025"] {
        for negated in [false, true] {
            let mut g = Scenario::new(set_db("1.46b"), ["OP17-039", "OP09-042"])
                .turn(4, P1)
                .deck(P0, &["OP06-013", "EB05-025", FILLER, FILLER, FILLER])
                .deck(P1, &[FILLER; 8])
                .life(P0, &[id, FILLER, FILLER])
                .don(P0, 10, 0, 0)
                .don(P1, 10, 0, 0)
                .field(P1, &[YAMA])
                .build();
            if negated {
                let me = leader(&g, P0);
                g.card_mut(me).no_on_play = true;
            }
            let (attacker, me) = (uid(&g, P1, ZoneKind::Characters, YAMA), leader(&g, P0));
            act(&mut g, Action::Attack(attacker));
            act(&mut g, Action::Pick(me));
            press(&mut g, ButtonKind::NoBlocker);
            press(&mut g, ButtonKind::ResolveAttack);
            press(&mut g, ButtonKind::Trigger);
            assert_eq!(g.shown().is_empty(), negated, "{id}, negated {negated}: {:?}", g.decision().labels);
        }
    }
}

/// ST38-001 Mr.0 (Crocodile): "[Activate: Main] [Once Per Turn] You may K.O. 1 of your "Baroque Works"
/// Characters with a base cost of 3 or more: Draw 1 card." The printed cost counts, not the cost now: a
/// Character printed at 4 that costs 0 now is taken, one printed at 1 that costs 4 now is not.
#[test]
fn st38_001_reads_the_base_cost() {
    let mut g = Scenario::new(set_db("1.46b"), ["ST38-001", "OP09-042"])
        .turn(3, P0)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .don(P0, 10, 0, 0)
        .field(P0, &["OP05-073", "OP02-063"])
        .build();
    let (dear, cheap) = (uid(&g, P0, ZoneKind::Characters, "OP05-073"), uid(&g, P0, ZoneKind::Characters, "OP02-063"));
    g.card_mut(dear).cost_change = -4;
    g.card_mut(cheap).cost_change = 3;
    let me = leader(&g, P0);
    act(&mut g, Action::Activate { card: me, choice: 1 });
    let found = picks(&g);
    assert!(found.contains(&dear), "printed 4, costs 0 now: {:?}", g.decision().labels);
    assert!(!found.contains(&cheap), "printed 1, costs 4 now");
}

/// ST06-006 Tashigi: "[Activate: Main] You may rest this Character: Give up to 1 of your opponent's Characters
/// -2 cost during this turn." There is no [Once Per Turn]: active again, she may be used again.
#[test]
fn st06_006_has_no_once_per_turn() {
    let g = Scenario::new(set_db("1.46b"), ["OP17-039", "OP09-042"])
        .turn(3, P0)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .don(P0, 10, 0, 0)
        .field(P0, &["ST06-006"])
        .field(P1, &[FILLER])
        .build();
    let tashigi = uid(&g, P0, ZoneKind::Characters, "ST06-006");
    assert!(g.activatable().contains(&(tashigi, 0)));
    let mut g = g;
    g.card_mut(tashigi).used = 1;
    assert!(g.activatable().contains(&(tashigi, 0)), "used this turn, and still offered");
    let _ = P1;
}

// ---------------------------------------------------------------------------------------------
// Rec-fix 8: the tests that set a cost themselves

const FINGER: &str = "OP05-073";
const THATCH: &str = "OP08-045";
const MARCO: &str = "OP01-023";
const LUFFY: &str = "OP10-118";
const BLUENO: &str = "EB01-017";
const HAMMOND: &str = "OP06-032";

fn ids(g: &Game, seat: Seat, z: ZoneKind) -> Vec<crate::ids::Uid> {
    g.zone(seat, z).into_iter().map(|(u, _)| u).collect()
}

/// Presses the buttons that only confirm: "use this effect".
fn go_on(g: &mut Game) {
    for _ in 0..4 {
        let confirm = g.decision().options.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay, .. }));
        match confirm {
            Some(a) => act(g, a),
            None => break,
        }
    }
}

fn rec_fix8_base(leaders: [&str; 2]) -> Scenario {
    let deck = [FILLER; 12];
    Scenario::new(set_db("1.46b"), leaders)
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[FILLER, FILLER, FILLER])
        .life(P1, &[FILLER, FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

/// ST38-013 Mr.5(Gem), `data/card_text_1.46b.jsonl`: "[On Play] If your Leader's type includes "Baroque Works" and your
/// opponent has 2 or more Characters with a base cost of 4 or more, K.O. up to 1 of your opponent's Characters with a
/// cost of 5 or less." The base cost is the printed one: a card printed at 4 and cut to 2 counts, one printed at 3 and
/// raised to 5 does not.
fn mr5_with_costs(theirs: &[(&str, i8)]) -> Option<Vec<crate::ids::Uid>> {
    let names: Vec<&str> = theirs.iter().map(|(id, _)| *id).collect();
    let mut g = rec_fix8_base(["ST38-001", "OP09-042"]).hand(P0, &["ST38-013"]).field(P1, &names).build();
    for (id, change) in theirs {
        let u = uid(&g, P1, ZoneKind::Characters, id);
        g.card_mut(u).cost_change = *change;
    }
    let card = uid(&g, P0, ZoneKind::Hand, "ST38-013");
    act(&mut g, Action::Deploy(card));
    go_on(&mut g);
    g.effect().map(|_| picks(&g))
}

#[test]
fn st38_013_counts_the_printed_cost_not_the_cost_now() {
    let cut = mr5_with_costs(&[(FINGER, -2), (THATCH, 0)]).expect("printed 4 cut to 2 still counts");
    assert_eq!(cut.len(), 2, "both cost 5 or less");
    assert_eq!(mr5_with_costs(&[(MARCO, 2), (FINGER, 0)]), None, "printed 3 raised to 5 does not count: only one counts");
    assert_eq!(mr5_with_costs(&[(THATCH, 3), (FINGER, 3)]).map(|p| p.len()), Some(0), "two printed 4 raised to 7 count, and none costs 5 or less");
}

/// OP10-118 Monkey.D.Luffy, `data/card_text_1.46b.jsonl`: "Once per turn, this Character cannot be K.O.'d by your
/// opponent's effects." The opponent's [Main] "K.O. up to 1 of your opponent's Characters with a cost of 5 or less"
/// (OP18-115 Ten Finger Pistol), against Luffy cut to cost 4 to be a target: stopped once per turn, then K.O.'d.
#[test]
fn op10_118_is_safe_from_the_opponents_effect_once_per_turn() {
    let mut g = rec_fix8_base(["OP17-039", "OP09-042"]).hand(P0, &["OP18-115", "OP18-115"]).field(P1, &[LUFFY]).build();
    let luffy = uid(&g, P1, ZoneKind::Characters, LUFFY);
    g.card_mut(luffy).cost_change = -2;
    for (n, event) in ids(&g, P0, ZoneKind::Hand).into_iter().enumerate() {
        act(&mut g, Action::Activate { card: event, choice: 0 });
        go_on(&mut g);
        if picks(&g).contains(&luffy) {
            act(&mut g, Action::Pick(luffy));
        }
        for _ in 0..6 {
            if g.effect().is_none() {
                break;
            }
            let o = g.decision().options.clone();
            act(&mut g, o[0]);
        }
        let there = ids(&g, P1, ZoneKind::Characters).contains(&luffy);
        assert_eq!(there, n == 0, "after the {} K.O. by the opponent's effect this turn", n + 1);
    }
}

/// EB05-048 Hedgehog Stinger, `data/card_text_1.46b.jsonl`: "[Main] You may rest 1 of your DON!! cards and K.O. 1 of
/// your Characters with a type including "Baroque Works": All of your opponent's Characters with a cost of 0 cannot
/// activate [Blocker] during this turn." Zach, 2026-12-25 (D085): "No it's only cards that are cost 0 at the moment
/// it's played." The opponent holds three Blockers of printed cost 2 (Blueno, Hammond, Nico Robin OP09-071); `before` is
/// the cost change each carries when the Event resolves, `after` the one it carries when its owner attacks. Returns
/// who may block then.
fn stinger(before: [i8; 3], after: [i8; 3]) -> [bool; 3] {
    let mut g = rec_fix8_base(["OP17-039", "OP09-042"]).hand(P0, &["EB05-048"]).field(P0, &[FINGER]).field(P1, &[BLUENO, HAMMOND, "OP09-071"]).build();
    let theirs = ids(&g, P1, ZoneKind::Characters);
    for (u, change) in theirs.iter().zip(before) {
        g.card_mut(*u).cost_change = change;
    }
    let (event, finger) = (uid(&g, P0, ZoneKind::Hand, "EB05-048"), uid(&g, P0, ZoneKind::Characters, FINGER));
    act(&mut g, Action::Activate { card: event, choice: 0 });
    for _ in 0..8 {
        if g.effect().is_none() {
            break;
        }
        let o = g.decision().options.clone();
        let confirm = o.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay, .. }));
        let pick = o.iter().copied().find(|a| *a == Action::Pick(finger));
        act(&mut g, confirm.or(pick).unwrap_or(o[0]));
    }
    assert!(!ids(&g, P0, ZoneKind::Characters).contains(&finger), "the price was paid: the Baroque Works Character was K.O.'d");
    for (u, change) in theirs.iter().zip(after) {
        g.card_mut(*u).cost_change = change;
    }
    let attacker = leader(&g, P0);
    act(&mut g, Action::Attack(attacker));
    let target = leader(&g, P1);
    act(&mut g, Action::Pick(target));
    // The Leader's own [When Attacking] asks first: not used.
    while g.decision().actor == P0 && g.decision().options.iter().any(|a| matches!(a, Action::Button { kind: ButtonKind::Cancel, .. })) {
        press(&mut g, ButtonKind::Cancel);
    }
    let can = picks(&g);
    [can.contains(&theirs[0]), can.contains(&theirs[1]), can.contains(&theirs[2])]
}

#[test]
fn eb05_048_stops_only_blockers_that_are_at_cost_zero_when_it_is_played() {
    assert_eq!(stinger([-2, 0, -2], [-2, 0, -2]), [false, true, false], "at cost 0 when the Event resolves: can't block");
}

#[test]
fn eb05_048_does_not_stop_a_character_cut_to_zero_afterwards() {
    assert_eq!(stinger([0, 0, 0], [-2, -2, -2]), [true, true, true], "cut to 0 later in the same turn (as OP05-087 Hakuba's -5 does): still can");
}

#[test]
fn eb05_048_still_stops_a_character_raised_above_zero_afterwards() {
    assert_eq!(stinger([-2, 0, -2], [0, 0, 0]), [false, true, false], "at cost 0 when it resolved, raised afterwards: still can't");
}
