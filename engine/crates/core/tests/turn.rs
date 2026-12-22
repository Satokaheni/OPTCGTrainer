//! Opening, turn flow and the sim's spellings. Rule numbers are from `data/rules/comprehensive_rules.txt`
//! (v1.2.1).

use std::fs;
use std::path::PathBuf;

use optcg_cards::testing::test_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::events::Event;
use optcg_core::phase::Phase;
use optcg_core::testing::{Scenario, vanilla_db, vanilla_decks};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const KEEP: Action = Action::Button {
    kind: ButtonKind::StartingHandKeep,
    choice: -1,
};
const REDRAW: Action = Action::Button {
    kind: ButtonKind::StartingHandMulligan,
    choice: -1,
};

fn fresh(first: Seat, seed: u64) -> Game {
    let db = vanilla_db();
    Game::new(db.clone(), vanilla_decks(&db), first, seed).expect("vanilla decks are supported")
}

fn act(g: &mut Game, a: Action) -> Vec<Event> {
    g.apply(&a)
        .unwrap_or_else(|e| panic!("{a:?} was refused: {e}"))
}

fn uids(g: &Game, seat: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone(seat, z).into_iter().map(|(u, _)| u).collect()
}

/// CR 5-2-1-6: beginning with the first player, each player may redraw once.
#[test]
fn mulligan_first_player_decides_first() {
    for first in Seat::BOTH {
        let mut g = fresh(first, 1);
        let d = g.decision();
        assert_eq!(d.actor, first);
        assert_eq!(d.phase, Phase::Mulligan);
        assert_eq!(d.options, [KEEP, REDRAW]);
        assert_eq!(d.labels.len(), d.options.len());
        assert_eq!(g.turn(), 0, "no turn has started yet");

        act(&mut g, KEEP);
        assert_eq!(
            g.decision().actor,
            first.other(),
            "then the other player decides"
        );
        assert_eq!(g.decision().phase, Phase::Mulligan);
        assert_eq!(g.decision().options, [KEEP, REDRAW]);

        act(&mut g, KEEP);
        assert_eq!(g.decision().phase, Phase::Main);
        assert_eq!(g.decision().actor, first);
        assert_eq!(g.turn(), 1);
    }
}

/// A table imported at the opening shows a Leader's power as the sim reads it before any turn (it asks
/// "your opponent's turn" of the first seat whatever the order of play is), and `match_shown_power` stores
/// the difference as power for "this turn". No turn has run, so nothing of it lasts into the first one.
#[test]
fn a_power_matched_to_the_opening_table_does_not_last_into_the_first_turn() {
    for first in Seat::BOTH {
        let mut g = fresh(first, 1);
        let leader = uids(&g, first.other(), ZoneKind::Leader)[0];
        let printed = g.power(leader);
        g.match_shown_power(leader, printed + 2000);
        assert_eq!(g.power(leader), printed + 2000, "{first:?}: matched to the opening table");
        act(&mut g, KEEP);
        act(&mut g, KEEP);
        assert_eq!(g.power(leader), printed, "{first:?}: in the first turn");
    }
}

/// CR 5-2-1-6-1: return the whole hand, reshuffle, redraw 5. Once per player.
#[test]
fn mulligan_redraws_five_once() {
    let mut g = fresh(Seat::P0, 4);
    let old = uids(&g, Seat::P0, ZoneKind::Hand);
    let other_hand = uids(&g, Seat::P1, ZoneKind::Hand);

    act(&mut g, REDRAW);
    let new = uids(&g, Seat::P0, ZoneKind::Hand);
    assert_eq!(new.len(), 5);
    assert_eq!(uids(&g, Seat::P0, ZoneKind::Deck).len(), 45);
    assert_ne!(new, old, "a new hand");
    let deck = uids(&g, Seat::P0, ZoneKind::Deck);
    assert!(
        old.iter().all(|u| deck.contains(u) || new.contains(u)),
        "the old hand went back into the deck, and some of it may have been drawn again"
    );
    for &u in &deck {
        assert_eq!(
            g.card(u).known,
            [Default::default(); 2],
            "a reshuffled deck is unknown to everyone"
        );
    }
    for &u in &new {
        let k = g.card(u).known;
        assert!(
            k[0].identity && !k[1].identity,
            "the new hand is seen by its owner only"
        );
    }
    assert_eq!(
        uids(&g, Seat::P1, ZoneKind::Hand),
        other_hand,
        "the other player's hand is untouched"
    );

    assert_eq!(g.decision().actor, Seat::P1);
    let again = g
        .why_not_for(Seat::P0, &REDRAW)
        .expect("P0 has had their turn to redraw");
    assert_eq!(again.rule, "not_your_turn");

    act(&mut g, KEEP);
    assert_eq!(g.decision().phase, Phase::Main);
    let late = g.why_not(&REDRAW).expect("the redraw is over");
    assert_eq!(late.rule, "wrong_phase");
}

/// CR 5-2-1-7: Life cards come off the top of the deck once both players are done, with the top
/// card ending at the bottom of the Life area.
#[test]
fn life_placed_after_mulligans() {
    for (first_choice, second_choice) in [
        (KEEP, KEEP),
        (REDRAW, KEEP),
        (KEEP, REDRAW),
        (REDRAW, REDRAW),
    ] {
        let mut g = fresh(Seat::P0, 5);
        act(&mut g, first_choice);
        assert!(
            uids(&g, Seat::P0, ZoneKind::Life).is_empty(),
            "life waits for the second player"
        );
        assert!(uids(&g, Seat::P1, ZoneKind::Life).is_empty());
        act(&mut g, second_choice);

        for (seat, life) in [(Seat::P0, 5), (Seat::P1, 4)] {
            let got = uids(&g, seat, ZoneKind::Life);
            assert_eq!(got.len(), life, "{seat:?}: L1 has 5 life, L2 has 4");
            let mut dealt: Vec<Uid> = got.clone();
            dealt.reverse();
            let deck = uids(&g, seat, ZoneKind::Deck);
            assert_eq!(deck.len(), 45 - life);
            assert!(dealt.iter().all(|u| !deck.contains(u)));
            for &u in &got {
                assert_eq!(
                    g.card(u).known,
                    [Default::default(); 2],
                    "face-down life is unknown to both"
                );
                assert!(!g.card(u).face_up);
            }
        }
    }

    let mut g = fresh(Seat::P0, 5);
    act(&mut g, KEEP);
    let top: Vec<Vec<Uid>> = Seat::BOTH
        .iter()
        .map(|&s| uids(&g, s, ZoneKind::Deck).into_iter().take(5).collect())
        .collect();
    act(&mut g, KEEP);
    for (seat, life) in [(Seat::P0, 5usize), (Seat::P1, 4)] {
        let mut want: Vec<Uid> = top[seat.index()][..life].to_vec();
        want.reverse();
        assert_eq!(
            uids(&g, seat, ZoneKind::Life),
            want,
            "the top deck card is the bottom Life card"
        );
    }
}

/// CR 6-3-1: the player going first does not draw on their first turn.
#[test]
fn first_player_no_draw_turn_one() {
    for first in Seat::BOTH {
        let mut g = fresh(first, 6);
        act(&mut g, KEEP);
        let events = act(&mut g, KEEP);
        assert!(
            !events.iter().any(|e| matches!(e, Event::Drew { .. })),
            "{events:?}"
        );
        assert_eq!(uids(&g, first, ZoneKind::Hand).len(), 5);
        let life = if first == Seat::P0 { 5 } else { 4 };
        assert_eq!(uids(&g, first, ZoneKind::Deck).len(), 45 - life);

        let events = act(&mut g, Action::EndTurn);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::Drew { seat, .. } if *seat == first.other()))
        );
        assert_eq!(
            uids(&g, first.other(), ZoneKind::Hand).len(),
            6,
            "the second player draws on turn 2"
        );
    }
}

/// CR 6-4-1 to 6-4-3, 5-1-2: 1 DON!! on the first player's first turn, 2 on every later turn,
/// from a 10-card DON!! deck.
#[test]
fn don_phase_gives_one_then_two() {
    let mut g = fresh(Seat::P0, 8);
    act(&mut g, KEEP);
    let events = act(&mut g, KEEP);
    assert!(events.contains(&Event::DonAdded {
        seat: Seat::P0,
        n: 1
    }));
    assert_eq!(g.turn(), 1);
    assert_eq!(g.don(Seat::P0).active, 1);
    assert_eq!(g.don(Seat::P0).deck, 9);

    let mut left = [vec![9u8], vec![]];
    let mut added = [vec![1u8], vec![]];
    for _ in 0..13 {
        let events = act(&mut g, Action::EndTurn);
        let seat = g.turn_player();
        left[seat.index()].push(g.don(seat).deck);
        added[seat.index()].push(
            events
                .iter()
                .find_map(|e| match e {
                    Event::DonAdded { n, .. } => Some(*n),
                    _ => None,
                })
                .unwrap_or(0),
        );
        for s in Seat::BOTH {
            let d = g.don(s);
            assert_eq!(
                d.deck + d.active + d.rested,
                10,
                "the 10 DON!! are all accounted for"
            );
        }
    }
    assert_eq!(
        left[0],
        [9, 7, 5, 3, 1, 0, 0],
        "first player: 1, then 2 a turn, then the last one, then none"
    );
    assert_eq!(left[1], [8, 6, 4, 2, 0, 0, 0], "second player: 2 a turn");
    assert_eq!(
        added[0],
        [1, 2, 2, 2, 2, 1, 0],
        "CR 6-4-2: with 1 card left, place 1; CR 6-4-3: with 0, none"
    );
    assert_eq!(added[1], [2, 2, 2, 2, 2, 0, 0]);
    assert_eq!(g.don(Seat::P0).active, 10);
}

/// CR 6-2-3, 6-2-4: attached DON!! return to the cost area rested, and then everything rested
/// becomes active.
#[test]
fn refresh_returns_attached_don_and_untaps() {
    let db = vanilla_db();
    let mut g = Scenario::new(db, ["L1", "L2"])
        .turn(3, Seat::P0)
        .hand(Seat::P0, &["C1"])
        .field(Seat::P0, &["C3"])
        .rested_field(Seat::P0, &["C2", "S2"])
        .deck(Seat::P0, &["C1", "C1", "C1"])
        .deck(Seat::P1, &["C1", "C1", "C1"])
        .rest_leader(Seat::P0)
        .don(Seat::P0, 3, 0, 7)
        .build();
    let leader = g.zone(Seat::P0, ZoneKind::Leader)[0].0;
    let c3 = g.zone(Seat::P0, ZoneKind::Characters)[0].0;
    let c1 = g.zone(Seat::P0, ZoneKind::Hand)[0].0;

    act(&mut g, Action::Deploy(c1));
    act(&mut g, Action::AttachDon(leader));
    act(&mut g, Action::AttachDon(c3));
    assert_eq!((g.don(Seat::P0).active, g.don(Seat::P0).rested), (0, 1));
    assert_eq!((g.card(leader).don, g.card(c3).don), (1, 1));

    act(&mut g, Action::EndTurn);
    assert_eq!(g.turn_player(), Seat::P1);
    assert_eq!(
        (g.card(leader).don, g.card(c3).don),
        (1, 1),
        "the opponent's turn doesn't refresh me"
    );
    let events = act(&mut g, Action::EndTurn);
    assert_eq!(g.turn(), 5);
    assert!(events.contains(&Event::DonReturned {
        seat: Seat::P0,
        n: 2
    }));
    assert!(events.contains(&Event::Refreshed { seat: Seat::P0 }));

    assert_eq!((g.card(leader).don, g.card(c3).don), (0, 0));
    assert_eq!(
        (g.don(Seat::P0).active, g.don(Seat::P0).rested),
        (3 + 2, 0),
        "3 refreshed, then 2 more"
    );
    assert_eq!(g.don(Seat::P0).deck, 5);
    for z in [ZoneKind::Leader, ZoneKind::Characters, ZoneKind::Stage] {
        for (u, _) in g.zone(Seat::P0, z) {
            assert!(!g.card(u).rested, "{z:?} uid {u} is active again");
        }
    }
}

#[test]
fn end_turn_passes_turn() {
    let db = vanilla_db();
    let mut g = Scenario::new(db, ["L1", "L2"])
        .turn(3, Seat::P0)
        .deck(Seat::P0, &["C1", "C1"])
        .deck(Seat::P1, &["C1", "C1"])
        .build();
    assert_eq!((g.turn(), g.turn_player()), (3, Seat::P0));
    let events = act(&mut g, Action::EndTurn);
    assert_eq!((g.turn(), g.turn_player()), (4, Seat::P1));
    assert!(events.contains(&Event::TurnStarted {
        seat: Seat::P1,
        turn: 4
    }));
    assert_eq!(g.decision().actor, Seat::P1);
    assert_eq!(g.decision().phase, Phase::Main);
    assert!(g.decision().options.contains(&Action::EndTurn));
    assert!(g.view(Seat::P1).my_turn);
    assert!(!g.view(Seat::P0).my_turn);
}

#[test]
fn game_new_refuses_unsupported_decks() {
    let db = test_db(
        "L1\t{\"cardDefinition\":{\"cardType\":0,\"cardLife\":5}}\n\
         BAD-1\t{\"cardDefinition\":{\"cardType\":1,\"cardCost\":1,\"cardActions\":[{\"x\":1}]}}\n\
         OK-1\t{\"cardDefinition\":{\"cardType\":1,\"cardCost\":1}}\n",
    );
    let deck = |card: &str| optcg_cards::Deck {
        name: "t".into(),
        leader: db.idx("L1").unwrap(),
        cards: vec![db.idx(card).unwrap(); 50],
    };
    assert!(Game::new(db.clone(), [deck("OK-1"), deck("OK-1")], Seat::P0, 1).is_ok());
    let err = Game::new(db.clone(), [deck("OK-1"), deck("BAD-1")], Seat::P0, 1)
        .err()
        .expect("refused");
    assert!(err.to_string().contains("BAD-1"), "{err}");
}

#[test]
fn button_kinds_round_trip_through_sim_names() {
    for kind in ButtonKind::ALL {
        assert_eq!(ButtonKind::from_sim_name(kind.sim_name()), Some(kind));
    }
    assert_eq!(
        ButtonKind::from_sim_name("StartingHand_Keep"),
        Some(ButtonKind::StartingHandKeep)
    );
    assert_eq!(
        ButtonKind::from_sim_name("TopDeckToBottom"),
        None,
        "not a button E1 knows"
    );
}

fn recon_file(name: &str) -> String {
    let home = std::env::var("HOME").expect("HOME is set");
    let path: PathBuf = [home.as_str(), "Work/optcg-recon/decompiled-1.45a", name]
        .iter()
        .collect();
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

fn words(text: &str) -> std::collections::BTreeSet<&str> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty())
        .collect()
}

/// The translator in Task 9 matches the sim's spellings, so a typo here must fail now.
#[test]
fn button_and_phase_names_exist_in_sim() {
    let buttons = recon_file("ButtonChoiceType.cs");
    let states = recon_file("GameplayState.cs");
    let (buttons, states) = (words(&buttons), words(&states));
    for kind in ButtonKind::ALL {
        assert!(
            buttons.contains(kind.sim_name()),
            "{kind:?} is spelled {:?}, not in ButtonChoiceType",
            kind.sim_name()
        );
    }
    for phase in Phase::ALL {
        assert!(
            states.contains(phase.sim_name()),
            "{phase:?} is spelled {:?}, not in GameplayState",
            phase.sim_name()
        );
    }
    assert_eq!(
        Phase::ALL.map(Phase::sim_name)[..9],
        [
            "Start_WaitOnMulliganChoice",
            "PlayerTurn_Action",
            "Attack_SelectingTarget",
            "Attack_BeforeBlocker",
            "Attack_WaitOnBlocker",
            "Attack_WaitOnCounters",
            "Life_ActivateTrigger",
            "Action_SelectingDeploySwap",
            "EndTurnEqualDon",
        ],
        "the plan's order"
    );
}

/// CR 5-2-1-6-1: a redraw reshuffles the deck. Without the shuffle the returned hand would sit
/// at the bottom of the deck, in order.
#[test]
fn mulligan_redraw_reshuffles_the_deck() {
    for seed in 0..40 {
        let mut g = fresh(Seat::P0, seed);
        let old = uids(&g, Seat::P0, ZoneKind::Hand);
        act(&mut g, REDRAW);
        let deck = uids(&g, Seat::P0, ZoneKind::Deck);
        assert_ne!(
            deck[deck.len() - 5..],
            old[..],
            "seed {seed}: the old hand wasn't shuffled in"
        );
    }
}
