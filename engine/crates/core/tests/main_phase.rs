//! Main Phase moves, "why not", events and the loss conditions. Rule numbers are from
//! `data/rules/comprehensive_rules.txt` (v1.2.1).

use optcg_core::actions::{Action, ButtonKind};
use optcg_core::events::Event;
use optcg_core::phase::Phase;
use optcg_core::testing::{Scenario, uid, vanilla_db};
use optcg_core::{EndReason, Game, Outcome, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;

/// Turn 3, P0's main phase, each seat with a deck so that nobody loses at the first rule check.
fn base() -> Scenario {
    Scenario::new(vanilla_db(), ["L1", "L2"])
        .turn(3, P0)
        .deck(P0, &["C1", "C1", "C1"])
        .deck(P1, &["C1", "C1", "C1"])
}

fn act(g: &mut Game, a: Action) -> Vec<Event> {
    g.apply(&a)
        .unwrap_or_else(|e| panic!("{a:?} was refused: {e}"))
}

fn ids(g: &Game, seat: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone(seat, z).into_iter().map(|(u, _)| u).collect()
}

fn leader(g: &Game, seat: Seat) -> Uid {
    ids(g, seat, ZoneKind::Leader)[0]
}

/// CR 6-5-3-1, 4-7-1: pay the cost with active DON!!, and the card is played.
#[test]
fn deploy_needs_cost_in_active_don() {
    let mut g = base().hand(P0, &["C3", "C2"]).don(P0, 2, 0, 8).build();
    let (c3, c2) = (
        uid(&g, P0, ZoneKind::Hand, "C3"),
        uid(&g, P0, ZoneKind::Hand, "C2"),
    );
    let options = &g.decision().options;
    assert!(options.contains(&Action::Deploy(c2)));
    assert!(
        !options.contains(&Action::Deploy(c3)),
        "cost 3 with 2 DON!!"
    );

    let events = act(&mut g, Action::Deploy(c2));
    assert_eq!(
        (g.don(P0).active, g.don(P0).rested),
        (0, 2),
        "the cost is paid by resting DON!!"
    );
    assert_eq!(ids(&g, P0, ZoneKind::Characters), [c2]);
    assert_eq!(ids(&g, P0, ZoneKind::Hand), [c3]);
    assert!(events.contains(&Event::Played {
        uid: c2,
        from: ZoneKind::Hand
    }));
    assert!(events.contains(&Event::DonRested { seat: P0, n: 2 }));
    assert!(g.card(c2).sick, "CR 3-7-4");
    assert!(!g.card(c2).rested, "CR 3-7-5: played active");
    assert!(!g.decision().options.contains(&Action::Deploy(c3)));
}

#[test]
fn why_not_deploy_not_enough_don() {
    let mut g = base().hand(P0, &["C3"]).don(P0, 2, 0, 8).build();
    let c3 = uid(&g, P0, ZoneKind::Hand, "C3");
    let why = g.why_not(&Action::Deploy(c3)).expect("cost 3 with 2 DON!!");
    assert_eq!(why.rule, "not_enough_don");
    assert!(
        why.text.contains('3') && why.text.contains('2'),
        "{}",
        why.text
    );

    let before = (g.decision().clone(), g.view(P0));
    let err = g.apply(&Action::Deploy(c3)).expect_err("illegal");
    assert_eq!(err.why.rule, "not_enough_don");
    assert_eq!(
        (g.decision().clone(), g.view(P0)),
        before,
        "a refused move changes nothing"
    );
}

#[test]
fn why_not_names_the_other_reasons() {
    let g = base()
        .hand(P0, &["C1", "E1"])
        .hand(P1, &["C1"])
        .field(P0, &["C2"])
        .rested_field(P0, &["S2"])
        .don(P0, 0, 0, 10)
        .build();
    let (c1, e1) = (
        uid(&g, P0, ZoneKind::Hand, "C1"),
        uid(&g, P0, ZoneKind::Hand, "E1"),
    );
    let theirs = uid(&g, P1, ZoneKind::Hand, "C1");
    let stage = uid(&g, P0, ZoneKind::Stage, "S2");
    let char_ = uid(&g, P0, ZoneKind::Characters, "C2");
    let rule = |a: Action| g.why_not(&a).map(|w| w.rule);

    assert_eq!(rule(Action::Deploy(c1)), Some("not_enough_don"));
    assert_eq!(
        rule(Action::Deploy(e1)),
        Some("not_playable"),
        "events need a [Main] effect, which E1 has none of yet"
    );
    assert_eq!(rule(Action::Deploy(char_)), Some("not_in_hand"));
    assert_eq!(rule(Action::Deploy(theirs)), Some("not_your_card"));
    assert_eq!(
        rule(Action::AttachDon(char_)),
        Some("not_enough_don"),
        "no active DON!!"
    );
    assert_eq!(rule(Action::AttachDon(stage)), Some("bad_target"));
    assert_eq!(
        rule(Action::AttachDon(leader(&g, P1))),
        Some("not_your_card")
    );
    assert_eq!(rule(Action::Pick(char_)), Some("wrong_phase"));
    assert_eq!(
        rule(Action::Activate {
            card: char_,
            choice: 0
        }),
        Some("no_ability"),
        "a vanilla Character has no effect to activate"
    );
    assert_eq!(
        rule(Action::Button {
            kind: ButtonKind::StartingHandKeep,
            choice: 1
        }),
        Some("wrong_phase"),
        "the mulligan is over"
    );
    assert_eq!(rule(Action::EndTurn), None);

    let other = g
        .why_not_for(P1, &Action::EndTurn)
        .expect("not P1's decision");
    assert_eq!(other.rule, "not_your_turn");
}

/// CR 3-7-6, 3-7-6-1: with 5 Characters, playing a 6th trashes one of them first. The trashing is
/// rule processing, so no effect applies (CR 3-7-6-1-1).
#[test]
fn deploy_sixth_character_asks_swap() {
    let mut g = base()
        .hand(P0, &["C1"])
        .field(P0, &["C1", "C2", "C3", "C4", "C5"])
        .don(P0, 1, 0, 9)
        .build();
    let c1 = uid(&g, P0, ZoneKind::Hand, "C1");
    let five = ids(&g, P0, ZoneKind::Characters);
    assert_eq!(five.len(), 5);

    let events = act(&mut g, Action::Deploy(c1));
    let d = g.decision();
    assert_eq!((d.actor, d.phase), (P0, Phase::DeploySwap));
    assert_eq!(
        d.options,
        five.iter().map(|&u| Action::Pick(u)).collect::<Vec<_>>()
    );
    assert_eq!(d.labels.len(), 5);
    assert!(
        events.contains(&Event::Revealed { uid: c1 }),
        "CR 3-7-6-1: reveal the card to play"
    );
    assert_eq!(g.don(P0).active, 0, "the cost is already paid");
    assert_eq!(
        ids(&g, P0, ZoneKind::Hand),
        [c1],
        "still in hand until a Character is trashed"
    );
    assert!(g.card(c1).known[1].identity, "the opponent saw it");
    assert_eq!(
        g.why_not(&Action::Deploy(c1)).map(|w| w.rule),
        Some("wrong_phase")
    );
    assert_eq!(
        g.why_not(&Action::EndTurn).map(|w| w.rule),
        Some("wrong_phase"),
        "finish the swap first"
    );
    assert_eq!(
        g.why_not(&Action::Pick(c1)).map(|w| w.rule),
        Some("bad_target")
    );

    let events = act(&mut g, Action::Pick(five[2]));
    assert_eq!(g.decision().phase, Phase::Main);
    assert_eq!(ids(&g, P0, ZoneKind::Trash), [five[2]]);
    assert_eq!(
        ids(&g, P0, ZoneKind::Characters),
        [five[0], five[1], five[3], five[4], c1]
    );
    assert!(g.card(c1).sick);
    assert!(ids(&g, P0, ZoneKind::Hand).is_empty());
    assert!(events.contains(&Event::Played {
        uid: c1,
        from: ZoneKind::Hand
    }));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Moved { uid, to: ZoneKind::Trash, .. } if *uid == five[2]))
    );
}

/// CR 6-5-5-4: DON!! given to a card that leaves the field return to the cost area, rested.
#[test]
fn swapped_out_character_returns_its_don() {
    let mut g = base()
        .hand(P0, &["C1"])
        .field(P0, &["C1", "C2", "C3", "C4", "C5"])
        .don(P0, 3, 0, 7)
        .build();
    let victim = ids(&g, P0, ZoneKind::Characters)[0];
    act(&mut g, Action::AttachDon(victim));
    act(&mut g, Action::AttachDon(victim));
    assert_eq!((g.card(victim).don, g.don(P0).active), (2, 1));

    let c1 = uid(&g, P0, ZoneKind::Hand, "C1");
    act(&mut g, Action::Deploy(c1));
    act(&mut g, Action::Pick(victim));
    assert_eq!(
        (g.don(P0).active, g.don(P0).rested),
        (0, 1 + 2),
        "1 paid for the card, 2 came home rested"
    );
    assert_eq!(g.card(victim).don, 0);
}

/// CR 3-8-5, 3-8-5-1: a new Stage replaces the old one; that is no choice.
#[test]
fn deploy_stage_replaces_the_old_stage() {
    let mut g = base()
        .hand(P0, &["S2"])
        .field(P0, &["S2"])
        .don(P0, 2, 0, 8)
        .build();
    let (old, new) = (
        ids(&g, P0, ZoneKind::Stage)[0],
        uid(&g, P0, ZoneKind::Hand, "S2"),
    );
    act(&mut g, Action::Deploy(new));
    assert_eq!(ids(&g, P0, ZoneKind::Stage), [new]);
    assert_eq!(ids(&g, P0, ZoneKind::Trash), [old]);
    assert_eq!(g.decision().phase, Phase::Main);
}

/// CR 3-7-4: a Character can't attack on the turn it is played.
#[test]
fn summoning_sick_cannot_attack() {
    let mut g = base()
        .hand(P0, &["C1"])
        .field(P0, &["C2"])
        .don(P0, 1, 0, 9)
        .build();
    let old = ids(&g, P0, ZoneKind::Characters)[0];
    let c1 = uid(&g, P0, ZoneKind::Hand, "C1");
    act(&mut g, Action::Deploy(c1));
    assert_eq!(
        g.why_not(&Action::Attack(c1)).map(|w| w.rule),
        Some("summoning_sick")
    );
    assert!(
        !g.decision().options.contains(&Action::Attack(c1)),
        "a card played this turn isn't offered an attack"
    );
    assert!(g.decision().options.contains(&Action::Attack(old)));
    assert_ne!(
        g.why_not(&Action::Attack(old)).map(|w| w.rule),
        Some("summoning_sick")
    );

    act(&mut g, Action::EndTurn);
    act(&mut g, Action::EndTurn);
    assert!(!g.card(c1).sick, "it can attack on its owner's next turn");
    assert_ne!(
        g.why_not(&Action::Attack(c1)).map(|w| w.rule),
        Some("summoning_sick")
    );
}

/// CR 6-5-6-1: neither player can battle on their first turn.
#[test]
fn neither_player_can_battle_on_their_first_turn() {
    for (turn, seat) in [(1, P0), (2, P1), (1, P1), (2, P0)] {
        let g = base().turn(turn, seat).field(seat, &["C2"]).build();
        for card in [leader(&g, seat), ids(&g, seat, ZoneKind::Characters)[0]] {
            let why = g
                .why_not(&Action::Attack(card))
                .expect("no battle on the first turn");
            assert_eq!(why.rule, "first_turn_no_battle", "turn {turn}");
        }
    }
    let g = base().turn(3, P0).field(P0, &["C2"]).build();
    assert_ne!(
        g.why_not(&Action::Attack(leader(&g, P0))).map(|w| w.rule),
        Some("first_turn_no_battle")
    );
}

#[test]
fn a_rested_card_cannot_attack() {
    let g = base().rested_field(P0, &["C2"]).rest_leader(P0).build();
    let c = ids(&g, P0, ZoneKind::Characters)[0];
    assert_eq!(
        g.why_not(&Action::Attack(c)).map(|w| w.rule),
        Some("rested")
    );
    assert_eq!(
        g.why_not(&Action::Attack(leader(&g, P0))).map(|w| w.rule),
        Some("rested")
    );
}

/// CR 6-5-5-1, 6-5-5-3: give 1 active DON!! at a time, as often as there are DON!! to give.
#[test]
fn attach_don_moves_one_active_don() {
    let mut g = base().field(P0, &["C2"]).don(P0, 3, 0, 7).build();
    let (lead, ch) = (leader(&g, P0), ids(&g, P0, ZoneKind::Characters)[0]);
    let options = &g.decision().options;
    assert!(options.contains(&Action::AttachDon(lead)) && options.contains(&Action::AttachDon(ch)));

    let events = act(&mut g, Action::AttachDon(lead));
    assert!(events.contains(&Event::DonAttached { target: lead, n: 1 }));
    assert_eq!((g.card(lead).don, g.don(P0).active), (1, 2));
    act(&mut g, Action::AttachDon(lead));
    act(&mut g, Action::AttachDon(ch));
    assert_eq!(
        (g.card(lead).don, g.card(ch).don, g.don(P0).active),
        (2, 1, 0)
    );
    assert!(
        g.decision()
            .options
            .iter()
            .all(|a| !matches!(a, Action::AttachDon(_))),
        "none left to give"
    );
    assert_eq!(
        g.view(P1).opp.leader.don,
        2,
        "the opponent sees the DON!! given"
    );
}

/// Ruling R70: a mulligan line says "your" for the viewer's own seat and "their" for the other.
#[test]
fn mulligan_lines_say_your_for_the_viewers_own_seat() {
    let g = base().build();
    let line = |seat: Seat, redrew: bool, viewer: Seat| {
        Event::Mulligan { seat, redrew }.describe(&g, viewer)
    };
    for seat in [P0, P1] {
        let other = if seat == P0 { P1 } else { P0 };
        assert_eq!(line(seat, true, seat), "You redrew your opening hand.");
        assert_eq!(line(seat, false, seat), "You kept your opening hand.");
        assert_eq!(
            line(seat, true, other),
            "Your opponent redrew their opening hand."
        );
        assert_eq!(
            line(seat, false, other),
            "Your opponent kept their opening hand."
        );
    }
}

#[test]
fn events_describe_hides_unknown_cards() {
    let mut g = base()
        .deck(P1, &["X1", "C1"])
        .hand(P0, &["X1"])
        .turn(3, P0)
        .build();
    let secret = uid(&g, P1, ZoneKind::Deck, "X1");
    let events = act(&mut g, Action::EndTurn);
    let drew = events
        .iter()
        .find(|e| matches!(e, Event::Drew { seat, .. } if *seat == P1))
        .expect("P1 drew");
    assert_eq!(
        *drew,
        Event::Drew {
            seat: P1,
            uid: secret
        }
    );

    let seen = drew.describe(&g, P0);
    assert_eq!(seen, "Your opponent drew a card.");
    assert!(
        !seen.contains("Secret Pirate")
            && !seen.contains("X1")
            && !seen.contains(&secret.to_string()),
        "{seen}"
    );
    let own = drew.describe(&g, P1);
    assert!(
        own.starts_with("You drew") && own.contains("Secret Pirate"),
        "{own}"
    );

    let moved = Event::Moved {
        uid: secret,
        from: ZoneKind::Deck,
        to: ZoneKind::Hand,
        visible_to: [false, true],
    };
    let seen = moved.describe(&g, P0);
    assert!(
        !seen.contains("Secret") && !seen.contains(&secret.to_string()),
        "{seen}"
    );
    assert!(
        seen.contains("a card") && seen.contains("deck") && seen.contains("hand"),
        "{seen}"
    );
    assert!(moved.describe(&g, P1).contains("Secret Pirate"));

    let played = act(&mut g, Action::Deploy(secret));
    let played = played
        .iter()
        .find(|e| matches!(e, Event::Played { .. }))
        .expect("played");
    assert!(
        played.describe(&g, P0).contains("Secret Pirate"),
        "a played card is on the table for both"
    );
    assert!(played.describe(&g, P0).starts_with("Your opponent played"));
}

/// A uid decodes to its card through the decklists, so a description of a hidden card's event
/// must hold no uid, no card id and no name, over every kind of hidden event in whole games.
#[test]
fn describe_never_prints_a_uid_or_card_for_hidden_cards() {
    use optcg_core::testing::vanilla_decks;
    let db = vanilla_db();
    let mut hidden_seen = 0;
    for seed in 0..20 {
        let first = if seed % 2 == 0 { P0 } else { P1 };
        let mut g = Game::new(db.clone(), vanilla_decks(&db), first, seed).unwrap();
        let mut rng = optcg_core::rng::Rng::new(seed);
        let mut events = Vec::new();
        for _ in 0..150 {
            if g.outcome().is_some() {
                break;
            }
            let options = &g.decision().options;
            let a = options[rng.below(options.len() as u32) as usize];
            events.extend(act(&mut g, a));
        }
        for e in &events {
            let uid = match *e {
                Event::Drew { uid, .. } => uid,
                Event::Moved { uid, .. } => uid,
                _ => continue,
            };
            let def = db.def(g.card(uid).card);
            for viewer in Seat::BOTH {
                let knows = match *e {
                    Event::Drew { seat, .. } => seat == viewer,
                    Event::Moved { visible_to, .. } => visible_to[viewer.index()],
                    _ => unreachable!(),
                };
                if knows {
                    continue;
                }
                hidden_seen += 1;
                let text = e.describe(&g, viewer);
                assert!(
                    !text.contains(&def.name) && !text.contains(&def.id),
                    "{text}"
                );
                let numbers: Vec<&str> = text
                    .split(|c: char| !(c.is_ascii_digit() || c == '-'))
                    .collect();
                assert!(
                    !numbers.contains(&uid.to_string().as_str()),
                    "{text} holds uid {uid}"
                );
            }
        }
    }
    assert!(
        hidden_seen > 100,
        "the games hold many hidden events: {hidden_seen}"
    );
}

/// CR 1-2-1-1-2, 1-2-2, 9-2-1-2: a player with 0 cards in their deck has met a defeat condition and
/// loses at the next rule processing. Drawing the last card is what empties the deck, so the loss
/// lands in the Draw Phase, before the DON!! Phase.
#[test]
fn deck_out_loses() {
    let mut g = base().deck(P1, &["C2"]).hand(P0, &["C1"]).build();
    let events = act(&mut g, Action::EndTurn);
    let outcome = Outcome {
        winner: Some(P0),
        reason: EndReason::DeckOut,
    };
    assert_eq!(g.outcome(), Some(outcome));
    assert!(events.contains(&Event::GameOver(outcome)));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Drew { seat, .. } if *seat == P1))
    );
    assert!(
        !events.iter().any(|e| matches!(e, Event::DonAdded { .. })),
        "the DON!! Phase never happens"
    );
    assert_eq!(g.don(P1).deck, 10);
    assert_eq!(g.phase(), Phase::GameOver);
    assert!(g.decision().options.is_empty());
    assert_eq!(
        g.apply(&Action::EndTurn).expect_err("game over").why.rule,
        "game_over"
    );
    assert!(events.iter().any(|e| e.describe(&g, P0).contains("won")));
    assert!(events.iter().any(|e| e.describe(&g, P1).contains("lost")));
}

/// The loss is for having 0 cards, not for failing to draw: one card left is still a game.
#[test]
fn drawing_the_second_to_last_card_is_not_a_loss() {
    let mut g = base()
        .deck(P1, &["C2", "C2"])
        .deck(P0, &["C1", "C1"])
        .build();
    act(&mut g, Action::EndTurn);
    assert_eq!(g.outcome(), None);
    assert_eq!(ids(&g, P1, ZoneKind::Deck).len(), 1);
    assert_eq!(g.decision().phase, Phase::Main);
    act(&mut g, Action::EndTurn);
    assert_eq!(
        g.outcome(),
        None,
        "P0 draws the second-to-last card of its own deck"
    );
    act(&mut g, Action::EndTurn);
    assert_eq!(
        g.outcome().map(|o| o.winner),
        Some(Some(P0)),
        "P1 drew their last card"
    );
}

/// CR 9-2-1: the check runs whenever rule processing begins, which is after every move, not only
/// when a card is drawn.
#[test]
fn an_empty_deck_loses_at_the_next_rule_check() {
    let mut g = base().deck(P0, &[]).build();
    assert_eq!(g.outcome(), None, "nothing has run the check yet");
    act(&mut g, Action::EndTurn);
    assert_eq!(
        g.outcome(),
        Some(Outcome {
            winner: Some(P1),
            reason: EndReason::DeckOut
        })
    );
}

/// CR 9-2-1: "all of those players lose the game".
#[test]
fn both_decks_empty_loses_for_both() {
    let mut g = base().deck(P0, &[]).deck(P1, &[]).build();
    act(&mut g, Action::EndTurn);
    assert_eq!(
        g.outcome(),
        Some(Outcome {
            winner: None,
            reason: EndReason::DeckOut
        })
    );
}

/// CR 1-2-3: a player may concede at any point and loses immediately.
#[test]
fn concede_loses_immediately() {
    let mut g = base().build();
    let events = g.concede(P0);
    let outcome = Outcome {
        winner: Some(P1),
        reason: EndReason::Concede,
    };
    assert_eq!(g.outcome(), Some(outcome));
    assert_eq!(events, [Event::GameOver(outcome)]);
    assert!(g.concede(P1).is_empty(), "the game is already over");
    assert_eq!(g.outcome(), Some(outcome));

    let mut fresh = Game::new(
        vanilla_db(),
        optcg_core::testing::vanilla_decks(&vanilla_db()),
        P0,
        1,
    )
    .unwrap();
    assert_eq!(fresh.phase(), Phase::Mulligan);
    fresh.concede(P1);
    assert_eq!(
        fresh.outcome(),
        Some(Outcome {
            winner: Some(P0),
            reason: EndReason::Concede
        })
    );
}

/// The pending swap names a hand card by uid. A seat copy moves unknown cards around, so the
/// pending card must keep pointing at the same card, and the copy must offer the same choice.
#[test]
fn seat_copy_keeps_the_pending_deploy_swap() {
    let mut g = base()
        .hand(P0, &["C1", "C2"])
        .hand(P1, &["C3", "C4"])
        .field(P0, &["C1", "C2", "C3", "C4", "C5"])
        .don(P0, 1, 0, 9)
        .build();
    let c1 = uid(&g, P0, ZoneKind::Hand, "C1");
    act(&mut g, Action::Deploy(c1));
    assert_eq!(g.phase(), Phase::DeploySwap);
    for viewer in Seat::BOTH {
        for seed in 0..30 {
            let copy = g.seat_copy(viewer, seed);
            assert_eq!(copy.phase(), Phase::DeploySwap);
            assert_eq!(
                copy.decision(),
                g.decision(),
                "the revealed card is known to {viewer:?}: same choice"
            );
            assert_eq!(copy.card(c1), g.card(c1));
            let mut copy = copy;
            act(&mut copy, g.decision().options[0]);
            assert!(
                ids(&copy, P0, ZoneKind::Characters).contains(&c1),
                "the pending card is the one played"
            );
        }
    }
}

/// When the opponent is the one deciding, the copy's choice is rebuilt for the cards it dealt them.
#[test]
fn seat_copy_rebuilds_the_other_seats_options() {
    let g = base()
        .turn(4, P1)
        .hand(P1, &["C3", "C4", "C5"])
        .don(P1, 3, 0, 7)
        .build();
    let db = vanilla_db();
    let mut differed = false;
    for seed in 0..30 {
        let copy = g.seat_copy(P0, seed);
        let d = copy.decision();
        assert_eq!((d.actor, d.phase), (P1, Phase::Main));
        assert_eq!(d.labels.len(), d.options.len());
        for a in &d.options {
            assert!(copy.why_not(a).is_none(), "{a:?}");
        }
        for (card, idx) in copy.zone(P1, ZoneKind::Hand) {
            let affordable = db.def(idx).cost <= 3;
            assert_eq!(
                d.options.contains(&Action::Deploy(card)),
                affordable,
                "seed {seed} uid {card}"
            );
        }
        differed |= d.options != g.decision().options;
    }
    assert!(
        differed,
        "some deals give P1 a different hand, so a different choice"
    );
}
