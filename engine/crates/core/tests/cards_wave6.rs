//! Wave 6 pieces, each tested with a real card's own words. Sim lines are 1.46b
//! `GameplayLogicScript.cs`. A line that starts `data/card_text_1.46b.jsonl` quotes the card. A test
//! that names a check (`1.9`) means `reports/wave6-check.md`.

use optcg_cards::testing::set_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::DonSpot;
use optcg_core::events::Event;
use optcg_core::keywords::{has_blocker, has_double_attack};
use optcg_core::knowledge::Knowledge;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const ROCKS: &str = "OP17-039";
const BUGGY: &str = "OP09-042";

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


/// Attacks the opposing Leader with `attacker` and goes as far as the Block Step.
fn attack_up_to_block(g: &mut Game, attacker: Uid) {
    let them = leader(g, g.card(attacker).owner.other());
    act(g, Action::Attack(attacker));
    act(g, Action::Pick(them));
}


fn give(g: &mut Game, card: Uid) {
    act(g, Action::AttachDon(card));
}

fn power_of(g: &Game, id: &str, seat: Seat) -> i32 {
    g.power(uid(g, seat, ZoneKind::Characters, id))
}

// ---------------------------------------------------------------------------------------------
// proc.SelfAttachedDon

/// `data/card_text_1.46b.jsonl`, OP13-112 Vegapunk: "If you have a total of 2 or more given DON!!
/// cards, this Character gains [Blocker]." The count is over the owner's Leader and every Character,
/// whichever card holds the DON!! (sim `CountOfAttachedDon` 19375, read live at 3630).
#[test]
fn card_op13_112_gains_blocker_with_two_given_don_in_all() {
    for (to_self, to_leader, blocker) in [(0, 0, false), (1, 0, false), (1, 1, true), (0, 2, true), (2, 0, true)] {
        let mut g = base().field(P0, &["OP13-112"]).build();
        let (vega, lead) = (uid(&g, P0, ZoneKind::Characters, "OP13-112"), leader(&g, P0));
        (0..to_self).for_each(|_| give(&mut g, vega));
        (0..to_leader).for_each(|_| give(&mut g, lead));
        assert_eq!(has_blocker(&g, vega), blocker, "{to_self} on it and {to_leader} on the Leader");
    }
}

/// OP13-112 again: DON!! given to the owner's other Character count, the opponent's don't.
#[test]
fn given_don_of_the_opponent_do_not_count_for_the_count() {
    let mut g = base().field(P0, &["OP13-112", FILLER]).field(P1, &[FILLER]).build();
    let (vega, other) = (uid(&g, P0, ZoneKind::Characters, "OP13-112"), uid(&g, P0, ZoneKind::Characters, FILLER));
    give(&mut g, vega);
    assert!(!has_blocker(&g, vega));
    give(&mut g, other);
    assert!(has_blocker(&g, vega), "one on Vegapunk and one on another Character of theirs");
}

/// `data/card_text_1.46b.jsonl`, ST31-003 Brook: "[Opponent's Turn] If you have a total of 3 or more
/// given DON!! cards, this Character gains [Blocker] and +3000 power." Two passives carry the same
/// count (sim 3630). Given DON!! stay through the opponent's turn, where they give no power.
#[test]
fn card_st31_003_gains_blocker_and_power_in_the_opponents_turn_with_three_given_don() {
    for (given, on) in [(2, false), (3, true)] {
        let mut g = base().field(P0, &["ST31-003"]).build();
        let (brook, lead) = (uid(&g, P0, ZoneKind::Characters, "ST31-003"), leader(&g, P0));
        give(&mut g, brook);
        (1..given).for_each(|_| give(&mut g, lead));
        assert!(!has_blocker(&g, brook), "{given} given, in its own turn: it is an [Opponent's Turn] passive");
        end_turn(&mut g);
        assert_eq!(g.turn_player(), P1);
        assert_eq!(has_blocker(&g, brook), on, "{given} given, in the opponent's turn");
        assert_eq!(g.power(brook), if on { 6000 } else { 3000 }, "{given} given: +3000, and no power from the DON!!");
    }
}

/// `data/card_text_1.46b.jsonl`, OP12-024 Gyukimaru: "[When Attacking] If you have a total of 3 or more
/// given DON!! cards, rest up to 1 of your opponent's Characters with a base cost of 6 or less." The
/// Leader's DON!! count (sim `CountOfAttachedDon` 19375).
#[test]
fn card_op12_024_rests_a_character_when_attacking_with_three_given_don() {
    for (on_leader, asked) in [(1, false), (2, true)] {
        let mut g = base().field(P0, &["OP12-024"]).field(P1, &[FILLER]).build();
        let (gyu, lead, victim) =
            (uid(&g, P0, ZoneKind::Characters, "OP12-024"), leader(&g, P0), uid(&g, P1, ZoneKind::Characters, FILLER));
        give(&mut g, gyu);
        (0..on_leader).for_each(|_| give(&mut g, lead));
        attack_up_to_block(&mut g, gyu);
        assert_eq!(picks(&g).contains(&victim), asked, "{} given in all", on_leader + 1);
    }
}

/// `data/card_text_1.46b.jsonl`, OP13-061 Inuarashi: "[On Play] If you have any DON!! cards given,
/// add up to 1 DON!! card from your DON!! deck and rest it. Then, K.O. up to 1 of your opponent's
/// Characters with a cost of 1 or less." The condition is the proc's: at 0 given nothing at all
/// happens, the K.O. after the "Then" included (CR 4-10-1).
#[test]
fn card_op13_061_does_nothing_at_all_with_no_given_don() {
    for given in [0, 1] {
        let mut g = base().hand(P0, &["OP13-061"]).field(P0, &[FILLER]).field(P1, &["OP03-101"]).don(P0, 8, 0, 2).build();
        if given > 0 {
            let first = uid(&g, P0, ZoneKind::Characters, FILLER);
            give(&mut g, first);
        }
        let cost_one = uid(&g, P1, ZoneKind::Characters, "OP03-101");
        play(&mut g, "OP13-061");
        assert_eq!(has_button(&g, ButtonKind::V3Choice), given > 0, "{given} given: the \"up to 1\" DON!! is asked or not");
        if given > 0 {
            act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: 1 });
            assert_eq!(g.don(P0).deck, 1, "the extra DON!! came from the deck");
        }
        assert_eq!(picks(&g).contains(&cost_one), given > 0, "{given} given: the K.O. after the \"Then\" is asked or not");
    }
}

/// `data/card_text_1.46b.jsonl`, OP13-072 Buggy: "[On Play] If your Leader's type includes "Roger
/// Pirates" and you have any DON!! cards given, add up to 1 DON!! card from your DON!! deck and rest
/// it." Both conditions are needed.
#[test]
fn card_op13_072_needs_the_leader_type_and_a_given_don() {
    for (leader_id, given, added) in [("OP13-003", true, true), ("OP13-003", false, false), (ROCKS, true, false)] {
        let mut g = base_for([leader_id, BUGGY]).hand(P0, &["OP13-072"]).field(P0, &[FILLER]).don(P0, 8, 0, 2).build();
        if given {
            let first = uid(&g, P0, ZoneKind::Characters, FILLER);
            give(&mut g, first);
        }
        play(&mut g, "OP13-072");
        assert_eq!(has_button(&g, ButtonKind::V3Choice), added, "{leader_id}, given {given}: the \"up to 1\" is asked");
        if added {
            act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: 1 });
        }
        assert_eq!(g.don(P0).deck, if added { 1 } else { 2 }, "{leader_id}, given {given}");
    }
}

/// `data/card_text_1.46b.jsonl`, OP12-015 Monkey.D.Luffy: "If you have a total of 2 or more given
/// DON!! cards, this Character gains +2000 power."
#[test]
fn card_op12_015_gains_power_with_two_given_don() {
    let mut g = base().field(P0, &["OP12-015"]).build();
    let (luffy, lead) = (uid(&g, P0, ZoneKind::Characters, "OP12-015"), leader(&g, P0));
    let printed = g.power(luffy);
    give(&mut g, lead);
    assert_eq!(g.power(luffy), printed, "one given");
    give(&mut g, lead);
    assert_eq!(g.power(luffy), printed + 2000, "two given, both on the Leader");
}

// ---------------------------------------------------------------------------------------------
// proc.NameInYourDeploy

const SARFUNKEL: &str = "EB02-014";
const PORUSHUUMI: &str = "OP07-012";

/// `data/card_text_1.46b.jsonl`, EB02-012 Gaimon: "If you have a [Sarfunkel], this Character gains
/// [Blocker]." Another card with the name counts at any power, below 0 too (CR 1-3-6-1). In the sim a named
/// Character at negative power does not count (13459): the engine follows the rules, entry D053 in
/// `differences.md`.
#[test]
fn card_eb02_012_gains_blocker_with_a_sarfunkel_at_any_power() {
    let g = base().field(P0, &["EB02-012"]).build();
    assert!(!has_blocker(&g, uid(&g, P0, ZoneKind::Characters, "EB02-012")), "no Sarfunkel");
    let mut g = base().field(P0, &["EB02-012", SARFUNKEL]).hand(P1, &[PORUSHUUMI]).build();
    let gaimon = uid(&g, P0, ZoneKind::Characters, "EB02-012");
    assert_eq!(power_of(&g, SARFUNKEL, P0), 0, "printed power 0");
    assert!(has_blocker(&g, gaimon), "Sarfunkel at power 0 counts");
    end_turn(&mut g);
    let porushuumi = uid(&g, P1, ZoneKind::Hand, PORUSHUUMI);
    act(&mut g, Action::Deploy(porushuumi));
    let sarfunkel = uid(&g, P0, ZoneKind::Characters, SARFUNKEL);
    act(&mut g, Action::Pick(sarfunkel));
    assert_eq!(power_of(&g, SARFUNKEL, P0), -1000);
    assert!(has_blocker(&g, gaimon), "at -1000 it still counts (CR 1-3-6-1), where the sim's doesn't");
}

/// `data/card_text_1.46b.jsonl`, EB02-033 Klabautermann: "If you have [Merry Go] on your field, this
/// Character gains [Blocker]." The data names "Going Merry" and the check reads the Characters and the
/// Stage (sim `CharacterNameIsInDeploy` 13438).
#[test]
fn card_eb02_033_counts_a_stage_with_the_name() {
    for (stage, blocker) in [(false, false), (true, true)] {
        let g = base().field(P0, if stage { &["EB02-033", "EB02-041"][..] } else { &["EB02-033"] }).build();
        assert_eq!(has_blocker(&g, uid(&g, P0, ZoneKind::Characters, "EB02-033")), blocker);
    }
}

/// `data/card_text_1.46b.jsonl`, OP08-004 Kuromarimo: "[On Play] If you have [Chess], K.O. up to 1 of
/// your opponent's Characters with 3000 power or less." Names are exact: [Chessmarimo] is not [Chess].
#[test]
fn card_op08_004_needs_a_card_named_chess() {
    for (other, asked) in [(None, false), (Some("OP08-006"), false), (Some("OP08-005"), true)] {
        let mut g = base().hand(P0, &["OP08-004"]).field(P0, &other.map_or(vec![], |id| vec![id])).field(P1, &["OP03-101"]).build();
        let victim = uid(&g, P1, ZoneKind::Characters, "OP03-101");
        play(&mut g, "OP08-004");
        assert_eq!(picks(&g).contains(&victim), asked, "{other:?}");
    }
}

/// `data/card_text_1.46b.jsonl`, OP11-109 Pappag: "[On Play] If you have [Camie], draw 2 cards and
/// trash 2 cards from your hand." And OP07-030 Pappag: "If you have a [Camie] Character, this
/// Character gains [Blocker]."
#[test]
fn both_pappags_need_a_camie() {
    for (camie, drew) in [(false, false), (true, true)] {
        let mut g = base().hand(P0, &["OP11-109"]).field(P0, if camie { &["OP03-101"][..] } else { &[] }).build();
        play(&mut g, "OP11-109");
        assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), if drew { 2 } else { 0 }, "camie {camie}");
        let g = base().field(P0, if camie { &["OP07-030", "OP03-101"][..] } else { &["OP07-030"] }).build();
        assert_eq!(has_blocker(&g, uid(&g, P0, ZoneKind::Characters, "OP07-030")), camie);
    }
}

/// OP15-050 Bobby Funk: "If you have [Kelly Funk], this Character gains +3000 power." Read live.
#[test]
fn card_op15_050_gains_power_with_a_kelly_funk() {
    let g = base().field(P0, &["OP15-050"]).build();
    assert_eq!(power_of(&g, "OP15-050", P0), 3000);
    let g = base().field(P0, &["OP15-050", "OP15-043"]).build();
    assert_eq!(power_of(&g, "OP15-050", P0), 6000);
}

/// P-128 Portgas D. Ace (no printed text in the data; the data's [On Play] needs [Sabo] or [Monkey D.
/// Luffy] on the field, then gives -3000 power): either name is enough, neither is not. A Leader of
/// that name doesn't count in the sim (check 1.13): less than the words, a note for Zach's list.
#[test]
fn card_p_128_needs_sabo_or_monkey_d_luffy() {
    for (others, asked) in [(vec![], false), (vec!["EB02-002"], true), (vec!["OP01-024"], true), (vec!["EB02-002", "OP01-024"], true)] {
        let mut g = base().hand(P0, &["P-128"]).field(P0, &others).field(P1, &["OP03-101"]).build();
        let victim = uid(&g, P1, ZoneKind::Characters, "OP03-101");
        play(&mut g, "P-128");
        assert_eq!(picks(&g).contains(&victim), asked, "{others:?}");
    }
    let mut g = base_for(["OP05-001", BUGGY]).hand(P0, &["P-128"]).field(P1, &["OP03-101"]).build();
    let victim = uid(&g, P1, ZoneKind::Characters, "OP03-101");
    play(&mut g, "P-128");
    assert!(!picks(&g).contains(&victim), "a Leader named Sabo is not on the field for this check");
}

/// `data/card_text_1.46b.jsonl`, OP18-081 Oars: "If you have a [Gecko Moria] Character, this
/// Character gains [Double Attack] and [Blocker]." Both settings of the passive come and go
/// together.
#[test]
fn card_op18_081_has_both_keywords_only_with_a_gecko_moria() {
    for (moria, on) in [(false, false), (true, true)] {
        let g = base().field(P0, if moria { &["OP18-081", "OP01-068"][..] } else { &["OP18-081"] }).build();
        let oars = uid(&g, P0, ZoneKind::Characters, "OP18-081");
        assert_eq!(has_blocker(&g, oars), on, "[Blocker], Moria {moria}");
        assert_eq!(has_double_attack(&g, oars), on, "[Double Attack], Moria {moria}");
    }
}

// ---------------------------------------------------------------------------------------------
// effect.DoubleAttack

const LIFE_A: &str = "OP02-061";
const LIFE_B: &str = "OP02-062";
const LIFE_C: &str = "OP02-063";
const TRIGGER_CARD: &str = "EB01-035";

fn life_ids(g: &Game, seat: Seat) -> Vec<Uid> {
    ids(g, seat, ZoneKind::Life)
}

fn attack_leader(g: &mut Game, attacker: Uid) {
    let them = leader(g, g.card(attacker).owner.other());
    act(g, Action::Attack(attacker));
    act(g, Action::Pick(them));
    press(g, ButtonKind::NoBlocker);
    press(g, ButtonKind::ResolveAttack);
}

/// `data/card_text_1.46b.jsonl`, OP18-106 Doberman: "[Double Attack] (This card deals 2 damage.)" The
/// second damage is dealt while there is Life to take it (sim `TriggerEnd_DoubleAttack` 28049, Life
/// above 0 only): 3 Life leaves 1; 2 leaves 0 and no loss; 1 takes one card, the second is dropped,
/// and the Leader stands at 0; the next damage wins. With no Life at all the first damage wins.
#[test]
fn card_op18_106_deals_two_damages_while_there_is_life_to_take() {
    for (life, left) in [(3usize, 1usize), (2, 0), (1, 0)] {
        let mut g = base().field(P0, &["OP18-106"]).life(P1, &vec![LIFE_A; life]).build();
        let doberman = uid(&g, P0, ZoneKind::Characters, "OP18-106");
        attack_leader(&mut g, doberman);
        assert_eq!(life_ids(&g, P1).len(), left, "Life {life}");
        assert!(g.outcome().is_none(), "Life {life}: at 0 Life the Leader has not lost yet");
        assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), life.min(2), "Life {life}: the cards hit went to the hand");
    }
    let mut g = base().field(P0, &["OP18-106"]).life(P1, &[]).build();
    let doberman = uid(&g, P0, ZoneKind::Characters, "OP18-106");
    attack_leader(&mut g, doberman);
    assert_eq!(g.outcome().and_then(|o| o.winner), Some(P0), "a hit with no Life left wins");
}

/// Doberman at Life 2 whose first Life card has a [Trigger] (EB01-035): the first damage waits for the
/// answer, then the second damage comes whether the [Trigger] was used or not (CR 7-1-4-1-1-3).
#[test]
fn the_second_damage_follows_a_trigger_question_of_the_first() {
    let mut g = base().field(P0, &["OP18-106"]).life(P1, &[TRIGGER_CARD, LIFE_A]).build();
    let (doberman, first, second) = (uid(&g, P0, ZoneKind::Characters, "OP18-106"), life_ids(&g, P1)[0], life_ids(&g, P1)[1]);
    attack_leader(&mut g, doberman);
    assert!(has_button(&g, ButtonKind::Trigger), "the first card's [Trigger] is offered");
    press(&mut g, ButtonKind::NoTrigger);
    assert!(ids(&g, P1, ZoneKind::Hand).contains(&first) && ids(&g, P1, ZoneKind::Hand).contains(&second));
    assert!(life_ids(&g, P1).is_empty() && g.outcome().is_none());
}

/// `data/card_text_1.46b.jsonl`, OP10-094 Ryuma: "[DON!! x1] This Character gains [Double Attack]." And
/// P-003 Kid: "[DON!! x2] This Character gains [Double Attack]." The DON!! count is the card's own.
#[test]
fn the_don_ranks_of_ryuma_and_kid_decide_one_damage_or_two() {
    for (id, don, taken) in [("OP10-094", 0u8, 1usize), ("OP10-094", 1, 2), ("P-003", 1, 1), ("P-003", 2, 2)] {
        let mut g = base().field(P0, &[id]).life(P1, &[LIFE_A, LIFE_B, LIFE_C]).build();
        let hitter = uid(&g, P0, ZoneKind::Characters, id);
        (0..don).for_each(|_| give(&mut g, hitter));
        assert_eq!(has_double_attack(&g, hitter), taken == 2, "{id} with {don} DON!!");
        attack_leader(&mut g, hitter);
        assert_eq!(life_ids(&g, P1).len(), 3 - taken, "{id} with {don} DON!!");
    }
}

/// OP06-022 Yamato (Leader): "[Double Attack] (This card deals 2 damage.)": a Leader hits twice too. And
/// against a Character it does nothing more than one battle.
#[test]
fn leader_op06_022_hits_a_leader_twice_and_a_character_once() {
    let mut g = base_for(["OP06-022", BUGGY]).life(P1, &[LIFE_A, LIFE_B, LIFE_C]).build();
    let yamato = leader(&g, P0);
    assert!(has_double_attack(&g, yamato));
    attack_leader(&mut g, yamato);
    assert_eq!(life_ids(&g, P1).len(), 1);
    let mut g = base_for(["OP06-022", BUGGY]).turn(3, P0).field(P0, &["OP18-106"]).rested_field(P1, &[FILLER]).build();
    let (doberman, victim) = (uid(&g, P0, ZoneKind::Characters, "OP18-106"), uid(&g, P1, ZoneKind::Characters, FILLER));
    act(&mut g, Action::Attack(doberman));
    act(&mut g, Action::Pick(victim));
    press(&mut g, ButtonKind::NoBlocker);
    press(&mut g, ButtonKind::ResolveAttack);
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&victim), "K.O.'d once");
    assert_eq!(life_ids(&g, P1).len(), 2, "no damage to the Life cards");
}

/// EB04-023 Chaka & Pell: "[Double Attack] ... [On Play] You may give your active Leader -5000 power
/// during this turn: Draw 2 cards." The data repeats `DoubleAttack` in the [On Play] steps (check 1.15):
/// there it does nothing; the passive is what counts.
#[test]
fn card_eb04_023_has_double_attack_from_its_passive_only() {
    let g = base().field(P0, &["EB04-023"]).build();
    assert!(has_double_attack(&g, uid(&g, P0, ZoneKind::Characters, "EB04-023")));
    let mut g = base().hand(P0, &["EB04-023"]).build();
    play(&mut g, "EB04-023");
    let chaka = uid(&g, P0, ZoneKind::Characters, "EB04-023");
    assert!(has_double_attack(&g, chaka), "its passive");
    let lead = leader(&g, P0);
    assert_eq!(g.power(lead), 5000, "the [On Play]'s steps change no power before an answer");
}

/// Proof (check 1.11): a [Double Attack] counts as used when its second damage is dealt, not while it
/// merely stands in force. Doberman on the field alone: nothing. Two damages: the ability counts. One
/// damage at Life 1: the second is dropped, so nothing.
#[test]
fn a_double_attack_counts_as_used_when_its_second_damage_is_dealt() {
    for (life, counted) in [(3usize, true), (2, true), (1, false)] {
        let mut g = base().field(P0, &["OP18-106"]).life(P1, &vec![LIFE_A; life]).build();
        g.set_track_acts(true);
        assert!(g.take_acted().is_empty(), "in force, not used");
        let doberman = uid(&g, P0, ZoneKind::Characters, "OP18-106");
        attack_leader(&mut g, doberman);
        let acted = g.take_acted();
        assert_eq!(acted.iter().any(|a| a.action == 0 && a.step == 0), counted, "Life {life}: {acted:?}");
    }
}

// ---------------------------------------------------------------------------------------------
// details.CategoryInPlayRequired and CategoryInPlayCount

/// P1's Character attacks P0's Leader, and the Counter Step waits for P0.
fn to_counter(s: Scenario) -> Game {
    let mut g = s.turn(4, P1).field(P1, &[FILLER]).build();
    let attacker = ids(&g, P1, ZoneKind::Characters)[0];
    let target = leader(&g, P0);
    act(&mut g, Action::Attack(attacker));
    act(&mut g, Action::Pick(target));
    press(&mut g, ButtonKind::NoBlocker);
    assert_eq!(g.phase(), optcg_core::Phase::Counter);
    g
}

/// `data/card_text_1.46b.jsonl`, OP07-050 Boa Sandersonia: "[On Play] If you have 2 or more {Amazon Lily}
/// or {Kuja Pirates} type Characters on your field, return up to 1 of your opponent's Characters with a
/// cost of 3 or less to the owner's hand." The count includes the card itself (sim
/// `NumCategoryCharactersInPlay` 27905); a card with either type counts once.
#[test]
fn card_op07_050_needs_two_amazon_lily_or_kuja_pirates_characters_counting_itself() {
    for (others, asked) in [(vec![], false), (vec!["OP01-078"], true), (vec!["OP08-048"], true), (vec![FILLER], false)] {
        let mut g = base().hand(P0, &["OP07-050"]).field(P0, &others).field(P1, &["OP03-101"]).build();
        let victim = uid(&g, P1, ZoneKind::Characters, "OP03-101");
        play(&mut g, "OP07-050");
        assert_eq!(picks(&g).contains(&victim), asked, "{others:?}");
    }
}

/// `data/card_text_1.46b.jsonl`, OP16-076 The Three Admirals!!: "[Counter] If you have an {Admiral} type
/// Character, up to 1 of your Leader or Character cards gains +4000 power during this battle." The step is
/// `Required`: with no Admiral the Event is spent (trashed, DON!! rested) and nothing is asked. OP16-063
/// Kuzan is an {Admiral}.
#[test]
fn card_op16_076_counters_only_with_an_admiral() {
    for (admiral, asked) in [(false, false), (true, true)] {
        let mut g = to_counter(base().hand(P0, &["OP16-076"]).field(P0, if admiral { &["OP16-063"][..] } else { &[FILLER] }));
        let event = uid(&g, P0, ZoneKind::Hand, "OP16-076");
        act(&mut g, Action::Pick(event));
        assert!(ids(&g, P0, ZoneKind::Trash).contains(&event), "the Event is spent, Admiral {admiral}");
        assert_eq!(picks(&g).contains(&leader(&g, P0)), asked, "Admiral {admiral}");
        assert_eq!(g.don(P0).rested, 1, "its cost is paid either way");
    }
}

/// `data/card_text_1.46b.jsonl`, P-081 Dracule Mihawk: "[Activate: Main] You may return this Character to
/// the owner's hand: If you have 3 or more blue {Cross Guild} type Characters, play up to 1 {Cross Guild}
/// type Character card with a cost of 5 from your hand." The count is read after the price, so Mihawk
/// himself no longer counts: three others are needed.
#[test]
fn card_p_081_needs_three_cross_guild_characters_after_returning_himself() {
    for (others, plays) in [(2usize, false), (3, true)] {
        let cross = ["OP09-055", "OP12-049", "OP12-055"];
        let mut g = base().field(P0, &[&["P-081"][..], &cross[..others]].concat()).hand(P0, &["OP09-055"]).build();
        let mihawk = uid(&g, P0, ZoneKind::Characters, "P-081");
        act(&mut g, Action::Activate { card: mihawk, choice: 0 });
        if g.decision().options.iter().any(|a| matches!(a, Action::Button { kind: ButtonKind::V3Choice, .. })) {
            press_offered(&mut g, ButtonKind::V3Choice);
        }
        assert!(ids(&g, P0, ZoneKind::Hand).contains(&mihawk), "returned himself either way, with {others} others");
        assert_eq!(!picks(&g).is_empty(), plays, "with {others} others");
    }
}

/// `data/card_text_1.46b.jsonl`, OP08-021 Carrot (Leader): "[Activate: Main] [Once Per Turn] If you have a
/// {Minks} type Character, rest up to 1 of your opponent's Characters with a cost of 5 or less." Her one
/// step isn't `Required`, so the sim would offer her with no {Minks} Character and do nothing, with
/// [Once Per Turn] unspent, for ever (check 1.10). An ability none of whose steps can run isn't offered.
#[test]
fn leader_op08_021_is_offered_only_with_a_minks_character() {
    for (minks, offered) in [(false, false), (true, true)] {
        let g = base_for(["OP08-021", BUGGY]).field(P0, &[if minks { "OP01-009" } else { FILLER }]).field(P1, &[FILLER]).build();
        assert_eq!(activatable(&g, leader(&g, P0), 0), offered, "Minks {minks}");
    }
}

/// `data/card_text_1.46b.jsonl`, OP07-059 Foxy (Leader): "[When Attacking] DON!! -3: If you have 3 or more
/// {Foxy Pirates} type Characters, select up to 1 each of your opponent's rested Leader and Character
/// cards. The selected cards will not become active in your opponent's next Refresh Phase." The price is
/// paid whatever the count; with 2 the rest does nothing.
#[test]
fn leader_op07_059_freezes_only_with_three_foxy_pirates() {
    for (foxies, asked) in [(2usize, false), (3, true)] {
        let mut g = base_for(["OP07-059", BUGGY])
            .field(P0, &vec!["EB02-034"; foxies])
            .rested_field(P1, &[FILLER])
            .rest_leader(P1)
            .build();
        let foxy = leader(&g, P0);
        attack_up_to_block(&mut g, foxy);
        press(&mut g, ButtonKind::UseV3OnPlay);
        for _ in 0..3 {
            let spot = g.decision().options.iter().find_map(|a| match *a {
                Action::PickDon(s) => Some(s),
                _ => None,
            });
            act(&mut g, Action::PickDon(spot.expect("a DON!! is offered for the price")));
        }
        assert_eq!(g.don(P0).deck, 3, "the DON!! -3 is paid with {foxies} Foxy Pirates");
        let theirs = [leader(&g, P1), uid(&g, P1, ZoneKind::Characters, FILLER)];
        assert_eq!(picks(&g).iter().any(|p| theirs.contains(p)), asked, "{foxies} Foxy Pirates: the freeze is asked or not");
    }
}

// ---------------------------------------------------------------------------------------------
// details.FieldIsOnlyCategory

fn don_picks(g: &Game) -> Vec<DonSpot> {
    g.decision()
        .options
        .iter()
        .filter_map(|a| match *a {
            Action::PickDon(s) => Some(s),
            _ => None,
        })
        .collect()
}

/// `data/card_text_1.46b.jsonl`, OP13-095 Saint Rosward: "[On Play] You may trash 1 card from your hand: If
/// you only have {Celestial Dragons} type Characters, K.O. up to 2 of your opponent's Characters with a base
/// cost of 3 or less." The price is paid before the condition is read; he is a {Celestial Dragons} himself.
/// With any other Character beside him the card is trashed and nothing is K.O.'d.
#[test]
fn card_op13_095_needs_only_celestial_dragons_after_the_price_is_paid() {
    for (others, ko) in [(vec![], true), (vec!["OP05-084"], true), (vec![FILLER], false)] {
        let mut g = base().hand(P0, &["OP13-095", FILLER]).field(P0, &others).field(P1, &["OP03-101"]).build();
        let victim = uid(&g, P1, ZoneKind::Characters, "OP03-101");
        play(&mut g, "OP13-095");
        let card = picks(&g)[0];
        act(&mut g, Action::Pick(card));
        assert!(ids(&g, P0, ZoneKind::Trash).contains(&card), "the price is paid with {others:?}");
        assert_eq!(picks(&g).contains(&victim), ko, "{others:?}");
    }
}

/// `data/card_text_1.46b.jsonl`, ST37-017 I'm Gonna Defeat You!!!: "[Main] If you only have {Alabasta} type
/// Characters, trash up to 1 of your opponent's Characters with 10000 base power or less." With no Characters
/// the condition is false (Q&A `qa/OP17.txt` 346-349); with an off-type one it is false and the Event is spent.
#[test]
fn card_st37_017_needs_a_field_of_only_alabasta_characters() {
    for (field, asked) in [(vec![], false), (vec!["OP04-002"], true), (vec!["OP04-002", FILLER], false)] {
        let mut g = base().hand(P0, &["ST37-017"]).field(P0, &field).field(P1, &["OP03-101"]).build();
        let (event, victim) = (uid(&g, P0, ZoneKind::Hand, "ST37-017"), uid(&g, P1, ZoneKind::Characters, "OP03-101"));
        act(&mut g, Action::Activate { card: event, choice: 0 });
        assert!(ids(&g, P0, ZoneKind::Trash).contains(&event), "spent {field:?}");
        assert_eq!(picks(&g).contains(&victim), asked, "{field:?}");
    }
}

/// `data/card_text_1.46b.jsonl`, OP11-043 Vinsmoke Ichiji: "[On Your Opponent's Attack] [Once Per Turn] This
/// effect can be activated when you only have Characters with a type including "GERMA"." EB03-038 reads two
/// type numbers (94 and 109): either one is enough. Read at the first step, a `Required` one: no question and
/// no [Once Per Turn] spent when it is false.
#[test]
fn card_op11_043_is_asked_only_while_every_character_is_germa() {
    for (others, asked) in [(vec![], true), (vec!["OP11-045"], true), (vec![FILLER], false)] {
        let mut g = base().turn(4, P1).field(P0, &[&["OP11-043"][..], &others[..]].concat()).field(P1, &[FILLER]).build();
        let ichiji = uid(&g, P0, ZoneKind::Characters, "OP11-043");
        let attacker = uid(&g, P1, ZoneKind::Characters, FILLER);
        let target = leader(&g, P0);
        act(&mut g, Action::Attack(attacker));
        act(&mut g, Action::Pick(target));
        assert_eq!(g.decision().actor == P0 && has_button(&g, ButtonKind::UseV3OnPlay), asked, "{others:?}");
        assert_eq!(g.card(ichiji).used & 0b10, 0, "[Once Per Turn] is not spent when the effect isn't asked");
    }
}

/// `data/card_text_1.46b.jsonl`, EB02-010 Monkey.D.Luffy (Leader): "[Activate: Main] [Once Per Turn] DON!! -2:
/// If the only Characters on your field are {Straw Hat Crew} type Characters, set up to 2 of your DON!! cards as
/// active. Then, this Leader gains +1000 power until the end of your opponent's next turn." No Characters at
/// all, or one of another type: the DON!! is returned and nothing else happens.
#[test]
fn leader_eb02_010_sets_don_active_only_with_straw_hat_crew_characters_alone() {
    for (field, asked) in [(vec![], false), (vec!["OP01-004"], true), (vec!["OP01-004", FILLER], false)] {
        let mut g = base_for(["EB02-010", BUGGY]).field(P0, &field).don(P0, 4, 4, 2).build();
        let lead = leader(&g, P0);
        let before = g.power(lead);
        act(&mut g, Action::Activate { card: lead, choice: 0 });
        for _ in 0..2 {
            let spot = don_picks(&g)[0];
            act(&mut g, Action::PickDon(spot));
        }
        assert_eq!(g.don(P0).deck, 4, "DON!! -2 is paid whatever the field is: {field:?}");
        assert_eq!(!don_picks(&g).is_empty(), asked, "{field:?}");
        if asked {
            let spot = don_picks(&g)[0];
            act(&mut g, Action::PickDon(spot));
        }
        let _ = before;
    }
}

// ---------------------------------------------------------------------------------------------
// details.LeaderColorCountOrMore

/// `data/card_text_1.46b.jsonl`, EB02-026 Nefeltari Vivi: "[On Play] If your Leader is multicolored and you
/// have 5 or less cards in your hand, draw 2 cards." Both conditions are on one step and either alone fails.
/// OP13-003 is a two-colour Leader, `ROCKS` has one.
#[test]
fn card_eb02_026_draws_only_with_a_multicolored_leader_and_a_small_hand() {
    for (leader_id, hand, draws) in [("OP13-003", 3usize, true), ("OP13-003", 6, false), (ROCKS, 3, false)] {
        let mut g = base_for([leader_id, BUGGY]).hand(P0, &[&["EB02-026"][..], &vec![FILLER; hand]].concat()).build();
        play(&mut g, "EB02-026");
        assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), hand + if draws { 2 } else { 0 }, "{leader_id}, {hand} cards");
    }
}

/// `data/card_text_1.46b.jsonl`, OP12-060 Boeuf Burst: "[Main] If your Leader is multicolored, choose one: ..."
/// The first step is `Required`: with a one-colour Leader the Event is spent and nothing is chosen.
#[test]
fn card_op12_060_is_spent_for_nothing_with_a_one_colour_leader() {
    for (leader_id, asked) in [("OP13-003", true), (ROCKS, false)] {
        let mut g = base_for([leader_id, BUGGY]).hand(P0, &["OP12-060", FILLER]).field(P1, &[FILLER]).build();
        let event = uid(&g, P0, ZoneKind::Hand, "OP12-060");
        act(&mut g, Action::Activate { card: event, choice: 0 });
        assert!(ids(&g, P0, ZoneKind::Trash).contains(&event), "spent {leader_id}");
        assert_eq!(has_button(&g, ButtonKind::V3Choice), asked, "{leader_id}");
    }
}

/// `data/card_text_1.46b.jsonl`, OP13-104 Kouzuki Hiyori: "[Blocker] [On K.O.] You may trash 1 card from your
/// hand: If your Leader is multicolored, add up to 1 card from the top of your deck to the top of your Life
/// cards." The hand card is paid before the Leader is read: a mono-colour Leader trashes it for nothing.
#[test]
fn card_op13_104_pays_its_hand_card_before_the_leader_colours_are_read() {
    for (leader_id, gains) in [("OP13-003", true), (ROCKS, false)] {
        let mut g = base_for([leader_id, BUGGY]).turn(4, P1).rested_field(P0, &["OP13-104"]).field(P1, &["OP05-119"]).hand(P0, &[FILLER]).build();
        let (hiyori, attacker) = (uid(&g, P0, ZoneKind::Characters, "OP13-104"), uid(&g, P1, ZoneKind::Characters, "OP05-119"));
        act(&mut g, Action::Attack(attacker));
        act(&mut g, Action::Pick(hiyori));
        press(&mut g, ButtonKind::NoBlocker);
        press(&mut g, ButtonKind::ResolveAttack);
        let card = picks(&g)[0];
        act(&mut g, Action::Pick(card));
        assert!(ids(&g, P0, ZoneKind::Trash).contains(&card), "paid with {leader_id}");
        if has_button(&g, ButtonKind::V3Choice) {
            act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: 1 });
        }
        assert_eq!(life_ids(&g, P0).len(), 2 + usize::from(gains), "{leader_id}");
    }
}

// ---------------------------------------------------------------------------------------------
// details.CharacterCostXOrMore

/// `data/card_text_1.46b.jsonl`, OP16-081 Otama: "[Activate: Main] You may rest this Character: If you have a
/// Character with a cost of 8 or more, give up to 1 of your opponent's Characters -2000 power during this
/// turn." The data reads both fields (sim 3867), and the official Q&A for her says a cost-8 Character only on
/// the opponent's side is enough (`qa/OP16.txt` 290): kept as the data has it. Cost 7 isn't enough.
#[test]
fn card_op16_081_counts_a_character_of_cost_eight_on_either_side() {
    for (mine, theirs, asked) in [(None, None, false), (Some("OP02-041"), None, false), (Some("OP04-014"), None, true), (None, Some("OP04-014"), true)] {
        let mut g = base()
            .field(P0, &["OP16-081", FILLER])
            .field(P0, &[&["OP16-081"][..], mine.as_slice()].concat())
            .field(P1, &[&[FILLER][..], theirs.as_slice()].concat())
            .build();
        let otama = uid(&g, P0, ZoneKind::Characters, "OP16-081");
        act(&mut g, Action::Activate { card: otama, choice: 0 });
        assert!(g.card(otama).rested, "the rest is paid");
        let victims: Vec<Uid> = ids(&g, P1, ZoneKind::Characters);
        assert_eq!(picks(&g).iter().any(|p| victims.contains(p)), asked, "{mine:?} {theirs:?}");
    }
}

/// `data/card_text_1.46b.jsonl`, OP17-096 I'm Luffy!! The Man Who Will Be King of the Pirates!!: "[Counter] If
/// there is a Character with a cost of 12 or more, up to 1 of your Leader or Characters gains +4000 power during
/// this battle." Either side's Character; a cost of 10 doesn't reach 12.
#[test]
fn card_op17_096_needs_a_character_of_cost_twelve_somewhere() {
    let mut g = to_counter(base().hand(P0, &["OP17-096"]).field(P0, &["OP05-119"]));
    let event = uid(&g, P0, ZoneKind::Hand, "OP17-096");
    act(&mut g, Action::Pick(event));
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&event), "spent");
    assert!(!picks(&g).contains(&leader(&g, P0)), "a cost-10 Character is not enough");
}

/// P-163 Dracule Mihawk (Leader, no printed text; the card says "If there is a Character with a cost of 5 or
/// more"): the price rests one of one's own cards, then a Character of cost 5 or more, either side's, lets the
/// Leader take up to three rested DON!!. Saint Rosward (OP05-092) costs 5.
#[test]
fn leader_p_163_reads_the_cost_of_either_sides_characters() {
    for (mine, theirs, asked) in [(None, None, false), (None, Some("OP05-092"), true), (Some("OP05-092"), None, true), (Some("OP04-004"), None, false)] {
        let mut g = base_for(["P-163", BUGGY])
            .field(P0, &[&[FILLER][..], mine.as_slice()].concat())
            .field(P1, &theirs.map_or(vec![], |t| vec![t]))
            .don(P0, 6, 3, 1)
            .build();
        let lead = leader(&g, P0);
        act(&mut g, Action::Activate { card: lead, choice: 0 });
        let own = uid(&g, P0, ZoneKind::Characters, FILLER);
        act(&mut g, Action::Pick(own));
        assert!(g.card(own).rested, "the price is paid");
        assert_eq!(picks(&g).contains(&lead), asked, "{mine:?} {theirs:?}");
    }
}

// ---------------------------------------------------------------------------------------------
// target.OriginalPowerXOrMore

const LUFFY_7: &str = "OP02-041";
const SWEET_PEA_6: &str = "OP08-048";
const USOPP_5: &str = "OP04-003";
const LUFFY_9: &str = "OP04-014";

/// `data/card_text_1.46b.jsonl`, EB03-027 Marguerite: "[On Play] Return up to 1 Character with 7000 base
/// power to the owner's hand." With `OriginalPowerXOrLess` of the same number it means exactly 7000: the
/// printed power and base changes, no DON!! and no buffs (sim 4494, `GetCardOriginalPower` 29868), either
/// side. A 5000 Character with two DON!! has the power of 7000 and is not a target.
#[test]
fn card_eb03_027_returns_a_character_with_exactly_seven_thousand_base_power() {
    let mut g = base().hand(P0, &["EB03-027"]).field(P0, &[LUFFY_7, USOPP_5]).field(P1, &[SWEET_PEA_6, LUFFY_9]).build();
    let (luffy, usopp) = (uid(&g, P0, ZoneKind::Characters, LUFFY_7), uid(&g, P0, ZoneKind::Characters, USOPP_5));
    give(&mut g, usopp);
    give(&mut g, usopp);
    assert_eq!(g.power(usopp), 7000, "the power now is 7000");
    play(&mut g, "EB03-027");
    let marguerite = uid(&g, P0, ZoneKind::Characters, "EB03-027");
    assert_eq!(picks(&g), [luffy, marguerite], "only a printed 7000 can be chosen, her own card too (it is 7000)");
}

/// `data/card_text_1.46b.jsonl`, ST30-003 Edward.Newgate: "[Your Turn] All of your Characters with 6000 base
/// power gain +1000 power." Base power exactly 6000, in the owner's turn only, himself included when he has it.
#[test]
fn card_st30_003_buffs_characters_with_six_thousand_base_power_in_its_owners_turn() {
    let mut g = base().field(P0, &["ST30-003", SWEET_PEA_6, USOPP_5, LUFFY_7]).build();
    let power = |g: &Game, id: &str| power_of(g, id, P0);
    assert_eq!((power(&g, SWEET_PEA_6), power(&g, USOPP_5), power(&g, LUFFY_7)), (7000, 5000, 7000));
    let newgate_base = g.power(uid(&g, P0, ZoneKind::Characters, "ST30-003"));
    end_turn(&mut g);
    assert_eq!(power(&g, SWEET_PEA_6), 6000, "not in the opponent's turn");
    assert!(newgate_base > 0);
}

/// `data/card_text_1.46b.jsonl`, OP16-008 Squard: "[On Play] You may trash 1 of your Characters with 10000 base
/// power: K.O. up to 1 of your opponent's Characters with 8000 power or less." Exactly 10000 base: OP01-120
/// Shanks (10000) can be paid, OP05-119 Luffy (12000) can't.
#[test]
fn card_op16_008_pays_with_a_character_of_exactly_ten_thousand_base_power() {
    let mut g = base().hand(P0, &["OP16-008"]).field(P0, &["OP01-120", "OP05-119", USOPP_5]).build();
    let shanks = uid(&g, P0, ZoneKind::Characters, "OP01-120");
    play(&mut g, "OP16-008");
    if has_button(&g, ButtonKind::UseV3OnPlay) {
        press_offered(&mut g, ButtonKind::UseV3OnPlay);
    }
    assert_eq!(picks(&g), [shanks]);
}

/// `data/card_text_1.46b.jsonl`, EB01-011 Mini-Merry II: "[Activate: Main] You may rest this card and place 1
/// of your Characters with 1000 base power at the bottom of your deck: Draw 1 card." Exactly 1000.
#[test]
fn card_eb01_011_places_a_character_with_exactly_one_thousand_base_power() {
    let mut g = base().field(P0, &["EB01-011", "OP02-063", USOPP_5, "OP05-092"]).build();
    let (stage, bonez) = (uid(&g, P0, ZoneKind::Stage, "EB01-011"), uid(&g, P0, ZoneKind::Characters, "OP02-063"));
    act(&mut g, Action::Activate { card: stage, choice: 0 });
    if has_button(&g, ButtonKind::UseV3OnPlay) {
        press_offered(&mut g, ButtonKind::UseV3OnPlay);
    }
    assert_eq!(picks(&g), [bonez]);
}

// ---------------------------------------------------------------------------------------------
// effect.GainCanAttackActive

const KOBY_LEADER: &str = "OP11-001";
const BLUENO: &str = "EB01-017";

/// What `attacker` may attack now, among the opponent's Characters.
fn attackable_characters(g: &Game, attacker: Uid) -> Vec<Uid> {
    let theirs = ids(g, g.card(attacker).owner.other(), ZoneKind::Characters);
    g.attack_targets(attacker).into_iter().filter(|u| theirs.contains(u)).collect()
}

/// `data/card_text_1.46b.jsonl`, EB04-050 I'll Whip You Into Shape.: "[Main] Up to 1 of your {SWORD} type
/// Leader or Character cards can also attack active Characters during this turn." The Leader (OP11-001 Koby
/// is {SWORD}) reaches the active Character as well as the rested one; a Character that isn't {SWORD} isn't
/// offered; the mark ends with the turn (sim 10352, 10506, 8250).
#[test]
fn card_eb04_050_lets_a_sword_card_attack_an_active_character_this_turn() {
    let mut g = base_for([KOBY_LEADER, BUGGY]).hand(P0, &["EB04-050"]).field(P0, &[FILLER]).field(P1, &[SWEET_PEA_6]).rested_field(P1, &[USOPP_5]).build();
    let (lead, event) = (leader(&g, P0), uid(&g, P0, ZoneKind::Hand, "EB04-050"));
    let (active, rested) = (uid(&g, P1, ZoneKind::Characters, SWEET_PEA_6), uid(&g, P1, ZoneKind::Characters, USOPP_5));
    assert_eq!(attackable_characters(&g, lead), [rested], "before: only the rested one");
    act(&mut g, Action::Activate { card: event, choice: 0 });
    assert_eq!(picks(&g), [lead], "only a {{SWORD}} card can be chosen");
    act(&mut g, Action::Pick(lead));
    assert_eq!(attackable_characters(&g, lead), [active, rested], "now the active one too");
    let own = uid(&g, P0, ZoneKind::Characters, FILLER);
    assert_eq!(attackable_characters(&g, own), [rested], "the card that was not chosen is unchanged");
    end_turn(&mut g);
    end_turn(&mut g);
    assert!(!g.card(lead).can_attack_active, "the mark ended with the turn");
}

/// An active Character under such an attack: it is "the card being attacked" and can't block itself, while
/// another [Blocker] can block for it (CR 10-1-4-1).
#[test]
fn an_active_blocker_under_attack_cannot_block_for_itself() {
    let mut g = base_for([KOBY_LEADER, BUGGY]).hand(P0, &["EB04-050"]).field(P1, &[BLUENO, BLUENO]).build();
    let (lead, event) = (leader(&g, P0), uid(&g, P0, ZoneKind::Hand, "EB04-050"));
    let blockers = ids(&g, P1, ZoneKind::Characters);
    act(&mut g, Action::Activate { card: event, choice: 0 });
    act(&mut g, Action::Pick(lead));
    act(&mut g, Action::Attack(lead));
    act(&mut g, Action::Pick(blockers[0]));
    assert_eq!(g.decision().actor, P1);
    assert_eq!(picks(&g), [blockers[1]], "the other one may block, the attacked one may not");
}

/// `data/card_text_1.46b.jsonl`, OP11-119 Koby: "[On Play] Up to 1 of your Characters can also attack active
/// Characters during this turn." The target is the player's own Characters, not the Leader.
#[test]
fn card_op11_119_chooses_among_its_owners_characters_only() {
    let mut g = base().hand(P0, &["OP11-119"]).field(P0, &[FILLER]).field(P1, &[SWEET_PEA_6]).build();
    play(&mut g, "OP11-119");
    let (koby, other) = (uid(&g, P0, ZoneKind::Characters, "OP11-119"), uid(&g, P0, ZoneKind::Characters, FILLER));
    let mut options = picks(&g);
    options.sort_unstable();
    let mut expect = vec![koby, other];
    expect.sort_unstable();
    assert_eq!(options, expect, "own Characters only, himself included");
    act(&mut g, Action::Pick(other));
    assert!(g.card(other).can_attack_active);
}

/// Check 5.9: a Character that was just played with [Rush: Character] (ST32-005) may attack only Characters, and
/// with only active ones to hit it has no attack (D002); marked by Koby (OP11-119: "can also attack active
/// Characters") it has one, at the active Character and not at the Leader.
#[test]
fn a_rush_character_card_with_the_mark_can_attack_an_active_character() {
    let mut g = base().hand(P0, &["ST32-005", "OP11-119"]).field(P1, &[SWEET_PEA_6]).build();
    play(&mut g, "ST32-005");
    press_offered(&mut g, ButtonKind::SelectEnemyCharacters);
    let (rush, victim) = (uid(&g, P0, ZoneKind::Characters, "ST32-005"), uid(&g, P1, ZoneKind::Characters, SWEET_PEA_6));
    assert!(g.attack_targets(rush).is_empty(), "nothing to hit: D002");
    play(&mut g, "OP11-119");
    act(&mut g, Action::Pick(rush));
    assert_eq!(g.attack_targets(rush), [victim], "the active Character, not the Leader");
}

/// `data/card_text_1.46b.jsonl`, OP11-010 Hibari: "[When Attacking] ... Then, up to 1 of your {Navy} type
/// Leader can also attack active Characters during this turn." Only with a {Navy} Leader: with the other
/// Leader no target is offered.
#[test]
fn card_op11_010_marks_only_a_navy_leader() {
    for (leader_id, asked) in [("OP02-002", true), (BUGGY, false)] {
        let mut g = base_for([leader_id, BUGGY]).field(P0, &["OP11-010"]).field(P1, &[SWEET_PEA_6]).build();
        let (hibari, lead) = (uid(&g, P0, ZoneKind::Characters, "OP11-010"), leader(&g, P0));
        attack_up_to_block(&mut g, hibari);
        let wait = g.decision().actor == P0 && picks(&g).contains(&lead);
        assert_eq!(wait, asked, "{leader_id}");
    }
}

// ---------------------------------------------------------------------------------------------
// effect.TrashTopLife

fn choose(g: &mut Game, n: i8) {
    act(g, Action::Button { kind: ButtonKind::V3Choice, choice: n });
}

fn in_trash(g: &Game, seat: Seat, card: Uid) -> bool {
    ids(g, seat, ZoneKind::Trash).contains(&card)
}

/// `data/card_text_1.46b.jsonl`, EB03-054 Nico Robin: "[On Play] You may trash 1 card from the top of your Life
/// cards: Add up to 1 card from the top of your deck to the top of your Life cards." The price is the trash; a
/// face-up card trashed is open to both, as the whole trash is. At 0 Life the step needs a Life card
/// (`LifeXOrMore:1`, `Required`): nothing is asked at all.
#[test]
fn card_eb03_054_trashes_the_top_life_card_as_its_price_and_is_not_offered_at_zero_life() {
    for (life, asked) in [(0usize, false), (1, true), (2, true)] {
        let mut g = base().hand(P0, &["EB03-054"]).life(P0, &vec![LIFE_A; life]).life_face_up(P0, &if life > 0 { vec![0] } else { vec![] }).build();
        let top = life_ids(&g, P0).first().copied();
        play(&mut g, "EB03-054");
        assert_eq!(has_button(&g, ButtonKind::UseV3OnPlay), asked, "{life} Life cards");
        if asked {
            press_offered(&mut g, ButtonKind::UseV3OnPlay);
            let top = top.expect("a top card");
            assert!(in_trash(&g, P0, top), "the top Life card is in the trash");
            assert_eq!(g.card(top).known, [Knowledge::FULL; 2], "the trash is open to both");
            choose(&mut g, 1);
            assert_eq!(life_ids(&g, P0).len(), life, "trashed one, added one");
        }
    }
}

/// `data/card_text_1.46b.jsonl`, OP08-117 Burn Blade: "[Main] You may trash 1 card from the top of your Life
/// cards: K.O. up to 1 of your opponent's Characters with a cost of 7 or less." At 0 Life the Event is spent and
/// the effect ends at the price (sim 3739, a `Required` step that can't run).
#[test]
fn card_op08_117_is_spent_at_zero_life_and_trashes_a_life_card_otherwise() {
    for (life, asked) in [(0usize, false), (1, true)] {
        let mut g = base().hand(P0, &["OP08-117"]).field(P1, &[FILLER]).life(P0, &vec![LIFE_A; life]).build();
        let (event, victim) = (uid(&g, P0, ZoneKind::Hand, "OP08-117"), uid(&g, P1, ZoneKind::Characters, FILLER));
        act(&mut g, Action::Activate { card: event, choice: 0 });
        assert!(in_trash(&g, P0, event), "the Event is spent");
        assert_eq!(has_button(&g, ButtonKind::UseV3OnPlay), asked, "{life} Life cards");
        if asked {
            press_offered(&mut g, ButtonKind::UseV3OnPlay);
            assert!(life_ids(&g, P0).is_empty(), "the price");
            assert!(picks(&g).contains(&victim));
        }
    }
}

/// `data/card_text_1.46b.jsonl`, ST13-015 Monkey.D.Luffy: "[Activate: Main] [Once Per Turn] This Character gains
/// +2000 power until the start of your next turn. Then, if you have 1 or more Life cards, draw 1 card and trash
/// 1 card from the top of your Life cards." One step does both, the draw first. At Life 1 the last Life card goes
/// and nobody loses (the Leader loses at the next hit); at 0 the step is skipped.
#[test]
fn card_st13_015_draws_then_trashes_and_goes_to_zero_life_without_losing() {
    for (life, draws) in [(0usize, false), (1, true)] {
        let mut g = base().field(P0, &["ST13-015"]).life(P0, &vec![LIFE_A; life]).build();
        let (luffy, hand) = (uid(&g, P0, ZoneKind::Characters, "ST13-015"), ids(&g, P0, ZoneKind::Hand).len());
        act(&mut g, Action::Activate { card: luffy, choice: 0 });
        assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), hand + usize::from(draws), "{life} Life cards");
        assert_eq!(life_ids(&g, P0).len(), 0);
        assert!(g.outcome().is_none(), "no loss at 0 Life by itself");
    }
}

/// `data/card_text_1.46b.jsonl`, ST07-010 Charlotte Linlin: "[On Play] Your opponent chooses one: - Trash 1 card
/// from the top of your opponent's Life cards. - Add 1 card from the top of your deck to the top of your Life
/// cards." The opponent chooses, and the Life that goes is the caster's own (the forced seat's, sim 949: the
/// actor is `CurrentPlayer()`, and after `ForceOpponent` that is the forced seat) only for ... the card's text
/// says "your opponent's", here the chooser's. With the chooser at 0 Life both buttons stay (check 3, 5).
#[test]
fn card_st07_010_keeps_both_buttons_when_the_chooser_has_no_life() {
    for (their_life, trashed) in [(0usize, false), (2, true)] {
        let mut g = base().hand(P0, &["ST07-010"]).life(P1, &vec![LIFE_A; their_life]).life(P0, &[LIFE_B, LIFE_C]).build();
        let mine = life_ids(&g, P0);
        play(&mut g, "ST07-010");
        assert_eq!(g.decision().actor, P1, "the opponent chooses");
        let buttons = g.decision().options.iter().filter(|a| matches!(a, Action::Button { kind: ButtonKind::V3Choice, .. })).count();
        assert_eq!(buttons, 2, "both buttons at {their_life} Life");
        choose(&mut g, 0);
        assert_eq!(life_ids(&g, P1).len(), their_life.saturating_sub(1), "the forced seat's top card goes");
        assert_eq!(life_ids(&g, P0), mine, "the caster's Life is untouched");
        assert_eq!(trashed, their_life > 0);
    }
}

/// `data/card_text_1.46b.jsonl`, OP05-099 Amazon: "[On Your Opponent's Attack] You may rest this Character: Your
/// opponent may trash 1 card from the top of their Life cards. If they do not, give up to 1 of your opponent's
/// Leader or Character cards -2000 power during this turn." With the attacker at 0 Life the question isn't asked
/// (`LifeXOrMore:1` on that step) and the -2000 follows.
#[test]
fn card_op05_099_skips_the_question_when_the_attacker_has_no_life() {
    for (their_life, asked) in [(0usize, false), (2, true)] {
        let mut g = base().turn(4, P1).field(P0, &["OP05-099"]).field(P1, &[FILLER]).life(P1, &vec![LIFE_A; their_life]).build();
        let (attacker, target) = (uid(&g, P1, ZoneKind::Characters, FILLER), leader(&g, P0));
        act(&mut g, Action::Attack(attacker));
        act(&mut g, Action::Pick(target));
        press_offered(&mut g, ButtonKind::UseV3OnPlay);
        assert_eq!(g.decision().actor == P1 && has_button(&g, ButtonKind::V3Choice), asked, "{their_life} Life");
        if asked {
            choose(&mut g, 0);
            assert_eq!(life_ids(&g, P1).len(), 1, "they trashed their top card");
        } else {
            assert!(picks(&g).contains(&attacker), "the -2000 is asked at once");
        }
    }
}

/// `data/card_text_1.46b.jsonl`, OP15-116 Gum-Gum Golden Rifle: "[Main] If your Leader has the {Straw Hat Crew}
/// type, trash 1 card from the top of your Life cards. Then, add up to 1 card from the top of your deck to the
/// top of your Life cards and trash 1 card from your hand." At 0 Life nothing leaves and the rest still runs.
#[test]
fn card_op15_116_goes_on_after_the_trash_at_zero_life() {
    let mut g = base_for(["EB02-010", BUGGY]).hand(P0, &["OP15-116", FILLER]).life(P0, &[]).build();
    let event = uid(&g, P0, ZoneKind::Hand, "OP15-116");
    act(&mut g, Action::Activate { card: event, choice: 0 });
    choose(&mut g, 1);
    assert_eq!(life_ids(&g, P0).len(), 1, "the Heal ran");
}

// ---------------------------------------------------------------------------------------------
// effect.SendToBottomLife

const STUSSY_CP: &str = "OP04-084";
const KUZAN_IMMUNE: &str = "OP10-082";
const THATCH: &str = "OP08-045";

fn press_button(g: &mut Game, kind: ButtonKind, choice: i8) {
    act(g, Action::Button { kind, choice });
}

fn face_up_ids(g: &Game, seat: Seat) -> Vec<bool> {
    life_ids(g, seat).iter().map(|&u| g.card(u).face_up).collect()
}

/// `data/card_text_1.46b.jsonl`, EB01-053 Gastino: "[On Play] Place up to 1 of your opponent's Characters with a
/// cost of 3 or less at the top or bottom of your opponent's Life cards face-up." The step before the move is a
/// choice of end (the first button is the bottom): the Character goes to its owner's Life, face up, known to both
/// by name and place; cost 3 can be chosen, cost 4 can't.
#[test]
fn card_eb01_053_places_an_opponents_character_at_the_bottom_or_top_of_their_life() {
    for (end, bottom) in [(0, true), (1, false)] {
        let mut g = base().hand(P0, &["EB01-053"]).field(P1, &["OP03-101", "OP04-002"]).life(P1, &[LIFE_A, LIFE_B]).build();
        let (cost_one, cost_two) = (uid(&g, P1, ZoneKind::Characters, "OP03-101"), uid(&g, P1, ZoneKind::Characters, "OP04-002"));
        let (a, b) = (life_ids(&g, P1)[0], life_ids(&g, P1)[1]);
        play(&mut g, "EB01-053");
        assert_eq!(picks(&g), [cost_one, cost_two], "cost 1 and cost 2 are both within 3");
        act(&mut g, Action::Pick(cost_two));
        press_button(&mut g, ButtonKind::V3Choice, end);
        let expect = if bottom { vec![a, b, cost_two] } else { vec![cost_two, a, b] };
        assert_eq!(life_ids(&g, P1), expect, "{} the end", if bottom { "bottom" } else { "top" });
        assert!(g.card(cost_two).face_up, "face up");
        assert_eq!(g.card(cost_two).known, [Knowledge::FULL; 2]);
        assert_eq!(g.card(cost_two).owner, P1, "it goes to its owner's Life");
        assert!(g.zone(P1, ZoneKind::Characters).iter().all(|&(u, _)| u != cost_two));
    }
}

/// OP18-099 Kaku: "[On Play] Add up to 1 card with a type including "CP" from your hand to the top or bottom of
/// your Life cards face-up." Top or bottom is asked first, so it is asked whatever the hand holds (a missing
/// question would tell the opponent about the hand), and a hand with no CP card then offers nothing to pick.
#[test]
fn card_op18_099_asks_top_or_bottom_whatever_the_hand_holds() {
    for (hand, picks_one) in [(vec![FILLER], false), (vec![STUSSY_CP, FILLER], true)] {
        let mut g = base().hand(P0, &[&["OP18-099"][..], &hand[..]].concat()).life(P0, &[LIFE_A, LIFE_B]).build();
        let (a, b) = (life_ids(&g, P0)[0], life_ids(&g, P0)[1]);
        play(&mut g, "OP18-099");
        assert!(has_button(&g, ButtonKind::V3Choice), "asked with {hand:?}");
        press_button(&mut g, ButtonKind::V3Choice, 0);
        assert_eq!(!picks(&g).is_empty(), picks_one, "{hand:?}");
        if picks_one {
            let cp = uid(&g, P0, ZoneKind::Hand, STUSSY_CP);
            act(&mut g, Action::Pick(cp));
            assert_eq!(life_ids(&g, P0), [a, b, cp], "bottom");
            assert!(g.card(cp).face_up);
            assert_eq!(g.card(cp).known, [Knowledge::FULL; 2], "both know it, by name and place");
        }
    }
}

/// OP11-116 Merman Combat Ultramarine: "[Main] Add up to 1 Character with a cost of 6 or less to the top or bottom
/// of the owner's Life cards face-up." Either side's Character, to its owner's Life (sim 2547, 12448). One that
/// "can't be removed from the field by your opponent's effects" (OP10-082 Kuzan) can be chosen, as the choice
/// step has no effect, and stays (sim 2571): top and bottom (check 1.5).
#[test]
fn card_op11_116_moves_either_sides_character_but_not_one_that_cannot_be_removed() {
    for end in [0i8, 1] {
        let mut g = base().hand(P0, &["OP11-116"]).field(P0, &["OP03-101"]).field(P1, &[KUZAN_IMMUNE, "OP03-101"]).life(P0, &[LIFE_A]).life(P1, &[LIFE_B]).build();
        let (mine, kuzan) = (uid(&g, P0, ZoneKind::Characters, "OP03-101"), uid(&g, P1, ZoneKind::Characters, KUZAN_IMMUNE));
        let event = uid(&g, P0, ZoneKind::Hand, "OP11-116");
        act(&mut g, Action::Activate { card: event, choice: 0 });
        assert!(picks(&g).contains(&kuzan) && picks(&g).contains(&mine), "both can be chosen");
        act(&mut g, Action::Pick(kuzan));
        press_button(&mut g, ButtonKind::V3Choice, end);
        assert!(g.zone(P1, ZoneKind::Characters).iter().any(|&(u, _)| u == kuzan), "Kuzan stays");
        assert_eq!(life_ids(&g, P1).len(), 1);
        let mut g = base().hand(P0, &["OP11-116"]).field(P0, &["OP03-101"]).life(P0, &[LIFE_A]).build();
        let (mine, event) = (uid(&g, P0, ZoneKind::Characters, "OP03-101"), uid(&g, P0, ZoneKind::Hand, "OP11-116"));
        let a = life_ids(&g, P0)[0];
        act(&mut g, Action::Activate { card: event, choice: 0 });
        act(&mut g, Action::Pick(mine));
        press_button(&mut g, ButtonKind::V3Choice, end);
        assert_eq!(life_ids(&g, P0), if end == 0 { vec![a, mine] } else { vec![mine, a] }, "an own Character goes to its own Life");
        assert!(g.card(mine).face_up);
    }
}

/// OP12-117 Slam Gibson: "[Main] You may rest 5 of your DON!! cards: If your Leader has the {Supernovas} type,
/// add up to 1 Character with a cost of 9 or less to the top or bottom of the owner's Life cards face-down."
/// Face down, and both seats saw it on the field and saw where it went, so both know it by name and place (check
/// 3, question 4).
#[test]
fn card_op12_117_lays_the_character_face_down_and_both_seats_know_it() {
    let mut g = base_for(["OP01-002", BUGGY]).hand(P0, &["OP12-117"]).field(P1, &[SWEET_PEA_6]).life(P1, &[LIFE_A, LIFE_B]).build();
    let (event, victim) = (uid(&g, P0, ZoneKind::Hand, "OP12-117"), uid(&g, P1, ZoneKind::Characters, SWEET_PEA_6));
    act(&mut g, Action::Activate { card: event, choice: 0 });
    press_offered(&mut g, ButtonKind::UseV3OnPlay);
    act(&mut g, Action::Pick(victim));
    press_button(&mut g, ButtonKind::V3Choice, 0);
    assert_eq!(face_up_ids(&g, P1), [false, false, false], "face down");
    assert_eq!(life_ids(&g, P1).last(), Some(&victim), "at the bottom");
    assert_eq!(g.card(victim).known, [Knowledge::FULL; 2], "known to both");
}

/// OP08-045 Thatch: "If this Character would be removed from the field by your opponent's effect or K.O.'d, trash
/// this Character and draw 1 card instead." The settings of the card name the bottom of the Life too, which no
/// effect reached before wave 6: the move waits for him, and the owner draws.
#[test]
fn a_replacement_covers_the_bottom_of_the_life_too() {
    let mut g = base().hand(P0, &["OP11-116"]).field(P1, &[THATCH]).life(P1, &[LIFE_A]).build();
    let (event, thatch) = (uid(&g, P0, ZoneKind::Hand, "OP11-116"), uid(&g, P1, ZoneKind::Characters, THATCH));
    let hand = ids(&g, P1, ZoneKind::Hand).len();
    act(&mut g, Action::Activate { card: event, choice: 0 });
    act(&mut g, Action::Pick(thatch));
    press_button(&mut g, ButtonKind::V3Choice, 0);
    assert_eq!(g.decision().actor, P1, "the owner of the Character is asked");
    while g.decision().actor == P1 {
        let o = g.decision().options.clone();
        let yes = o.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay, .. })).unwrap_or(o[0]);
        act(&mut g, yes);
    }
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&thatch), "trashed instead");
    assert_eq!(life_ids(&g, P1).len(), 1, "no Life card was added");
    assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), hand + 1, "and they drew 1 card");
}

/// Check 1.6: a move that waits for a replacement and then goes on (the owner says Cancel) lays the card as the
/// move said. The sim always lays it face up (`EndActionEarlyV3` 25232, 25243); Slam Gibson says face down, so
/// the engine keeps its words (entry D051). Thatch (OP08-045) is asked against an opponent's effect.
#[test]
fn a_declined_replacement_still_lays_the_card_face_down_when_the_move_said_so() {
    let mut g = base_for(["OP01-002", BUGGY]).hand(P0, &["OP12-117"]).field(P1, &[THATCH]).life(P1, &[LIFE_A, LIFE_B]).build();
    let (event, thatch) = (uid(&g, P0, ZoneKind::Hand, "OP12-117"), uid(&g, P1, ZoneKind::Characters, THATCH));
    act(&mut g, Action::Activate { card: event, choice: 0 });
    press_offered(&mut g, ButtonKind::UseV3OnPlay);
    act(&mut g, Action::Pick(thatch));
    press_button(&mut g, ButtonKind::V3Choice, 0);
    assert_eq!(g.decision().actor, P1, "Thatch's owner is asked");
    press(&mut g, ButtonKind::Cancel);
    assert_eq!(life_ids(&g, P1).last(), Some(&thatch), "the move went on, to the bottom");
    assert_eq!(face_up_ids(&g, P1), [false, false, false], "face down, as Slam Gibson says");
    assert_eq!(g.card(thatch).known, [Knowledge::FULL; 2], "known to both");
}

// ---------------------------------------------------------------------------------------------
// proc.PreKO and proc.OnKOEffectOnly

const KAIDO: &str = "EB04-030";
const VISTA: &str = "OP13-046";
const SHIRAHOSHI: &str = "EB01-057";
const CRACKER: &str = "ST20-002";
const BIG_ATTACKER: &str = "OP05-119";

/// P1's `attacker` attacks P0's rested `target` and P0 declines to block and counter; stops where the
/// battle's own buttons end.
fn battle_on(g: &mut Game, attacker: Uid, target: Uid) {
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

fn their_turn() -> Scenario {
    base().turn(4, P1).field(P1, &[BIG_ATTACKER])
}

fn is_trashed(g: &Game, seat: Seat, card: Uid) -> bool {
    ids(g, seat, ZoneKind::Trash).contains(&card)
}

/// Answers the question of a replacement that asks one thing with "yes": a DON!! to return, or its button.
fn say_yes(g: &mut Game) {
    for _ in 0..4 {
        let o = g.decision().options.clone();
        let yes = o
            .iter()
            .copied()
            .find(|a| matches!(a, Action::PickDon(_)))
            .or_else(|| o.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay, .. })))
            .or_else(|| o.iter().copied().find(|a| matches!(a, Action::Pick(_))));
        match yes {
            Some(a) => act(g, a),
            None => break,
        };
        if g.decision().actor == P1 {
            break;
        }
    }
}

/// `data/card_text_1.46b.jsonl`, EB04-030 Kaido: "If this Character would be K.O.'d, you may return 1 DON!! card
/// from your field to your DON!! deck instead." `PreKO` covers a K.O. in battle too (sim `QueueUpPreKOAction`
/// 19004, called with the attacker's owner 27411). While the question stands the battle is over in the table,
/// as in the sim (check 1.8): no attacker, no defender, the step is the Main Phase. The attacker's own ability is
/// not noted as having acted: a battle has none. Yes: Kaido stays and a DON!! is back in the deck. Cancel: he is
/// K.O.'d. With no DON!! at all nothing is asked (a price that can't be paid isn't offered).
#[test]
fn card_eb04_030_is_asked_in_battle_and_the_battle_is_over_meanwhile() {
    for (don, answer) in [(10u8, "yes"), (10, "cancel"), (0, "none")] {
        let mut g = their_turn().rested_field(P0, &[KAIDO]).don(P0, don, 0, 10 - don).build();
        g.set_track_acts(true);
        let (kaido, big) = (uid(&g, P0, ZoneKind::Characters, KAIDO), uid(&g, P1, ZoneKind::Characters, BIG_ATTACKER));
        battle_on(&mut g, big, kaido);
        if answer == "none" {
            assert!(is_trashed(&g, P0, kaido), "no DON!! to return: K.O.'d with no question");
            assert_eq!(g.decision().actor, P1);
            continue;
        }
        assert_eq!(g.decision().actor, P0, "Kaido's owner is asked");
        assert!(g.attacker().is_none() && g.defender().is_none(), "the battle is over meanwhile");
        assert!(g.zone(P0, ZoneKind::Characters).iter().any(|&(u, _)| u == kaido), "he is still on the field");
        if answer == "yes" {
            say_yes(&mut g);
            assert!(g.zone(P0, ZoneKind::Characters).iter().any(|&(u, _)| u == kaido), "he stays");
            assert_eq!(g.don(P0).deck, 1, "one DON!! went back");
        } else {
            press(&mut g, ButtonKind::Cancel);
            assert!(is_trashed(&g, P0, kaido), "Cancel: K.O.'d after all");
        }
        let acted = g.take_acted();
        assert!(acted.iter().all(|a| g.db().def(a.card).id != BIG_ATTACKER), "the attacker's ability didn't act: {acted:?}");
        assert_eq!(g.decision().actor, P1, "P1's turn goes on");
    }
}

/// An "effect-only" replacement doesn't cover a battle K.O. (check 1.1, sim 19010): ST20-002 Cracker ("If this
/// Character would be K.O.'d by an effect, you may trash 1 card from the top of your Life cards instead.") and
/// OP07-042 Moria lose a battle: K.O.'d with no question.
#[test]
fn an_effect_only_replacement_does_not_save_in_battle() {
    for id in [CRACKER, "OP07-042", "OP17-045", "ST25-003"] {
        let mut g = their_turn().rested_field(P0, &[id]).life(P0, &[LIFE_A, LIFE_B]).hand(P0, &[FILLER, FILLER, FILLER]).build();
        let (card, big) = (uid(&g, P0, ZoneKind::Characters, id), uid(&g, P1, ZoneKind::Characters, BIG_ATTACKER));
        battle_on(&mut g, big, card);
        assert!(is_trashed(&g, P0, card), "{id} is K.O.'d in battle");
        assert_eq!(g.decision().actor, P1, "{id}: nobody was asked");
    }
}

/// `data/card_text_1.46b.jsonl`, OP13-046 Vista: "[Double Attack] [Once Per Turn] If this Character would be K.O.'d or
/// would be removed from the field by your opponent's effect, you may trash 1 card with a type including
/// "Whitebeard Pirates" from your hand instead." Asked whenever the hand holds a card, whatever it is, and not
/// at 0 (check question 2): a missing question would tell the opponent what the hand holds. With no
/// Whitebeard Pirates card only Cancel is left.
#[test]
fn card_op13_046_is_asked_whenever_the_hand_holds_a_card() {
    for (hand, asked, can_pay) in [(vec![], false, false), (vec![FILLER], true, false), (vec!["OP02-018"], true, true)] {
        let mut g = their_turn().rested_field(P0, &[VISTA]).hand(P0, &hand).build();
        let (vista, big) = (uid(&g, P0, ZoneKind::Characters, VISTA), uid(&g, P1, ZoneKind::Characters, BIG_ATTACKER));
        battle_on(&mut g, big, vista);
        assert_eq!(g.decision().actor == P0, asked, "hand {hand:?}");
        if !asked {
            assert!(is_trashed(&g, P0, vista));
            continue;
        }
        assert_eq!(picks(&g).len(), usize::from(can_pay), "hand {hand:?}: a Whitebeard card can be trashed");
        if can_pay {
            let pay = picks(&g)[0];
            act(&mut g, Action::Pick(pay));
            assert!(g.zone(P0, ZoneKind::Characters).iter().any(|&(u, _)| u == vista), "Vista stays");
        } else {
            press(&mut g, ButtonKind::Cancel);
            assert!(is_trashed(&g, P0, vista), "only Cancel was left");
        }
    }
}

/// `data/card_text_1.46b.jsonl`, OP14-092 Mr.3 (Galdino): "[Opponent's Turn] [Once Per Turn] If this Character
/// would be K.O.'d, you may place 3 cards from your trash at the bottom of your deck in any order instead." With
/// 2 cards in the trash it can't be paid and nothing is asked.
#[test]
fn card_op14_092_needs_three_cards_in_the_trash() {
    for (trash, asked) in [(2usize, false), (3, true)] {
        let mut g = their_turn().rested_field(P0, &["OP14-092"]).trash(P0, &vec![FILLER; trash]).build();
        let (mr3, big) = (uid(&g, P0, ZoneKind::Characters, "OP14-092"), uid(&g, P1, ZoneKind::Characters, BIG_ATTACKER));
        battle_on(&mut g, big, mr3);
        assert_eq!(g.decision().actor == P0, asked, "{trash} cards in the trash");
        assert_eq!(is_trashed(&g, P0, mr3), !asked);
    }
}

/// `data/card_text_1.46b.jsonl`, OP11-110 Fukaboshi: "If this Character would be K.O.'d, you may rest 1 of your
/// [Fish-Man Island] or your [Shirahoshi] Leader instead." With the Leader rested nothing can be paid: no
/// question.
#[test]
fn card_op11_110_is_asked_only_with_an_active_shirahoshi_leader() {
    for (rested, asked) in [(false, true), (true, false)] {
        let mut s = base_for(["OP11-022", BUGGY]).turn(4, P1).field(P1, &[BIG_ATTACKER]).rested_field(P0, &["OP11-110"]);
        if rested {
            s = s.rest_leader(P0);
        }
        let mut g = s.build();
        let (fuka, big) = (uid(&g, P0, ZoneKind::Characters, "OP11-110"), uid(&g, P1, ZoneKind::Characters, BIG_ATTACKER));
        battle_on(&mut g, big, fuka);
        assert_eq!(g.decision().actor == P0, asked, "Leader rested {rested}");
    }
}

/// P-071 Marco: "[On K.O.] You may add this Character card to your hand." The data makes it a replacement: he
/// is never K.O.'d, so it is the same result for his owner (check question 9).
#[test]
fn card_p_071_goes_to_the_hand_instead_of_being_ko_d_in_battle() {
    let mut g = their_turn().rested_field(P0, &["P-071"]).build();
    let (marco, big) = (uid(&g, P0, ZoneKind::Characters, "P-071"), uid(&g, P1, ZoneKind::Characters, BIG_ATTACKER));
    battle_on(&mut g, big, marco);
    assert_eq!(g.decision().actor, P0);
    say_yes(&mut g);
    assert!(ids(&g, P0, ZoneKind::Hand).contains(&marco), "added to the hand instead");
    assert!(!is_trashed(&g, P0, marco));
}

/// OP08-045 Thatch: "If this Character would be removed from the field by your opponent's effect or K.O.'d,
/// trash this Character and draw 1 card instead." In battle it is asked (`PreKO`); "by your opponent's effect" is
/// the data's `OnlyOppActions`, which a battle's remover satisfies (the attacker's owner).
#[test]
fn card_op08_045_is_asked_when_ko_d_in_battle() {
    let mut g = their_turn().rested_field(P0, &[THATCH]).build();
    let (thatch, big) = (uid(&g, P0, ZoneKind::Characters, THATCH), uid(&g, P1, ZoneKind::Characters, BIG_ATTACKER));
    let hand = ids(&g, P0, ZoneKind::Hand).len();
    battle_on(&mut g, big, thatch);
    assert_eq!(g.decision().actor, P0);
    say_yes(&mut g);
    assert!(is_trashed(&g, P0, thatch), "trashed instead (not K.O.'d)");
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), hand + 1, "drew 1 card");
}

/// `data/card_text_1.46b.jsonl`, EB01-057 Shirahoshi: "When this Character is K.O.'d by your opponent's effect, add
/// up to 1 card from the top of your deck to the top of your Life cards." A battle never fires it (sim 27420), an
/// opponent's effect does (27485).
#[test]
fn card_eb01_057_fires_for_an_opponents_effect_and_not_in_battle() {
    let mut g = their_turn().rested_field(P0, &[SHIRAHOSHI]).life(P0, &[LIFE_A]).build();
    let (shira, big) = (uid(&g, P0, ZoneKind::Characters, SHIRAHOSHI), uid(&g, P1, ZoneKind::Characters, BIG_ATTACKER));
    battle_on(&mut g, big, shira);
    assert!(is_trashed(&g, P0, shira));
    assert_eq!(life_ids(&g, P0).len(), 1, "in battle: nothing");
    assert_eq!(g.decision().actor, P1);

    let mut g = base()
        .turn(4, P1)
        .field(P0, &[SHIRAHOSHI])
        .field(P1, &["OP08-005"])
        .hand(P1, &["OP08-004"])
        .life(P0, &[LIFE_A])
        .build();
    let (shira, kuromarimo) = (uid(&g, P0, ZoneKind::Characters, SHIRAHOSHI), uid(&g, P1, ZoneKind::Hand, "OP08-004"));
    act(&mut g, Action::Deploy(kuromarimo));
    act(&mut g, Action::Pick(shira));
    assert!(is_trashed(&g, P0, shira));
    assert_eq!(g.decision().actor, P0, "Shirahoshi's effect asks: add a card or not");
    choose(&mut g, 1);
    assert_eq!(life_ids(&g, P0).len(), 2, "by an opponent's effect: a card was added to the Life");
}

/// Check 1.12: Rosward's [On Play] ("K.O. up to 2 of your opponent's Characters with a base cost of 3 or less")
/// K.O.s Shirahoshi and Fukaboshi together; Fukaboshi is saved by his replacement (the Leader rests). The sim
/// would resolve the waiting K.O. with the replacement's owner as the effect's owner and lose Shirahoshi's
/// effect; the words say it fires (entry D052), so the engine follows the words.
#[test]
fn a_saved_character_beside_does_not_lose_on_ko_effect_only() {
    let mut g = base_for(["OP11-022", BUGGY])
        .turn(4, P1)
        .field(P0, &[SHIRAHOSHI, "OP11-110"])
        .hand(P1, &["OP13-095", FILLER])
        .life(P0, &[LIFE_A])
        .build();
    let (shira, fuka) = (uid(&g, P0, ZoneKind::Characters, SHIRAHOSHI), uid(&g, P0, ZoneKind::Characters, "OP11-110"));
    play_as(&mut g, P1, "OP13-095");
    let card = picks(&g)[0];
    act(&mut g, Action::Pick(card));
    act(&mut g, Action::Pick(shira));
    act(&mut g, Action::Pick(fuka));
    for kind in [ButtonKind::SelectEnemyCharacters, ButtonKind::SelectTargets] {
        if has_button(&g, kind) {
            press_offered(&mut g, kind);
        }
    }
    assert_eq!(g.decision().actor, P0, "Fukaboshi's replacement or Shirahoshi's effect is asked");
    for _ in 0..4 {
        if has_button(&g, ButtonKind::V3Choice) {
            choose(&mut g, 1);
            break;
        }
        say_yes(&mut g);
    }
    assert!(is_trashed(&g, P0, shira), "Shirahoshi was K.O.'d");
    assert!(g.zone(P0, ZoneKind::Characters).iter().any(|&(u, _)| u == fuka), "Fukaboshi was saved");
    assert_eq!(life_ids(&g, P0).len(), 2, "and Shirahoshi's effect still added a Life card");
}

fn play_as(g: &mut Game, seat: Seat, id: &str) {
    let card = uid(g, seat, ZoneKind::Hand, id);
    act(g, Action::Deploy(card));
}

/// A card made for the test has both `PreKO` (draw 1 after a yes) and `OnKOEffectOnly` (draw 2): K.O.'d in battle
/// with a Cancel, it is K.O.'d and the second effect never starts, since a battle is no effect (sim 27420), and
/// the attacker's ability isn't noted as having acted.
#[test]
fn a_declined_replacement_in_battle_starts_no_on_ko_effect_only() {
    use serde_json::json;
    let card = |id: &str, def: serde_json::Value| format!("{id}\t{}\n", json!({ "cardDefinition": def }));
    let mut lines = String::new();
    for (id, life) in [("L1", 5), ("L2", 4)] {
        lines += &card(id, json!({ "cardType": 0, "characterName": id, "cardLife": life, "cardPower": 5000 }));
    }
    lines += &card("V1", json!({ "cardType": 1, "characterName": "Vanilla", "cardCost": 1, "cardPower": 2000 }));
    lines += &card("ATK", json!({ "cardType": 1, "characterName": "Attacker", "cardCost": 1, "cardPower": 9000 }));
    lines += &card("BOTH", json!({ "cardType": 1, "characterName": "Both", "cardCost": 1, "cardPower": 3000, "actionV3s": [
        { "proc": { "PreKO": true }, "steps": [{ "details": { "ConfirmAction": true }, "target": [], "effect": {} },
            { "details": {}, "target": [], "effect": { "DrawCards": 1 } }] },
        { "proc": { "OnKOEffectOnly": true }, "steps": [{ "details": {}, "target": [], "effect": { "DrawCards": 2 } }] }] }));
    let db = optcg_cards::testing::test_db(&lines);
    let mut g = Scenario::new(db, ["L1", "L2"])
        .turn(4, P1)
        .deck(P0, &["V1"; 8])
        .deck(P1, &["V1"; 8])
        .rested_field(P0, &["BOTH"])
        .field(P1, &["ATK"])
        .don(P0, 10, 0, 0)
        .build();
    g.set_track_acts(true);
    let (both, atk) = (uid(&g, P0, ZoneKind::Characters, "BOTH"), uid(&g, P1, ZoneKind::Characters, "ATK"));
    battle_on(&mut g, atk, both);
    assert_eq!(g.decision().actor, P0, "the replacement is asked in battle");
    press(&mut g, ButtonKind::Cancel);
    assert!(is_trashed(&g, P0, both), "declined: K.O.'d");
    assert!(ids(&g, P0, ZoneKind::Hand).is_empty(), "no draw, from the replacement or the effect-only effect");
    assert!(g.take_acted().iter().all(|a| g.db().def(a.card).id != "ATK"), "a battle has no source ability to note");
}

// ---------------------------------------------------------------------------------------------
// The tests of check section 5 that no card above covers

/// Check 5.2: what the other seat sees of a Vista's question doesn't depend on what the hand holds (a Whitebeard
/// Pirates card or not), until the answer.
#[test]
fn vistas_question_looks_the_same_to_the_opponent_whatever_the_hand_holds() {
    let view = |hand: &str| {
        let mut g = their_turn().rested_field(P0, &[VISTA]).hand(P0, &[hand]).build();
        let (vista, big) = (uid(&g, P0, ZoneKind::Characters, VISTA), uid(&g, P1, ZoneKind::Characters, BIG_ATTACKER));
        battle_on(&mut g, big, vista);
        assert_eq!(g.decision().actor, P0, "{hand}");
        // The opponent's pool lists which cards their deck list holds, which differs by the card chosen.
        let view = format!("{:?}", g.view(P1));
        view.split("opp_pool").next().expect("a view").to_owned()
    };
    assert_eq!(view(FILLER), view("OP02-018"));
}

/// Check 5.5: Slam Gibson's card lies face down at the bottom after a Cancel, and both seats know it; the hit
/// that takes it puts it into the hand and the other seat still knows which card it is.
#[test]
fn a_face_down_character_in_life_is_still_known_to_the_other_seat_when_a_hit_takes_it() {
    let mut g = base_for(["OP01-002", BUGGY]).hand(P0, &["OP12-117"]).field(P0, &["OP18-106"]).field(P1, &[SWEET_PEA_6]).life(P1, &[]).build();
    let (event, victim) = (uid(&g, P0, ZoneKind::Hand, "OP12-117"), uid(&g, P1, ZoneKind::Characters, SWEET_PEA_6));
    act(&mut g, Action::Activate { card: event, choice: 0 });
    press_offered(&mut g, ButtonKind::UseV3OnPlay);
    act(&mut g, Action::Pick(victim));
    press_button(&mut g, ButtonKind::V3Choice, 0);
    assert_eq!(life_ids(&g, P1), [victim]);
    let doberman = uid(&g, P0, ZoneKind::Characters, "OP18-106");
    attack_leader(&mut g, doberman);
    assert!(ids(&g, P1, ZoneKind::Hand).contains(&victim), "the hit put it into their hand");
    assert_eq!(g.card(victim).known[P0.index()], Knowledge::FULL, "and the attacker's seat still knows which card it is");
}

/// Check 5.16 and 5.13: ST09-015 Thunder Bagua ("... if you have 2 or less Life cards, add up to 1 of your opponent's
/// Characters with a cost of 3 or less to the top or bottom of the owner's Life cards face-up"): on the attacker
/// the battle ends, and the DON!! given to the Character return rested. The opponent's Thatch is asked for the top
/// as for the bottom of the Life.
#[test]
fn card_st09_015_takes_the_attacker_out_of_the_battle_and_its_don_come_back_rested() {
    let mut g = to_counter(base().hand(P0, &["ST09-015"]).life(P0, &[LIFE_A]));
    let attacker = ids(&g, P1, ZoneKind::Characters)[0];
    let _ = attacker;
    assert_eq!(g.decision().actor, P0);
    let event = uid(&g, P0, ZoneKind::Hand, "ST09-015");
    act(&mut g, Action::Pick(event));
    let lead = leader(&g, P0);
    if picks(&g).contains(&lead) {
        act(&mut g, Action::Pick(lead));
    }
    let attacker = ids(&g, P1, ZoneKind::Characters)[0];
    assert!(picks(&g).contains(&attacker), "the attacker is a Character of cost 3 or less: {:?}", picks(&g));
    act(&mut g, Action::Pick(attacker));
    press_button(&mut g, ButtonKind::V3Choice, 0);
    assert_eq!(life_ids(&g, P1).last(), Some(&attacker), "at the bottom of its owner's Life");
    assert_eq!(g.decision().phase, optcg_core::Phase::Main, "the battle ended: the attacker is gone");
}

/// Check 5.17: OP18-100 Kalifa ("[On Play] Draw 1 card, then add up to 1 card with a type including "CP" from your
/// hand to the top or bottom of your Life cards face-up."): the card added at the bottom is known to both seats,
/// and the other card of the hand the opponent knew by name stays known.
#[test]
fn card_op18_100_adds_a_known_card_and_leaves_the_other_known_names_of_the_hand() {
    let mut g = base().hand(P0, &["OP18-100", STUSSY_CP, FILLER]).hand_seen(P0, &[FILLER]).life(P0, &[LIFE_A, LIFE_B]).build();
    play(&mut g, "OP18-100");
    press_button(&mut g, ButtonKind::V3Choice, 0);
    let cp = uid(&g, P0, ZoneKind::Hand, STUSSY_CP);
    act(&mut g, Action::Pick(cp));
    assert_eq!(life_ids(&g, P0).last(), Some(&cp), "at the bottom");
    assert_eq!(g.card(cp).known, [Knowledge::FULL; 2]);
    let seen = uid(&g, P0, ZoneKind::Hand, FILLER);
    assert!(g.card(seen).known[P1.index()].identity, "the card the opponent knew by name is still known");
}

/// Check 1.14, CR 8-1-3-4-2: a Character's own replacement comes before an ally's. Thatch (OP08-045, his own
/// "instead" for a K.O.) beside Kyo (OP17-045, "if an ally Character would be K.O.'d by an effect, trash 2 cards from
/// your hand instead"): when an opponent's effect K.O.s Thatch, only Thatch's is offered first.
#[test]
fn a_characters_own_replacement_is_offered_before_an_allys() {
    for own_left in [true, false] {
        let field = if own_left { [THATCH, "OP17-045"] } else { ["OP17-045", THATCH] };
        let mut g = base()
            .turn(4, P1)
            .rested_field(P0, &field)
            .hand(P0, &[FILLER, FILLER, FILLER])
            .hand(P1, &["OP06-036"])
            .build();
        let (thatch, ryuma) = (uid(&g, P0, ZoneKind::Characters, THATCH), uid(&g, P1, ZoneKind::Hand, "OP06-036"));
        act(&mut g, Action::Deploy(ryuma));
        act(&mut g, Action::Pick(thatch));
        assert_eq!(g.decision().actor, P0);
        let order: Vec<Uid> = picks(&g);
        assert_eq!(order.len(), 1, "one waiting effect may go first: {order:?}");
        act(&mut g, Action::Pick(order[0]));
        assert_eq!(g.effect().map(|e| e.card), Some(thatch), "it is Thatch's own, with Thatch left of Kyo: {own_left}");
    }
}

// ---------------------------------------------------------------------------------------------
// Round 2: the four gaps the review found behind green breaks, and the Doberman test with ST07-015

fn click_order(g: &mut Game) {
    while matches!(g.decision().options[0], Action::Pick(u) if u >= optcg_core::effects::ORDER_BASE) {
        let a = g.decision().options[0];
        act(g, a);
    }
}

fn effect_card(g: &Game) -> Option<String> {
    g.effect().map(|e| g.db().def(g.card(e.card).card).id.clone())
}

/// Review M3 (07b), required test 7: `OnKOEffectOnly` ("by your opponent's effect") doesn't start when the card's
/// own owner K.O.s it with their own effect, and does when the other player does. Cards made for the test: `KO`
/// ([On Play] K.O. a Character of either side) and `EO` (draw 2 when K.O.'d by the other player's effect).
#[test]
fn an_effect_only_on_ko_does_not_start_after_its_owners_own_effect() {
    use serde_json::json;
    let card = |id: &str, def: serde_json::Value| format!("{id}\t{}\n", json!({ "cardDefinition": def }));
    let mut lines = String::new();
    for id in ["L1", "L2"] {
        lines += &card(id, json!({ "cardType": 0, "characterName": id, "cardLife": 5, "cardPower": 5000 }));
    }
    lines += &card("V1", json!({ "cardType": 1, "characterName": "Vanilla", "cardCost": 1, "cardPower": 2000 }));
    lines += &card("KO", json!({ "cardType": 1, "characterName": "Ko", "cardCost": 1, "cardPower": 2000, "actionV3s": [
        { "proc": { "OnPlay": true }, "steps": [{ "details": { "NoCancel": true },
            "target": [{ "TargetCount": 1, "DeployedCharacter": true }], "effect": { "KOCard": true } }] }] }));
    lines += &card("EO", json!({ "cardType": 1, "characterName": "Eo", "cardCost": 1, "cardPower": 3000, "actionV3s": [
        { "proc": { "OnKOEffectOnly": true }, "steps": [{ "details": {}, "target": [], "effect": { "DrawCards": 2 } }] }] }));
    for owner in [P0, P1] {
        let mut g = Scenario::new(optcg_cards::testing::test_db(&lines), ["L1", "L2"])
            .turn(3, P0)
            .deck(P0, &["V1"; 8])
            .deck(P1, &["V1"; 8])
            .hand(P0, &["KO"])
            .field(owner, &["EO"])
            .don(P0, 5, 0, 5)
            .build();
        let (ko, eo) = (uid(&g, P0, ZoneKind::Hand, "KO"), uid(&g, owner, ZoneKind::Characters, "EO"));
        act(&mut g, Action::Deploy(ko));
        act(&mut g, Action::Pick(eo));
        for kind in [ButtonKind::SelectTargets, ButtonKind::SelectEnemyCharacters, ButtonKind::SelectFriendlyTargets] {
            if has_button(&g, kind) {
                press(&mut g, kind);
            }
        }
        if g.decision().actor == P1 {
            click_order(&mut g);
        }
        assert!(is_trashed(&g, owner, eo), "{owner:?}");
        assert_eq!(ids(&g, owner, ZoneKind::Hand).len(), if owner == P0 { 0 } else { 2 }, "the effect started only for the other player's K.O.: {owner:?}");
    }
}

/// Review M3 (13b), required test 13: an ALLY's replacement is asked for a move to the bottom of the Life, as for the
/// top. P1's Kyo ("trash 2 cards from your hand instead") beside the Character Gastino places at either end.
#[test]
fn an_allys_replacement_is_asked_for_a_move_to_either_end_of_the_life() {
    for end in [0i8, 1] {
        for yes in [true, false] {
            let mut g = base().hand(P0, &["EB01-053"]).field(P1, &[FILLER, "OP17-045"]).hand(P1, &[FILLER, FILLER]).life(P1, &[LIFE_A, LIFE_B]).build();
            let (gastino, victim) = (uid(&g, P0, ZoneKind::Hand, "EB01-053"), uid(&g, P1, ZoneKind::Characters, FILLER));
            act(&mut g, Action::Deploy(gastino));
            act(&mut g, Action::Pick(victim));
            if has_button(&g, ButtonKind::SelectEnemyCharacters) {
                press(&mut g, ButtonKind::SelectEnemyCharacters);
            }
            choose(&mut g, end);
            assert_eq!(g.decision().actor, P1, "Kyo's owner is asked");
            click_order(&mut g);
            assert_eq!(effect_card(&g).as_deref(), Some("OP17-045"));
            if yes {
                for _ in 0..2 {
                    let c = picks(&g)[0];
                    act(&mut g, Action::Pick(c));
                }
                if g.decision().actor == P1 {
                    press(&mut g, ButtonKind::SelectFriendlyTargets);
                }
            } else {
                press(&mut g, ButtonKind::Cancel);
            }
            let life = life_ids(&g, P1);
            let place = life.iter().position(|&u| u == victim);
            assert_eq!(place, if yes { None } else { Some(if end == 0 { 2 } else { 0 }) }, "end {end}, yes {yes}");
            assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), if yes { 0 } else { 2 });
            assert!(yes || g.card(victim).face_up, "laid face up, as Gastino says");
        }
    }
}

/// Review M3 (21): the "why not" of an attack target says "only a rested Character can be attacked" only to a card
/// that has no mark. Hibari's [When Attacking] marked the Leader (OP11-001); EB03-008 attacks unmarked.
#[test]
fn the_why_not_of_a_target_knows_the_mark() {
    let mut g = base_for(["OP11-001", BUGGY]).field(P0, &["EB03-008"]).field(P1, &[FILLER]).build();
    let (hibari, victim, lead) = (uid(&g, P0, ZoneKind::Characters, "EB03-008"), uid(&g, P1, ZoneKind::Characters, FILLER), leader(&g, P0));
    act(&mut g, Action::Attack(hibari));
    assert!(g.why_not(&Action::Pick(victim)).is_some_and(|w| w.text.contains("only a rested Character")), "unmarked: refused");
    assert!(g.why_not(&Action::Pick(hibari)).is_some_and(|w| w.text.contains("one of their rested Characters")), "unmarked: the general sentence");
    let their_leader = leader(&g, P1);
    act(&mut g, Action::Pick(their_leader));
    click_order(&mut g);
    act(&mut g, Action::Pick(lead));
    for _ in 0..6 {
        let o = g.decision().options.clone();
        let Some(a) = o.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::NoBlocker | ButtonKind::ResolveAttack | ButtonKind::SelectFriendlyTargets, .. })) else { break };
        act(&mut g, a);
    }
    act(&mut g, Action::Attack(lead));
    assert!(g.why_not(&Action::Pick(victim)).is_none(), "marked: the active Character is a target");
    assert!(
        g.why_not(&Action::Pick(hibari)).is_some_and(|w| w.text.contains("one of their Characters") && !w.text.contains("rested")),
        "marked: the general sentence names every Character"
    );
}

/// Review M4, required test 10: Doberman (OP18-106) hits at Life 1, and the card is ST07-015 Soul Pocus, whose
/// [Trigger] lets the attacker choose: the Trigger's owner adds a card from the top of the deck to the Life cards,
/// or the attacker trashes the top of their own Life. The card
/// added is hit by the second damage (0 Life, no loss); without it there is no second damage (0 Life, no loss). At
/// Life 2 and 3 the other Life cards stay.
#[test]
fn the_second_damage_hits_a_life_card_that_a_trigger_added() {
    for (life, way, left, hand, mine) in [(1usize, 1i8, 0usize, 1usize, 1usize), (1, 0, 0, 0, 0), (2, 1, 1, 1, 1), (3, 0, 1, 1, 0)] {
        let cards: Vec<&str> = std::iter::once("ST07-015").chain([FILLER; 2]).take(life).collect();
        let mut g = base().field(P0, &["OP18-106"]).life(P1, &cards).life(P0, &[FILLER]).build();
        let doberman = uid(&g, P0, ZoneKind::Characters, "OP18-106");
        let them = leader(&g, P1);
        act(&mut g, Action::Attack(doberman));
        act(&mut g, Action::Pick(them));
        while !has_button(&g, ButtonKind::Trigger) {
            let o = g.decision().options.clone();
            let a = o.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::NoBlocker | ButtonKind::ResolveAttack, .. })).expect("the attack's buttons");
            act(&mut g, a);
        }
        press(&mut g, ButtonKind::Trigger);
        assert_eq!(g.decision().actor, P0, "the attacker chooses");
        choose(&mut g, way);
        assert!(g.outcome().is_none(), "no loss at 0 Life by itself");
        assert_eq!(
            (life_ids(&g, P1).len(), ids(&g, P1, ZoneKind::Hand).len(), life_ids(&g, P0).len()),
            (left, hand, mine),
            "Life {life}, way {way}"
        );
    }
}

/// Review round 2, M7: a marked attacker may reach an active Character, but a rested Captain John (OP17-044, "your
/// opponent can attack only [Captain John]") still limits it: the why-not says so, not "only a rested Character".
#[test]
fn a_marked_attacker_is_still_held_to_captain_john() {
    let mut g = base_for([KOBY_LEADER, ROCKS]).hand(P0, &["EB04-050"]).field(P1, &[SWEET_PEA_6]).rested_field(P1, &["OP17-044"]).build();
    let (lead, event, active) = (leader(&g, P0), uid(&g, P0, ZoneKind::Hand, "EB04-050"), uid(&g, P1, ZoneKind::Characters, SWEET_PEA_6));
    act(&mut g, Action::Activate { card: event, choice: 0 });
    act(&mut g, Action::Pick(lead));
    act(&mut g, Action::Attack(lead));
    let said = g.why_not(&Action::Pick(active)).expect("refused").text;
    assert!(said.contains("Only Captain John can be attacked"), "{said}");
}

/// 1.46b game 100: two Kyo (OP17-045, "if one of your Characters would be removed ... trash 2 cards from your hand
/// instead") and Ryuma removes the right one. Kyo covers any Character, so neither is the removed card's "own"
/// replacement: they are offered by place, the left one first.
#[test]
fn two_kyo_are_offered_by_place_when_one_of_them_is_removed() {
    let mut g = base()
        .turn(4, P1)
        .rested_field(P0, &["OP17-045", "OP17-045"])
        .hand(P0, &[FILLER, FILLER, FILLER])
        .hand(P1, &["OP06-036"])
        .build();
    let kyos: Vec<Uid> = g.zone(P0, ZoneKind::Characters).iter().map(|c| c.0).collect();
    let ryuma = uid(&g, P1, ZoneKind::Hand, "OP06-036");
    act(&mut g, Action::Deploy(ryuma));
    act(&mut g, Action::Pick(kyos[1]));
    assert_eq!(g.decision().actor, P0);
    assert_eq!(picks(&g).len(), 2, "both Kyo may go first");
    let first = picks(&g)[0];
    act(&mut g, Action::Pick(first));
    assert_eq!(g.effect().map(|e| e.card), Some(kyos[0]), "the left Kyo goes first");
}
