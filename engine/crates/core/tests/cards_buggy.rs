//! The Buggy deck's cards whose effects need the Task 7 settings. Each test cites the card's line
//! in `data/card_text.jsonl`. Passives and replacement effects are in `cards_passive.rs`.

use optcg_cards::testing::real_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::events::Event;
use optcg_core::knowledge::Knowledge;
use optcg_core::phase::Phase;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
/// Mohji, a vanilla cost-1 Character that is neither {Cross Guild} nor "Baroque Works".
const FILLER: &str = "OP02-060";
/// Hina, a vanilla cost-7 Navy Character with 8000 power.
const HINA: &str = "EB05-026";
/// Vergo, a vanilla cost-5 Character with 7000 power.
const VERGO: &str = "OP01-065";

fn button(kind: ButtonKind) -> Action {
    Action::Button { kind, choice: 0 }
}

fn finalize() -> Action {
    Action::Button {
        kind: ButtonKind::FinalizeTopDeck,
        choice: -1,
    }
}

fn base() -> Scenario {
    let deck = [FILLER; 8];
    Scenario::new(real_db(), ["OP09-042", "OP17-039"])
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .don(P0, 10, 0, 0)
}

fn act(g: &mut Game, a: Action) -> Vec<Event> {
    let ev = g
        .apply(&a)
        .unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
    for o in &g.decision().options {
        assert!(g.why_not(o).is_none(), "offered {o:?} is accepted");
    }
    ev
}

fn ids(g: &Game, seat: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone(seat, z).into_iter().map(|(u, _)| u).collect()
}

fn leader(g: &Game, seat: Seat) -> Uid {
    ids(g, seat, ZoneKind::Leader)[0]
}

/// The options as a sorted list, for prompts whose order isn't the point.
fn sorted(options: &[Action]) -> Vec<String> {
    let mut v: Vec<String> = options.iter().map(|o| format!("{o:?}")).collect();
    v.sort();
    v
}

fn picks_and(buttons: &[Action], cards: &[Uid]) -> Vec<String> {
    let all: Vec<Action> = buttons
        .iter()
        .copied()
        .chain(cards.iter().map(|&u| Action::Pick(u)))
        .collect();
    sorted(&all)
}

/// `data/card_text.jsonl:266`, EB05-021 Alvida: "[On Play] Draw 2 cards and play up to 1 {Cross
/// Guild} type Character card with a cost of 8 or less from your hand. Then, you cannot play
/// Character cards during this turn."
#[test]
fn card_eb05_021_draws_2_plays_cross_guild_then_no_characters() {
    let mut g = base()
        .hand(P0, &["EB05-021", "OP16-051", "ST25-003", HINA, FILLER])
        .build();
    let alvida = uid(&g, P0, ZoneKind::Hand, "EB05-021");
    let (mohji, cm, filler) = (
        uid(&g, P0, ZoneKind::Hand, "OP16-051"),
        uid(&g, P0, ZoneKind::Hand, "ST25-003"),
        uid(&g, P0, ZoneKind::Hand, FILLER),
    );
    act(&mut g, Action::Deploy(alvida));
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 6, "drew 2");
    assert_eq!(
        sorted(&g.decision().options),
        picks_and(&[button(ButtonKind::SelectFriendlyTargets)], &[mohji, cm]),
        "Cross Guild Characters of cost 8 or less"
    );
    act(&mut g, Action::Pick(mohji));
    assert!(ids(&g, P0, ZoneKind::Characters).contains(&mohji));
    assert_eq!(g.phase(), Phase::Main);
    assert!(g.don(P0).active >= 1, "a cost-1 Character is affordable");
    assert!(
        !g.decision()
            .options
            .iter()
            .any(|o| matches!(o, Action::Deploy(_))),
        "no Character may be played this turn"
    );
    assert_eq!(
        g.why_not(&Action::Deploy(filler)).map(|w| w.rule),
        Some("cant_play_characters")
    );
    act(&mut g, Action::EndTurn);
    act(&mut g, Action::EndTurn);
    assert!(
        g.decision().options.contains(&Action::Deploy(filler)),
        "the lock lasts one turn"
    );
}

/// `data/card_text.jsonl:266`, EB05-021 Alvida: "[When Attacking] Negate the effect of up to 1 of
/// your opponent's Characters during this turn."
#[test]
fn card_eb05_021_when_attacking_negates_up_to_1() {
    let mut g = base()
        .field(P0, &["EB05-021"])
        .field(P1, &["OP16-051"])
        .life(P1, &[FILLER])
        .build();
    let alvida = uid(&g, P0, ZoneKind::Characters, "EB05-021");
    let theirs = uid(&g, P1, ZoneKind::Characters, "OP16-051");
    act(&mut g, Action::Attack(alvida));
    let l = leader(&g, P1);
    act(&mut g, Action::Pick(l));
    assert_eq!(
        g.decision().options,
        [
            button(ButtonKind::SelectEnemyCharacters),
            Action::Pick(theirs)
        ]
    );
    act(&mut g, Action::Pick(theirs));
    assert!(g.card(theirs).silenced);
    act(
        &mut g,
        Action::Button {
            kind: ButtonKind::NoBlocker,
            choice: -1,
        },
    );
    act(
        &mut g,
        Action::Button {
            kind: ButtonKind::ResolveAttack,
            choice: -1,
        },
    );
    act(&mut g, Action::EndTurn);
    assert!(!g.card(theirs).silenced, "only during this turn");
}

/// `data/card_text.jsonl:2769`, ST25-003 Crocodile & Mihawk: "[On Play] Draw 2 cards and trash 1
/// card from your hand. Then, play up to 1 {Cross Guild} type Character card with a cost of 4 or
/// less from your hand." OP16-056 is cost 4 but not {Cross Guild}; OP16-051 is {Cross Guild} but
/// cost 6.
#[test]
fn card_st25_003_draws_2_trashes_1_then_plays_cost_4_cross_guild() {
    let mut g = base()
        .hand(
            P0,
            &["ST25-003", "OP09-056", "ST25-002", "OP16-056", "OP16-051"],
        )
        .build();
    let cm = uid(&g, P0, ZoneKind::Hand, "ST25-003");
    let (mr3, cabaji) = (
        uid(&g, P0, ZoneKind::Hand, "OP09-056"),
        uid(&g, P0, ZoneKind::Hand, "ST25-002"),
    );
    act(&mut g, Action::Deploy(cm));
    let hand = ids(&g, P0, ZoneKind::Hand);
    assert_eq!(hand.len(), 6);
    assert_eq!(
        sorted(&g.decision().options),
        picks_and(&[], &hand),
        "the trash is required: no Select, no Cancel"
    );
    let drawn = hand[5];
    act(&mut g, Action::Pick(drawn));
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&drawn));
    assert_eq!(
        sorted(&g.decision().options),
        picks_and(&[button(ButtonKind::SelectFriendlyTargets)], &[mr3, cabaji])
    );
    act(&mut g, Action::Pick(cabaji));
    assert!(ids(&g, P0, ZoneKind::Characters).contains(&cabaji));
}

/// `data/card_text.jsonl:1322`, OP09-056 Mr.3: "[On Play] Look at 4 cards from the top of your
/// deck; reveal up to 1 {Cross Guild} type card or card with a type including "Baroque Works"
/// other than [Mr.3(Galdino)] and add it to your hand. Then, place the rest at the bottom of your
/// deck in any order." D003: `Pick` puts a card next at the bottom; `FinalizeTopDeck` places the
/// rest in the order they were looked at.
#[test]
fn card_op09_056_looks_4_takes_one_then_orders_the_rest_to_the_bottom() {
    // OP02-053 Crocodile is "Former Baroque Works" and not {Cross Guild}; OP16-056 is
    // "Former Baroque Works" but named Mr.3(Galdino).
    let deck = [
        FILLER, "OP02-053", "OP16-056", "EB05-021", FILLER, FILLER, FILLER,
    ];
    let mut g = base().hand(P0, &["OP09-056"]).deck(P0, &deck).build();
    let mr3 = uid(&g, P0, ZoneKind::Hand, "OP09-056");
    let look: Vec<Uid> = ids(&g, P0, ZoneKind::Deck)[..4].to_vec();
    let (filler, former_bw, other_mr3, alvida) = (look[0], look[1], look[2], look[3]);
    act(&mut g, Action::Deploy(mr3));
    assert_eq!(g.shown(), look);
    assert_eq!(
        sorted(&g.decision().options),
        picks_and(
            &[button(ButtonKind::SelectFriendlyTargets)],
            &[former_bw, alvida]
        ),
        "not Mr.3 by name, not a filler"
    );
    let ev = act(&mut g, Action::Pick(alvida));
    assert!(ids(&g, P0, ZoneKind::Hand).contains(&alvida));
    assert_eq!(g.card(alvida).known, [Knowledge::FULL; 2], "revealed");
    let revealed: Vec<usize> = (0..ev.len())
        .filter(|&i| matches!(ev[i], Event::Revealed { .. }))
        .collect();
    assert_eq!(revealed.len(), 1, "{ev:?}");
    assert_eq!(ev[revealed[0]], Event::Revealed { uid: alvida });
    let moved = ev
        .iter()
        .position(|e| matches!(e, Event::Moved { uid, .. } if *uid == alvida))
        .expect("moved to hand");
    assert!(
        revealed[0] < moved,
        "revealed, then added to hand (sim `Log.DrawFromTopDeck`)"
    );
    assert_eq!(
        sorted(&g.decision().options),
        picks_and(&[finalize()], &[filler, former_bw, other_mr3])
    );
    assert_eq!(g.decision().actor, P0);
    act(&mut g, Action::Pick(other_mr3));
    act(&mut g, finalize());
    let deck = ids(&g, P0, ZoneKind::Deck);
    assert_eq!(deck[deck.len() - 3..], [other_mr3, filler, former_bw]);
    assert_eq!(deck.len(), 6);
    for u in [other_mr3, filler, former_bw] {
        assert_eq!(g.card(u).known, [Knowledge::FULL, Knowledge::NONE]);
    }
    assert!(g.shown().is_empty());
    assert_eq!(g.phase(), Phase::Main);

    // Finalizing at once keeps the order the cards were looked at.
    let mut g = base().hand(P0, &["OP09-056"]).deck(P0, &deck_ids()).build();
    let mr3 = uid(&g, P0, ZoneKind::Hand, "OP09-056");
    let look: Vec<Uid> = ids(&g, P0, ZoneKind::Deck)[..4].to_vec();
    act(&mut g, Action::Deploy(mr3));
    act(&mut g, button(ButtonKind::SelectFriendlyTargets));
    assert_eq!(g.decision().options[0], finalize());
    act(&mut g, finalize());
    let deck = ids(&g, P0, ZoneKind::Deck);
    assert_eq!(deck[deck.len() - 4..], look[..]);
}

/// The sim records each card it puts at the bottom of the deck as a move (`V3FinalizeTopDeck`
/// 29427, `MoveDeckCardToBottom`; game 1000012 move 10 logs three deck-to-deck records), so the
/// engine says so too, in the order it places them. A pick only reorders the cards looked at, so
/// every move comes with Finalize (D003).
#[test]
fn card_op09_056_each_card_put_at_the_bottom_is_a_move() {
    let mut g = base().hand(P0, &["OP09-056"]).deck(P0, &deck_ids()).build();
    let mr3 = uid(&g, P0, ZoneKind::Hand, "OP09-056");
    let look: Vec<Uid> = ids(&g, P0, ZoneKind::Deck)[..4].to_vec();
    act(&mut g, Action::Deploy(mr3));
    act(&mut g, button(ButtonKind::SelectFriendlyTargets));
    let bottomed = |ev: &[Event]| -> Vec<Uid> {
        ev.iter()
            .filter_map(|e| match *e {
                Event::Moved {
                    uid,
                    from: ZoneKind::Deck,
                    to: ZoneKind::Deck,
                    ..
                } => Some(uid),
                _ => None,
            })
            .collect()
    };
    let first = act(&mut g, Action::Pick(look[2]));
    assert!(bottomed(&first).is_empty());
    let rest = act(&mut g, finalize());
    assert_eq!(bottomed(&rest), [look[2], look[0], look[1], look[3]]);
}

fn deck_ids() -> [&'static str; 6] {
    [FILLER, "OP16-056", FILLER, "EB05-021", FILLER, FILLER]
}

/// `data/card_text.jsonl:1323`, OP09-057 Cross Guild: "[Main] Look at 4 cards from the top of your
/// deck; reveal up to 1 {Cross Guild} type card and add it to your hand. Then, place the rest at
/// the bottom of your deck in any order." Its cost of 1 is the step's `DonTap`.
#[test]
fn card_op09_057_main_pays_1_looks_4_and_orders_the_rest() {
    let mut g = base()
        .hand(P0, &["OP09-057"])
        .deck(P0, &deck_ids())
        .don(P0, 1, 0, 9)
        .build();
    let event = uid(&g, P0, ZoneKind::Hand, "OP09-057");
    let alvida = uid(&g, P0, ZoneKind::Deck, "EB05-021");
    act(
        &mut g,
        Action::Activate {
            card: event,
            choice: 0,
        },
    );
    assert_eq!(g.don(P0).active, 0);
    assert_eq!(ids(&g, P0, ZoneKind::Trash), [event]);
    assert_eq!(g.shown().len(), 4);
    act(&mut g, Action::Pick(alvida));
    act(&mut g, finalize());
    assert_eq!(ids(&g, P0, ZoneKind::Hand), [alvida]);
    assert_eq!(g.phase(), Phase::Main);
}

/// `data/card_text.jsonl:1323`, OP09-057: "[Trigger] Activate this card's [Main] effect." No DON!!
/// is rested; the card is trashed once the effect is done (CR 10-1-5-3).
#[test]
fn card_op09_057_trigger_activates_its_main_effect() {
    let mut g = base()
        .turn(4, P1)
        .deck(P0, &deck_ids())
        .life(P0, &["OP09-057"])
        .field(P1, &[HINA])
        .don(P0, 0, 0, 10)
        .build();
    let card = ids(&g, P0, ZoneKind::Life)[0];
    let attacker = uid(&g, P1, ZoneKind::Characters, HINA);
    let alvida = uid(&g, P0, ZoneKind::Deck, "EB05-021");
    act(&mut g, Action::Attack(attacker));
    let l = leader(&g, P0);
    act(&mut g, Action::Pick(l));
    act(
        &mut g,
        Action::Button {
            kind: ButtonKind::NoBlocker,
            choice: -1,
        },
    );
    act(
        &mut g,
        Action::Button {
            kind: ButtonKind::ResolveAttack,
            choice: -1,
        },
    );
    act(
        &mut g,
        Action::Button {
            kind: ButtonKind::Trigger,
            choice: -1,
        },
    );
    assert_eq!(g.shown().len(), 4);
    act(&mut g, Action::Pick(alvida));
    act(&mut g, finalize());
    assert_eq!(ids(&g, P0, ZoneKind::Trash), [card]);
    assert_eq!(ids(&g, P0, ZoneKind::Hand), [alvida]);
    assert_eq!((g.decision().actor, g.phase()), (P1, Phase::Main));
}

/// `data/card_text.jsonl:1308`, OP09-042 Buggy (Leader): "[Activate: Main] You may rest 5 of your
/// DON!! cards and trash 1 card from your hand: Play up to 1 {Cross Guild} type Character card
/// from your hand." D001: offered only with 5 active DON!! and a card in hand.
#[test]
fn card_op09_042_offered_only_when_its_cost_can_be_paid() {
    let activate = |g: &Game| Action::Activate {
        card: leader(g, P0),
        choice: 0,
    };
    let g = base().hand(P0, &[FILLER]).don(P0, 4, 0, 6).build();
    assert!(!g.decision().options.contains(&activate(&g)), "4 DON!!");
    let g = base().don(P0, 5, 0, 5).build();
    assert!(!g.decision().options.contains(&activate(&g)), "no hand");
    let g = base().hand(P0, &[FILLER]).don(P0, 5, 2, 3).build();
    assert!(g.decision().options.contains(&activate(&g)));
}

/// OP09-042: the cost is optional (Cancel pays nothing); paid, it rests 5 DON!!, trashes 1, and
/// any {Cross Guild} Character from hand may be played, whatever its cost.
#[test]
fn card_op09_042_rests_5_trashes_1_and_plays_cross_guild() {
    let mut g = base()
        .hand(P0, &[FILLER, "OP09-051", HINA])
        .don(P0, 6, 0, 4)
        .build();
    let (filler, buggy) = (
        uid(&g, P0, ZoneKind::Hand, FILLER),
        uid(&g, P0, ZoneKind::Hand, "OP09-051"),
    );
    let before = g.decision().clone();
    let l = leader(&g, P0);
    act(&mut g, Action::Activate { card: l, choice: 0 });
    let cancel = Action::Button {
        kind: ButtonKind::Cancel,
        choice: -1,
    };
    assert!(g.decision().options.contains(&cancel));
    act(&mut g, cancel);
    assert_eq!(*g.decision(), before, "nothing paid");

    act(&mut g, Action::Activate { card: l, choice: 0 });
    act(&mut g, Action::Pick(filler));
    assert_eq!((g.don(P0).active, g.don(P0).rested), (1, 5));
    assert_eq!(ids(&g, P0, ZoneKind::Trash), [filler]);
    assert_eq!(
        g.decision().options,
        [
            button(ButtonKind::SelectFriendlyTargets),
            Action::Pick(buggy)
        ],
        "cost 10 is fine; Hina isn't {{Cross Guild}}"
    );
    act(&mut g, Action::Pick(buggy));
    assert!(ids(&g, P0, ZoneKind::Characters).contains(&buggy));
}

/// `data/card_text.jsonl:1317`, OP09-051 Buggy: "[On Play] Place up to 1 of your opponent's
/// Characters at the bottom of the owner's deck. Then, if you do not have 5 Characters with a cost
/// of 5 or more, place this Character at the bottom of the owner's deck."
#[test]
fn card_op09_051_bottoms_an_opponent_then_itself_unless_five_cost_5() {
    let mut g = base().hand(P0, &["OP09-051"]).field(P1, &[HINA]).build();
    let buggy = uid(&g, P0, ZoneKind::Hand, "OP09-051");
    let hina = uid(&g, P1, ZoneKind::Characters, HINA);
    act(&mut g, Action::Deploy(buggy));
    act(&mut g, Action::Pick(hina));
    assert_eq!(ids(&g, P1, ZoneKind::Deck).last(), Some(&hina));
    assert_eq!(
        g.card(hina).known,
        [Knowledge::FULL; 2],
        "one card: its place is known"
    );
    assert_eq!(ids(&g, P0, ZoneKind::Deck).last(), Some(&buggy));

    let mut g = base()
        .hand(P0, &["OP09-051"])
        .field(P0, &[HINA, "OP05-044", "OP01-065", "OP02-055"])
        .build();
    let buggy = uid(&g, P0, ZoneKind::Hand, "OP09-051");
    act(&mut g, Action::Deploy(buggy));
    act(&mut g, button(ButtonKind::SelectEnemyCharacters));
    assert!(
        ids(&g, P0, ZoneKind::Characters).contains(&buggy),
        "five Characters of cost 5 or more"
    );
}

/// `data/card_text.jsonl:2157`, OP16-056 Mr.3: "[Activate: Main] You may trash this Character:
/// Draw 2 cards, and up to 1 of your opponent's Characters with a cost of 9 or less cannot attack
/// until the end of your opponent's next End Phase."
#[test]
fn card_op16_056_trashes_itself_draws_2_and_stops_an_attack() {
    let mut g = base()
        .field(P0, &["OP16-056"])
        .field(P1, &["OP05-044", "OP09-051"])
        .build();
    let mr3 = uid(&g, P0, ZoneKind::Characters, "OP16-056");
    let (giant, buggy) = (
        uid(&g, P1, ZoneKind::Characters, "OP05-044"),
        uid(&g, P1, ZoneKind::Characters, "OP09-051"),
    );
    act(
        &mut g,
        Action::Activate {
            card: mr3,
            choice: 0,
        },
    );
    assert_eq!(ids(&g, P0, ZoneKind::Trash), [mr3]);
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 2);
    assert_eq!(
        g.decision().options,
        [
            button(ButtonKind::SelectEnemyCharacters),
            Action::Pick(giant)
        ],
        "cost 10 is out of reach"
    );
    act(&mut g, Action::Pick(giant));
    act(&mut g, Action::EndTurn);
    assert_eq!(
        g.why_not(&Action::Attack(giant)).map(|w| w.rule),
        Some("cant_attack")
    );
    assert!(g.decision().options.contains(&Action::Attack(buggy)));
    act(&mut g, Action::EndTurn);
    act(&mut g, Action::EndTurn);
    assert!(
        g.decision().options.contains(&Action::Attack(giant)),
        "free after the opponent's End Phase"
    );
}

/// `data/card_text.jsonl:967`, OP06-058 Gravity Blade Raging Tiger: "[Main] Place up to 2
/// Characters with a cost of 6 or less at the bottom of the owner's deck in any order." Its own
/// player's Characters go in the order they were chosen, which is their owner's choice.
#[test]
fn card_op06_058_bottoms_up_to_2_cost_6_or_less() {
    let mut g = base()
        .hand(P0, &["OP06-058"])
        .field(P0, &["OP16-051", FILLER])
        .field(P1, &[HINA])
        .build();
    let tiger = uid(&g, P0, ZoneKind::Hand, "OP06-058");
    let (mohji, filler) = (
        uid(&g, P0, ZoneKind::Characters, "OP16-051"),
        uid(&g, P0, ZoneKind::Characters, FILLER),
    );
    act(
        &mut g,
        Action::Activate {
            card: tiger,
            choice: 0,
        },
    );
    assert_eq!(g.don(P0).active, 3);
    assert_eq!(
        sorted(&g.decision().options),
        picks_and(&[button(ButtonKind::SelectTargets)], &[mohji, filler]),
        "Hina costs 7"
    );
    act(&mut g, Action::Pick(filler));
    act(&mut g, Action::Pick(mohji));
    let deck = ids(&g, P0, ZoneKind::Deck);
    assert_eq!(deck[deck.len() - 2..], [filler, mohji]);
    assert_eq!(g.phase(), Phase::Main);
    assert_eq!(
        g.decision().actor,
        P0,
        "no order question for one's own cards"
    );
    for u in [filler, mohji] {
        assert_eq!(
            g.card(u).known,
            [
                Knowledge::FULL,
                Knowledge {
                    identity: true,
                    position: false
                }
            ]
        );
    }
}

/// `data/card_text.jsonl:967`, OP06-058: "[Trigger] Place up to 1 Character with a cost of 5 or
/// less at the bottom of the owner's deck." The battle ends when the attacker leaves.
#[test]
fn card_op06_058_trigger_bottoms_the_attacker() {
    let mut g = base()
        .turn(4, P1)
        .life(P0, &["OP06-058"])
        .field(P1, &[VERGO])
        .don(P0, 0, 0, 10)
        .build();
    let card = ids(&g, P0, ZoneKind::Life)[0];
    let attacker = uid(&g, P1, ZoneKind::Characters, VERGO);
    act(&mut g, Action::Attack(attacker));
    let l = leader(&g, P0);
    act(&mut g, Action::Pick(l));
    for kind in [
        ButtonKind::NoBlocker,
        ButtonKind::ResolveAttack,
        ButtonKind::Trigger,
    ] {
        act(&mut g, Action::Button { kind, choice: -1 });
    }
    let ev = act(&mut g, Action::Pick(attacker));
    assert_eq!(ids(&g, P1, ZoneKind::Deck).last(), Some(&attacker));
    assert_eq!(ids(&g, P0, ZoneKind::Trash), [card]);
    assert!(ev.contains(&Event::BattleEnded));
    assert_eq!((g.decision().actor, g.phase()), (P1, Phase::Main));
}

/// `data/card_text.jsonl:1314`, OP09-048 Dracule Mihawk: "[On Play] Draw 2 cards and trash 1 card
/// from your hand."
#[test]
fn card_op09_048_on_play_draws_2_and_trashes_1() {
    let mut g = base().hand(P0, &["OP09-048"]).build();
    let mihawk = uid(&g, P0, ZoneKind::Hand, "OP09-048");
    act(&mut g, Action::Deploy(mihawk));
    let hand = ids(&g, P0, ZoneKind::Hand);
    assert_eq!(hand.len(), 2);
    assert_eq!(sorted(&g.decision().options), picks_and(&[], &hand));
    act(&mut g, Action::Pick(hand[1]));
    assert_eq!(ids(&g, P0, ZoneKind::Trash), [hand[1]]);
    assert_eq!(ids(&g, P0, ZoneKind::Hand), [hand[0]]);
}

/// `data/card_text.jsonl:2417`, P-084 Buggy: "[On Play] Play up to 1 {Cross Guild} type Character
/// card with a cost of 6 or less from your hand."
#[test]
fn card_p_084_on_play_plays_cost_6_cross_guild() {
    let mut g = base()
        .hand(P0, &["P-084", "OP16-051", "ST25-003", FILLER])
        .build();
    let p084 = uid(&g, P0, ZoneKind::Hand, "P-084");
    let mohji = uid(&g, P0, ZoneKind::Hand, "OP16-051");
    act(&mut g, Action::Deploy(p084));
    assert_eq!(
        g.decision().options,
        [
            button(ButtonKind::SelectFriendlyTargets),
            Action::Pick(mohji)
        ]
    );
    act(&mut g, Action::Pick(mohji));
    assert!(ids(&g, P0, ZoneKind::Characters).contains(&mohji));
}

/// `data/card_text.jsonl:2417`, P-084: "This Character cannot attack."
#[test]
fn card_p_084_cannot_attack() {
    let g = base().field(P0, &["P-084"]).build();
    let p084 = uid(&g, P0, ZoneKind::Characters, "P-084");
    assert!(!g.decision().options.contains(&Action::Attack(p084)));
}

/// `data/card_text.jsonl:2770`, ST25-004 Buggy: "[Activate: Main] You may trash 1 card from your hand
/// and trash this Character: If your Leader is [Buggy], play up to 1 {Cross Guild} type Character
/// card with a cost of 6 or less from your hand." The cost is paid under any leader; the play needs
/// a Leader named Buggy, as the sim reads the name at the step (`CanUseV3ActionStep` 3620). Rocks
/// and Luffy are other leaders. OP16-041 is a Buggy of another type, and still a Leader named Buggy.
#[test]
fn st25_004_plays_cross_guild_only_under_a_buggy_leader() {
    let run = |leader: &str| {
        let mut g = Scenario::new(real_db(), [leader, "OP17-039"])
            .turn(3, P0)
            .deck(P0, &[FILLER; 8])
            .deck(P1, &[FILLER; 8])
            .don(P0, 10, 0, 0)
            .field(P0, &["ST25-004"])
            .hand(P0, &[HINA, "OP16-051", "ST25-002", "ST25-003"])
            .build();
        let buggy = uid(&g, P0, ZoneKind::Characters, "ST25-004");
        let (pay, cross_guild) = (
            uid(&g, P0, ZoneKind::Hand, HINA),
            uid(&g, P0, ZoneKind::Hand, "ST25-002"),
        );
        act(
            &mut g,
            Action::Activate {
                card: buggy,
                choice: 0,
            },
        );
        act(&mut g, Action::Pick(pay));
        (g, buggy, pay, cross_guild)
    };
    for leader in ["OP09-042", "OP16-041"] {
        let (mut g, buggy, pay, cross_guild) = run(leader);
        assert_eq!(
            g.decision().options.iter().filter(|o| matches!(o, Action::Pick(_))).count(),
            2,
            "{leader}: the two {{Cross Guild}} cards of cost 6 or less, not the one of cost 8"
        );
        act(&mut g, Action::Pick(cross_guild));
        assert!(ids(&g, P0, ZoneKind::Characters).contains(&cross_guild));
        assert_eq!(ids(&g, P0, ZoneKind::Trash), [buggy, pay]);
        assert_eq!(g.phase(), Phase::Main);
    }
    for leader in ["OP17-039", "OP17-079", "OP09-081"] {
        let (g, buggy, pay, _) = run(leader);
        assert_eq!(
            ids(&g, P0, ZoneKind::Trash),
            [buggy, pay],
            "{leader}: the cost was paid"
        );
        assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 3, "{leader}: nothing was played");
        assert!(ids(&g, P0, ZoneKind::Characters).is_empty());
        assert!(g.effect().is_none(), "{leader}: the effect ended, nothing is asked");
        assert_eq!(g.phase(), Phase::Main);
    }
}
