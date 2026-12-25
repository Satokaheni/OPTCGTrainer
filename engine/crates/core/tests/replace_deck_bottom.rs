//! A Character put at the bottom of its owner's deck while the owner has a replacement that applies
//! (`effects/replace.rs`): what the removing effect does once the owner declines, and who orders the
//! Characters that go to the bottom together (CR 3-1-7, 3-1-8).
//!
//! P0's Crocodile & Mihawk (ST25-003) may trash a card from hand instead of a {Cross Guild}
//! Character's removal by the opponent's effect, once per turn. `ZZ-003` is the same card without
//! "by your opponent's effect", and `ZZ-058` is Gravity Blade Raging Tiger (OP06-058) with a third
//! step, "draw 1 card", after the removal. Both are in `replace_cards.jsonl`.

use std::collections::HashSet;
use std::fs;
use std::sync::Arc;

use optcg_cards::testing::test_db;
use optcg_cards::{CardDb, repo_path};
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::events::Event;
use optcg_core::knowledge::Knowledge;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const BUGGY: &str = "OP09-042";
const ROCKS: &str = "OP17-039";
const FILLER: &str = "OP02-060";
const VERGO: &str = "OP01-065";
const HINA: &str = "EB05-026";
const CABAJI: &str = "ST25-002";
const ALVIDA: &str = "ST25-001";
const BLADE: &str = "OP06-058";
const BLADE_THEN_DRAW: &str = "ZZ-058";
const CROC_MIHAWK: &str = "ST25-003";
const CROC_MIHAWK_OWN: &str = "ZZ-003";

fn db() -> Arc<CardDb> {
    let real = [
        BUGGY, ROCKS, FILLER, VERGO, HINA, CABAJI, ALVIDA, BLADE, CROC_MIHAWK,
    ];
    let dump = fs::read_to_string(repo_path("data/cards_dump.jsonl")).expect("card data reads");
    let mut lines: String = dump
        .lines()
        .filter(|l| real.contains(&l.split('\t').next().unwrap_or_default()))
        .flat_map(|l| [l, "\n"])
        .collect();
    lines.push_str(include_str!("replace_cards.jsonl"));
    test_db(&lines)
}

fn button(kind: ButtonKind) -> Action {
    Action::Button { kind, choice: -1 }
}

fn act(g: &mut Game, a: Action) -> Vec<Event> {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?} refused: {e}"))
}

fn ids(g: &Game, seat: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone(seat, z).into_iter().map(|(u, _)| u).collect()
}

fn count(ev: &[Event], f: impl Fn(&Event) -> bool) -> usize {
    ev.iter().filter(|e| f(e)).count()
}

/// `owner` has the replacement card, Cabaji and Alvida in play, and a Hina and a Vergo in hand to
/// trash for it. `remover` has `removal` in hand and 10 DON!! to play it.
fn scenario(removal: &str, replacer: &str, owner: Seat, remover: Seat) -> Scenario {
    let deck = [FILLER; 8];
    let mut hands = [Vec::new(), Vec::new()];
    hands[owner.index()].extend([HINA, VERGO]);
    hands[remover.index()].push(removal);
    Scenario::new(db(), [BUGGY, ROCKS])
        .turn(4, remover)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .field(owner, &[replacer, CABAJI, ALVIDA])
        .hand(P0, &hands[0])
        .hand(P1, &hands[1])
}

struct Blade {
    g: Game,
    blade: Uid,
    cabaji: Uid,
    alvida: Uid,
}

/// P1 plays `blade` on P0's Cabaji and Alvida. The game stops at P0's replacement question.
fn blade_on_both(blade: &str) -> Blade {
    let mut g = scenario(blade, CROC_MIHAWK, P0, P1).build();
    let tiger = uid(&g, P1, ZoneKind::Hand, blade);
    let cabaji = uid(&g, P0, ZoneKind::Characters, CABAJI);
    let alvida = uid(&g, P0, ZoneKind::Characters, ALVIDA);
    act(&mut g, Action::Activate { card: tiger, choice: 0 });
    act(&mut g, Action::Pick(cabaji));
    act(&mut g, Action::Pick(alvida));
    skip_order_click(&mut g);
    Blade { g, blade: tiger, cabaji, alvida }
}

/// The player who isn't taking the turn is asked to click even their only waiting effect.
fn skip_order_click(g: &mut Game) {
    if let [only @ Action::Pick(u)] = g.decision().options[..]
        && u >= 1_000_000
    {
        act(g, only);
    }
}

fn started(ev: &[Event], card: Uid) -> usize {
    count(ev, |e| matches!(e, Event::EffectStarted { uid, .. } if *uid == card))
}

fn ended(ev: &[Event], card: Uid) -> usize {
    count(ev, |e| matches!(e, Event::EffectEnded { uid } if *uid == card))
}

/// The owner declines the replacement, the removing effect goes on only after the owner orders the
/// two Characters, and it ends once, at its own end, whatever steps it has after the removal.
fn declined_removal_runs_the_effect_to_its_own_end(blade: &str, draws_after: bool) {
    let Blade { mut g, blade, cabaji, alvida } = blade_on_both(blade);
    assert_eq!(g.decision().actor, P0, "the owner is asked about the replacement");
    let hand = ids(&g, P1, ZoneKind::Hand).len();

    let declined = act(&mut g, button(ButtonKind::Cancel));
    assert_eq!(g.decision().actor, P0, "the owner orders the two");
    assert!(g.decision().options.contains(&button(ButtonKind::FinalizeTopDeck)));
    assert_eq!(ended(&declined, blade), 0, "the removing effect isn't over at the question");
    assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), hand, "its next step waits for the answer");

    let ordered = act(&mut g, button(ButtonKind::FinalizeTopDeck));
    assert_eq!(started(&ordered, blade), 0, "it started before the decline, once");
    assert_eq!(
        ended(&declined, blade) + ended(&ordered, blade),
        usize::from(draws_after),
        "the removing effect ends once, at its own end"
    );
    assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), hand + usize::from(draws_after));
    let deck = ids(&g, P0, ZoneKind::Deck);
    assert_eq!(deck[deck.len() - 2..], [alvida, cabaji]);
    assert_eq!(g.decision().actor, P1, "the turn goes on");
}

/// The effect stepped aside for the replacement and `Arrange::resume` is `Flow::Ended`, not
/// `Flow::Finish`: the ordering question isn't the removing effect's end.
#[test]
fn declined_removal_ends_a_removing_effect_once() {
    declined_removal_runs_the_effect_to_its_own_end(BLADE, false);
}

#[test]
fn declined_removal_runs_the_step_after_the_removal_once() {
    declined_removal_runs_the_effect_to_its_own_end(BLADE_THEN_DRAW, true);
}


/// CR 3-1-7: one Character has no order to choose, so the owner is asked nothing, and the
/// opponent keeps knowing where it is.
#[test]
fn one_declined_character_at_the_bottom_asks_no_ordering_question() {
    let mut g = scenario(BLADE, CROC_MIHAWK, P0, P1).build();
    let tiger = uid(&g, P1, ZoneKind::Hand, BLADE);
    let cabaji = uid(&g, P0, ZoneKind::Characters, CABAJI);
    act(&mut g, Action::Activate { card: tiger, choice: 0 });
    act(&mut g, Action::Pick(cabaji));
    act(&mut g, Action::Button { kind: ButtonKind::SelectTargets, choice: 0 });
    skip_order_click(&mut g);
    assert_eq!(g.decision().actor, P0, "the owner is asked about the replacement");

    act(&mut g, button(ButtonKind::Cancel));
    assert_eq!(g.decision().actor, P1, "no ordering question: the turn goes on");
    assert!(!g.decision().options.contains(&button(ButtonKind::FinalizeTopDeck)));
    assert_eq!(ids(&g, P0, ZoneKind::Deck).last(), Some(&cabaji));
    assert_eq!(g.card(cabaji).known, [Knowledge::FULL, Knowledge::FULL]);
}

/// CR 3-1-8: two Characters that go to the bottom of the deck together keep their order from the
/// opponent, and nobody orders them when the owner's own effect put them there.
#[test]
fn owner_removing_their_own_characters_orders_nothing_and_hides_the_order() {
    let mut g = scenario(BLADE_THEN_DRAW, CROC_MIHAWK_OWN, P0, P0).build();
    let tiger = uid(&g, P0, ZoneKind::Hand, BLADE_THEN_DRAW);
    let cabaji = uid(&g, P0, ZoneKind::Characters, CABAJI);
    let alvida = uid(&g, P0, ZoneKind::Characters, ALVIDA);
    act(&mut g, Action::Activate { card: tiger, choice: 0 });
    act(&mut g, Action::Pick(cabaji));
    act(&mut g, Action::Pick(alvida));
    assert_eq!(g.decision().actor, P0);
    assert!(
        g.decision().options.contains(&button(ButtonKind::Cancel)),
        "the replacement covers the owner's own effect: {:?}",
        g.decision()
    );

    let hand = ids(&g, P0, ZoneKind::Hand).len();
    act(&mut g, button(ButtonKind::Cancel));
    assert_eq!(g.decision().actor, P0, "the removing effect's third step, then the turn");
    assert!(!g.decision().options.contains(&button(ButtonKind::FinalizeTopDeck)));
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), hand + 1, "it drew");
    let deck = ids(&g, P0, ZoneKind::Deck);
    let at_bottom: HashSet<Uid> = deck[deck.len() - 2..].iter().copied().collect();
    assert_eq!(at_bottom, HashSet::from([cabaji, alvida]));
    for card in [cabaji, alvida] {
        // The order is hidden, and the owner's draw after it costs the other
        // player the name too: it can't tell whether the card drawn was one of the two.
        assert_eq!(g.card(card).known, [Knowledge::FULL, Knowledge::NONE]);
    }
}
