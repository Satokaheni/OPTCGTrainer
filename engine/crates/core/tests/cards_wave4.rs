//! Wave 4 pieces, each tested with a real card's own words. Sim lines are 1.46b
//! `GameplayLogicScript.cs`. A line that starts `data/card_text_1.46b.jsonl` quotes the card.

use optcg_cards::testing::set_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::events::Event;
use optcg_core::keywords::{has_banish, has_blocker, has_rush};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const ROCKS: &str = "OP17-039";
const BUGGY: &str = "OP09-042";
const CROCUS: &str = "EB01-041";
const DOMA: &str = "EB01-005";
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

fn trash_of(n: usize) -> Vec<&'static str> {
    vec![FILLER; n]
}

fn attack_targets_of(g: &Game, attacker: Uid) -> Option<Vec<Uid>> {
    g.decision().options.contains(&Action::Attack(attacker)).then(|| g.attack_targets(attacker))
}

fn activatable(g: &Game, card: Uid, choice: u8) -> bool {
    g.decision().options.contains(&Action::Activate { card, choice })
}

// ---------------------------------------------------------------------------------------------
// proc.TrashXOrMore

/// `data/card_text_1.46b.jsonl`, ST38-009 Mr. 1: "If you have 10 or more cards in your trash, this
/// Character gains [Rush]." The count is the owner's trash, any card (sim 3324, 2831).
#[test]
fn card_st38_009_has_rush_with_ten_cards_in_the_trash() {
    for (n, rush) in [(9, false), (10, true), (11, true)] {
        let mut g = base().hand(P0, &["ST38-009"]).trash(P0, &trash_of(n)).build();
        play(&mut g, "ST38-009");
        let mr1 = uid(&g, P0, ZoneKind::Characters, "ST38-009");
        assert_eq!(has_rush(&g, mr1), rush, "{n} cards in the trash");
        assert_eq!(attack_targets_of(&g, mr1).is_some(), rush, "{n} cards in the trash");
    }
    let mut g = base().hand(P0, &["ST38-009"]).trash(P1, &trash_of(10)).build();
    play(&mut g, "ST38-009");
    let mr1 = uid(&g, P0, ZoneKind::Characters, "ST38-009");
    assert!(!has_rush(&g, mr1), "the opponent's trash is not the owner's");
}

/// `data/card_text_1.46b.jsonl`, OP10-085 Jesus Burgess: "[DON!! x1] If you have 8 or more cards in
/// your trash, this Character gains [Rush]." Both conditions are needed.
#[test]
fn card_op10_085_needs_a_don_and_eight_cards_for_rush() {
    for (n, given, rush) in [(7, 1, false), (8, 0, false), (8, 1, true)] {
        let mut g = base().hand(P0, &["OP10-085"]).trash(P0, &trash_of(n)).build();
        play(&mut g, "OP10-085");
        let burgess = uid(&g, P0, ZoneKind::Characters, "OP10-085");
        for _ in 0..given {
            act(&mut g, Action::AttachDon(burgess));
        }
        assert_eq!(has_rush(&g, burgess), rush, "{n} cards, {given} DON!!");
    }
}

/// `data/card_text_1.46b.jsonl`, OP13-089 St. Topman Warcury: "If you have 7 or more cards in your
/// trash, this Character cannot be removed from the field by your opponent's effects and gains
/// [Blocker]." At 6 neither, at 7 both, read when the question is asked.
#[test]
fn card_op13_089_gains_blocker_at_seven_cards_in_the_trash() {
    for (n, blocks) in [(6, false), (7, true)] {
        let g = base().field(P0, &["OP13-089"]).trash(P0, &trash_of(n)).build();
        let warcury = uid(&g, P0, ZoneKind::Characters, "OP13-089");
        assert_eq!(has_blocker(&g, warcury), blocks, "{n} cards in the trash");
    }
    let mut g = base().turn(4, P1).field(P0, &["OP13-089"]).field(P1, &[DOMA]).trash(P0, &trash_of(7)).build();
    let warcury = uid(&g, P0, ZoneKind::Characters, "OP13-089");
    let (doma, mine) = (uid(&g, P1, ZoneKind::Characters, DOMA), leader(&g, P0));
    act(&mut g, Action::Attack(doma));
    act(&mut g, Action::Pick(mine));
    assert!(picks(&g).contains(&warcury), "offered as a Blocker: {:?}", g.decision().options);
}

/// `data/card_text_1.46b.jsonl`, OP15-087 Nico Robin: "If you have 10 or more cards in your trash,
/// this Character gains [Blocker]. [On Play] Draw 2 cards and trash 2 cards from your hand." The
/// passive is read live: her own [On Play] puts her over the line.
#[test]
fn card_op15_087_gains_blocker_once_her_own_effect_fills_the_trash() {
    let mut g = base().hand(P0, &["OP15-087", FILLER, FILLER]).trash(P0, &trash_of(8)).build();
    play(&mut g, "OP15-087");
    let robin = uid(&g, P0, ZoneKind::Characters, "OP15-087");
    assert!(!has_blocker(&g, robin), "8 in the trash");
    while !done(&g) {
        let next = picks(&g)[0];
        act(&mut g, Action::Pick(next));
        if has_button(&g, ButtonKind::SelectTargets) {
            press(&mut g, ButtonKind::SelectTargets);
        }
    }
    assert_eq!(ids(&g, P0, ZoneKind::Trash).len(), 10);
    assert!(has_blocker(&g, robin), "10 in the trash");
}

/// `data/card_text_1.46b.jsonl`, PRB02-014 Sabo: "If you have 15 or more cards in your trash, give
/// this card in your hand -3 cost." The cost in hand follows the count.
#[test]
fn card_prb02_014_costs_three_less_in_hand_at_fifteen_cards() {
    for (n, cost) in [(14, 6), (15, 3)] {
        let g = base().hand(P0, &["PRB02-014"]).trash(P0, &trash_of(n)).build();
        let sabo = uid(&g, P0, ZoneKind::Hand, "PRB02-014");
        assert_eq!(g.cost(sabo), cost, "{n} cards in the trash");
    }
}

/// `data/card_text_1.46b.jsonl`, OP12-091 Poker: "[Activate: Main] [Once Per Turn] You may place 3
/// cards from your trash at the bottom of your deck in any order: Up to 2 of your {SMILE} type
/// Characters gain +2000 power during this turn." The count is the price: with 2 it isn't offered,
/// and once the 3 are placed the count is 0.
#[test]
fn card_op12_091_is_offered_with_three_cards_in_the_trash() {
    let g = base().field(P0, &["OP12-091"]).trash(P0, &trash_of(2)).build();
    let poker = uid(&g, P0, ZoneKind::Characters, "OP12-091");
    assert!(!activatable(&g, poker, 0), "2 cards in the trash");
    let g = base().field(P0, &["OP12-091"]).trash(P0, &trash_of(3)).build();
    let poker = uid(&g, P0, ZoneKind::Characters, "OP12-091");
    assert!(activatable(&g, poker, 0), "3 cards in the trash");
}

// ---------------------------------------------------------------------------------------------
// proc.AllyCostOrMore, proc.LifeXOrMore

const LUFFY_LEADER: &str = "ST14-001";

/// `data/card_text_1.46b.jsonl`, P-075 Luffy: "[When Attacking] If you have a Character with a cost
/// of 8 or more on your field, draw 1 card and trash 1 card from your hand." His own cost is 7. With
/// ST14-001 Luffy ("[DON!! x1] All of your Characters gain +1 cost") and a DON!! on that Leader it
/// is 8, and he counts himself. The cost is read when the attack's effects are queued (sim 2903).
#[test]
fn card_p_075_counts_his_own_cost_with_the_leader_that_adds_one() {
    for (given, draws) in [(0, false), (1, true)] {
        let mut g = base_for([LUFFY_LEADER, BUGGY]).field(P0, &["P-075"]).build();
        let (luffy, me, them) = (uid(&g, P0, ZoneKind::Characters, "P-075"), leader(&g, P0), leader(&g, P1));
        for _ in 0..given {
            act(&mut g, Action::AttachDon(me));
        }
        assert_eq!(g.cost(luffy), if draws { 8 } else { 7 });
        act(&mut g, Action::Attack(luffy));
        act(&mut g, Action::Pick(them));
        assert_eq!(g.effect().is_some(), draws, "{given} DON!! on the Leader");
    }
}

/// `data/card_text_1.46b.jsonl`, ST14-012 Luffy: "If you have a Character with a cost of 10 or more,
/// this Character gains [Rush]." His cost is 8; ST14-004 Jinbe gives him +2 until the end of the
/// opponent's next turn, which makes him count himself, and ends with it.
#[test]
fn card_st14_012_gains_rush_when_a_gift_makes_him_cost_ten() {
    let mut g = base().field(P0, &["ST14-012", "ST14-004"]).build();
    let (luffy, jinbe) = (uid(&g, P0, ZoneKind::Characters, "ST14-012"), uid(&g, P0, ZoneKind::Characters, "ST14-004"));
    assert!(!has_rush(&g, luffy));
    act(&mut g, Action::Activate { card: jinbe, choice: 0 });
    act(&mut g, Action::Pick(luffy));
    assert_eq!((g.cost(luffy), has_rush(&g, luffy)), (10, true));
    end_turn(&mut g);
    assert_eq!((g.cost(luffy), has_rush(&g, luffy)), (10, true), "still there in their turn");
    end_turn(&mut g);
    assert_eq!((g.cost(luffy), has_rush(&g, luffy)), (8, false), "gone when their turn ended");
}

/// `data/card_text_1.46b.jsonl`, ST14-006 Nami: "[On Play] If you have 6 or less cards in your hand
/// and a Character with a cost of 8 or more, draw 1 card." Both are read when she is played.
#[test]
fn card_st14_006_needs_a_cost_eight_character_and_a_small_hand() {
    let five = [FILLER; 5];
    let seven = [FILLER; 7];
    for (field, hand, draws) in [(&["ST14-012"][..], &five[..], true), (&["ST14-012"], &seven, false), (&["ST14-004"], &five, false)] {
        let mut cards = vec!["ST14-006"];
        cards.extend_from_slice(hand);
        let mut g = base().hand(P0, &cards).field(P0, field).build();
        play(&mut g, "ST14-006");
        let drew = ids(&g, P0, ZoneKind::Hand).len() == hand.len() + 1;
        assert_eq!(drew, draws, "{field:?}, {} others in hand", hand.len());
    }
}

/// `data/card_text_1.46b.jsonl`, ST14-009 Franky: "[DON!! x1] [Opponent's Turn] If you have a
/// Character with a cost of 6 or more, this Character cannot be K.O.'d by your opponent's effects
/// and gains +2000 power." He costs 5, so he doesn't count himself.
#[test]
fn card_st14_009_needs_another_cost_six_character_in_their_turn() {
    for (others, power) in [(&[][..], 6000), (&["ST14-007"], 8000)] {
        let mut field = vec!["ST14-009"];
        field.extend_from_slice(others);
        let mut g = base().field(P0, &field).build();
        let franky = uid(&g, P0, ZoneKind::Characters, "ST14-009");
        act(&mut g, Action::AttachDon(franky));
        assert_eq!(g.power(franky), 7000, "my turn: the DON!! only");
        end_turn(&mut g);
        assert_eq!(g.power(franky), power, "{others:?} in their turn");
    }
}

// ---------------------------------------------------------------------------------------------
// proc.LifeXOrMore

/// `data/card_text_1.46b.jsonl`, ST10-003 Eustass "Captain" Kidd: "[Your Turn] If you have 4 or more
/// Life cards, give this Leader -1000 power." All Life cards count, and only in the owner's turn.
#[test]
fn leader_st10_003_loses_power_at_four_life_cards_in_its_own_turn() {
    for (life, power) in [(3, 5000), (4, 4000), (5, 4000)] {
        let mut g = base_for(["ST10-003", BUGGY]).life(P0, &vec![FILLER; life]).build();
        let me = leader(&g, P0);
        assert_eq!(g.power(me), power, "{life} Life cards, my turn");
        end_turn(&mut g);
        assert_eq!(g.power(me), 5000, "{life} Life cards, their turn");
    }
}

// ---------------------------------------------------------------------------------------------
// effect.ChangeCostToOppEnd

/// `data/card_text_1.46b.jsonl`, OP12-119 Bartholomew Kuma: "[On Play] You may trash 1 card from
/// your hand: Add up to 1 card from the top of your deck to the top of your Life cards. Then, this
/// Character gains +2 cost until the end of your opponent's next End Phase." Heal runs before the
/// cost in the sim's order, and the cost is on Kuma himself.
#[test]
fn card_op12_119_gives_itself_two_cost_after_adding_life() {
    let mut g = base().hand(P0, &["OP12-119", FILLER]).build();
    let life = ids(&g, P0, ZoneKind::Life).len();
    play(&mut g, "OP12-119");
    while !done(&g) {
        let next = picks(&g)[0];
        act(&mut g, Action::Pick(next));
    }
    let kuma = uid(&g, P0, ZoneKind::Characters, "OP12-119");
    assert_eq!(ids(&g, P0, ZoneKind::Life).len(), life + 1);
    assert_eq!(g.cost(kuma), 8);
    end_turn(&mut g);
    assert_eq!(g.cost(kuma), 8, "their turn");
    end_turn(&mut g);
    assert_eq!(g.cost(kuma), 6, "gone");
}

/// Costs are summed before they are cut at 0 (CR 1-3-6-2): printed 3 (ST14-006 Nami), +2 from
/// ST14-004 Jinbe through the opponent's turn, -5 from their ST14-007 Robin: 0, not 2.
#[test]
fn a_cost_is_cut_at_zero_once_after_the_sum() {
    let mut g = base().field(P0, &["ST14-004", "ST14-006"]).field(P1, &["ST14-012"]).hand(P1, &["ST14-007"]).build();
    let (nami, jinbe) = (uid(&g, P0, ZoneKind::Characters, "ST14-006"), uid(&g, P0, ZoneKind::Characters, "ST14-004"));
    act(&mut g, Action::Activate { card: jinbe, choice: 0 });
    act(&mut g, Action::Pick(nami));
    assert_eq!(g.cost(nami), 5);
    end_turn(&mut g);
    let robin = uid(&g, P1, ZoneKind::Hand, "ST14-007");
    act(&mut g, Action::Deploy(robin));
    act(&mut g, Action::Pick(nami));
    assert_eq!(g.cost(nami), 0, "3 + 2 - 5, cut once");
}

/// D036: "until the end of your opponent's next turn" given in the opponent's own turn lasts through
/// their following one, for the ten cards that say "turn" (OP08-088 Duval). EB05-004 Baby 5 is K.O.'d
/// in P1's turn 6 and plays Duval from the hand; his +1 cost is on Baby 5's owner's Character.
#[test]
fn a_cost_gift_made_in_the_opponents_turn_lasts_through_their_following_turn() {
    let mut g = base().turn(6, P1).hand(P0, &["OP08-088"]).rested_field(P0, &["EB05-004"]).field(P1, &[YAMA]).build();
    let (baby, attacker, duval) = (
        uid(&g, P0, ZoneKind::Characters, "EB05-004"),
        uid(&g, P1, ZoneKind::Characters, YAMA),
        uid(&g, P0, ZoneKind::Hand, "OP08-088"),
    );
    act(&mut g, Action::Attack(attacker));
    act(&mut g, Action::Pick(baby));
    for _ in 0..25 {
        let o = g.decision().options.clone();
        if o.contains(&Action::EndTurn) {
            break;
        }
        let next = if o.contains(&Action::Pick(duval)) && g.effect().is_some() {
            Action::Pick(duval)
        } else if o.contains(&button(ButtonKind::NoBlocker)) {
            button(ButtonKind::NoBlocker)
        } else if o.contains(&button(ButtonKind::ResolveAttack)) {
            button(ButtonKind::ResolveAttack)
        } else {
            o.iter().copied().find(|a| matches!(a, Action::Pick(_))).unwrap_or(*o.last().unwrap())
        };
        act(&mut g, next);
    }
    let duval = uid(&g, P0, ZoneKind::Characters, "OP08-088");
    let mut seen = Vec::new();
    for turn in 0..4 {
        seen.push(g.cost(duval));
        if turn < 3 {
            end_turn(&mut g);
            while !done(&g) {
                let first = g.decision().options[0];
                act(&mut g, first);
            }
        }
    }
    assert_eq!(seen, [2, 2, 2, 1], "+1 through turn 8, the opponent's following turn");
}

// ---------------------------------------------------------------------------------------------
// effect.AllyFieldCostChange

/// `data/card_text_1.46b.jsonl`, EB04-046 Doll: "[Opponent's Turn] All of your {Navy} type
/// Characters gain +2 cost." Only in the other player's turn, and she is one of them. Reading a cost
/// with her on the field also has to end: her target is tried against each card, whose cost is what
/// is being read.
#[test]
fn card_eb04_046_adds_two_to_navy_characters_in_their_turn() {
    let mut g = base().field(P0, &["EB04-046", "ST02-014", "ST14-004"]).build();
    let (doll, drake, jinbe) = (
        uid(&g, P0, ZoneKind::Characters, "EB04-046"),
        uid(&g, P0, ZoneKind::Characters, "ST02-014"),
        uid(&g, P0, ZoneKind::Characters, "ST14-004"),
    );
    assert_eq!((g.cost(doll), g.cost(drake), g.cost(jinbe)), (2, 4, 3), "my turn");
    end_turn(&mut g);
    assert_eq!((g.cost(doll), g.cost(drake), g.cost(jinbe)), (4, 6, 3), "their turn: the Navy ones, she too");
}

/// `data/card_text_1.46b.jsonl`, ST14-001 Monkey D. Luffy: "[DON!! x1] All of your Characters gain +1
/// cost." and ST14-017 Thousand Sunny: "All of your black {Straw Hat Crew} type Characters gain +1
/// cost." Two sources add up, and the Leader's needs its DON!!.
#[test]
fn cards_st14_001_and_st14_017_stack_their_cost() {
    let mut g = base_for([LUFFY_LEADER, BUGGY]).field(P0, &["ST14-017", "ST14-006", "ST14-004"]).build();
    let (nami, jinbe, me) = (
        uid(&g, P0, ZoneKind::Characters, "ST14-006"),
        uid(&g, P0, ZoneKind::Characters, "ST14-004"),
        leader(&g, P0),
    );
    assert_eq!((g.cost(nami), g.cost(jinbe)), (4, 3), "Sunny: black {{Straw Hat Crew}} only");
    act(&mut g, Action::AttachDon(me));
    assert_eq!((g.cost(nami), g.cost(jinbe)), (5, 4), "and the Leader's +1 for all");
}

/// `data/card_text_1.46b.jsonl`, OP16-080 Marshall D. Teach: "[Opponent's Turn] All of your
/// Characters gain +1 cost." The Leader is a source too.
#[test]
fn leader_op16_080_adds_one_to_all_characters_in_their_turn() {
    let mut g = base_for(["OP16-080", BUGGY]).field(P0, &["ST14-004"]).build();
    let jinbe = uid(&g, P0, ZoneKind::Characters, "ST14-004");
    assert_eq!(g.cost(jinbe), 3);
    end_turn(&mut g);
    assert_eq!(g.cost(jinbe), 4);
}

/// `data/card_text_1.46b.jsonl`, OP14-086 Miss Doublefinger (Zala): "If you have 7 or more cards in
/// your trash, this Character gains +1000 power, and all of your Characters with a type including
/// "Baroque Works" gain +2 cost." She costs 5 and is one of them.
#[test]
fn card_op14_086_adds_cost_and_power_at_seven_cards_in_the_trash() {
    for (n, cost, power) in [(6, 5, 6000), (7, 7, 7000)] {
        let g = base().field(P0, &["OP14-086"]).trash(P0, &trash_of(n)).build();
        let zala = uid(&g, P0, ZoneKind::Characters, "OP14-086");
        assert_eq!((g.cost(zala), g.power(zala)), (cost, power), "{n} cards in the trash");
    }
}

// ---------------------------------------------------------------------------------------------
// effect.FieldPowerBuff

/// `data/card_text_1.46b.jsonl`, EB01-024 Hamlet: "If you have 4 or less cards in your hand, all of
/// your {SMILE} type Characters gain +1000 power." Both turns, and she is one of them (sim 13497,
/// 26695).
#[test]
fn card_eb01_024_buffs_smile_characters_with_four_cards_or_less_in_hand() {
    for (hand, buffed) in [(4, true), (5, false)] {
        let mut g = base().field(P0, &["EB01-024", "OP12-091", "OP01-004"]).hand(P0, &vec![FILLER; hand]).build();
        let (hamlet, poker, usopp) = (
            uid(&g, P0, ZoneKind::Characters, "EB01-024"),
            uid(&g, P0, ZoneKind::Characters, "OP12-091"),
            uid(&g, P0, ZoneKind::Characters, "OP01-004"),
        );
        let up = if buffed { 1000 } else { 0 };
        let read = |g: &Game| (g.power(hamlet), g.power(poker), g.power(usopp));
        assert_eq!(read(&g), (4000 + up, 4000 + up, 3000), "{hand} cards in hand, my turn");
        end_turn(&mut g);
        assert_eq!(read(&g), (4000 + up, 4000 + up, 3000), "{hand} cards in hand, their turn");
    }
}

/// `data/card_text_1.46b.jsonl`, EB03-041 Kujyaku: "[Opponent's Turn] All of your {SWORD} type
/// Characters with a cost of 6 or less gain +2000 power." The cost is the current one, so a cost
/// gift from EB04-046 Doll ("[Opponent's Turn] All of your {Navy} type Characters gain +2 cost") can
/// take a cost-5 Hibari past the line in the same turn.
#[test]
fn card_eb03_041_reads_the_current_cost_of_its_targets() {
    let mut g = base().field(P0, &["EB03-041", "EB05-027"]).build();
    let (kujyaku, hibari) = (uid(&g, P0, ZoneKind::Characters, "EB03-041"), uid(&g, P0, ZoneKind::Characters, "EB05-027"));
    assert_eq!((g.power(kujyaku), g.power(hibari)), (6000, 6000), "my turn");
    end_turn(&mut g);
    assert_eq!((g.power(kujyaku), g.power(hibari)), (8000, 8000), "their turn");
    let mut g = base().field(P0, &["EB03-041", "EB05-027", "EB04-046"]).build();
    let (kujyaku, hibari) = (uid(&g, P0, ZoneKind::Characters, "EB03-041"), uid(&g, P0, ZoneKind::Characters, "EB05-027"));
    end_turn(&mut g);
    assert_eq!(g.cost(hibari), 7);
    assert_eq!((g.power(kujyaku), g.power(hibari)), (8000, 6000), "Doll makes Hibari cost 7: no +2000; Kujyaku costs 6");
}

/// `data/card_text_1.46b.jsonl`, OP08-020 Drum Kingdom: "[Opponent's Turn] All of your {Drum Kingdom}
/// type Characters gain +1000 power." A Stage is a source, in the other player's turn only.
#[test]
fn card_op08_020_buffs_drum_kingdom_characters_in_their_turn() {
    let mut g = base().field(P0, &["OP08-020", "OP08-009", "OP01-004"]).build();
    let (maria, usopp) = (uid(&g, P0, ZoneKind::Characters, "OP08-009"), uid(&g, P0, ZoneKind::Characters, "OP01-004"));
    assert_eq!((g.power(maria), g.power(usopp)), (5000, 3000));
    end_turn(&mut g);
    assert_eq!((g.power(maria), g.power(usopp)), (6000, 3000));
}

/// `data/card_text_1.46b.jsonl`, ST02-014 X.Drake: "[DON!! x1] [Your Turn] If this Character is
/// rested, your {Supernovas} or {Navy} type Leaders and Characters gain +1000 power." He is one of
/// them, once he is rested by attacking.
#[test]
fn card_st02_014_buffs_the_leader_while_he_is_rested() {
    let mut g = base_for(["OP01-001", BUGGY]).field(P0, &["ST02-014", "OP01-004"]).field(P1, &[DOMA]).build();
    let (drake, usopp, me) = (uid(&g, P0, ZoneKind::Characters, "ST02-014"), uid(&g, P0, ZoneKind::Characters, "OP01-004"), leader(&g, P0));
    act(&mut g, Action::AttachDon(drake));
    assert_eq!((g.power(me), g.power(drake)), (5000, 6000), "active: nothing");
    act(&mut g, Action::Attack(drake));
    assert_eq!((g.power(me), g.power(drake), g.power(usopp)), (6000, 7000, 3000), "rested with a DON!!");
}

/// `data/card_text_1.46b.jsonl`, P-027 Franky Shougun: "[Opponent's Turn] All of your Characters
/// with 3000 base power or less gain +1000 power." The base power is the printed one.
#[test]
fn card_p_027_reads_the_base_power_of_its_targets() {
    let mut g = base().field(P0, &["P-027", "OP01-004", "OP01-015"]).build();
    let (usopp, chopper) = (uid(&g, P0, ZoneKind::Characters, "OP01-004"), uid(&g, P0, ZoneKind::Characters, "OP01-015"));
    end_turn(&mut g);
    assert_eq!((g.power(usopp), g.power(chopper)), (4000, 4000), "3000 gets it, 4000 doesn't");
}

/// `data/card_text_1.46b.jsonl`, P-066 Boa Hancock has no printed text; her data says: with 5 or
/// less cards in hand, in her owner's turn, {Boa Hancock} type Characters gain +1000 power.
#[test]
fn card_p_066_buffs_the_family_in_its_owners_turn() {
    for (hand, up) in [(5, 1000), (6, 0)] {
        let mut g = base().field(P0, &["P-066", "OP13-050"]).hand(P0, &vec![FILLER; hand]).build();
        let (hancock, sandersonia) = (uid(&g, P0, ZoneKind::Characters, "P-066"), uid(&g, P0, ZoneKind::Characters, "OP13-050"));
        assert_eq!((g.power(hancock), g.power(sandersonia)), (5000 + up, 3000 + up), "{hand} in hand");
        end_turn(&mut g);
        assert_eq!((g.power(hancock), g.power(sandersonia)), (5000, 3000), "their turn");
    }
}

/// `data/card_text_1.46b.jsonl`, OP13-004 Sabo: "If you have 4 or more Life cards, give this Leader
/// -1000 power. [DON!! x1] If you have a Character with a cost of 8 or more, your Leader and all of
/// your Characters gain +1000 power." The two read different things: Life cards, and a DON!! on the
/// Leader with a cost.
#[test]
fn leader_op13_004_buffs_the_leader_and_characters_and_loses_power_at_four_life() {
    for (life, minus) in [(3, 0), (4, 1000)] {
        let mut g = base_for(["OP13-004", BUGGY]).life(P0, &vec![FILLER; life]).field(P0, &["ST14-012"]).build();
        let (me, luffy) = (leader(&g, P0), uid(&g, P0, ZoneKind::Characters, "ST14-012"));
        assert_eq!((g.power(me), g.power(luffy)), (5000 - minus, 10000), "{life} Life, no DON!!");
        act(&mut g, Action::AttachDon(me));
        assert_eq!((g.power(me), g.power(luffy)), (7000 - minus, 11000), "{life} Life, a DON!! on the Leader");
        end_turn(&mut g);
        assert_eq!((g.power(me), g.power(luffy)), (6000 - minus, 11000), "{life} Life, their turn");
    }
}

// ---------------------------------------------------------------------------------------------
// effect.Banish

const TRIGGER_CARD: &str = "EB01-035";

fn attack_leader(g: &mut Game, attacker: Uid) {
    let them = leader(g, P1);
    act(g, Action::Attack(attacker));
    act(g, Action::Pick(them));
    press(g, ButtonKind::NoBlocker);
    press(g, ButtonKind::ResolveAttack);
}

/// `data/card_text_1.46b.jsonl`, OP17-024 Howling Gab: "[Banish] (When this card deals damage, the
/// target card is trashed without activating its Trigger.)" The Life card goes to the trash, nobody
/// is asked about its [Trigger], and the opponent's hand stays as it is. Without it the question
/// comes.
#[test]
fn card_op17_024_trashes_the_life_card_without_a_trigger_question() {
    let mut g = base().field(P0, &["OP17-024"]).life(P1, &[TRIGGER_CARD, FILLER]).build();
    let (gab, top) = (uid(&g, P0, ZoneKind::Characters, "OP17-024"), uid(&g, P1, ZoneKind::Life, TRIGGER_CARD));
    assert!(has_banish(&g, gab));
    attack_leader(&mut g, gab);
    assert!(!has_button(&g, ButtonKind::Trigger), "nobody is asked");
    assert!(done(&g));
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 1);
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&top), "trashed, and so open to both");
    assert!(!ids(&g, P1, ZoneKind::Hand).contains(&top));
    let mut g = base().field(P0, &["OP17-024"]).life(P1, &[]).build();
    let gab = uid(&g, P0, ZoneKind::Characters, "OP17-024");
    attack_leader(&mut g, gab);
    assert!(g.outcome().is_some(), "no Life left: the damage wins the game");
}

/// `data/card_text_1.46b.jsonl`, OP18-007 Smoker: "If your Leader has the {Navy} type, this
/// Character gains [Banish] and +1000 power." Both only while the Leader has the type, and not
/// while he is negated.
#[test]
fn card_op18_007_has_banish_only_with_a_navy_leader() {
    let g = base_for(["OP02-002", BUGGY]).field(P0, &["OP18-007"]).build();
    let smoker = uid(&g, P0, ZoneKind::Characters, "OP18-007");
    assert_eq!((has_banish(&g, smoker), g.power(smoker)), (true, 6000), "a {{Navy}} Leader");
    let g = base().field(P0, &["OP18-007"]).build();
    let smoker = uid(&g, P0, ZoneKind::Characters, "OP18-007");
    assert_eq!((has_banish(&g, smoker), g.power(smoker)), (false, 5000), "another Leader");
}

/// `data/card_text_1.46b.jsonl`, OP09-062 Nico Robin: "[Banish] ... [When Attacking] You may trash 1
/// card with a [Trigger] from your hand: Add up to 1 DON!! card from your DON!! deck and rest it."
/// The Leader has it too.
#[test]
fn leader_op09_062_banishes_with_its_own_attack() {
    let mut g = base_for(["OP09-062", BUGGY]).life(P1, &[TRIGGER_CARD, FILLER]).build();
    let me = leader(&g, P0);
    assert!(has_banish(&g, me));
    let them = leader(&g, P1);
    act(&mut g, Action::Attack(me));
    act(&mut g, Action::Pick(them));
    press(&mut g, ButtonKind::Cancel);
    press(&mut g, ButtonKind::NoBlocker);
    press(&mut g, ButtonKind::ResolveAttack);
    assert!(!has_button(&g, ButtonKind::Trigger));
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 1);
}

// ---------------------------------------------------------------------------------------------
// effect.SendToDeckTop

fn choice(i: i8) -> Action {
    Action::Button { kind: ButtonKind::V3Choice, choice: i }
}

fn deck_top(g: &Game, seat: Seat) -> Uid {
    ids(g, seat, ZoneKind::Deck)[0]
}

fn moved_hand_to_deck(ev: &[Event]) -> Vec<(Uid, [bool; 2])> {
    ev.iter()
        .filter_map(|e| match *e {
            Event::Moved { uid, from: ZoneKind::Hand, to: ZoneKind::Deck, visible_to } => Some((uid, visible_to)),
            _ => None,
        })
        .collect()
}

/// `data/card_text_1.46b.jsonl`, EB03-034 Charlotte Linlin: "[On Play] Draw 1 card and place 1 card
/// from your hand at the top of your deck." The pick is forced and may be the card just drawn. The
/// owner sees which card it was; the other seat sees only that a hand card went to the deck, so what
/// it is shown is the same whichever card was placed.
#[test]
fn card_eb03_034_places_a_hand_card_on_top_and_shows_the_other_seat_nothing() {
    let run = |placed: &str| {
        let mut g = base().hand(P0, &["EB03-034", CROCUS, DOMA]).build();
        let picked = uid(&g, P0, ZoneKind::Hand, placed);
        play(&mut g, "EB03-034");
        assert!(picks(&g).contains(&picked) && picks(&g).len() == 3, "all three: the drawn card too");
        assert!(!has_button(&g, ButtonKind::Cancel), "a forced pick");
        let ev = act(&mut g, Action::Pick(picked));
        assert_eq!(deck_top(&g, P0), picked, "{placed} is on top");
        let seen = moved_hand_to_deck(&ev);
        assert_eq!(seen.len(), 1);
        assert_eq!(seen[0].1, [true, false], "its owner sees it, the other seat does not");
        (g.view(P1), ev.iter().filter(|e| !matches!(e, Event::Moved { .. })).count())
    };
    assert_eq!(run(CROCUS), run(DOMA), "the other seat's view doesn't depend on which card");
}

/// `data/card_text_1.46b.jsonl`, OP07-053 Portgas D. Ace: "[On Play] Draw 2 cards and place 2 cards
/// from your hand at the top or bottom of your deck in any order." Top and bottom is one question for
/// both cards; at the top the second card placed ends on top.
#[test]
fn card_op07_053_places_two_cards_on_top_in_the_order_picked() {
    let mut g = base().hand(P0, &["OP07-053", CROCUS, DOMA]).build();
    let (crocus, doma) = (uid(&g, P0, ZoneKind::Hand, CROCUS), uid(&g, P0, ZoneKind::Hand, DOMA));
    play(&mut g, "OP07-053");
    assert!(g.decision().options.contains(&choice(0)) && g.decision().options.contains(&choice(1)));
    act(&mut g, choice(1));
    act(&mut g, Action::Pick(crocus));
    act(&mut g, Action::Pick(doma));
    assert_eq!(&ids(&g, P0, ZoneKind::Deck)[..2], [doma, crocus], "the second pick is on top");
    assert!(done(&g));
}

/// `data/card_text_1.46b.jsonl`, P-103 Portgas D. Ace: "[On Play] Draw 2 cards and place 2 cards from
/// your hand at the top or bottom of your deck in any order. Then, give up to 1 rested DON!! card to
/// your Leader." Both cards are chosen in one step, and the effect goes on to the DON!!.
#[test]
fn card_p_103_places_two_cards_and_then_gives_a_don() {
    let mut g = base().hand(P0, &["P-103", CROCUS, DOMA]).build();
    let (crocus, doma, me) = (uid(&g, P0, ZoneKind::Hand, CROCUS), uid(&g, P0, ZoneKind::Hand, DOMA), leader(&g, P0));
    play(&mut g, "P-103");
    act(&mut g, choice(1));
    act(&mut g, Action::Pick(doma));
    act(&mut g, Action::Pick(crocus));
    assert_eq!(&ids(&g, P0, ZoneKind::Deck)[..2], [crocus, doma]);
    while !done(&g) {
        let next = if picks(&g).contains(&me) { me } else { picks(&g)[0] };
        act(&mut g, Action::Pick(next));
    }
    assert_eq!(g.card(me).don, 1, "the rested DON!! went to the Leader");
}

/// `data/card_text_1.46b.jsonl`, ST17-005 Marshall D. Teach: "[Activate: Main] [Once Per Turn] You may
/// place 1 card from your hand at the top of your deck: Give up to 2 rested DON!! cards to your
/// Leader or 1 of your Characters." The card is the price. With an empty hand only Cancel is shown
/// and nothing is given for free.
#[test]
fn card_st17_005_asks_for_the_card_and_gives_nothing_without_it() {
    let mut g = base().field(P0, &["ST17-005"]).hand(P0, &[CROCUS]).don(P0, 8, 2, 0).build();
    let (teach, crocus, me) = (uid(&g, P0, ZoneKind::Characters, "ST17-005"), uid(&g, P0, ZoneKind::Hand, CROCUS), leader(&g, P0));
    act(&mut g, Action::Activate { card: teach, choice: 0 });
    assert_eq!(picks(&g), [crocus]);
    assert!(has_button(&g, ButtonKind::Cancel), "Cancel until the card is chosen");
    act(&mut g, Action::Pick(crocus));
    assert_eq!(deck_top(&g, P0), crocus);
    act(&mut g, Action::Pick(me));
    assert_eq!(g.card(me).don, 1);

    let mut g = base().field(P0, &["ST17-005"]).don(P0, 8, 2, 0).build();
    let (teach, me) = (uid(&g, P0, ZoneKind::Characters, "ST17-005"), leader(&g, P0));
    if activatable(&g, teach, 0) {
        act(&mut g, Action::Activate { card: teach, choice: 0 });
        assert_eq!(g.decision().options, [button(ButtonKind::Cancel)], "nothing to choose: Cancel only");
        act(&mut g, button(ButtonKind::Cancel));
    }
    assert_eq!(g.card(me).don, 0, "no DON!! for a price nobody paid");
    assert!(done(&g));
}

/// `data/card_text_1.46b.jsonl`, ST22-001 Ace & Newgate: "[Activate: Main] [Once Per Turn] You may
/// reveal 1 card with a type including "Whitebeard Pirates" from your hand: Draw 1 card and place the
/// revealed card at the top of your deck." The other seat saw the card, so it knows it on top and
/// knows the hand lost it (one copy of its own name, no other).
#[test]
fn leader_st22_001_puts_the_revealed_card_on_top_and_the_other_seat_knows_it() {
    let mut g = base_for(["ST22-001", BUGGY]).hand(P0, &["P-103", "OP07-053", CROCUS]).build();
    let (me, ace, other) = (leader(&g, P0), uid(&g, P0, ZoneKind::Hand, "P-103"), uid(&g, P0, ZoneKind::Hand, "OP07-053"));
    let (idx_ace, idx_other) = (g.card(ace).card, g.card(other).card);
    let before = g.view(P1).opp_pool;
    act(&mut g, Action::Activate { card: me, choice: 0 });
    act(&mut g, Action::Pick(ace));
    assert_eq!(g.decision().options, [choice(0)], "its data has no ForceOpponent: the owner confirms");
    act(&mut g, choice(0));
    while !done(&g) {
        let next = picks(&g)[0];
        act(&mut g, Action::Pick(next));
    }
    assert_eq!(deck_top(&g, P0), ace, "on top of the deck");
    let after = g.view(P1).opp_pool;
    assert_eq!(after.get(&idx_ace).copied().unwrap_or(0) + 1, before.get(&idx_ace).copied().unwrap_or(0), "the other seat can account for the card");
    assert_eq!(after.get(&idx_other), before.get(&idx_other), "and for no other");
}

/// `data/card_text_1.46b.jsonl`, ST17-001 Crocodile: "[On Play] Reveal 1 card from the top of your
/// deck. If that card is a {The Seven Warlords of the Sea} type card, draw 2 cards and place 1 card
/// from your hand at the top of your deck." With another card the effect ends and the card stays on top.
#[test]
fn card_st17_001_places_a_card_only_after_revealing_a_warlord() {
    for (top, placed) in [("ST17-005", true), (FILLER, false)] {
        let mut deck = vec![top];
        deck.extend([FILLER; 11]);
        let mut g = base().hand(P0, &["ST17-001", CROCUS]).deck(P0, &deck).build();
        let before_top = deck_top(&g, P0);
        play(&mut g, "ST17-001");
        act(&mut g, choice(0));
        while !done(&g) {
            let o = g.decision().options.clone();
            let next = match o.iter().find(|a| matches!(a, Action::Pick(_))) {
                Some(&p) => p,
                None => o[0],
            };
            act(&mut g, next);
        }
        if placed {
            assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 2, "1 in hand, 2 drawn, 1 placed");
            assert_eq!(ids(&g, P0, ZoneKind::Deck).len(), 11);
            assert!(g.card(deck_top(&g, P0)).owner == P0 && !ids(&g, P0, ZoneKind::Hand).contains(&deck_top(&g, P0)));
        } else {
            assert_eq!(deck_top(&g, P0), before_top, "the revealed card stays where it was");
            assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 1, "nothing drawn");
        }
    }
}

/// `data/card_text_1.46b.jsonl`, OP06-057 I Could Never Doubt a Woman's Tears!!!: "[Main] ... Then,
/// reveal 1 card from the top of your deck, play up to 1 Character card with a cost of 2, and place
/// the rest at the top or bottom of your deck." Placing the rest on top moves nothing: the card is
/// where it was.
#[test]
fn card_op06_057_puts_the_rest_back_on_top_without_moving_it() {
    let mut g = base().hand(P0, &["OP06-057"]).field(P0, &["OP01-004"]).build();
    let (event, top) = (uid(&g, P0, ZoneKind::Hand, "OP06-057"), deck_top(&g, P0));
    act(&mut g, Action::Activate { card: event, choice: 0 });
    let usopp = uid(&g, P0, ZoneKind::Characters, "OP01-004");
    act(&mut g, Action::Pick(usopp));
    for _ in 0..8 {
        if done(&g) {
            break;
        }
        let o = g.decision().options.clone();
        let next = if o.contains(&choice(1)) { choice(1) } else { o[0] };
        act(&mut g, next);
    }
    assert_eq!(deck_top(&g, P0), top, "still on top");
    assert_eq!(ids(&g, P0, ZoneKind::Deck).len(), 12);
}

// ---------------------------------------------------------------------------------------------
// effect.CantRest

/// Answers what an effect asks until the player is back at the Main Phase: the first of `prefer`
/// that is offered, else the first card, else the first button.
fn finish(g: &mut Game, prefer: &[Uid]) {
    for _ in 0..60 {
        if done(g) {
            return;
        }
        let o = g.decision().options.clone();
        let next = prefer
            .iter()
            .find(|&&u| o.contains(&Action::Pick(u)))
            .map(|&u| Action::Pick(u))
            .or_else(|| o.iter().copied().find(|a| matches!(a, Action::Pick(_) | Action::PickDon(_))))
            .unwrap_or(o[0]);
        act(g, next);
    }
    panic!("the effect never ended: {:?}", g.decision().options);
}

/// Picks the marked cards of an effect that takes up to `n`, and presses Select when it is offered.
fn mark(g: &mut Game, cards: &[Uid]) {
    for &c in cards {
        act(g, Action::Pick(c));
    }
    let select = g.decision().options.iter().copied().find(|a| {
        matches!(a, Action::Button { kind: ButtonKind::SelectEnemyCharacters | ButtonKind::SelectEnemyTargets, .. })
    });
    if let Some(select) = select {
        act(g, select);
    }
}

/// `data/card_text_1.46b.jsonl`, OP14-033 Perona: "[On Play] Up to 2 of your opponent's Characters
/// with a cost of 5 or less cannot be rested until the end of your opponent's next End Phase." Given
/// in its owner's opponent's turn it holds through that player's whole next turn: the card can't
/// attack or block, and then it is free (sim 9366, 13298, 24768).
#[test]
fn card_op14_033_stops_two_characters_attacking_and_blocking_for_a_turn() {
    let mut g = base()
        .hand(P0, &["OP14-033"])
        .field(P1, &["OP01-004", "ST14-006", "ST14-012"])
        .build();
    let (usopp, nami, luffy) = (
        uid(&g, P1, ZoneKind::Characters, "OP01-004"),
        uid(&g, P1, ZoneKind::Characters, "ST14-006"),
        uid(&g, P1, ZoneKind::Characters, "ST14-012"),
    );
    play(&mut g, "OP14-033");
    assert_eq!(picks(&g), [usopp, nami], "cost 5 or less: not the cost 8 Luffy");
    mark(&mut g, &[usopp, nami]);
    assert!(done(&g));
    assert_eq!((g.cant_rest(usopp), g.cant_rest(nami), g.cant_rest(luffy)), (true, true, false));
    let perona = uid(&g, P0, ZoneKind::Characters, "OP14-033");
    end_turn(&mut g);
    assert_eq!(
        (attack_targets_of(&g, usopp), attack_targets_of(&g, nami).is_some(), attack_targets_of(&g, luffy).is_some()),
        (None, false, true),
        "their turn: a marked card can't attack"
    );
    end_turn(&mut g);
    assert_eq!((g.turn_player(), g.cant_rest(usopp), g.cant_rest(nami)), (P0, false, false), "free after their turn");
    let _ = perona;
}

/// A marked [Blocker] isn't offered (sim `CardCanBlock` 13298), and an unmarked one is.
#[test]
fn a_character_that_cannot_be_rested_cannot_block() {
    for (marked, offered) in [(false, true), (true, false)] {
        let mut hand = vec![];
        if marked {
            hand.push("OP14-033");
        }
        let mut g = base().hand(P0, &hand).field(P0, &[YAMA]).field(P1, &["ST14-006"]).build();
        let (yama, nami) = (uid(&g, P0, ZoneKind::Characters, YAMA), uid(&g, P1, ZoneKind::Characters, "ST14-006"));
        if marked {
            play(&mut g, "OP14-033");
            mark(&mut g, &[nami]);
        }
        let them = leader(&g, P1);
        act(&mut g, Action::Attack(yama));
        act(&mut g, Action::Pick(them));
        assert_eq!(picks(&g).contains(&nami), offered, "marked: {marked}");
    }
}

/// EB05-012 Camie's [On Play] rests up to 1 of the opponent's active Characters with a cost of 6 or
/// less. A Character that can't be rested isn't offered to an effect that rests (sim 4551).
#[test]
fn a_character_that_cannot_be_rested_is_not_offered_to_an_effect_that_rests() {
    for (marked, offered) in [(false, true), (true, false)] {
        let mut hand = vec!["EB05-012"];
        if marked {
            hand.push("OP14-033");
        }
        let mut g = base().hand(P0, &hand).field(P1, &["OP01-004"]).build();
        let usopp = uid(&g, P1, ZoneKind::Characters, "OP01-004");
        if marked {
            play(&mut g, "OP14-033");
            mark(&mut g, &[usopp]);
        }
        play(&mut g, "EB05-012");
        assert_eq!(picks(&g).contains(&usopp), offered, "marked: {marked}");
    }
}

/// Plays P1's Perona in P1's turn on `targets` of P0 and ends with P1's turn still going, as P1's
/// attack is next.
fn p1_marks(g: &mut Game, targets: &[Uid]) {
    let perona = uid(g, P1, ZoneKind::Hand, "OP14-033");
    act(g, Action::Deploy(perona));
    mark(g, targets);
}

/// `data/card_text_1.46b.jsonl`, OP11-025 Ishilly: "[On Your Opponent's Attack] [Once Per Turn] You
/// may rest 1 of your DON!! cards and this Character: Up to 1 of your Leader or Character cards gains
/// +1000 power during this battle." Resting the Character is the price, and a Character that can't
/// be rested can't pay it: no question, no free +1000 (CR 8-3-1-3). OP15-059 Amazon is the same.
#[test]
fn a_marked_character_cannot_use_an_ability_that_rests_it() {
    for (card, marked) in [("OP11-025", false), ("OP11-025", true), ("OP15-059", false), ("OP15-059", true)] {
        let mut g = base().turn(4, P1).hand(P1, &["OP14-033"]).field(P0, &[card]).field(P1, &[YAMA]).build();
        let (mine, yama, me) = (uid(&g, P0, ZoneKind::Characters, card), uid(&g, P1, ZoneKind::Characters, YAMA), leader(&g, P0));
        if marked {
            p1_marks(&mut g, &[mine]);
        }
        act(&mut g, Action::Attack(yama));
        act(&mut g, Action::Pick(me));
        assert_eq!(g.effect().is_some(), !marked, "{card}, marked: {marked}");
        assert!(!marked || g.decision().options.contains(&button(ButtonKind::NoBlocker)), "{card}: straight to the Block Step");
    }
}

/// `data/card_text_1.46b.jsonl`, OP11-034 Hatchan: "[Activate: Main] You may rest this Character: If
/// your Leader has the {Fish-Man} or {Merfolk} type, up to 1 of your opponent's Characters with a cost
/// of 3 or less cannot be rested until the end of your opponent's next turn." Marked, he isn't
/// offered; and what he marks lasts through the opponent's next turn.
#[test]
fn card_op11_034_cannot_be_used_while_marked_and_marks_for_a_turn() {
    let mut g = base_for(["OP03-022", BUGGY]).field(P0, &["OP11-034"]).field(P1, &["OP01-004"]).build();
    let (hatchan, usopp) = (uid(&g, P0, ZoneKind::Characters, "OP11-034"), uid(&g, P1, ZoneKind::Characters, "OP01-004"));
    assert!(activatable(&g, hatchan, 0));
    act(&mut g, Action::Activate { card: hatchan, choice: 0 });
    act(&mut g, Action::Pick(usopp));
    assert!(g.cant_rest(usopp));
    end_turn(&mut g);
    assert!(g.cant_rest(usopp), "their turn: still marked");
    end_turn(&mut g);
    assert!(!g.cant_rest(usopp), "gone when their turn ended");

    let mut g = base_for(["OP03-022", BUGGY]).turn(4, P1).hand(P1, &["OP14-033"]).field(P0, &["OP11-034"]).build();
    let hatchan = uid(&g, P0, ZoneKind::Characters, "OP11-034");
    p1_marks(&mut g, &[hatchan]);
    end_turn(&mut g);
    assert!(g.cant_rest(hatchan));
    assert!(!activatable(&g, hatchan, 0), "marked: not listed in the Main Phase");
}

/// "Next turn" and "End Phase" given in the marked card's own turn (D036). OP14-033 Perona is K.O.'d
/// in P1's turn and plays a green Character from the hand: EB02-011 Arlong says "until the end of your
/// opponent's next turn", so P1's Yama-san stays marked through P1's following turn; OP15-029 Kuma says
/// "End Phase" and frees it with this one.
#[test]
fn a_mark_given_in_the_marked_cards_own_turn_lasts_as_the_card_says() {
    for (card, marked_at) in [("EB02-011", [true, true, true, false]), ("OP15-029", [true, false, false, false])] {
        let mut g = base_for(["OP03-022", BUGGY])
            .turn(6, P1)
            .hand(P0, &[card])
            .rested_field(P0, &["OP14-033"])
            .field(P1, &[YAMA])
            .don(P0, 8, 2, 0)
            .build();
        let (perona, yama, me) = (uid(&g, P0, ZoneKind::Characters, "OP14-033"), uid(&g, P1, ZoneKind::Characters, YAMA), leader(&g, P0));
        act(&mut g, Action::Attack(yama));
        act(&mut g, Action::Pick(perona));
        press(&mut g, ButtonKind::NoBlocker);
        press(&mut g, ButtonKind::ResolveAttack);
        finish(&mut g, &[me, yama]);
        let mut seen = Vec::new();
        for turn in 0..4 {
            seen.push(g.cant_rest(yama));
            if turn < 3 {
                end_turn(&mut g);
                finish(&mut g, &[]);
            }
        }
        assert_eq!(seen, marked_at, "{card}, turns 6 to 9");
    }
}

// ---------------------------------------------------------------------------------------------
// effect.BecomeDefenderCharacter

fn pay_don(g: &mut Game) {
    let spot = g
        .decision()
        .options
        .iter()
        .find_map(|a| match *a {
            Action::PickDon(s) => Some(s),
            _ => None,
        })
        .expect("a DON!! to return");
    act(g, Action::PickDon(spot));
}

fn only_picks(g: &Game) -> bool {
    g.decision().options.iter().all(|a| matches!(a, Action::Pick(_)))
}

/// `data/card_text_1.46b.jsonl`, OP14-060 Donquixote Doflamingo: "[On Your Opponent's Attack] [Once
/// Per Turn] DON!! -1: Select your Leader or 1 of your {Donquixote Pirates} type Characters. Change
/// the attack target to the selected card." Once the DON!! is returned the card must be chosen: no
/// Cancel, no Select with nothing chosen (D042). The Block Step goes on for the new target, which is
/// hit if the attacker is strong enough (sim 1529).
#[test]
fn leader_op14_060_redirects_the_attack_and_cannot_decline_after_paying() {
    let mut g = base_for(["OP14-060", BUGGY]).turn(4, P1).field(P0, &["OP01-082", "OP01-004"]).field(P1, &[YAMA]).build();
    let (monet, usopp, me, yama) = (
        uid(&g, P0, ZoneKind::Characters, "OP01-082"),
        uid(&g, P0, ZoneKind::Characters, "OP01-004"),
        leader(&g, P0),
        uid(&g, P1, ZoneKind::Characters, YAMA),
    );
    act(&mut g, Action::Attack(yama));
    act(&mut g, Action::Pick(me));
    assert!(g.effect().is_some(), "the question is asked");
    pay_don(&mut g);
    assert_eq!(picks(&g), [me, monet], "the Leader or a {{Donquixote Pirates}} Character, not Usopp");
    assert!(only_picks(&g), "no Cancel, no Select: {:?}", g.decision().options);
    let ev = act(&mut g, Action::Pick(monet));
    assert!(ev.contains(&Event::DefenderChanged { by: leader(&g, P0), target: monet }));
    assert_eq!(g.defender(), Some(monet));
    assert!(has_button(&g, ButtonKind::NoBlocker), "the Block Step goes on");
    assert_eq!(g.decision().actor, P0);
    press(&mut g, ButtonKind::NoBlocker);
    press(&mut g, ButtonKind::ResolveAttack);
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&monet), "7000 against 3000");
    assert!(ids(&g, P0, ZoneKind::Characters).contains(&usopp));
    assert_eq!(ids(&g, P0, ZoneKind::Life).len(), 2, "the Leader took nothing");
}

/// `data/card_text_1.46b.jsonl`, OP16-080 Marshall D. Teach: "[On Your Opponent's Attack] [Once Per
/// Turn] You may trash 1 card with a [Trigger] from your hand: Change the target of that attack to
/// this Leader or to one of your {Blackbeard Pirates} type Character cards." The question is asked
/// whatever the hand holds, so the attacker learns nothing from a skipped prompt: with no such card it
/// shows Cancel and nothing else.
#[test]
fn leader_op16_080_asks_whatever_the_hand_holds_and_redirects_for_a_trigger_card() {
    for (hand, trigger) in [(&[FILLER][..], false), (&[TRIGGER_CARD, FILLER][..], true)] {
        let mut g = base_for(["OP16-080", BUGGY]).turn(4, P1).hand(P0, hand).field(P0, &["OP09-082", "OP01-004"]).field(P1, &[YAMA]).build();
        let (pizarro, me, yama) = (
            uid(&g, P0, ZoneKind::Characters, "OP09-082"),
            leader(&g, P0),
            uid(&g, P1, ZoneKind::Characters, YAMA),
        );
        act(&mut g, Action::Attack(yama));
        act(&mut g, Action::Pick(me));
        assert!(g.effect().is_some(), "asked: {hand:?}");
        if !trigger {
            assert_eq!(g.decision().options, [button(ButtonKind::Cancel)], "nothing to pick: Cancel only");
            continue;
        }
        let card = uid(&g, P0, ZoneKind::Hand, TRIGGER_CARD);
        assert_eq!(picks(&g), [card], "only the [Trigger] card");
        act(&mut g, Action::Pick(card));
        assert!(ids(&g, P0, ZoneKind::Trash).contains(&card));
        assert_eq!(picks(&g), [me, pizarro], "this Leader or a {{Blackbeard Pirates}} Character");
        assert!(only_picks(&g));
        act(&mut g, Action::Pick(pizarro));
        assert_eq!(g.defender(), Some(pizarro));
    }
}

/// `data/card_text_1.46b.jsonl`, ST37-012 Chaka & Pell: "[On Your Opponent's Attack] [Once Per Turn]
/// You may trash 1 card from your hand: If your Leader has the {Alabasta} type, make this Character
/// the new target of the attack." The card is trashed whatever the Leader is; only an {Alabasta}
/// Leader makes the redirect.
#[test]
fn card_st37_012_redirects_to_itself_only_with_an_alabasta_leader() {
    for (lead, redirected) in [("EB03-001", true), (ROCKS, false)] {
        let mut g = base_for([lead, BUGGY]).turn(4, P1).hand(P0, &[CROCUS]).field(P0, &["ST37-012"]).field(P1, &[YAMA]).build();
        let (chaka, me, yama, card) = (
            uid(&g, P0, ZoneKind::Characters, "ST37-012"),
            leader(&g, P0),
            uid(&g, P1, ZoneKind::Characters, YAMA),
            uid(&g, P0, ZoneKind::Hand, CROCUS),
        );
        act(&mut g, Action::Attack(yama));
        act(&mut g, Action::Pick(me));
        act(&mut g, Action::Pick(card));
        assert!(ids(&g, P0, ZoneKind::Trash).contains(&card), "{lead}: trashed all the same");
        let target = if redirected { chaka } else { me };
        assert_eq!(g.defender(), Some(target), "{lead}");
    }
}

/// `data/card_text_1.46b.jsonl`, EB01-038 Okama Way: "[Counter] DON!! -1: If your Leader's type
/// includes "Baroque Works", select 1 of your Characters. Change the attack target to the selected
/// Character." In the Counter Step. A counter given before stays with the card it was given to (CR
/// 7-1-3-1-1), where the sim moves the total to the new card (D043).
#[test]
fn card_eb01_038_redirects_in_the_counter_step_and_earlier_counters_stay() {
    let mut g = base_for(["OP01-062", BUGGY])
        .turn(4, P1)
        .hand(P0, &["EB01-038", YAMA])
        .field(P0, &["OP01-004"])
        .field(P1, &[YAMA])
        .build();
    let (okama, counter, usopp, me, attacker) = (
        uid(&g, P0, ZoneKind::Hand, "EB01-038"),
        uid(&g, P0, ZoneKind::Hand, YAMA),
        uid(&g, P0, ZoneKind::Characters, "OP01-004"),
        leader(&g, P0),
        uid(&g, P1, ZoneKind::Characters, YAMA),
    );
    act(&mut g, Action::Attack(attacker));
    act(&mut g, Action::Pick(me));
    press(&mut g, ButtonKind::NoBlocker);
    act(&mut g, Action::Pick(counter));
    assert_eq!(g.view(P0).counter_amount, 1000);
    act(&mut g, Action::Pick(okama));
    pay_don(&mut g);
    assert_eq!(picks(&g), [usopp], "one of your Characters");
    assert!(only_picks(&g));
    act(&mut g, Action::Pick(usopp));
    assert_eq!(g.defender(), Some(usopp));
    assert_eq!(g.view(P0).counter_amount, 0, "the total doesn't move");
    assert_eq!(g.power(me), 6000, "the Leader keeps the 1000 it was given");
    assert_eq!(g.power(usopp), 3000);
    assert!(has_button(&g, ButtonKind::ResolveAttack), "still the Counter Step, no new Block Step");
    press(&mut g, ButtonKind::ResolveAttack);
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&usopp), "7000 against 3000");
}

/// With no Character to choose, Okama Way shows Select only: its price was paid and Cancel is gone.
#[test]
fn card_eb01_038_with_no_character_shows_select_only() {
    let mut g = base_for(["OP01-062", BUGGY]).turn(4, P1).hand(P0, &["EB01-038"]).field(P1, &[YAMA]).build();
    let (okama, me, attacker) = (uid(&g, P0, ZoneKind::Hand, "EB01-038"), leader(&g, P0), uid(&g, P1, ZoneKind::Characters, YAMA));
    act(&mut g, Action::Attack(attacker));
    act(&mut g, Action::Pick(me));
    press(&mut g, ButtonKind::NoBlocker);
    act(&mut g, Action::Pick(okama));
    pay_don(&mut g);
    let options = g.decision().options.clone();
    assert!(matches!(options[..], [Action::Button { kind: ButtonKind::SelectFriendlyTargets, .. }]), "{options:?}");
    act(&mut g, options[0]);
    assert_eq!(g.defender(), Some(me));
}

// ---------------------------------------------------------------------------------------------
// ST38-012 Babe: the price of a look into the trash (D025)

/// `data/card_text_1.46b.jsonl`, ST38-012 Mr. 4 (Babe): "[Activate: Main] [Once Per Turn] You may
/// place 2 cards with a type including "Baroque Works" from your trash at the bottom of your deck in
/// any order: This Character gains +2000 power until the end of your opponent's next End Phase." Its
/// condition counts any 2 cards, its price 2 {Baroque Works} ones: with fewer the price can't be paid
/// (CR 8-3-1-3) and the ability isn't offered, where the sim starts it, uses up [Once Per Turn] and
/// ends it at the step that needs them.
#[test]
fn card_st38_012_is_offered_only_with_two_baroque_works_cards_in_the_trash() {
    let cases: [(&[&str], bool); 4] = [
        (&[FILLER, FILLER, FILLER, FILLER, FILLER], false),
        (&["ST38-009", FILLER, FILLER, FILLER], false),
        (&["ST38-009", "ST38-009"], true),
        (&["ST38-009", FILLER, "ST38-009"], true),
    ];
    for (trash, offered) in cases {
        let g = base().field(P0, &["ST38-012"]).trash(P0, trash).build();
        let babe = uid(&g, P0, ZoneKind::Characters, "ST38-012");
        assert_eq!(activatable(&g, babe, 0), offered, "{trash:?}");
    }
    let mut g = base().field(P0, &["ST38-012"]).trash(P0, &["ST38-009", FILLER, "ST38-009"]).build();
    let babe = uid(&g, P0, ZoneKind::Characters, "ST38-012");
    act(&mut g, Action::Activate { card: babe, choice: 0 });
    finish(&mut g, &[]);
    assert_eq!(ids(&g, P0, ZoneKind::Trash).len(), 1, "the two went under the deck");
    assert_eq!(g.power(babe), 8000);
}

/// A redirect changes only the card being attacked, yet it is what the step does: the four cards that
/// make one must be able to earn a place on the tested list, so the step counts as having acted
/// (check 1.3). The same redirect to the card already attacked changes nothing and doesn't.
#[test]
fn a_redirect_counts_as_a_step_that_acted_and_a_redirect_to_the_same_card_does_not() {
    for (pick_other, acted) in [(true, true), (false, false)] {
        let mut g = base_for(["OP14-060", BUGGY]).turn(4, P1).field(P0, &["OP01-082"]).field(P1, &[YAMA]).build();
        let (monet, me, yama) = (uid(&g, P0, ZoneKind::Characters, "OP01-082"), leader(&g, P0), uid(&g, P1, ZoneKind::Characters, YAMA));
        g.set_track_acts(true);
        act(&mut g, Action::Attack(yama));
        act(&mut g, Action::Pick(me));
        pay_don(&mut g);
        act(&mut g, Action::Pick(if pick_other { monet } else { me }));
        let steps: Vec<u8> = g.take_acted().iter().map(|a| a.step).collect();
        assert_eq!(steps.contains(&1), acted, "{steps:?}");
    }
}

// ---------------------------------------------------------------------------------------------
// Round 2

/// OP08-046 Shakuyaku: "... your opponent places 1 card from their hand at the bottom of their deck.
/// Then, rest this Character." Her `YouRemovedCharacter` timing isn't built, so the made-up card
/// `ZZ-046` has her data with [Activate: Main] in its place (`w4_shakuyaku.jsonl`). The rest comes after
/// the effect has begun and nothing asks for it: it is an effect, not a price. Marked, she is still
/// offered, the opponent still places the card, and only the rest is skipped.
#[test]
fn a_then_rest_this_character_is_skipped_on_a_marked_card_and_costs_it_no_ability() {
    let db = optcg_cards::testing::test_db(include_str!("w4_shakuyaku.jsonl"));
    for marked in [false, true] {
        let mut g = Scenario::new(std::sync::Arc::clone(&db), [ROCKS, BUGGY])
            .turn(4, P1)
            .deck(P0, &[FILLER; 9])
            .deck(P1, &[FILLER; 9])
            .life(P0, &[FILLER; 2])
            .life(P1, &[FILLER; 2])
            .don(P0, 10, 0, 0)
            .don(P1, 10, 0, 0)
            .field(P0, &["ZZ-046"])
            .hand(P1, &["OP18-118", FILLER, FILLER, FILLER, FILLER, FILLER])
            .build();
        let shakuyaku = uid(&g, P0, ZoneKind::Characters, "ZZ-046");
        let luffy = uid(&g, P1, ZoneKind::Hand, "OP18-118");
        if marked {
            act(&mut g, Action::Deploy(luffy));
            finish(&mut g, &[shakuyaku]);
        }
        act(&mut g, Action::EndTurn);
        finish(&mut g, &[]);
        assert_eq!(g.cant_rest(shakuyaku), marked);
        assert!(activatable(&g, shakuyaku, 0), "marked: {marked}: her rest is no price");
        act(&mut g, Action::Activate { card: shakuyaku, choice: 0 });
        assert_eq!(g.decision().actor, P1, "marked: {marked}: the opponent places a card");
        let hand = ids(&g, P1, ZoneKind::Hand);
        let placed = picks(&g)[0];
        act(&mut g, Action::Pick(placed));
        assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), hand.len() - 1, "marked: {marked}");
        assert_eq!(g.card(shakuyaku).rested, !marked, "marked: {marked}: the rest is skipped, not paid");
    }
}

/// Of the abilities of 1.46b that rest their card before a step that acts, the data tells the rest
/// that is an effect from a price: only Shakuyaku's (and two cards that carry no text here) has no
/// "use this?", no choice and no required price before the rest, and isn't the first step.
#[test]
fn only_a_few_abilities_rest_their_card_as_an_effect_before_another_step() {
    let db = set_db("1.46b");
    let mut effects = Vec::new();
    for i in 0..db.len() {
        let def = db.def(optcg_cards::CardIdx(u16::try_from(i).expect("few cards")));
        for (ai, a) in def.actions.iter().enumerate() {
            for (si, s) in a.steps.iter().enumerate() {
                let acts_after = (si + 1..a.steps.len()).any(|j| optcg_core::effects::order::step_can_act(a, j));
                if s.effect.rest_self && acts_after && !optcg_core::effects::order::rest_self_is_price(a, si) {
                    effects.push(format!("{} a{ai} s{si}", def.id));
                }
            }
        }
    }
    assert_eq!(effects, ["OP08-046 a0 s2"], "the rest of these is an effect");
}

/// The ruling on the price of a look into the trash (D025, CR 8-3-1-3), for the shape and not for
/// names: an [Activate: Main] whose first step looks into the trash and whose next step, required with
/// full targets and with a way out, sends cards of it to the bottom of the deck can't be paid with
/// fewer cards of the kind than it takes, so it isn't offered. OP10-092 Perona (2 {Thriller Bark
/// Pirates}), OP13-081 Koala, ST19-004 Hina and ST19-005 Garp (1 card, any), ST38-012 Babe (2 {Baroque
/// Works}). With an empty trash the three of 1 card were offered, asked nothing and used up
/// [Once Per Turn].
#[test]
fn the_activate_main_cards_that_place_trash_cards_are_not_offered_short_of_them() {
    let thriller = "OP14-082";
    let cases: [(&str, usize, &str); 5] = [
        ("OP10-092", 2, thriller),
        ("OP13-081", 1, FILLER),
        ("ST19-004", 1, FILLER),
        ("ST19-005", 1, FILLER),
        ("ST38-012", 2, "ST38-009"),
    ];
    for (id, need, kind) in cases {
        for have in 0..=need {
            let mut trash = vec![kind; have];
            if kind != FILLER {
                trash.extend([FILLER; 5]);
            }
            let g = base().field(P0, &[id]).trash(P0, &trash).build();
            let card = uid(&g, P0, ZoneKind::Characters, id);
            let choice = optcg_cards::testing::set_db("1.46b").def(g.card(card).card).actions.iter().position(|a| a.proc.activate_main).expect("an Activate: Main") as u8;
            assert_eq!(activatable(&g, card, choice), have >= need, "{id} with {have} of {need}");
        }
    }
}
