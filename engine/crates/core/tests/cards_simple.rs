//! Real cards whose effects need only the Task 6 settings. Each test cites the card's line in
//! `data/card_text.jsonl`.

use optcg_cards::testing::real_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::phase::Phase;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const FILLER: &str = "OP02-060";

fn base() -> Scenario {
    let deck = [FILLER; 8];
    Scenario::new(real_db(), ["OP09-042", "OP17-039"])
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(Seat::P1, &deck)
        .don(P0, 10, 0, 0)
}

fn act(g: &mut Game, a: Action) {
    g.apply(&a)
        .unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
}

fn hand(g: &Game) -> Vec<Uid> {
    g.zone(P0, ZoneKind::Hand)
        .into_iter()
        .map(|(u, _)| u)
        .collect()
}

fn play(hand_cards: &[&str], card: &str) -> Game {
    let mut g = base().hand(P0, hand_cards).build();
    let c = uid(&g, P0, ZoneKind::Hand, card);
    act(&mut g, Action::Deploy(c));
    g
}

/// `data/card_text.jsonl:2152`, OP16-051 Mohji & Cabaji: "[On Play] If you have 5 or less cards
/// in your hand, draw 2 cards." The hand is counted when the effect resolves, after the play.
#[test]
fn card_op16_051_draws_2_only_with_5_or_less_in_hand() {
    for (others, after) in [(5, 7), (6, 6)] {
        let mut cards = vec![FILLER; others];
        cards.push("OP16-051");
        let g = play(&cards, "OP16-051");
        assert_eq!(hand(&g).len(), after, "{others} in hand when it resolves");
        assert_eq!(g.decision().phase, Phase::Main);
    }
}

/// `data/card_text.jsonl:2272`, OP17-052 Don Marlon: "[On Play] Add up to 1 blue Event with a
/// cost of 0 from your trash to your hand." OP09-057 is a blue Event of cost 1 and OP17-045 a
/// Character, so only OP17-055 and OP17-056 are offered.
#[test]
fn card_op17_052_adds_blue_cost0_event_from_trash() {
    let mut g = base()
        .hand(P0, &["OP17-052"])
        .trash(P0, &["OP17-045", "OP17-055", "OP09-057", "OP17-056"])
        .build();
    let (e55, e56) = (
        uid(&g, P0, ZoneKind::Trash, "OP17-055"),
        uid(&g, P0, ZoneKind::Trash, "OP17-056"),
    );
    let c = uid(&g, P0, ZoneKind::Hand, "OP17-052");
    act(&mut g, Action::Deploy(c));
    let select = Action::Button {
        kind: ButtonKind::SelectFriendlyTargets,
        choice: 0,
    };
    assert_eq!(
        g.decision().options,
        [select, Action::Pick(e55), Action::Pick(e56)]
    );
    assert_eq!(
        g.shown(),
        [e55, e56],
        "the sim's look list holds the matches"
    );
    act(&mut g, Action::Pick(e56));
    assert_eq!(hand(&g), [e56]);
    assert!(!g.zone(P0, ZoneKind::Trash).iter().any(|&(u, _)| u == e56));
    assert!(g.shown().is_empty());
    assert_eq!(g.decision().phase, Phase::Main);
}

/// With no match in the trash the step that adds one is skipped (`TopDeckCountOrMore`), so
/// nothing is asked.
#[test]
fn card_op17_052_asks_nothing_without_a_match() {
    let mut g = base()
        .hand(P0, &["OP17-052"])
        .trash(P0, &["OP09-057"])
        .build();
    let c = uid(&g, P0, ZoneKind::Hand, "OP17-052");
    act(&mut g, Action::Deploy(c));
    assert_eq!(g.decision().phase, Phase::Main);
    assert!(g.decision().options.contains(&Action::EndTurn));
}

/// `data/card_text.jsonl:2265`, OP17-045 Kyo: "[On Play] Draw 1 card."
#[test]
fn card_op17_045_kyo_on_play_draws_1() {
    let g = play(&["OP17-045"], "OP17-045");
    assert_eq!(hand(&g).len(), 1);
}

/// `data/card_text.jsonl:2260`, OP17-040 Edward.Newgate: "[On Play] Draw 1 card."
#[test]
fn card_op17_040_newgate_on_play_draws_1() {
    let g = play(&["OP17-040"], "OP17-040");
    assert_eq!(hand(&g).len(), 1);
}
