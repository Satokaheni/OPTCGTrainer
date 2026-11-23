//! The Rocks deck's cards whose effects need the Task 7 settings. Each test cites the card's line in `data/card_text.jsonl`.

use std::collections::BTreeSet;

use optcg_cards::testing::real_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::events::Event;
use optcg_core::knowledge::Knowledge;
use optcg_core::phase::Phase;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
/// Mohji, a vanilla cost-1 Character with no type of the Rocks Pirates.
const FILLER: &str = "OP02-060";
/// Kyo, a cost-2 "Rocks Pirates" Character.
const KYO: &str = "OP17-045";
const WEEVIL: &str = "ST03-002";

fn button(kind: ButtonKind, choice: i8) -> Action {
    Action::Button { kind, choice }
}

fn cancel() -> Action {
    button(ButtonKind::Cancel, -1)
}

fn base() -> Scenario {
    let deck = [FILLER; 8];
    Scenario::new(real_db(), ["OP17-039", "OP09-042"])
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P1, &[FILLER, FILLER])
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

/// Attacks `target` with `attacker` and answers no Blocker, so the Counter Step waits.
fn to_counter_step(g: &mut Game, attacker: Uid, target: Uid) {
    act(g, Action::Attack(attacker));
    act(g, Action::Pick(target));
    act(g, button(ButtonKind::NoBlocker, -1));
    assert_eq!(g.phase(), Phase::Counter);
}

/// `data/card_text.jsonl:2259`, OP17-039 Rocks D. Xebec (Leader): "[When Attacking] You may trash
/// 1 card from your hand: Reveal 1 card from the top of your deck. If the revealed card's type
/// includes "Rocks Pirates", draw 2 cards."
#[test]
fn card_op17_039_trashes_1_reveals_the_top_and_draws_2_on_rocks() {
    for (top, drawn) in [(KYO, 2), (FILLER, 0)] {
        let mut g = base()
            .hand(P0, &[FILLER])
            .deck(P0, &[top, FILLER, FILLER])
            .build();
        let (me, them) = (leader(&g, P0), leader(&g, P1));
        let card = ids(&g, P0, ZoneKind::Hand)[0];
        let revealed = ids(&g, P0, ZoneKind::Deck)[0];
        act(&mut g, Action::Attack(me));
        act(&mut g, Action::Pick(them));
        assert_eq!(
            sorted(&g.decision().options),
            picks_and(&[cancel()], &[card]),
            "the cost is optional"
        );
        let ev = act(&mut g, Action::Pick(card));
        assert!(ev.contains(&Event::Revealed { uid: revealed }));
        assert_eq!(g.card(revealed).known, [Knowledge::FULL; 2]);
        assert_eq!(g.shown(), [revealed]);
        assert_eq!(g.decision().options, [button(ButtonKind::V3Choice, 0)]);
        act(&mut g, button(ButtonKind::V3Choice, 0));
        assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), drawn, "top card {top}");
        assert_eq!(g.phase(), Phase::Blocker);
    }
}

/// `data/card_text.jsonl:1198`, OP08-051 Buckin: "[Your Turn] [On Play] Up to 1 of your [Edward
/// Weevil] cards gains +2000 power during this turn."
#[test]
fn card_op08_051_gives_weevil_2000_this_turn() {
    let mut g = base().hand(P0, &["OP08-051"]).field(P0, &[WEEVIL]).build();
    let buckin = uid(&g, P0, ZoneKind::Hand, "OP08-051");
    let weevil = uid(&g, P0, ZoneKind::Characters, WEEVIL);
    act(&mut g, Action::Deploy(buckin));
    assert_eq!(
        g.decision().options,
        [
            button(ButtonKind::SelectFriendlyTargets, 0),
            Action::Pick(weevil)
        ]
    );
    act(&mut g, Action::Pick(weevil));
    assert_eq!(g.power(weevil), 7000);
    act(&mut g, Action::EndTurn);
    assert_eq!(g.power(weevil), 5000, "only during this turn");
}

/// `data/card_text.jsonl:2270`, OP17-050 Streusen: "[On Play] Look at 2 cards from the top of your
/// deck, reorganize them in any order and place them at the top or bottom of your deck. Then, draw
/// 1 card."
#[test]
fn card_op17_050_orders_2_on_top_or_bottom_then_draws() {
    let deck = [KYO, "OP17-049", FILLER, "OP17-040"];
    let mut g = base().hand(P0, &["OP17-050"]).deck(P0, &deck).build();
    let streusen = uid(&g, P0, ZoneKind::Hand, "OP17-050");
    let d: Vec<Uid> = ids(&g, P0, ZoneKind::Deck);
    act(&mut g, Action::Deploy(streusen));
    assert_eq!(g.shown(), &d[..2]);
    assert_eq!(
        g.decision().options,
        [
            button(ButtonKind::V3Choice, 0),
            button(ButtonKind::V3Choice, 1)
        ]
    );
    act(&mut g, button(ButtonKind::V3Choice, 0));
    assert_eq!(
        sorted(&g.decision().options),
        picks_and(&[button(ButtonKind::FinalizeTopDeck, -1)], &d[..2])
    );
    act(&mut g, button(ButtonKind::FinalizeTopDeck, -1));
    assert_eq!(ids(&g, P0, ZoneKind::Deck), [d[3], d[0], d[1]]);
    assert_eq!(
        ids(&g, P0, ZoneKind::Hand),
        [d[2]],
        "then drew the next card"
    );

    let mut g = base().hand(P0, &["OP17-050"]).deck(P0, &deck).build();
    let streusen = uid(&g, P0, ZoneKind::Hand, "OP17-050");
    act(&mut g, Action::Deploy(streusen));
    act(&mut g, button(ButtonKind::V3Choice, 1));
    act(&mut g, Action::Pick(d[1]));
    assert_eq!(
        ids(&g, P0, ZoneKind::Hand),
        [d[1]],
        "d[1] went on top, then was drawn"
    );
    assert_eq!(ids(&g, P0, ZoneKind::Deck), [d[0], d[2], d[3]]);
    assert_eq!(g.card(d[0]).known[0], Knowledge::FULL);
    assert_eq!(g.phase(), Phase::Main);
}

/// `data/card_text.jsonl:2274`, OP17-054 Stussy: "[On Play] Up to 1 of your opponent's Characters
/// with a base cost of 6 or less cannot attack until the end of your opponent's next End Phase."
#[test]
fn card_op17_054_on_play_stops_a_base_cost_6_attacker() {
    let mut g = base()
        .hand(P0, &["OP17-054"])
        .field(P1, &["OP16-051", "EB05-026"])
        .build();
    let stussy = uid(&g, P0, ZoneKind::Hand, "OP17-054");
    let (six, seven) = (
        uid(&g, P1, ZoneKind::Characters, "OP16-051"),
        uid(&g, P1, ZoneKind::Characters, "EB05-026"),
    );
    act(&mut g, Action::Deploy(stussy));
    assert_eq!(
        g.decision().options,
        [
            button(ButtonKind::SelectEnemyCharacters, 0),
            Action::Pick(six)
        ]
    );
    act(&mut g, Action::Pick(six));
    act(&mut g, Action::EndTurn);
    assert!(!g.decision().options.contains(&Action::Attack(six)));
    assert!(g.decision().options.contains(&Action::Attack(seven)));
}

/// `data/card_text.jsonl:2274`, OP17-054: "[Activate: Main] You may rest 3 of your DON!! cards and
/// this Character: ..." A rested Stussy can't pay.
#[test]
fn card_op17_054_activate_needs_stussy_active() {
    let g = base().rested_field(P0, &["OP17-054"]).build();
    let stussy = uid(&g, P0, ZoneKind::Characters, "OP17-054");
    assert!(!g.decision().options.contains(&Action::Activate {
        card: stussy,
        choice: 1
    }));
}

/// `data/card_text.jsonl:2266`, OP17-046 Gloriosa: "[On Play] Place up to 1 Character with a cost
/// of 5 or less at the bottom of the owner's deck."
#[test]
fn card_op17_046_bottoms_a_cost_5_character() {
    let mut g = base()
        .hand(P0, &["OP17-046"])
        .field(P0, &[FILLER])
        .field(P1, &["OP01-065", "OP02-055"])
        .build();
    let gloriosa = uid(&g, P0, ZoneKind::Hand, "OP17-046");
    let mine = uid(&g, P0, ZoneKind::Characters, FILLER);
    let vergo = uid(&g, P1, ZoneKind::Characters, "OP01-065");
    act(&mut g, Action::Deploy(gloriosa));
    assert_eq!(
        sorted(&g.decision().options),
        picks_and(
            &[button(ButtonKind::SelectTargets, 0)],
            &[mine, gloriosa, vergo]
        ),
        "either side, Gloriosa herself too; the cost-6 Mihawk is out of reach"
    );
    act(&mut g, Action::Pick(vergo));
    assert_eq!(ids(&g, P1, ZoneKind::Deck).last(), Some(&vergo));
}

/// `data/card_text.jsonl:273`, EB05-028 Boa Hancock: "[On Play] If your opponent has 9 or more
/// cards in their hand, they trash 4 cards from their hand." The opponent chooses which.
#[test]
fn card_eb05_028_opponent_trashes_4_from_9_or_more() {
    let mut g = base()
        .hand(P0, &["EB05-028"])
        .hand(P1, &[FILLER; 9])
        .build();
    let boa = uid(&g, P0, ZoneKind::Hand, "EB05-028");
    act(&mut g, Action::Deploy(boa));
    let theirs = ids(&g, P1, ZoneKind::Hand);
    let d = g.decision().clone();
    assert_eq!(d.actor, P1);
    assert_eq!(sorted(&d.options), picks_and(&[], &theirs));
    for &u in &theirs[..4] {
        act(&mut g, Action::Pick(u));
    }
    assert_eq!(ids(&g, P1, ZoneKind::Trash), theirs[..4]);
    assert_eq!((g.decision().actor, g.phase()), (P0, Phase::Main));

    let mut g = base()
        .hand(P0, &["EB05-028"])
        .hand(P1, &[FILLER; 8])
        .build();
    let boa = uid(&g, P0, ZoneKind::Hand, "EB05-028");
    act(&mut g, Action::Deploy(boa));
    assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), 8);
    assert_eq!(g.decision().actor, P0);
}

/// `data/card_text.jsonl:2269`, OP17-049 Charlotte Linlin: "[On Play] Your opponent chooses one:
/// • Draw 2 cards. • Your opponent trashes 2 cards from their hand." The sim's data lists the trash
/// first (choice 0) and the draw second (choice 1).
#[test]
fn card_op17_049_on_play_the_opponent_chooses() {
    let play = |p1_hand: &[&str]| {
        let mut g = base().hand(P0, &["OP17-049"]).hand(P1, p1_hand).build();
        let linlin = uid(&g, P0, ZoneKind::Hand, "OP17-049");
        act(&mut g, Action::Deploy(linlin));
        let d = g.decision();
        assert_eq!(d.actor, P1, "the opponent chooses");
        assert_eq!(
            d.options,
            [
                button(ButtonKind::V3Choice, 0),
                button(ButtonKind::V3Choice, 1)
            ]
        );
        g
    };
    let mut g = play(&[FILLER, FILLER, FILLER]);
    act(&mut g, button(ButtonKind::V3Choice, 1));
    assert_eq!(
        ids(&g, P0, ZoneKind::Hand).len(),
        2,
        "Linlin's owner drew 2"
    );
    assert_eq!((g.decision().actor, g.phase()), (P0, Phase::Main));

    let mut g = play(&[FILLER, FILLER, FILLER]);
    act(&mut g, button(ButtonKind::V3Choice, 0));
    let theirs = ids(&g, P1, ZoneKind::Hand);
    assert_eq!(g.decision().actor, P1);
    assert_eq!(sorted(&g.decision().options), picks_and(&[], &theirs));
    act(&mut g, Action::Pick(theirs[0]));
    act(&mut g, Action::Pick(theirs[2]));
    assert_eq!(ids(&g, P1, ZoneKind::Hand), [theirs[1]]);
    assert!(ids(&g, P0, ZoneKind::Hand).is_empty());
    assert_eq!(g.decision().actor, P0);

    // Sim `RemainingTargetsToSelect` 30726: with 1 card the opponent trashes it and the effect ends,
    // with no Select button to press.
    let mut g = play(&[FILLER]);
    act(&mut g, button(ButtonKind::V3Choice, 0));
    let only = ids(&g, P1, ZoneKind::Hand)[0];
    assert_eq!(g.decision().options, [Action::Pick(only)]);
    act(&mut g, Action::Pick(only));
    assert_eq!(ids(&g, P1, ZoneKind::Trash), [only]);
    assert_eq!((g.decision().actor, g.phase()), (P0, Phase::Main));
}

/// `data/card_text.jsonl:2269`, OP17-049: "[On Your Opponent's Attack] [Once Per Turn] You may
/// trash 1 card from your hand: Up to 1 of your Leader or Characters gains +1000 power during
/// this battle."
#[test]
fn card_op17_049_on_opponents_attack_gives_1000_this_battle() {
    let mut g = base()
        .turn(4, P1)
        .field(P0, &["OP17-049"])
        .hand(P0, &[FILLER])
        .field(P1, &["EB05-026"])
        .life(P0, &[FILLER])
        .build();
    let (me, hina) = (
        leader(&g, P0),
        uid(&g, P1, ZoneKind::Characters, "EB05-026"),
    );
    let card = ids(&g, P0, ZoneKind::Hand)[0];
    act(&mut g, Action::Attack(hina));
    act(&mut g, Action::Pick(me));
    assert_eq!(g.decision().actor, P0);
    act(&mut g, Action::Pick(card));
    act(&mut g, Action::Pick(me));
    assert_eq!(g.power(me), 6000);
    act(&mut g, button(ButtonKind::NoBlocker, -1));
    act(&mut g, button(ButtonKind::ResolveAttack, -1));
    assert_eq!(g.power(me), 5000, "the battle is over");
}

/// `data/card_text.jsonl:2268`, OP17-048 Shiki: "[When Attacking]/[On Your Opponent's Attack] [Once
/// Per Turn] You may trash 1 card with a type including "Rocks Pirates" from your hand: Give up to
/// 1 of your opponent's Characters −3000 power during this turn."
#[test]
fn card_op17_048_trashes_a_rocks_card_for_minus_3000() {
    let mut g = base()
        .field(P0, &["OP17-048"])
        .hand(P0, &[KYO, FILLER])
        .field(P1, &["EB05-026"])
        .build();
    let shiki = uid(&g, P0, ZoneKind::Characters, "OP17-048");
    let kyo = uid(&g, P0, ZoneKind::Hand, KYO);
    let hina = uid(&g, P1, ZoneKind::Characters, "EB05-026");
    act(&mut g, Action::Attack(shiki));
    let them = leader(&g, P1);
    act(&mut g, Action::Pick(them));
    assert_eq!(
        sorted(&g.decision().options),
        picks_and(&[cancel()], &[kyo]),
        "only a Rocks Pirates card pays"
    );
    act(&mut g, Action::Pick(kyo));
    act(&mut g, Action::Pick(hina));
    assert_eq!(g.power(hina), 5000);
    act(&mut g, button(ButtonKind::NoBlocker, -1));
    act(&mut g, button(ButtonKind::ResolveAttack, -1));
    assert_eq!(g.power(hina), 5000, "for the rest of the turn");
    act(&mut g, Action::EndTurn);
    assert_eq!(g.power(hina), 8000);
}

/// OP17-048: "[Rush: Character]".
#[test]
fn card_op17_048_rush_attacks_characters_the_turn_it_is_played() {
    let mut g = base()
        .hand(P0, &["OP17-048"])
        .rested_field(P1, &[FILLER])
        .build();
    let shiki = uid(&g, P0, ZoneKind::Hand, "OP17-048");
    act(&mut g, Action::Deploy(shiki));
    assert!(g.decision().options.contains(&Action::Attack(shiki)));
}

/// `data/card_text.jsonl:2338`, OP17-118 Rocks D. Xebec: "[On Play] Draw 1 card and play up to 2
/// {Rocks Pirates} type cards with different card names and a total cost of 9 or less from your
/// hand."
#[test]
fn card_op17_118_plays_two_rocks_cards_of_different_names_and_total_cost_9() {
    let mut g = base()
        .hand(P0, &["OP17-118", KYO, KYO, "OP17-040", "OP17-049"])
        .build();
    let xebec = uid(&g, P0, ZoneKind::Hand, "OP17-118");
    let hand = ids(&g, P0, ZoneKind::Hand);
    let (kyo1, kyo2, newgate, linlin) = (hand[1], hand[2], hand[3], hand[4]);
    act(&mut g, Action::Deploy(xebec));
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 5, "drew 1");
    assert_eq!(
        sorted(&g.decision().options),
        picks_and(
            &[button(ButtonKind::SelectFriendlyTargets, 0)],
            &[kyo1, kyo2, newgate, linlin]
        )
    );
    act(&mut g, Action::Pick(newgate));
    assert_eq!(
        sorted(&g.decision().options),
        picks_and(
            &[button(ButtonKind::SelectFriendlyTargets, 0)],
            &[kyo1, kyo2]
        ),
        "6 + 5 is over 9"
    );
    act(&mut g, Action::Pick(kyo1));
    let field: BTreeSet<Uid> = ids(&g, P0, ZoneKind::Characters).into_iter().collect();
    assert!(field.contains(&newgate) && field.contains(&kyo1) && field.contains(&xebec));
}

/// `data/card_text.jsonl:2275`, OP17-055: "[Main] You may rest 1 of your DON!! cards: Up to 1 of
/// your [Rocks.D.Xebec] gains [Unblockable] during this turn."
#[test]
fn card_op17_055_main_makes_xebec_unblockable() {
    let mut g = base()
        .hand(P0, &["OP17-055"])
        .field(P1, &["OP17-046"])
        .don(P0, 1, 0, 9)
        .build();
    let event = uid(&g, P0, ZoneKind::Hand, "OP17-055");
    let (me, them) = (leader(&g, P0), leader(&g, P1));
    act(
        &mut g,
        Action::Activate {
            card: event,
            choice: 0,
        },
    );
    assert_eq!(ids(&g, P0, ZoneKind::Trash), [event]);
    assert_eq!(
        g.decision().options,
        [cancel(), button(ButtonKind::UseV3OnPlay, -1)]
    );
    act(&mut g, button(ButtonKind::UseV3OnPlay, -1));
    assert_eq!(g.don(P0).active, 0);
    assert_eq!(
        g.decision().options,
        [
            button(ButtonKind::SelectFriendlyTargets, 0),
            Action::Pick(me)
        ]
    );
    act(&mut g, Action::Pick(me));
    act(&mut g, Action::Attack(me));
    act(&mut g, Action::Pick(them));
    assert_eq!(
        g.decision().options,
        [cancel()],
        "the Leader's own [When Attacking] cost, with no hand to pay it"
    );
    act(&mut g, cancel());
    assert_eq!(
        g.decision().options,
        [button(ButtonKind::NoBlocker, -1)],
        "Gloriosa's [Blocker] can't block it"
    );
}

/// OP17-055's [Unblockable] lasts "during this turn" (CR 6-6-1-3): on Xebec's next attack,
/// Gloriosa can block again.
#[test]
fn card_op17_055_unblockable_ends_with_the_turn() {
    let mut g = base()
        .hand(P0, &["OP17-055"])
        .field(P1, &["OP17-046"])
        .don(P0, 1, 0, 9)
        .build();
    let event = uid(&g, P0, ZoneKind::Hand, "OP17-055");
    let gloriosa = uid(&g, P1, ZoneKind::Characters, "OP17-046");
    let (me, them) = (leader(&g, P0), leader(&g, P1));
    act(&mut g, Action::Activate { card: event, choice: 0 });
    act(&mut g, button(ButtonKind::UseV3OnPlay, -1));
    act(&mut g, Action::Pick(me));
    act(&mut g, Action::EndTurn);
    act(&mut g, Action::EndTurn);
    assert_eq!(g.decision().actor, P0);
    act(&mut g, Action::Attack(me));
    act(&mut g, Action::Pick(them));
    act(&mut g, cancel());
    let options = g.decision().options.clone();
    assert!(options.contains(&Action::Pick(gloriosa)), "Gloriosa blocks again: {options:?}");
}

/// `data/card_text.jsonl:2275`, OP17-055: "[Counter] Up to 1 of your Leader with a type including
/// "Rocks Pirates" or up to 1 of your Character with a type including "Rocks Pirates" gains +2000
/// power during this battle."
#[test]
fn card_op17_055_counter_gives_2000_this_battle() {
    let mut g = base()
        .turn(4, P1)
        .hand(P0, &["OP17-055"])
        .field(P0, &[FILLER])
        .life(P0, &[FILLER])
        .field(P1, &["EB05-026"])
        .build();
    let event = uid(&g, P0, ZoneKind::Hand, "OP17-055");
    let (me, hina) = (
        leader(&g, P0),
        uid(&g, P1, ZoneKind::Characters, "EB05-026"),
    );
    to_counter_step(&mut g, hina, me);
    act(&mut g, Action::Pick(event));
    assert_eq!(
        g.decision().options,
        [
            button(ButtonKind::SelectFriendlyTargets, 0),
            Action::Pick(me)
        ],
        "the vanilla Character isn't Rocks Pirates"
    );
    act(&mut g, Action::Pick(me));
    assert_eq!(g.power(me), 7000);
    assert_eq!(g.phase(), Phase::Counter);
    let ev = act(&mut g, button(ButtonKind::ResolveAttack, -1));
    assert!(ev.contains(&Event::PowersCompared {
        attacker: hina,
        defender: me,
        attacker_power: 8000,
        defender_power: 7000,
    }));
    assert_eq!(g.power(me), 5000);
}

/// `data/card_text.jsonl:2276`, OP17-056: "[Main] You may rest 5 of your DON!! cards: Return up to
/// 1 Character with a cost of 6 or less to the owner's hand."
#[test]
fn card_op17_056_main_returns_a_cost_6_character() {
    let mut g = base()
        .hand(P0, &["OP17-056"])
        .field(P1, &["OP16-051", "EB05-026"])
        .don(P0, 5, 0, 5)
        .build();
    let event = uid(&g, P0, ZoneKind::Hand, "OP17-056");
    let six = uid(&g, P1, ZoneKind::Characters, "OP16-051");
    act(
        &mut g,
        Action::Activate {
            card: event,
            choice: 0,
        },
    );
    act(&mut g, button(ButtonKind::UseV3OnPlay, -1));
    assert_eq!(g.don(P0).rested, 5);
    assert_eq!(
        g.decision().options,
        [button(ButtonKind::SelectTargets, 0), Action::Pick(six)]
    );
    act(&mut g, Action::Pick(six));
    assert_eq!(ids(&g, P1, ZoneKind::Hand), [six]);
}

/// OP17-056 with fewer than 5 active DON!!: the "you may" cost can't be paid, so the step that
/// asks is skipped and the required effect ends. The Event is already trashed (sim step 0).
#[test]
fn card_op17_056_main_without_5_don_does_nothing() {
    let mut g = base()
        .hand(P0, &["OP17-056"])
        .field(P1, &["OP16-051"])
        .don(P0, 4, 0, 6)
        .build();
    let event = uid(&g, P0, ZoneKind::Hand, "OP17-056");
    act(
        &mut g,
        Action::Activate {
            card: event,
            choice: 0,
        },
    );
    assert_eq!(ids(&g, P0, ZoneKind::Trash), [event]);
    assert_eq!(g.don(P0).active, 4);
    assert_eq!(g.phase(), Phase::Main);
    assert_eq!(ids(&g, P1, ZoneKind::Characters).len(), 1);
}

/// `data/card_text.jsonl:2260`, OP17-040 Edward.Newgate: "[Once Per Turn] When your Leader with a
/// type including "Rocks Pirates" attacks or is attacked, you may trash 1 card from your hand to
/// activate this effect. Your Leader gains +3000 power during this battle."
#[test]
fn card_op17_040_leader_gains_3000_this_battle() {
    let mut g = base()
        .field(P0, &["OP17-040"])
        .hand(P0, &[FILLER, FILLER])
        .build();
    let newgate = uid(&g, P0, ZoneKind::Characters, "OP17-040");
    let (me, them) = (leader(&g, P0), leader(&g, P1));
    act(&mut g, Action::Attack(me));
    act(&mut g, Action::Pick(them));
    assert_eq!(g.action_choices(), [me, newgate]);
    act(&mut g, Action::Pick(1_000_001));
    let card = ids(&g, P0, ZoneKind::Hand)[0];
    act(&mut g, Action::Pick(card));
    assert_eq!(g.power(me), 8000);
    act(&mut g, cancel());
    act(&mut g, button(ButtonKind::NoBlocker, -1));
    act(&mut g, button(ButtonKind::ResolveAttack, -1));
    assert_eq!(g.power(me), 5000);
}
