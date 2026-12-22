//! Wave 5 pieces (Life), each tested with a real card's own words. Sim lines are 1.46b
//! `GameplayLogicScript.cs`. A line that starts `data/card_text_1.46b.jsonl` quotes the card.

use optcg_cards::testing::set_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::events::Event;
use optcg_core::keywords::{has_blocker, has_rush};
use optcg_core::knowledge::Knowledge;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const ROCKS: &str = "OP17-039";
const BUGGY: &str = "OP09-042";
const CROCUS: &str = "EB01-041";
const YAMA: &str = "EB01-018";

fn button(kind: ButtonKind) -> Action {
    Action::Button { kind, choice: -1 }
}

fn act(g: &mut Game, a: Action) -> Vec<Event> {
    let ev = g.apply(&a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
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

fn picks(g: &Game) -> Vec<Uid> {
    g.decision()
        .options
        .iter()
        .filter_map(|a| match *a {
            Action::Pick(u) => Some(u),
            _ => None,
        })
        .collect()
}

fn has_button(g: &Game, kind: ButtonKind) -> bool {
    g.decision().options.iter().any(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind))
}

fn press(g: &mut Game, kind: ButtonKind) {
    act(g, button(kind));
}

/// Presses the offered button of this kind, whatever its choice number.
fn press_offered(g: &mut Game, kind: ButtonKind) {
    let a = g
        .decision()
        .options
        .iter()
        .copied()
        .find(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind))
        .unwrap_or_else(|| panic!("no {kind:?} button in {:?}", g.decision().options));
    act(g, a);
}

fn done(g: &Game) -> bool {
    g.decision().options.contains(&Action::EndTurn)
}

fn end_turn(g: &mut Game) {
    act(g, Action::EndTurn);
}

fn play(g: &mut Game, id: &str) -> Vec<Event> {
    let card = uid(g, P0, ZoneKind::Hand, id);
    act(g, Action::Deploy(card))
}

fn base_for(leaders: [&str; 2]) -> Scenario {
    let deck = [FILLER; 12];
    Scenario::new(set_db("1.46b"), leaders)
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

fn base() -> Scenario {
    base_for([ROCKS, BUGGY])
}

fn activatable(g: &Game, card: Uid, choice: u8) -> bool {
    g.decision().options.contains(&Action::Activate { card, choice })
}


fn opened(g: &Game, kind: ButtonKind) -> bool {
    has_button(g, kind)
}

/// Attacks the opposing Leader with `attacker` and goes as far as the Block Step.
fn attack_up_to_block(g: &mut Game, attacker: Uid) {
    let them = leader(g, g.card(attacker).owner.other());
    act(g, Action::Attack(attacker));
    act(g, Action::Pick(them));
}

// ---------------------------------------------------------------------------------------------
// details.LifeXOrMore, details.OppLifeXOrLess, proc.LifeXOrLess

/// `data/card_text_1.46b.jsonl`, P-048 Arlong: "[DON!! x1] [When Attacking] If you have 4 or more
/// Life cards, your opponent places 1 card from their hand at the bottom of their deck." Exactly 4
/// passes, 3 doesn't, and then the opponent's step never starts (sim 4103: a `Required` step that
/// can't run ends the effect).
#[test]
fn card_p_048_asks_the_opponent_only_with_four_life_cards() {
    for (life, asked) in [(3, false), (4, true), (5, true)] {
        let mut g = base().field(P0, &["P-048"]).life(P0, &vec![FILLER; life]).hand(P1, &[FILLER, YAMA]).build();
        let arlong = uid(&g, P0, ZoneKind::Characters, "P-048");
        act(&mut g, Action::AttachDon(arlong));
        attack_up_to_block(&mut g, arlong);
        let asks_them = g.decision().actor == P1 && picks(&g).len() == 2;
        assert_eq!(asks_them, asked, "{life} Life cards");
        if asked {
            let card = picks(&g)[0];
            act(&mut g, Action::Pick(card));
            assert!(ids(&g, P1, ZoneKind::Deck).contains(&card), "placed at the bottom of their deck");
        } else {
            assert!(opened(&g, ButtonKind::NoBlocker), "the attack goes on, nobody was asked");
        }
    }
}

/// `data/card_text_1.46b.jsonl`, EB01-054 Gan.Fall: "[On Play] If your opponent has 1 or less Life
/// cards, K.O. up to 1 of your opponent's Characters with a cost of 3 or less." At 1 Life the
/// target is asked, at 2 the step can't run (it isn't `Required`, and nothing follows it).
#[test]
fn card_eb01_054_kos_only_while_the_opponent_has_one_life_card() {
    for (life, ko) in [(1, true), (2, false)] {
        let mut g = base().hand(P0, &["EB01-054"]).field(P1, &[FILLER]).life(P1, &vec![FILLER; life]).build();
        let victim = uid(&g, P1, ZoneKind::Characters, FILLER);
        play(&mut g, "EB01-054");
        assert_eq!(picks(&g).contains(&victim), ko, "{life} Life cards");
        if ko {
            act(&mut g, Action::Pick(victim));
            assert!(ids(&g, P1, ZoneKind::Trash).contains(&victim));
        }
    }
}

/// `data/card_text_1.46b.jsonl`, OP14-107 Shakuyaku: "[On Play] If your opponent has 3 or less Life
/// cards, draw 2 cards and trash 2 cards from your hand." The first step is `Required`: at 4 the
/// effect ends there, no draw and no trash; at exactly 3 both happen.
#[test]
fn card_op14_107_needs_the_opponent_at_three_life_or_less() {
    for (life, draws) in [(4, false), (3, true)] {
        let mut g = base().hand(P0, &["OP14-107", FILLER, FILLER]).life(P1, &vec![FILLER; life]).build();
        play(&mut g, "OP14-107");
        let hand = ids(&g, P0, ZoneKind::Hand).len();
        assert_eq!(hand, if draws { 4 } else { 2 }, "{life} Life cards: drew or not");
        assert_eq!(g.decision().actor == P0 && !picks(&g).is_empty(), draws, "the trash question");
    }
}

/// `data/card_text_1.46b.jsonl`, EB04-061 Monkey.D.Luffy: "If you have 1 or less Life cards, give
/// this card in your hand -1 cost." Cost 10 in the hand, 9 at Life 1 and at Life 0, 10 at Life 2.
#[test]
fn card_eb04_061_costs_one_less_in_the_hand_with_one_life_card() {
    for (life, cost) in [(0, 9), (1, 9), (2, 10)] {
        let g = base().hand(P0, &["EB04-061"]).life(P0, &vec![FILLER; life]).build();
        let luffy = uid(&g, P0, ZoneKind::Hand, "EB04-061");
        assert_eq!(g.cost(luffy), cost, "{life} Life cards");
    }
}

/// `data/card_text_1.46b.jsonl`, OP12-107 Donquixote Doflamingo: "If you have 2 or less Life cards,
/// this Character gains [Rush]." Exactly 2 has it, 3 doesn't, read live.
#[test]
fn card_op12_107_has_rush_at_two_life_cards_or_fewer() {
    for (life, rush) in [(3, false), (2, true), (0, true)] {
        let mut g = base().hand(P0, &["OP12-107"]).life(P0, &vec![FILLER; life]).build();
        play(&mut g, "OP12-107");
        let doffy = uid(&g, P0, ZoneKind::Characters, "OP12-107");
        assert_eq!(has_rush(&g, doffy), rush, "{life} Life cards");
    }
}

/// `data/card_text_1.46b.jsonl`, EB04-001 Jewelry Bonney (Leader): "[Opponent's Turn] If you have 1
/// or less Life cards, this Leader gains +2000 power." Read live: a hit that leaves 1 Life turns it
/// on after the hit (the attack of 6000 against 5000 hits, and the damage is not 7000 against 6000).
#[test]
fn leader_eb04_001_gains_power_in_the_opponents_turn_at_one_life() {
    for (life, power) in [(2, 5000), (1, 7000), (0, 7000)] {
        let g = base_for([BUGGY, "EB04-001"]).life(P1, &vec![FILLER; life]).build();
        let bonney = leader(&g, P1);
        assert_eq!(g.power(bonney), power, "{life} Life cards, in the opponent's turn");
    }
    let g = base_for(["EB04-001", BUGGY]).life(P0, &[FILLER]).build();
    assert_eq!(g.power(leader(&g, P0)), 5000, "not in its own turn");
}

// ---------------------------------------------------------------------------------------------
// effect.TakeTopLife, effect.TakeBottomLife

const LIFE_A: &str = "OP02-061";
const LIFE_B: &str = "OP02-062";
const LIFE_C: &str = "OP02-063";

fn life_ids(g: &Game, seat: Seat) -> Vec<Uid> {
    ids(g, seat, ZoneKind::Life)
}

/// What the other seat's view of `owner`'s hand holds by name.
fn known_to_other(g: &Game, owner: Seat) -> usize {
    g.view(owner.other()).opp_known_hand.values().map(|&n| usize::from(n)).sum()
}

/// `data/card_text_1.46b.jsonl`, OP12-100 Sabo: "If you have 3 or less Life cards, this Character
/// gains [Blocker] and +3 cost. [On Play] You may add 1 card from the top of your Life cards to
/// your hand: Draw 2 cards and trash 1 card from your hand." The top card goes to the hand (sim
/// 1111): its owner knows it and the other seat only that a Life card left. The passive reads the
/// Life count live, so Sabo has [Blocker] and costs 8 from the moment Life is 3. [On Play] is not
/// damage: nobody is asked about a [Trigger].
#[test]
fn card_op12_100_takes_the_top_life_card_then_draws_and_trashes() {
    let mut g = base().hand(P0, &["OP12-100", FILLER]).life(P0, &[LIFE_A, LIFE_B, LIFE_C, FILLER]).build();
    let (top, hand_before) = (life_ids(&g, P0)[0], ids(&g, P0, ZoneKind::Hand).len());
    play(&mut g, "OP12-100");
    let sabo = uid(&g, P0, ZoneKind::Characters, "OP12-100");
    assert_eq!((has_blocker(&g, sabo), g.cost(sabo)), (false, 5), "4 Life cards");
    assert!(has_button(&g, ButtonKind::UseV3OnPlay) && has_button(&g, ButtonKind::Cancel));
    let ev = act(&mut g, button(ButtonKind::UseV3OnPlay));
    assert!(ev.contains(&Event::LifeTaken { by: sabo, uid: top, top: true, slot: 3 }), "{ev:?}");
    assert_eq!(life_ids(&g, P0).len(), 3);
    assert!(ids(&g, P0, ZoneKind::Hand).contains(&top), "the top card is in the hand");
    assert_eq!(g.card(top).known[P0.index()], Knowledge::FULL, "known to its owner");
    assert_eq!(g.card(top).known[P1.index()], Knowledge::NONE, "and to nobody else");
    assert_eq!(known_to_other(&g, P0), 0, "P1 learned no name");
    assert_eq!((has_blocker(&g, sabo), g.cost(sabo)), (true, 8), "3 Life cards");
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), hand_before - 1 + 1 + 2, "Sabo left the hand, the Life card and two draws came");
    assert!(!picks(&g).is_empty(), "the trash question");
    let pick = picks(&g)[0];
    act(&mut g, Action::Pick(pick));
    assert!(done(&g));
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&pick));
}

fn choice(i: i8) -> Action {
    Action::Button { kind: ButtonKind::V3Choice, choice: i }
}

/// `data/card_text_1.46b.jsonl`, OP06-024 Ikaros Much: "[On Play] If your Leader has the {New
/// Fish-Man Pirates} type, play up to 1 {Fish-Man} type Character card with a cost of 4 or less
/// from your hand. Then, add 1 card from the top of your Life cards to your hand." The take is the
/// effect, not a price: with no {Fish-Man} in the hand it still happens (Q&A OP06-024).
#[test]
fn card_op06_024_takes_a_life_card_although_no_fish_man_can_be_played() {
    let mut g = base_for(["OP06-020", BUGGY]).hand(P0, &["OP06-024"]).life(P0, &[LIFE_A, LIFE_B]).build();
    let top = life_ids(&g, P0)[0];
    play(&mut g, "OP06-024");
    assert!(has_button(&g, ButtonKind::SelectFriendlyTargets), "asked although the hand holds no {{Fish-Man}}");
    press_offered(&mut g, ButtonKind::SelectFriendlyTargets);
    assert!(ids(&g, P0, ZoneKind::Hand).contains(&top), "the top Life card is in the hand");
    assert_eq!(life_ids(&g, P0).len(), 1);
}

/// `data/card_text_1.46b.jsonl`, OP15-100 Kamakiri: "[On Play] You may trash this Character and add
/// 1 card from the top of your Life cards to your hand: K.O. up to 1 of your opponent's Characters
/// with a cost of 6 or less." Both parts of the price, then the K.O. (the step order is the sim's:
/// the take, then the trash of itself). At 0 Life nothing is offered at all.
#[test]
fn card_op15_100_pays_with_itself_and_a_life_card_to_ko() {
    let mut g = base().hand(P0, &["OP15-100"]).life(P0, &[LIFE_A, LIFE_B]).field(P1, &[CROCUS]).build();
    let (top, victim) = (life_ids(&g, P0)[0], uid(&g, P1, ZoneKind::Characters, CROCUS));
    play(&mut g, "OP15-100");
    act(&mut g, button(ButtonKind::UseV3OnPlay));
    let kamakiri = ids(&g, P0, ZoneKind::Trash).first().copied().expect("it trashed itself");
    assert!(g.card(kamakiri).known == [Knowledge::FULL; 2]);
    assert!(ids(&g, P0, ZoneKind::Hand).contains(&top));
    act(&mut g, Action::Pick(victim));
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&victim), "K.O.'d");

    let mut g = base().hand(P0, &["OP15-100"]).life(P0, &[]).field(P1, &[CROCUS]).build();
    play(&mut g, "OP15-100");
    assert!(!has_button(&g, ButtonKind::UseV3OnPlay), "no Life card to pay with: the question isn't asked");
    assert!(done(&g));
    assert!(ids(&g, P0, ZoneKind::Characters).len() == 1, "it stays on the field");
}

/// `data/card_text_1.46b.jsonl`, OP07-110 York: "[On Play] You may add 1 card from the top or bottom
/// of your Life cards to your hand: K.O. up to 1 of your opponent's Characters with a cost of 2 or
/// less." Three different Life cards: the first button takes the bottom one, the second the top one
/// (sim 26963, 26990), the record names the place it lay at counted from the bottom; the other
/// two stay in their order. With no Life nothing is offered.
#[test]
fn card_op07_110_takes_the_top_or_the_bottom_card() {
    for (button_index, taken, slot, left) in [(0, 2, 0u8, [0, 1]), (1, 0, 2, [1, 2])] {
        let mut g = base().hand(P0, &["OP07-110"]).life(P0, &[LIFE_A, LIFE_B, LIFE_C]).field(P1, &[CROCUS]).build();
        let before = life_ids(&g, P0);
        play(&mut g, "OP07-110");
        let york = uid(&g, P0, ZoneKind::Characters, "OP07-110");
        let ev = act(&mut g, choice(button_index));
        assert!(ev.contains(&Event::LifeTaken { by: york, uid: before[taken], top: taken == 0, slot }), "{ev:?}");
        assert!(ids(&g, P0, ZoneKind::Hand).contains(&before[taken]));
        assert_eq!(life_ids(&g, P0), left.map(|i| before[i]), "the others stay in order");
        assert_eq!(g.card(before[taken]).known, [Knowledge::FULL, Knowledge::NONE]);
    }
    let mut g = base().hand(P0, &["OP07-110"]).life(P0, &[]).build();
    play(&mut g, "OP07-110");
    assert!(done(&g) && !has_button(&g, ButtonKind::V3Choice), "no Life: the choice isn't offered");
}

/// With one Life card the top and the bottom are the same card (sim 26963, 26990).
#[test]
fn a_single_life_card_is_both_the_top_and_the_bottom() {
    for button_index in [0, 1] {
        let mut g = base().hand(P0, &["OP07-110"]).life(P0, &[LIFE_A]).build();
        let card = life_ids(&g, P0)[0];
        play(&mut g, "OP07-110");
        act(&mut g, choice(button_index));
        assert!(ids(&g, P0, ZoneKind::Hand).contains(&card) && life_ids(&g, P0).is_empty());
    }
}

/// A take that leaves 0 Life isn't a loss (the sim's guard: no Life, no take, and the loss at 27175
/// is unreachable behind it); the next damage to that Leader ends the game (CR 9-2-1-1).
#[test]
fn taking_the_last_life_card_loses_nothing_and_the_next_hit_wins() {
    let mut g = base().hand(P0, &["OP12-100"]).life(P0, &[LIFE_A]).field(P1, &[YAMA]).build();
    play(&mut g, "OP12-100");
    act(&mut g, button(ButtonKind::UseV3OnPlay));
    let pick = picks(&g)[0];
    act(&mut g, Action::Pick(pick));
    assert!(life_ids(&g, P0).is_empty() && g.outcome().is_none());
    end_turn(&mut g);
    for _ in 0..40 {
        if g.outcome().is_some() {
            break;
        }
        let o = g.decision().options.clone();
        let who = g.decision().actor;
        let yama = uid(&g, P1, ZoneKind::Characters, YAMA);
        let next = if who == P1 && o.contains(&Action::Attack(yama)) {
            Action::Attack(yama)
        } else if o.contains(&Action::Pick(leader(&g, P0))) {
            Action::Pick(leader(&g, P0))
        } else {
            [ButtonKind::NoBlocker, ButtonKind::ResolveAttack].into_iter().map(button).find(|b| o.contains(b)).unwrap_or(o[0])
        };
        act(&mut g, next);
    }
    assert_eq!(g.outcome().and_then(|o| o.winner), Some(P1), "the hit on a Leader with no Life wins");
}

/// A face-up Life card that is taken is known to both seats in the hand, as before (the existing
/// `placed` rule): the other seat keeps knowing it by name after it leaves the Life cards.
#[test]
fn a_face_up_life_card_stays_known_to_both_in_the_hand() {
    let mut g = base().hand(P0, &["OP12-100"]).life(P0, &[LIFE_A, LIFE_B]).life_face_up(P0, &[0]).build();
    let top = life_ids(&g, P0)[0];
    play(&mut g, "OP12-100");
    let ev = act(&mut g, button(ButtonKind::UseV3OnPlay));
    assert_eq!(g.card(top).known, [Knowledge::FULL; 2]);
    assert!(!g.card(top).face_up, "it is a hand card now");
    assert!(ev.iter().any(|e| matches!(e, Event::Moved { uid, to: ZoneKind::Hand, visible_to: [true, true], .. } if *uid == top)));
    assert_eq!(known_to_other(&g, P0), 1, "P1 knows the card by name");
}

// ---------------------------------------------------------------------------------------------
// effect.FlipTopLifeUp, proc.FacedownLife

fn face_up_cards(g: &Game, seat: Seat) -> Vec<bool> {
    life_ids(g, seat).iter().map(|&u| g.card(u).face_up).collect()
}

/// `data/card_text_1.46b.jsonl`, EB01-040 Kyros (Leader): "[Activate: Main] [Once Per Turn] You may
/// turn 1 card from the top of your Life cards face-up: K.O. up to 1 of your opponent's Characters
/// with a cost of 0." Offered while the top card is face down, whatever lies below it (the count is
/// from the top down to the first face-up card, sim 18324). The flip is the price: both seats know
/// the card from then on and the K.O. step follows even with no cost-0 target.
#[test]
fn leader_eb01_040_flips_the_top_card_as_its_price() {
    for (up, offered) in [(vec![], true), (vec![0], false), (vec![1], true), (vec![2], true), (vec![0, 1, 2], false)] {
        let g = base_for(["EB01-040", BUGGY]).life(P0, &[LIFE_A, LIFE_B, LIFE_C]).life_face_up(P0, &up).build();
        assert_eq!(activatable(&g, leader(&g, P0), 0), offered, "face up at {up:?}");
    }
    let mut g = base_for(["EB01-040", BUGGY]).life(P0, &[LIFE_A, LIFE_B, LIFE_C]).field(P1, &[FILLER]).build();
    let (kyros, top) = (leader(&g, P0), life_ids(&g, P0)[0]);
    assert_eq!(g.card(top).known, [Knowledge::NONE; 2]);
    let ev = act(&mut g, Action::Activate { card: kyros, choice: 0 });
    assert!(ev.contains(&Event::LifeFlipped { by: kyros, uid: top, place: 0, of: 1 }), "{ev:?}");
    assert_eq!(face_up_cards(&g, P0), [true, false, false]);
    assert_eq!(g.card(top).known, [Knowledge::FULL; 2], "both seats know it, place included");
    assert_eq!(g.view(P1).opp.life_face_up, [g.card(top).card]);
    assert!(!activatable(&g, kyros, 0), "once per turn");
    assert!(g.decision().options.iter().all(|a| !matches!(a, Action::Pick(_))), "no cost-0 target: nothing to pick");
}

/// `data/card_text_1.46b.jsonl`, OP08-058 Charlotte Pudding (Leader): "[When Attacking] You may turn
/// 2 cards from the top of your Life cards face-up: Add up to 1 DON!! card from your DON!! deck and
/// rest it." Both cards turn, the top one first, then the DON!! comes in (sim 1010 before 1063);
/// with the DON!! deck empty the cards still turn. Q&A OP08.txt:89: with one of the top two
/// face-up it is not offered.
#[test]
fn leader_op08_058_flips_two_and_then_adds_a_rested_don() {
    for (deck, rested_after) in [(2u8, 1u8), (0, 0)] {
        let mut g = base_for(["OP08-058", BUGGY]).life(P0, &[LIFE_A, LIFE_B, LIFE_C]).don(P0, 10 - deck, 0, deck).build();
        let (pudding, (a, b)) = (leader(&g, P0), (life_ids(&g, P0)[0], life_ids(&g, P0)[1]));
        let them = leader(&g, P1);
        act(&mut g, Action::Attack(pudding));
        act(&mut g, Action::Pick(them));
        press_offered(&mut g, ButtonKind::UseV3OnPlay);
        assert_eq!(face_up_cards(&g, P0), [true, true, false]);
        assert_eq!((g.card(a).known, g.card(b).known), ([Knowledge::FULL; 2], [Knowledge::FULL; 2]));
        assert_eq!(g.don(P0).rested, rested_after, "{deck} DON!! in the deck");
    }
    for up in [vec![0], vec![1]] {
        let mut g = base_for(["OP08-058", BUGGY]).life(P0, &[LIFE_A, LIFE_B, LIFE_C]).life_face_up(P0, &up).build();
        let (me, them) = (leader(&g, P0), leader(&g, P1));
        act(&mut g, Action::Attack(me));
        act(&mut g, Action::Pick(them));
        assert!(!has_button(&g, ButtonKind::UseV3OnPlay), "one of the top two is face up: not offered ({up:?})");
    }
}

/// `data/card_text_1.46b.jsonl`, OP13-109 Jewelry Bonney: "If this Character would be removed from
/// the field by your opponent's effect, you may turn 1 card from the top of your Life cards face-up
/// instead." She stays, and only against the opponent's effect.
#[test]
fn card_op13_109_stays_by_turning_a_life_card_up() {
    let mut g = base().turn(3, P1).hand(P1, &["OP06-058"]).field(P0, &["OP13-109"]).life(P0, &[LIFE_A, LIFE_B]).build();
    let (bonney, top) = (uid(&g, P0, ZoneKind::Characters, "OP13-109"), life_ids(&g, P0)[0]);
    let blade = uid(&g, P1, ZoneKind::Hand, "OP06-058");
    act(&mut g, Action::Activate { card: blade, choice: 0 });
    act(&mut g, Action::Pick(bonney));
    press_offered(&mut g, ButtonKind::SelectTargets);
    for _ in 0..8 {
        if g.decision().actor == P0 && has_button(&g, ButtonKind::UseV3OnPlay) {
            break;
        }
        let o = g.decision().options.clone();
        act(&mut g, o[0]);
    }
    press_offered(&mut g, ButtonKind::UseV3OnPlay);
    assert!(ids(&g, P0, ZoneKind::Characters).contains(&bonney), "she stayed");
    assert!(g.card(top).face_up && g.card(top).known == [Knowledge::FULL; 2]);
}

/// Plays OP06-058 Gravity Blade for P1 on both of P0's cards named in `targets`, then answers
/// every question P0 is asked: "use this?" with yes, anything else with the first pick. Returns how
/// many times P0 was asked whether to use a replacement.
fn blade_against(g: &mut Game, targets: &[Uid]) -> usize {
    let blade = uid(g, P1, ZoneKind::Hand, "OP06-058");
    act(g, Action::Activate { card: blade, choice: 0 });
    for &t in targets {
        act(g, Action::Pick(t));
    }
    if has_button(g, ButtonKind::SelectTargets) {
        press_offered(g, ButtonKind::SelectTargets);
    }
    let mut asked = 0;
    for _ in 0..12 {
        let o = g.decision().options.clone();
        if g.decision().actor == P0 && o.iter().any(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay, .. })) {
            asked += 1;
            press_offered(g, ButtonKind::UseV3OnPlay);
        } else if g.decision().actor == P0 && o.iter().any(|a| matches!(a, Action::Pick(_))) {
            act(g, *o.iter().find(|a| matches!(a, Action::Pick(_))).unwrap());
        } else {
            break;
        }
    }
    asked
}

/// Check 1.6 and Q&A P-106 / OP08-058: the flip is a price, and the count of face-down cards on top is
/// read when each replacement starts. Two Bonneys that the same Gravity Blade would place at the
/// bottom of the deck: the first turns the top card up and stays, the second isn't offered
/// any more (it is looked at again when it starts) and goes. With the top card up already neither
/// is offered.
#[test]
fn two_bonneys_cannot_both_turn_up_the_same_top_card() {
    let build = |up: &[usize]| {
        base()
            .turn(3, P1)
            .hand(P1, &["OP06-058"])
            .field(P0, &["OP13-109", "OP13-109"])
            .life(P0, &[LIFE_A, LIFE_B, LIFE_C])
            .life_face_up(P0, up)
            .build()
    };
    let mut g = build(&[]);
    let both = ids(&g, P0, ZoneKind::Characters);
    let asked = blade_against(&mut g, &both);
    assert_eq!(asked, 1, "one question, not two");
    assert_eq!(ids(&g, P0, ZoneKind::Characters).len(), 1, "one saved, one placed at the bottom of the deck");
    assert_eq!(face_up_cards(&g, P0), [true, false, false], "one card was turned, once");

    let mut g = build(&[0]);
    let both = ids(&g, P0, ZoneKind::Characters);
    let asked = blade_against(&mut g, &both);
    assert_eq!((asked, ids(&g, P0, ZoneKind::Characters).len()), (0, 0), "the top card is up: neither is offered");
}

/// `data/card_text_1.46b.jsonl`, EB02-060 Merry Go (Stage): "[Activate: Main] You may rest this Stage
/// and turn 1 card from the top of your Life cards face-up: Up to 1 of your {Straw Hat Crew} type
/// Characters gains +1000 power until the end of your opponent's next turn." The rest and the flip
/// are one step (sim 1010, 1177); once the Stage is rested it can't be used again.
#[test]
fn card_eb02_060_rests_and_flips_in_one_step() {
    let mut g = base().field(P0, &["EB02-060", "ST01-008"]).life(P0, &[LIFE_A, LIFE_B]).build();
    let (merry, robin) = (uid(&g, P0, ZoneKind::Stage, "EB02-060"), uid(&g, P0, ZoneKind::Characters, "ST01-008"));
    let before = g.power(robin);
    act(&mut g, Action::Activate { card: merry, choice: 0 });
    assert!(g.card(merry).rested && face_up_cards(&g, P0) == [true, false]);
    act(&mut g, Action::Pick(robin));
    assert_eq!(g.power(robin), before + 1000);
    assert!(!activatable(&g, merry, 0), "rested");
}

/// `data/card_text_1.46b.jsonl`, OP10-099 Eustass "Captain" Kid (Leader): "[End of Your Turn] You may
/// turn 1 card from the top of your Life cards face-up: Set up to 1 of your {Supernovas} type
/// Characters with a cost of 3 to 8 as active. That Character gains [Blocker] until the end of your
/// opponent's next turn." With the top card already face up it is never queued.
#[test]
fn leader_op10_099_asks_at_the_end_of_the_turn_only_with_a_face_down_top_card() {
    for (up, asked) in [(vec![], true), (vec![0], false)] {
        let mut g = base_for(["OP10-099", BUGGY]).rested_field(P0, &["OP02-043"]).life(P0, &[LIFE_A, LIFE_B]).life_face_up(P0, &up).build();
        let zoro = uid(&g, P0, ZoneKind::Characters, "OP02-043");
        end_turn(&mut g);
        assert_eq!(g.decision().actor == P0 && has_button(&g, ButtonKind::UseV3OnPlay), asked, "face up at {up:?}");
        if asked {
            press_offered(&mut g, ButtonKind::UseV3OnPlay);
            act(&mut g, Action::Pick(zoro));
            assert!(!g.card(zoro).rested && face_up_cards(&g, P0) == [true, false]);
            assert!(has_blocker(&g, zoro), "[Blocker] through the opponent's next turn");
        }
    }
}

/// `data/card_text_1.46b.jsonl`, OP11-022 Shirahoshi (Leader): "[Activate: Main] [Once Per Turn] You
/// may rest 1 of your DON!! cards and turn 1 card from the top of your Life cards face-up: Play up to
/// 1 {Neptunian} type Character card or [Megalo] with a cost equal to or less than the number of
/// DON!! cards on your field from your hand." The rest and the flip come first; the DON!! on the
/// field count wherever they are, and the name [Megalo] needs the cost too (sim 4366, before 4370).
#[test]
fn leader_op11_022_plays_a_neptunian_or_megalo_by_the_don_on_the_field() {
    for (don_deck, offered) in [(5u8, false), (4, true)] {
        let mut g = base_for(["OP11-022", BUGGY]).hand(P0, &["OP11-026"]).life(P0, &[LIFE_A, LIFE_B]).don(P0, 10 - don_deck, 0, don_deck).build();
        let (shira, card) = (leader(&g, P0), uid(&g, P0, ZoneKind::Hand, "OP11-026"));
        act(&mut g, Action::Activate { card: shira, choice: 1 });
        assert_eq!(g.don(P0).rested, 1, "one DON!! rested");
        assert_eq!(face_up_cards(&g, P0), [true, false]);
        assert_eq!(picks(&g).contains(&card), offered, "{} DON!! on the field, cost 6", 10 - don_deck);
    }
    let g = base_for(["OP11-022", BUGGY]).hand(P0, &["OP11-112"]).life(P0, &[LIFE_A, LIFE_B]).build();
    let cost = u8::try_from(g.cost(uid(&g, P0, ZoneKind::Hand, "OP11-112"))).unwrap();
    for (field, offered) in [(cost - 1, false), (cost, true)] {
        let mut g = base_for(["OP11-022", BUGGY]).hand(P0, &["OP11-112"]).life(P0, &[LIFE_A, LIFE_B]).don(P0, field, 0, 10 - field).build();
        let (shira, megalo) = (leader(&g, P0), uid(&g, P0, ZoneKind::Hand, "OP11-112"));
        act(&mut g, Action::Activate { card: shira, choice: 1 });
        assert_eq!(picks(&g).contains(&megalo), offered, "[Megalo] of cost {cost} with {field} DON!!");
    }
}

// ---------------------------------------------------------------------------------------------
// effect.SendToTopLife, effect.ForcedFaceUp

const ZORO: &str = "OP02-043";
const ROBIN: &str = "ST01-008";
const FRANKY: &str = "ST01-010";

/// `data/card_text_1.46b.jsonl`, OP10-103 Capone "Gang" Bege: "[On Play] You may add 1 card from the
/// top or bottom of your Life cards to your hand: Add up to 1 {Supernovas} type Character card from
/// your hand to the top of your Life cards face-up." The card goes face up, so both seats know it and
/// know where it lies; the opponent keeps knowing the two other cards of the hand it had seen, and
/// the event names the card for both (check 1.1).
#[test]
fn card_op10_103_adds_a_character_face_up_and_costs_the_hand_nothing_else() {
    let mut g = base()
        .hand(P0, &["OP10-103", ZORO, ROBIN, FRANKY])
        .hand_seen(P0, &[ROBIN, FRANKY])
        .life(P0, &[LIFE_A, LIFE_B])
        .build();
    let (zoro, capone) = (uid(&g, P0, ZoneKind::Hand, ZORO), uid(&g, P0, ZoneKind::Hand, "OP10-103"));
    assert_eq!(known_to_other(&g, P0), 2);
    act(&mut g, Action::Deploy(capone));
    act(&mut g, choice(1));
    assert_eq!(known_to_other(&g, P0), 2, "the Life card the opponent never saw came to the hand, nothing is forgotten");
    let ev = act(&mut g, Action::Pick(zoro));
    assert_eq!(life_ids(&g, P0)[0], zoro, "on top of the Life cards");
    assert!(face_up_cards(&g, P0)[0]);
    assert_eq!(g.card(zoro).known, [Knowledge::FULL; 2]);
    assert!(ev.contains(&Event::Moved { uid: zoro, from: ZoneKind::Hand, to: ZoneKind::Life, visible_to: [true, true] }), "{ev:?}");
    assert_eq!(known_to_other(&g, P0), 2, "both cards it had seen are still known: only a copy of the added card's own name is lost");
    assert_eq!(g.view(P1).opp.life_face_up, [g.card(zoro).card]);
}

/// `data/card_text_1.46b.jsonl`, OP10-119 Trafalgar Law: "[On Play] Reveal up to 1 {Supernovas} type
/// Character card from your hand and add it to the top of your Life cards face-down." Two like cards
/// in the hand, one of them seen before: the other seat saw this one go, so it knows it by name
/// and place, and the hand loses one known copy of that name only (check 1.3). The card is face
/// down, so the board shows a back; taken back later it stays known to both.
#[test]
fn card_op10_119_reveals_and_adds_face_down_and_both_seats_keep_knowing_it() {
    let mut g = base_for(["EB04-001", BUGGY])
        .hand(P0, &["OP10-119", ZORO, ZORO, ROBIN])
        .hand_seen(P0, &[ZORO, ROBIN])
        .life(P0, &[LIFE_A, LIFE_B, LIFE_C])
        .field(P1, &[FILLER])
        .build();
    let (law, zoro) = (uid(&g, P0, ZoneKind::Hand, "OP10-119"), uid(&g, P0, ZoneKind::Hand, ZORO));
    act(&mut g, Action::Deploy(law));
    act(&mut g, Action::Pick(zoro));
    let top = life_ids(&g, P0)[0];
    assert_eq!(top, zoro);
    assert!(!g.card(zoro).face_up, "face down");
    assert_eq!(g.card(zoro).known, [Knowledge::FULL; 2], "known to both, by name and place");
    assert_eq!(g.view(P1).opp.life_face_up.len(), 0, "the board shows a back");
    assert_eq!(g.view(P1).opp_known_hand.values().map(|&n| usize::from(n)).sum::<usize>(), 1, "Robin is still known; the other like card was the one seen, now placed");
    while !done(&g) {
        let o = g.decision().options.clone();
        act(&mut g, o[0]);
    }
    let leader = leader(&g, P0);
    act(&mut g, Action::Activate { card: leader, choice: 1 });
    while !done(&g) && !has_button(&g, ButtonKind::V3Choice) {
        let o = g.decision().options.clone();
        act(&mut g, o.iter().copied().find(|a| matches!(a, Action::Pick(_))).unwrap_or(o[0]));
    }
    act(&mut g, choice(1));
    assert!(ids(&g, P0, ZoneKind::Hand).contains(&zoro), "taken back");
    assert_eq!(g.card(zoro).known, [Knowledge::FULL; 2], "the other seat still knows it in the hand");
}

/// `data/card_text_1.46b.jsonl`, EB05-053 Charlotte Praline: "[When Attacking] [Once Per Turn] If your
/// opponent has 9 or more cards in their hand, add up to 1 card from your hand to the top of your
/// Life cards." A hand card goes face down with no reveal: the other seat sees one card leave and
/// learns nothing, so its view is the same whichever of two cards goes; the owner knows the card
/// on top from then on.
#[test]
fn card_eb05_053_puts_a_hand_card_face_down_and_the_view_does_not_say_which() {
    let views = [ZORO, ROBIN].map(|chosen| {
        let mut g = base()
            .field(P0, &["EB05-053"])
            .hand(P0, &[ZORO, ROBIN])
            .hand_seen(P0, &[ZORO])
            .hand(P1, &[FILLER; 9])
            .life(P0, &[LIFE_A])
            .build();
        let (praline, them) = (uid(&g, P0, ZoneKind::Characters, "EB05-053"), leader(&g, P1));
        act(&mut g, Action::Attack(praline));
        act(&mut g, Action::Pick(them));
        let card = uid(&g, P0, ZoneKind::Hand, chosen);
        act(&mut g, Action::Pick(card));
        assert_eq!(life_ids(&g, P0)[0], card);
        assert!(!g.card(card).face_up);
        assert_eq!(g.card(card).known, [Knowledge::FULL, Knowledge::NONE], "its owner knows the card on top");
        g.view(P1)
    });
    assert_eq!(views[0], views[1], "the other seat can't tell which card went");
    assert!(views[0].opp_known_hand.is_empty(), "the one it had seen can't be told from the others any more");
}

/// `data/card_text_1.46b.jsonl`, EB03-059 S-Snake: "[On Play] If your Leader has the {Egghead} type
/// and you have 2 or more Life cards, add up to 1 Character card with a [Trigger] from your hand to
/// the top of your Life cards face-up." Life 2 passes and 1 fails with nothing asked. The question is
/// asked whatever the hand holds (a skipped question would tell the opponent the hand has no such
/// card), and a card without a [Trigger] isn't offered.
#[test]
fn card_eb03_059_adds_a_trigger_character_face_up_at_two_life_cards() {
    for (life, asked) in [(1usize, false), (2, true)] {
        let mut g = base_for(["OP07-097", BUGGY]).hand(P0, &["EB03-059", "OP12-104", ZORO]).life(P0, &vec![FILLER; life]).build();
        let (sentomaru, zoro) = (uid(&g, P0, ZoneKind::Hand, "OP12-104"), uid(&g, P0, ZoneKind::Hand, ZORO));
        play(&mut g, "EB03-059");
        let offered = picks(&g);
        assert_eq!(!offered.is_empty() || has_button(&g, ButtonKind::SelectFriendlyTargets), asked, "{life} Life cards");
        if asked {
            assert!(offered.contains(&sentomaru) && !offered.contains(&zoro), "only a Character with a [Trigger]");
            act(&mut g, Action::Pick(sentomaru));
            assert_eq!(life_ids(&g, P0)[0], sentomaru);
            assert!(g.card(sentomaru).face_up && g.card(sentomaru).known == [Knowledge::FULL; 2]);
        }
    }
    let mut g = base_for(["OP07-097", BUGGY]).hand(P0, &["EB03-059", ZORO]).life(P0, &[FILLER, FILLER]).build();
    play(&mut g, "EB03-059");
    assert!(picks(&g).is_empty() && has_button(&g, ButtonKind::SelectFriendlyTargets), "asked although no card qualifies");
}

/// `data/card_text_1.46b.jsonl`, OP07-097 Vegapunk (Leader, 2 Life): "[Activate: Main] [Once Per
/// Turn] You may rest 1 of your DON!! cards: Select up to 1 {Egghead} type card with a cost of 5 or
/// less from your hand and play it or add it to the top of your Life cards face-up." The DON!! is
/// rested first; the question "play or add" is asked before any card is chosen, so the branch says
/// nothing about the hand.
#[test]
fn leader_op07_097_adds_an_egghead_card_to_the_top_of_its_life_face_up() {
    let mut g = base_for(["OP07-097", BUGGY]).hand(P0, &["OP12-104"]).life(P0, &[FILLER, FILLER]).build();
    let (vega, card) = (leader(&g, P0), uid(&g, P0, ZoneKind::Hand, "OP12-104"));
    assert_eq!(g.view(P0).me.life_count, 2);
    act(&mut g, Action::Activate { card: vega, choice: 1 });
    assert_eq!(g.don(P0).rested, 1);
    assert!(g.decision().options.contains(&choice(0)) && g.decision().options.contains(&choice(1)), "play or add");
    act(&mut g, choice(1));
    act(&mut g, Action::Pick(card));
    assert_eq!((life_ids(&g, P0)[0], g.card(card).face_up), (card, true));
    assert_eq!(life_ids(&g, P0).len(), 3);
}

/// `data/card_text_1.46b.jsonl`, ST13-001 Sabo (Leader): "[DON!! x1] [Activate: Main] [Once Per Turn]
/// You may add 1 of your Characters with a cost of 3 or more and 7000 power or more to the top of
/// your Life cards face-up: Up to 1 of your Characters gains +2000 power until the start of your
/// next turn." The power is the current power (DON!! given count), the cost is at least 3, and the
/// price is `Required` with full targets, so with no such Character it can't be started.
#[test]
fn leader_st13_001_adds_a_strong_character_to_life_as_its_price() {
    let mut g = base_for(["ST13-001", BUGGY]).field(P0, &["OP08-099", ROBIN]).life(P0, &[FILLER, FILLER]).build();
    let (sabo, kalgara, robin) = (leader(&g, P0), uid(&g, P0, ZoneKind::Characters, "OP08-099"), uid(&g, P0, ZoneKind::Characters, ROBIN));
    assert!(!activatable(&g, sabo, 0), "[DON!! x1]: no DON!! given yet");
    act(&mut g, Action::AttachDon(sabo));
    assert!(activatable(&g, sabo, 0));
    act(&mut g, Action::Activate { card: sabo, choice: 0 });
    assert_eq!(picks(&g), [kalgara], "power 8000 and cost 6; Robin has 5000");
    act(&mut g, Action::Pick(kalgara));
    assert_eq!(life_ids(&g, P0)[0], kalgara);
    assert!(g.card(kalgara).face_up && ids(&g, P0, ZoneKind::Characters) == [robin]);
    act(&mut g, Action::Pick(robin));
    assert_eq!(g.power(robin), 5000 + 2000);

    let mut g = base_for(["ST13-001", BUGGY]).field(P0, &["OP08-099"]).life(P0, &[FILLER]).build();
    let sabo = leader(&g, P0);
    act(&mut g, Action::AttachDon(sabo));
    assert!(!activatable(&g, sabo, 0) || picks(&g).is_empty());
}

/// `data/card_text_1.46b.jsonl`, ST07-017 Queen Mama Chanter (Stage): "[Activate: Main] You may rest
/// this Stage and add 1 card from the top or bottom of your Life cards to your hand: Add up to 1 of
/// your Characters with a cost of 3 to the top of the owner's Life cards face-up." Exactly cost 3,
/// the DON!! given to the Character go back to the cost area rested (CR 6-5-5-4).
#[test]
fn card_st07_017_adds_a_cost_three_character_to_life_and_returns_its_don() {
    let mut g = base().field(P0, &["ST07-017", "OP06-105", ROBIN]).life(P0, &[LIFE_A, LIFE_B]).build();
    let (stage, genbo) = (uid(&g, P0, ZoneKind::Stage, "ST07-017"), uid(&g, P0, ZoneKind::Characters, "OP06-105"));
    let robin = uid(&g, P0, ZoneKind::Characters, ROBIN);
    act(&mut g, Action::AttachDon(genbo));
    act(&mut g, Action::Activate { card: stage, choice: 0 });
    act(&mut g, choice(1));
    assert!(g.card(stage).rested);
    assert!(picks(&g).contains(&genbo) && picks(&g).contains(&robin), "both cost 3");
    act(&mut g, Action::Pick(genbo));
    assert_eq!((life_ids(&g, P0)[0], g.card(genbo).face_up), (genbo, true));
    assert_eq!(g.don(P0).rested, 1, "the DON!! came back rested");
    assert_eq!(g.view(P1).opp.life_face_up, [g.card(genbo).card]);
}

/// `data/card_text_1.46b.jsonl`, OP14-104 Gecko Moria: "[On Play] Select up to 1 {Thriller Bark
/// Pirates} type Character with a cost of 4 or less from your trash and play it or add it to the
/// top of your Life cards face-up." The trash is open, so nothing is hidden; the card is turned up.
#[test]
fn card_op14_104_adds_a_card_from_the_trash_to_the_top_of_life_face_up() {
    let mut g = base().hand(P0, &["OP14-104"]).trash(P0, &["OP02-054", FILLER]).life(P0, &[LIFE_A]).build();
    let moria_in_trash = uid(&g, P0, ZoneKind::Trash, "OP02-054");
    play(&mut g, "OP14-104");
    act(&mut g, Action::Pick(moria_in_trash));
    act(&mut g, choice(1));
    assert_eq!(life_ids(&g, P0)[0], moria_in_trash, "on top of the Life cards");
    assert_eq!((g.card(moria_in_trash).face_up, g.card(moria_in_trash).known), (true, [Knowledge::FULL; 2]));
    assert_eq!(g.view(P1).opp.life_face_up, [g.card(moria_in_trash).card]);
}

/// `data/card_text_1.46b.jsonl`, OP16-108 Shiryu: "[On Play] You may trash 1 card from your hand:
/// Add up to 1 {Blackbeard Pirates} type card with a cost of 6 or less from your trash to the top of
/// your Life cards face-up." It may take the card it has just trashed.
#[test]
fn card_op16_108_may_add_the_card_it_just_trashed_to_life() {
    let mut g = base().hand(P0, &["OP16-108", "OP09-082"]).life(P0, &[LIFE_A]).build();
    let pizarro = uid(&g, P0, ZoneKind::Hand, "OP09-082");
    play(&mut g, "OP16-108");
    act(&mut g, Action::Pick(pizarro));
    let mut tries = 0;
    while life_ids(&g, P0).len() == 1 && tries < 6 {
        tries += 1;
        let o = g.decision().options.clone();
        act(&mut g, o.iter().copied().find(|a| matches!(a, Action::Pick(_))).unwrap_or(o[0]));
    }
    assert_eq!(life_ids(&g, P0)[0], pizarro, "the trashed card is on top of the Life cards");
    assert!(g.card(pizarro).face_up);
}

/// Answers every question with the first pick, DON!! pick or select button until the turn player can
/// act again (or `max` answers). Returns how many it gave.
fn answer_first(g: &mut Game, max: usize) -> usize {
    for n in 0..max {
        let o = g.decision().options.clone();
        if o.contains(&Action::EndTurn) {
            return n;
        }
        let next = o
            .iter()
            .copied()
            .find(|a| matches!(a, Action::Pick(_) | Action::PickDon(_)))
            .or_else(|| o.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::V3Choice | ButtonKind::UseV3OnPlay | ButtonKind::SelectTargets | ButtonKind::SelectEnemyTargets | ButtonKind::SelectTrashTargets | ButtonKind::SelectFriendlyTargets, .. })))
            .unwrap_or(o[0]);
        act(g, next);
    }
    max
}

/// `data/card_text_1.46b.jsonl`, OP11-072 Charlotte Mont-d'or: "[Activate: Main] [Once Per Turn] DON!!
/// -1, You may rest this Character: Your opponent places 2 cards from their trash at the bottom of
/// their deck in any order. Then, add 1 card from the top of your Life cards to your hand." The step
/// between is the opponent's, and the take after it is the owner's: the owner's Life goes. With
/// fewer than 2 cards in their trash the opponent places what there is (CR 1-3-2, D027) and the
/// Life card is still taken.
#[test]
fn card_op11_072_takes_its_owners_life_card_after_the_opponent_trash_step() {
    for trash in [2usize, 1, 0] {
        let mut g = base().field(P0, &["OP11-072"]).trash(P1, &vec![FILLER; trash]).life(P0, &[LIFE_A, LIFE_B]).life(P1, &[LIFE_C, LIFE_B]).build();
        let (montdor, top) = (uid(&g, P0, ZoneKind::Characters, "OP11-072"), life_ids(&g, P0)[0]);
        let opp_deck = ids(&g, P1, ZoneKind::Deck).len();
        act(&mut g, Action::Activate { card: montdor, choice: 0 });
        answer_first(&mut g, 12);
        assert_eq!(ids(&g, P1, ZoneKind::Trash).len(), 0, "{trash} cards in their trash: all placed");
        assert_eq!(ids(&g, P1, ZoneKind::Deck).len(), opp_deck + trash);
        assert_eq!(life_ids(&g, P0).len(), 1, "the owner's Life card went");
        assert_eq!(life_ids(&g, P1).len(), 2, "the opponent's did not");
        assert!(ids(&g, P0, ZoneKind::Hand).contains(&top) && g.card(montdor).rested);
    }
}

/// P1 attacks P0's rested `target` with `attacker`; P0 declines to block. Stops at the first decision
/// that is not the attack's own buttons, so the [On K.O.] question is next.
fn knock_out_in_their_turn(g: &mut Game, attacker: Uid, target: Uid) {
    act(g, Action::Attack(attacker));
    act(g, Action::Pick(target));
    for _ in 0..6 {
        let o = g.decision().options.clone();
        match [ButtonKind::NoBlocker, ButtonKind::ResolveAttack].into_iter().map(button).find(|b| o.contains(b)) {
            Some(b) => act(g, b),
            None => break,
        };
    }
}

/// `data/card_text_1.46b.jsonl`, ST29-007 Tony Tony.Chopper: "[On K.O.] You may add 1 card from the
/// top or bottom of your Life cards to your hand: Add up to 1 card from your hand to the top of your
/// Life cards." K.O.'d in the opponent's turn, the question is its owner's (the acting player
/// is the card's owner, sim 33195) and the owner's Life goes. The hand card goes face down: the
/// owner knows the card on top, the other seat only that a hand card went there.
#[test]
fn card_st29_007_is_the_owners_choice_when_ko_d_in_the_opponents_turn() {
    let mut g = base()
        .turn(6, P1)
        .rested_field(P0, &["ST29-007"])
        .field(P1, &[YAMA])
        .hand(P0, &[ZORO])
        .life(P0, &[LIFE_A, LIFE_B, LIFE_C])
        .build();
    let (chopper, attacker, zoro) = (uid(&g, P0, ZoneKind::Characters, "ST29-007"), uid(&g, P1, ZoneKind::Characters, YAMA), uid(&g, P0, ZoneKind::Hand, ZORO));
    let (bottom, ids_before) = (life_ids(&g, P0)[2], life_ids(&g, P0));
    knock_out_in_their_turn(&mut g, attacker, chopper);
    assert_eq!(g.decision().actor, P0, "the owner is asked, not the attacker");
    assert!(g.decision().options.contains(&choice(0)) && g.decision().options.contains(&choice(1)));
    act(&mut g, choice(0));
    assert!(ids(&g, P0, ZoneKind::Hand).contains(&bottom), "the bottom Life card is in the hand");
    act(&mut g, Action::Pick(zoro));
    assert_eq!(life_ids(&g, P0), [zoro, ids_before[0], ids_before[1]]);
    assert!(!g.card(zoro).face_up);
    assert_eq!(g.card(zoro).known, [Knowledge::FULL, Knowledge::NONE], "its owner knows the card on top, P1 doesn't");
}

/// `data/card_text_1.46b.jsonl`, OP09-028 Sanji: "[On K.O.] You may add 1 card from the top or bottom
/// of your Life cards to your hand: Play up to 1 {ODYSSEY} or {Straw Hat Crew} type Character card
/// with a cost of 4 or less from your trash rested." Also the owner's choice and Life.
#[test]
fn card_op09_028_plays_from_the_trash_after_taking_a_life_card_when_ko_d() {
    let mut g = base().turn(6, P1).rested_field(P0, &["OP09-028"]).field(P1, &[YAMA]).trash(P0, &[ROBIN]).life(P0, &[LIFE_A, LIFE_B]).build();
    let (sanji, attacker, robin) = (uid(&g, P0, ZoneKind::Characters, "OP09-028"), uid(&g, P1, ZoneKind::Characters, YAMA), uid(&g, P0, ZoneKind::Trash, ROBIN));
    knock_out_in_their_turn(&mut g, attacker, sanji);
    assert_eq!(g.decision().actor, P0);
    act(&mut g, choice(1));
    assert_eq!(life_ids(&g, P0).len(), 1, "the owner's Life went");
    answer_first(&mut g, 6);
    assert!(ids(&g, P0, ZoneKind::Characters).contains(&robin) && g.card(robin).rested, "played rested");
}

// ---------------------------------------------------------------------------------------------
// What the cards do at 0 Life, and the Leaders of the wave

/// `data/card_text_1.46b.jsonl`, OP08-116 Burn Bazooka [Counter]: "Up to 1 of your Leader or Character
/// cards gains +4000 power during this battle. Then, you may add 1 card from the top or bottom of your
/// Life cards to your hand. If you do, add up to 1 {Shandian Warrior} type card from your hand to the
/// top of your Life cards face-up." With no Life the first part still works: the buff is given and
/// the effect ends at the `Required` step that needs a Life card.
#[test]
fn card_op08_116_gives_its_power_at_zero_life() {
    let mut g = base().turn(4, P1).hand(P0, &["OP08-116"]).rested_field(P0, &[ROBIN]).field(P1, &[YAMA]).life(P0, &[]).build();
    let (event, robin, yama) = (uid(&g, P0, ZoneKind::Hand, "OP08-116"), uid(&g, P0, ZoneKind::Characters, ROBIN), uid(&g, P1, ZoneKind::Characters, YAMA));
    act(&mut g, Action::Attack(yama));
    act(&mut g, Action::Pick(robin));
    press_offered(&mut g, ButtonKind::NoBlocker);
    assert!(g.decision().options.contains(&Action::Pick(event)), "the Event is offered as a counter");
    let before = g.power(robin);
    act(&mut g, Action::Pick(event));
    act(&mut g, Action::Pick(robin));
    assert_eq!(g.power(robin), before + 4000, "the buff was given, and the effect ends at the step that needs a Life card");
    assert!(!has_button(&g, ButtonKind::V3Choice));
    assert!(g.outcome().is_none());
}

/// `data/card_text_1.46b.jsonl`, ST22-015 I Am Whitebeard!!: "[Main] If your Leader's type includes
/// "Whitebeard Pirates", play up to 1 [Edward.Newgate] from your hand. Then, you may add 1 card from
/// the top or bottom of your Life cards to your hand. If you do, up to 1 of your Leader gains +2000
/// power ..." With no Life the play still happens.
#[test]
fn card_st22_015_plays_newgate_at_zero_life() {
    let mut g = base_for(["OP02-001", BUGGY]).hand(P0, &["ST22-015", "OP02-004"]).life(P0, &[]).build();
    let event = uid(&g, P0, ZoneKind::Hand, "ST22-015");
    act(&mut g, Action::Activate { card: event, choice: 0 });
    answer_first(&mut g, 4);
    assert!(!ids(&g, P0, ZoneKind::Characters).is_empty(), "Edward.Newgate was played");
}

/// `data/card_text_1.46b.jsonl`, OP06-017 Meteor-Strike of Love: "[Main]/[Counter] You may add 1 card from
/// the top of your Life cards to your hand: Up to 1 of your Leader or Character cards gains +3000 power
/// during this turn." Offered at 0 Life as in the sim (wave 3's ruling, taken back in wave3-fix1): the
/// price can't be paid, the effect ends and nothing is gained.
#[test]
fn card_op06_017_is_offered_at_zero_life_and_gives_nothing() {
    let mut g = base().hand(P0, &["OP06-017"]).life(P0, &[]).build();
    let (event, me) = (uid(&g, P0, ZoneKind::Hand, "OP06-017"), leader(&g, P0));
    let before = g.power(me);
    assert!(activatable(&g, event, 0), "offered");
    act(&mut g, Action::Activate { card: event, choice: 0 });
    answer_first(&mut g, 3);
    assert_eq!(g.power(me), before, "nothing gained");
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&event), "the Event was spent");
}

/// `data/card_text_1.46b.jsonl`, OP08-098 Kalgara (Leader): "[DON!! x1] [When Attacking] Play up to 1
/// {Shandian Warrior} type Character card from your hand with a cost equal to or less than the number
/// of DON!! cards on your field. If you do, add 1 card from the top of your Life cards to your hand."
/// The Life card follows only a real play; at 0 Life the play still happens (Q&A OP08.txt:132).
#[test]
fn leader_op08_098_takes_a_life_card_only_after_a_real_play() {
    let run = |don_deck: u8, life: usize| {
        let mut g = base_for(["OP08-098", BUGGY]).hand(P0, &["OP06-105"]).life(P0, &vec![LIFE_A; life]).don(P0, 10 - don_deck, 0, don_deck).build();
        let (kalgara, them) = (leader(&g, P0), leader(&g, P1));
        act(&mut g, Action::AttachDon(kalgara));
        act(&mut g, Action::Attack(kalgara));
        act(&mut g, Action::Pick(them));
        let genbo = ids(&g, P0, ZoneKind::Hand).first().copied();
        let offered = genbo.is_some_and(|c| picks(&g).contains(&c));
        if offered {
            act(&mut g, Action::Pick(genbo.unwrap()));
        } else {
            press(&mut g, ButtonKind::Cancel);
        }
        (offered, ids(&g, P0, ZoneKind::Characters).len(), life_ids(&g, P0).len())
    };
    assert_eq!(run(8, 3), (false, 0, 3), "2 DON!! on the field: a cost-3 card can't be played, no Life card is taken");
    assert_eq!(run(7, 3), (true, 1, 2), "3 DON!! on the field: played, then the top Life card is taken");
    assert_eq!(run(7, 0), (true, 1, 0), "no Life: the play still happens");
}

const TRIGGER_CARD: &str = "EB01-035";

fn attack_leader(g: &mut Game, attacker: Uid) {
    let them = leader(g, g.card(attacker).owner.other());
    act(g, Action::Attack(attacker));
    act(g, Action::Pick(them));
    press(g, ButtonKind::NoBlocker);
    press(g, ButtonKind::ResolveAttack);
}

/// Damage to a Leader over a face-up Life card and a face-down one (CR 10-1-5, Q&A rules.txt:254): the
/// face-up card goes to the hand and its [Trigger] is offered, nobody is asked to guess it; with [Banish]
/// it is trashed with no question, in the open. A face-down card is hit as before.
#[test]
fn damage_takes_a_face_up_life_card_like_any_other_and_banish_trashes_it() {
    for (attacker, banish) in [(YAMA, false), ("OP17-024", true)] {
        let mut g = base().field(P0, &[attacker]).life(P1, &[TRIGGER_CARD, LIFE_B, LIFE_C]).life_face_up(P1, &[0]).build();
        let (hitter, top, next) = (uid(&g, P0, ZoneKind::Characters, attacker), life_ids(&g, P1)[0], life_ids(&g, P1)[1]);
        attack_leader(&mut g, hitter);
        if banish {
            assert!(!has_button(&g, ButtonKind::Trigger), "[Banish]: no question");
            assert!(ids(&g, P1, ZoneKind::Trash).contains(&top), "trashed, in the open");
        } else {
            assert!(has_button(&g, ButtonKind::Trigger), "the [Trigger] of a face-up card is offered");
            assert_eq!(g.view(P1).trigger, Some(g.card(top).card));
            assert_eq!(g.view(P0).trigger, Some(g.card(top).card), "known to both, the attacker too");
            press(&mut g, ButtonKind::NoTrigger);
            assert!(ids(&g, P1, ZoneKind::Hand).contains(&top), "declined: it is in their hand");
        }
        assert_eq!(life_ids(&g, P1), [next, life_ids(&g, P1)[1]], "the others are still down");
        assert_eq!(face_up_cards(&g, P1), [false, false]);
    }
    let mut g = base().field(P0, &[YAMA]).life(P1, &[TRIGGER_CARD, LIFE_B]).build();
    let (hitter, top) = (uid(&g, P0, ZoneKind::Characters, YAMA), life_ids(&g, P1)[0]);
    attack_leader(&mut g, hitter);
    assert!(has_button(&g, ButtonKind::Trigger));
    assert_eq!(g.view(P0).trigger, None, "a face-down [Trigger] card is the defender's to see");
    assert_eq!(g.view(P1).trigger, Some(g.card(top).card));
}

/// `data/card_text_1.46b.jsonl`, ST09-001 Yamato (Leader): "[DON!! x1] [Opponent's Turn] If you have
/// 2 or less Life cards, this Leader gains +1000 power." Needs the DON!! and the turn and exactly 2.
#[test]
fn leader_st09_001_gains_power_in_the_opponents_turn_with_a_don_at_two_life() {
    for (life, don, power) in [(3usize, 1u8, 5000), (2, 1, 6000), (2, 0, 5000), (0, 1, 6000)] {
        let mut g = base_for([BUGGY, "ST09-001"]).turn(3, P0).life(P1, &vec![FILLER; life]).build();
        let yamato = leader(&g, P1);
        for _ in 0..don {
            // the DON!! is given in the owner's own turn; the passive is read in the other one
            g = base_for([BUGGY, "ST09-001"]).turn(4, P1).life(P1, &vec![FILLER; life]).build();
            let y = leader(&g, P1);
            act(&mut g, Action::AttachDon(y));
            end_turn(&mut g);
        }
        let yamato2 = leader(&g, P1);
        assert_eq!(g.power(if don > 0 { yamato2 } else { yamato }), power, "{life} Life cards, {don} DON!!");
    }
}

// ---------------------------------------------------------------------------------------------
// Questions asked whatever the hand holds (check section 4)

/// For each of these, the same effect started with a hand that holds cards it could use and with one of
/// the same size that holds none: the other seat's view, what it is told and who is asked what kind of
/// question are the same (a question skipped for an empty hand would tell the opponent about the hand).
#[test]
fn the_hand_does_not_change_what_the_opponent_sees_of_a_question() {
    // (what starts it, leaders, the cards it could use, cards it can't, how it is started)
    type Case = (&'static str, [&'static str; 2], [&'static str; 2], [&'static str; 2], bool);
    let cases: [Case; 5] = [
        ("OP10-103", [ROCKS, BUGGY], [ZORO, ZORO], [ROBIN, FRANKY], false),
        ("OP10-119", [ROCKS, BUGGY], [ZORO, ZORO], [ROBIN, FRANKY], false),
        ("EB03-059", ["OP07-097", BUGGY], ["OP12-104", "OP12-104"], [ROBIN, FRANKY], false),
        ("OP07-097", ["OP07-097", BUGGY], ["OP12-104", "OP12-104"], [ROBIN, FRANKY], true),
        ("OP11-022", ["OP11-022", BUGGY], ["OP11-026", "OP11-026"], [ROBIN, FRANKY], true),
    ];
    let mut shown = Vec::new();
    for (card, leaders, usable, unusable, activate) in cases {
        let mut seen = Vec::new();
        for extra in [usable, unusable] {
            let mut hand = vec![card];
            hand.extend(extra);
            let mut g = base_for(leaders).hand(P0, &hand).life(P0, &[LIFE_A, LIFE_B, LIFE_C]).build();
            let ev = if activate {
                let me = leader(&g, P0);
                act(&mut g, Action::Activate { card: me, choice: 1 })
            } else {
                play(&mut g, card)
            };
            let told: Vec<String> = ev.iter().map(|e| e.describe(&g, P1)).collect();
            // The pool of cards it can't account for follows the decklists, which differ by the cards put
            // in the hand here; everything else it is shown must not.
            let v = g.view(P1);
            seen.push((v.me, v.opp, v.opp_known_hand, v.phase, g.decision().actor, g.effect().map(|e| (e.card, e.step)), told));
        }
        assert_eq!(seen[0].5, seen[1].5, "{card}: whether an effect is asking P0, and at which step");
        assert_eq!(seen[0].6, seen[1].6, "{card}: what P1 is told");
        assert_eq!((&seen[0].2, &seen[0].3, &seen[0].4), (&seen[1].2, &seen[1].3, &seen[1].4), "{card}");
        assert_eq!(seen[0].1, seen[1].1, "{card}: P0's side as P1 sees it");
        assert_eq!(seen[0].0, seen[1].0, "{card}: P1's own side");
        shown.push(card);
    }
    assert_eq!(shown.len(), 5);
}

// ---------------------------------------------------------------------------------------------
// A Character added to the Life cards and the replacements that cover it (check 1.10)

/// A Character an effect adds to its owner's Life cards face up (ST07-017, ST13-001) is a removal from
/// the field: its owner's "instead" effects for it apply (`QueueUpPreSendToTopLifeAction`), also
/// against their own effect. Cards made for the test: `SND` has the [Activate: Main] that adds a
/// Character to the Life cards face up, `SAV` "if this Character would be added to your Life cards,
/// you may trash 1 card from your hand instead".
#[test]
fn a_replacement_can_keep_a_character_from_being_added_to_life() {
    use serde_json::json;
    let card = |id: &str, def: serde_json::Value| format!("{id}\t{}\n", json!({ "cardDefinition": def }));
    let mut lines = String::new();
    for (id, life) in [("L1", 5), ("L2", 4)] {
        lines += &card(id, json!({ "cardType": 0, "characterName": id, "cardLife": life, "cardPower": 5000 }));
    }
    lines += &card("V1", json!({ "cardType": 1, "characterName": "Vanilla", "cardCost": 1, "cardPower": 2000 }));
    lines += &card("SND", json!({ "cardType": 1, "characterName": "Sender", "cardCost": 1, "cardPower": 2000, "actionV3s": [
        { "proc": { "ActivateMain": true }, "steps": [{ "details": { "NoCancel": true },
            "target": [{ "TargetCount": 1, "DeployedCharacter": true, "FriendlyOnly": true }],
            "effect": { "SendToTopLife": true, "ForcedFaceUp": true } }] }] }));
    lines += &card("SAV", json!({ "cardType": 1, "characterName": "Saver", "cardCost": 2, "cardPower": 3000, "actionV3s": [
        { "proc": { "PreSendToTopLife": true }, "steps": [{ "details": { "Required": true, "FullTargetsRequired": [0] },
            "target": [{ "TargetCount": 1, "HandCard": true, "FriendlyOnly": true }],
            "effect": { "TrashCard": true } }] }] }));
    let db = optcg_cards::testing::test_db(&lines);
    for (keep, expect_on_field) in [(true, true), (false, false)] {
        let mut g = Scenario::new(db.clone(), ["L1", "L2"])
            .turn(3, P0)
            .deck(P0, &["V1"; 8])
            .deck(P1, &["V1"; 8])
            .hand(P0, &["V1"])
            .field(P0, &["SND", "SAV"])
            .life(P0, &["V1", "V1"])
            .life(P1, &["V1", "V1"])
            .don(P0, 10, 0, 0)
            .build();
        let (sender, saver, spare) = (uid(&g, P0, ZoneKind::Characters, "SND"), uid(&g, P0, ZoneKind::Characters, "SAV"), uid(&g, P0, ZoneKind::Hand, "V1"));
        act(&mut g, Action::Activate { card: sender, choice: 0 });
        act(&mut g, Action::Pick(saver));
        assert!(g.decision().options.contains(&Action::Pick(spare)), "the replacement asks what to trash: {:?}", g.decision().options);
        if keep {
            act(&mut g, Action::Pick(spare));
        } else {
            let cancel = g.decision().options.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::Cancel, .. }));
            act(&mut g, cancel.expect("a way out of the replacement"));
        }
        assert_eq!(ids(&g, P0, ZoneKind::Characters).contains(&saver), expect_on_field, "keep: {keep}");
        assert_eq!(ids(&g, P0, ZoneKind::Trash).contains(&spare), keep);
        if !keep {
            assert_eq!((life_ids(&g, P0)[0], g.card(saver).face_up, g.card(saver).known), (saver, true, [Knowledge::FULL; 2]));
        }
    }
}

/// What the board is told about face-up Life cards (check 1.7): the place of each among the Life cards,
/// 0 for the top. Pudding turns the top two up and a card is added on top of them (`HEL` is a card
/// made for the test: [On Play] add 1 card from the top of your deck to the top of your Life cards):
/// the face-up cards then lie second and third, with a back over them. With one flip it is second.
#[test]
fn the_view_says_where_each_face_up_life_card_lies() {
    use serde_json::json;
    let card = |id: &str, def: serde_json::Value| format!("{id}\t{}\n", json!({ "cardDefinition": def }));
    let mut lines = String::new();
    for (id, life) in [("L1", 5), ("L2", 4)] {
        lines += &card(id, json!({ "cardType": 0, "characterName": id, "cardLife": life, "cardPower": 5000 }));
    }
    lines += &card("V1", json!({ "cardType": 1, "characterName": "Vanilla", "cardCost": 1, "cardPower": 2000 }));
    lines += &card("HEL", json!({ "cardType": 1, "characterName": "Healer", "cardCost": 1, "cardPower": 2000, "actionV3s": [
        { "proc": { "OnPlay": true }, "steps": [{ "details": {}, "target": [], "effect": { "Heal": 1 } }] }] }));
    let db = optcg_cards::testing::test_db(&lines);
    for (up, after) in [(vec![0usize, 1], vec![1u8, 2]), (vec![0], vec![1]), (vec![1], vec![2]), (vec![], vec![])] {
        let mut g = Scenario::new(db.clone(), ["L1", "L2"])
            .turn(3, P0)
            .deck(P0, &["V1"; 8])
            .deck(P1, &["V1"; 8])
            .hand(P0, &["HEL"])
            .life(P0, &["V1", "V1", "V1", "V1"])
            .life(P1, &["V1", "V1"])
            .life_face_up(P0, &up)
            .don(P0, 10, 0, 0)
            .build();
        let before: Vec<u8> = up.iter().map(|&p| p as u8).collect();
        assert_eq!(g.view(P1).opp.life_face_up_at, before, "as turned up");
        let healer = uid(&g, P0, ZoneKind::Hand, "HEL");
        act(&mut g, Action::Deploy(healer));
        assert_eq!(g.view(P1).opp.life_face_up_at, after, "a card added on top pushes them down");
        assert_eq!(g.view(P0).me.life_face_up_at, after);
        assert_eq!(g.view(P1).opp.life_face_up.len(), after.len());
        assert_eq!(g.view(P1).opp.life_count, 5);
    }
}

// ---------------------------------------------------------------------------------------------
// The why-not line of an Event that is short of DON!! (review I2)

/// For every playable Event with a [Main]: the number of active DON!! its why-not line asks for is the
/// number the engine really needs, which is the least with which it is offered. Each Event is tried
/// with the Leaders that fit its colours until one lets it be offered at all; the rest need something
/// else first and are only counted.
#[test]
fn the_why_not_of_an_event_asks_for_the_dons_the_engine_really_needs() {
    use optcg_cards::{CardIdx, CardKind, DeckFormat, fits_leader};
    let db = set_db("1.46b");
    let ok = |i: CardIdx| db.def(i).unsupported.is_empty() && !db.def(i).actions.is_empty();
    let leaders: Vec<CardIdx> = (0..db.len() as u16).map(CardIdx).filter(|&i| ok(i) && db.def(i).kind == CardKind::Leader).collect();
    let (mut checked, mut never) = (0, 0);
    for i in (0..db.len() as u16).map(CardIdx).filter(|&i| ok(i) && db.def(i).kind == CardKind::Event) {
        let def = db.def(i);
        let Some(choice) = def.actions.iter().position(|a| a.proc.activate_main) else { continue };
        let id = def.id.as_str();
        let mut found = None;
        for &l in leaders.iter().filter(|&&l| fits_leader(db.def(l), def, DeckFormat::Unlimited, &db)).take(6) {
            let build = |n: u8| {
                Scenario::new(db.clone(), [db.def(l).id.as_str(), BUGGY])
                    .turn(3, P0)
                    .hand(P0, &[id])
                    .deck(P0, &[FILLER; 12])
                    .deck(P1, &[FILLER; 12])
                    .life(P0, &[FILLER, FILLER])
                    .life(P1, &[FILLER, FILLER])
                    .don(P0, n, 10 - n, 0)
                    .build()
            };
            let offered = |n: u8| {
                let g = build(n);
                let event = uid(&g, P0, ZoneKind::Hand, id);
                g.decision().options.contains(&Action::Activate { card: event, choice: choice as u8 })
            };
            if let Some(least) = (0..=10u8).find(|&n| offered(n)) {
                found = Some(());
                if least > 0 {
                    let g = build(least - 1);
                    let event = uid(&g, P0, ZoneKind::Hand, id);
                    let why = g.why_not(&Action::Activate { card: event, choice: choice as u8 }).expect("refused");
                    assert_eq!(
                        why.text,
                        format!("{} needs {least} active DON!! and you have {}.", def.name, least - 1),
                        "{id} under {}",
                        db.def(l).id
                    );
                    checked += 1;
                }
                break;
            }
        }
        never += usize::from(found.is_none());
    }
    assert!(checked > 100, "{checked} Events checked, {never} never offered");
}
