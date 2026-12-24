//! The first 300 games with new cards (sim 1.46b): the differences found and repaired. Sim lines
//! are from `GameplayLogicScript.cs` of 1.46b.

use optcg_cards::testing::set_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::testing::Scenario;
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
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?}: {e}; offered {:?}", g.decision().options))
}

fn ids(g: &Game, s: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone(s, z).into_iter().map(|(u, _)| u).collect()
}

fn leader(g: &Game, s: Seat) -> Uid {
    ids(g, s, ZoneKind::Leader)[0]
}

fn button(g: &Game, kind: ButtonKind) -> Option<Action> {
    g.decision().options.iter().copied().find(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind))
}

// 1 -------------------------------------------------------------------------------------------

/// ST33-002 Sakazuki: "[When Attacking] You may trash 1 card from your hand: If your opponent has
/// 6 or more cards in their hand, your opponent trashes 1 card from their hand." The first step
/// trashes the card, the second is `ForceOpponent`. The sim hands the first card of the step before
/// to the opponent's part of the effect (`ForceOpponentV3Action` 11280, `NextV3ActionStep` 17099
/// with `bForcedStep`: "Skip Prev Target Clear"), so its table still names the card trashed.
#[test]
fn the_opponents_part_of_an_effect_still_names_the_card_before() {
    let mut g = base(["OP17-039", "OP09-042"])
        .field(P0, &["ST33-002"])
        .hand(P0, &["OP02-061"])
        .hand(P1, &[FILLER; 6])
        .build();
    let sak = ids(&g, P0, ZoneKind::Characters)[0];
    let mine = ids(&g, P0, ZoneKind::Hand)[0];
    act(&mut g, Action::Attack(sak));
    let t = leader(&g, P1);
    act(&mut g, Action::Pick(t));
    act(&mut g, Action::Pick(mine));
    let e = g.effect().expect("the opponent's part of the effect");
    assert_eq!((g.decision().actor, e.step), (P1, 2));
    assert_eq!(e.targets, vec![mine]);
}

// 4 -------------------------------------------------------------------------------------------

/// OP07-042 Gecko Moria has a replacement for itself (`PreBounce`), asked when ST03-009
/// Donquixote Doflamingo's [On Play] sends it to the hand. The sim's save queue (`lgo_SaveQueue`)
/// takes a Character only for a replacement that covers the owner's Characters
/// (`QueueUpPreBounceAction` 18917 to 18973): for a card's own replacement its table names no
/// target.
#[test]
fn a_replacement_for_its_own_card_names_no_target() {
    let mut g = base(["OP17-039", "OP06-080"])
        .hand(P0, &["ST03-009"])
        .field(P1, &["OP07-042", FILLER])
        .build();
    let moria = ids(&g, P1, ZoneKind::Characters)[0];
    let doffy = ids(&g, P0, ZoneKind::Hand)[0];
    act(&mut g, Action::Deploy(doffy));
    act(&mut g, Action::Pick(moria));
    let e = g.effect().expect("Moria's replacement is asked");
    assert_eq!((g.decision().actor, e.card), (P1, moria));
    assert_eq!(e.targets, Vec::<Uid>::new());
}

// 2 -------------------------------------------------------------------------------------------

/// OP06-092 Brook: "[On Play] Choose one: ... Your opponent places 3 cards from their trash at the
/// bottom of their deck in any order." After `ForceOpponent` the effect belongs to the opponent, and
/// the look list is their trash (`StartV3TopDeckFromTrash` 29343 reads `CurrentPlayer`, the player
/// acting). Which cards count is checked as the sim's `TempCheckCardIsViableTargetV3` 17437 does: on
/// a fresh copy of the effect for its card's owner, so "EnemyOnly" means the opponent's cards.
#[test]
fn the_opponent_looks_at_their_own_trash_after_a_forced_step() {
    let mut g = base(["OP17-039", "OP09-042"])
        .hand(P0, &["OP06-092"])
        .trash(P1, &["OP02-061", "OP02-062", "OP02-063", "OP02-064"])
        .build();
    let brook = ids(&g, P0, ZoneKind::Hand)[0];
    act(&mut g, Action::Deploy(brook));
    let second = g
        .decision()
        .options
        .iter()
        .copied()
        .find(|a| matches!(a, Action::Button { kind: ButtonKind::V3Choice, choice: 1 }))
        .expect("the second choice");
    act(&mut g, second);
    let trash = ids(&g, P1, ZoneKind::Trash);
    assert_eq!(g.decision().actor, P1);
    assert_eq!(g.shown(), trash.as_slice());
}

// 3 -------------------------------------------------------------------------------------------

/// EB02-045 Trafalgar Law: "[On Play] You may place 2 cards from your trash at the bottom of your
/// deck in any order: Choose one: draw 1 card, or if your opponent has 5 or more cards in their
/// hand, your opponent trashes 1 card from their hand." The cards looked at are shown while the
/// two are chosen. `ForceOpponent` ends the effect's turn at the table with `ClearActiveAction`
/// (25164), which empties the look list: the opponent's part shows nothing.
#[test]
fn the_look_list_is_empty_once_a_step_is_handed_to_the_opponent() {
    let mut g = base(["OP17-039", "OP09-042"])
        .hand(P0, &["EB02-045"])
        .hand(P1, &[FILLER; 5])
        .trash(P0, &["OP02-061", "OP02-062", "OP02-063", "OP02-064"])
        .build();
    let law = ids(&g, P0, ZoneKind::Hand)[0];
    act(&mut g, Action::Deploy(law));
    let cost = button(&g, ButtonKind::UseV3OnPlay).expect("the cost is asked");
    act(&mut g, cost);
    for card in ids(&g, P0, ZoneKind::Trash)[..2].to_vec() {
        act(&mut g, Action::Pick(card));
    }
    assert!(!g.shown().is_empty(), "the other trash cards are still looked at: {:?}", g.decision().options);
    let trash_choice = g
        .decision()
        .options
        .iter()
        .copied()
        .find(|a| matches!(a, Action::Button { kind: ButtonKind::V3Choice, choice: 0 }))
        .expect("the first choice");
    act(&mut g, trash_choice);
    assert_eq!(g.decision().actor, P1);
    assert_eq!(g.shown(), &[] as &[Uid]);
}

// 5 -------------------------------------------------------------------------------------------

/// OP06-119 Sanji: "[On Play] Reveal 1 card from the top of your deck and play up to 1 Character
/// with a cost of 9 or less other than [Sanji]. Then, place the rest at the bottom of your deck."
/// With another Sanji on top there is nothing to play, and the rest (that Sanji) goes to the bottom.
#[test]
fn sanji_puts_the_revealed_sanji_at_the_bottom() {
    let mut g = base(["OP17-039", "OP09-042"])
        .hand(P0, &["OP06-119"])
        .deck(P0, &["OP06-119", FILLER, FILLER, FILLER])
        .build();
    let top = ids(&g, P0, ZoneKind::Deck)[0];
    let sanji = ids(&g, P0, ZoneKind::Hand)[0];
    act(&mut g, Action::Deploy(sanji));
    let done = button(&g, ButtonKind::SelectFriendlyTargets).expect("nothing to play, so Done choosing");
    act(&mut g, done);
    assert!(g.effect().is_none());
    assert_eq!(ids(&g, P0, ZoneKind::Deck).last(), Some(&top), "{:?}", ids(&g, P0, ZoneKind::Deck));
}

// 9 -------------------------------------------------------------------------------------------

/// Game 901 move 145: ST33-002 Sakazuki's [When Attacking] trashes a card and hands its second part
/// to the opponent, who has fewer than 6 cards, so it ends at once. OP09-001 Shanks (the opponent's
/// Leader) waits with [On Your Opponent's Attack]. `ResolveAction` 14907 looks at who acts, not at
/// whose card it is: the opponent acts, effects wait, so the state is `Attack_BeforeBlocker`.
#[test]
fn the_effect_a_player_was_forced_into_ends_before_the_blocker_when_another_effect_waits() {
    let mut g = base(["OP17-039", "OP09-001"])
        .field(P0, &["ST33-002"])
        .hand(P0, &["OP02-061"])
        .hand(P1, &[FILLER; 2])
        .build();
    let sak = ids(&g, P0, ZoneKind::Characters)[0];
    let mine = ids(&g, P0, ZoneKind::Hand)[0];
    act(&mut g, Action::Attack(sak));
    let t = leader(&g, P1);
    act(&mut g, Action::Pick(t));
    act(&mut g, Action::Pick(mine));
    assert_eq!(g.phase().sim_name(), "Attack_BeforeBlocker");
    assert_eq!(g.decision().actor, P1);
    assert!(button(&g, ButtonKind::UseV3OnPlay).is_some(), "Shanks is asked: {:?}", g.decision().options);
}
