//! The first wave of cards in the sim's older format, each tested with its own words from
//! `data/card_text_1.46b.jsonl`. They load through `optcg_cards::legacy` and the pinned file
//! `engine/cards/legacy-1.46b.json`. Sim lines are 1.46b `GameplayLogicScript.cs`.
//!
//! The old format pays a price with the pick and has no "up to"; the engine pays first (CR 8-3-1)
//! and may pick nobody. A test that shows this says so.

use optcg_cards::testing::set_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::events::Event;
use optcg_core::keywords::has_blocker;
use optcg_core::knowledge::Knowledge;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
/// Mohji, a vanilla cost-1 Character with 3000 power.
const FILLER: &str = "OP02-060";
/// Vanilla Characters: cost 2 (4000), 3 (5000), 4 (6000), 5 (7000), 7 (8000).
const C2: &str = "OP01-012";
const C3: &str = "OP01-023";
const C4: &str = "OP01-018";
const C5: &str = "OP01-065";
const C7: &str = "EB05-026";
/// A cost-1 Character with 1000 power.
const WEAK: &str = "EB01-015";
const ROCKS: &str = "OP17-039";
const BUGGY: &str = "OP09-042";
/// Sabo, a Leader with the type {Revolutionary Army}.
const RA_LEADER: &str = "OP05-001";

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
    g.decision().options.iter().filter_map(|a| if let Action::Pick(u) = *a { Some(u) } else { None }).collect()
}

fn has_button(g: &Game, kind: ButtonKind) -> bool {
    g.decision().options.iter().any(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind))
}

fn press(g: &mut Game, kind: ButtonKind) {
    let a = g
        .decision()
        .options
        .iter()
        .copied()
        .find(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind))
        .unwrap_or_else(|| panic!("no {kind:?} button in {:?}", g.decision().options));
    act(g, a);
}

/// Presses the button whose label contains `words`.
fn press_labeled(g: &mut Game, words: &str) {
    let d = g.decision().clone();
    let i = d
        .labels
        .iter()
        .position(|l| l.contains(words))
        .unwrap_or_else(|| panic!("no option says {words:?} in {:?}", d.labels));
    act(g, d.options[i]);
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

fn play(g: &mut Game, id: &str) -> Vec<Event> {
    let card = uid(g, P0, ZoneKind::Hand, id);
    act(g, Action::Deploy(card))
}

fn activate(g: &mut Game, card: Uid) {
    act(g, Action::Activate { card, choice: 0 });
}

fn offered(g: &Game, card: Uid, choice: u8) -> bool {
    g.decision().options.contains(&Action::Activate { card, choice })
}

fn attack_up_to_block(g: &mut Game, attacker: Uid) {
    let them = leader(g, g.card(attacker).owner.other());
    act(g, Action::Attack(attacker));
    act(g, Action::Pick(them));
}

// ---------------------------------------------------------------------------------------------
// [Blocker]

/// "[Blocker] (After your opponent declares an attack, you may rest this card to make it the new
/// target of the attack.)" OP04-077 Ideo, OP05-013 Bunny Joe, OP05-024 Kyuin, OP05-052 Maynard and
/// OP05-113 Yama have nothing else. The path from the load to the list of options.
#[test]
fn five_old_blockers_block() {
    for id in ["OP04-077", "OP05-013", "OP05-024", "OP05-052", "OP05-113"] {
        let mut g = base().turn(4, P1).field(P0, &[id]).field(P1, &[FILLER]).build();
        let blocker = uid(&g, P0, ZoneKind::Characters, id);
        assert!(has_blocker(&g, blocker), "{id}");
        let attacker = uid(&g, P1, ZoneKind::Characters, FILLER);
        attack_up_to_block(&mut g, attacker);
        assert!(picks(&g).contains(&blocker), "{id} is offered as the blocker");
    }
}

/// "If you have 10 or more cards in your trash, this Character gains [Blocker]." OP05-086 Nefertari
/// Vivi. Exactly 10 has it, 9 doesn't, read live.
#[test]
fn card_op05_086_blocks_with_ten_cards_in_the_trash() {
    for (n, blocks) in [(9, false), (10, true), (11, true)] {
        let g = base().field(P0, &["OP05-086"]).trash(P0, &vec![FILLER; n]).build();
        let vivi = uid(&g, P0, ZoneKind::Characters, "OP05-086");
        assert_eq!(has_blocker(&g, vivi), blocks, "{n} cards in the trash");
    }
}

// ---------------------------------------------------------------------------------------------
// One pick

/// "[On Play] If your Leader has the {Revolutionary Army} type, give up to 1 of your opponent's
/// Characters −3000 power during this turn." OP05-006 Koala.
#[test]
fn card_op05_006_cuts_power_only_under_a_revolutionary_army_leader() {
    let mut g = base_for([RA_LEADER, BUGGY]).hand(P0, &["OP05-006"]).field(P1, &[FILLER]).build();
    let victim = uid(&g, P1, ZoneKind::Characters, FILLER);
    play(&mut g, "OP05-006");
    assert_eq!(picks(&g), [victim]);
    act(&mut g, Action::Pick(victim));
    assert_eq!(g.power(victim), 0, "3000 - 3000, this turn");
    let mut g = base().hand(P0, &["OP05-006"]).field(P1, &[FILLER]).build();
    play(&mut g, "OP05-006");
    assert!(picks(&g).is_empty(), "no {{Revolutionary Army}} Leader: nothing is asked");
}

/// "[On Play] K.O. up to 1 of your opponent's Characters with 1000 power or less." OP05-010 Nico
/// Robin. The cost doesn't matter, the power does.
#[test]
fn card_op05_010_kos_a_character_of_1000_power_or_less() {
    let mut g = base().hand(P0, &["OP05-010"]).field(P1, &[FILLER, WEAK]).build();
    let (weak, strong) = (uid(&g, P1, ZoneKind::Characters, WEAK), uid(&g, P1, ZoneKind::Characters, FILLER));
    play(&mut g, "OP05-010");
    assert_eq!(picks(&g), [weak], "3000 power is out of reach");
    act(&mut g, Action::Pick(weak));
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&weak) && ids(&g, P1, ZoneKind::Characters) == [strong]);
}

/// "[DON!! x1] [When Attacking] Give up to 1 of your opponent's Characters −2000 power during this
/// turn." OP05-014 Pell: without a DON!! given to it, the effect doesn't start.
#[test]
fn card_op05_014_cuts_power_when_attacking_with_a_don() {
    for (don, asked) in [(0, false), (1, true)] {
        let mut g = base().field(P0, &["OP05-014"]).field(P1, &[FILLER]).build();
        let pell = uid(&g, P0, ZoneKind::Characters, "OP05-014");
        let victim = uid(&g, P1, ZoneKind::Characters, FILLER);
        for _ in 0..don {
            act(&mut g, Action::AttachDon(pell));
        }
        attack_up_to_block(&mut g, pell);
        assert_eq!(picks(&g).contains(&victim), asked, "{don} DON!! given");
        if asked {
            act(&mut g, Action::Pick(victim));
            assert_eq!(g.power(victim), 1000);
        }
    }
}

/// "[DON!! x1] [When Attacking] K.O. up to 1 of your opponent's rested Characters with a cost of 3
/// or less." OP05-023 Vergo: only a rested one, only up to cost 3.
#[test]
fn card_op05_023_kos_a_rested_character_of_cost_three_or_less() {
    let mut g = base().field(P0, &["OP05-023"]).field(P1, &[C3]).rested_field(P1, &[C3, C5]).build();
    let vergo = uid(&g, P0, ZoneKind::Characters, "OP05-023");
    act(&mut g, Action::AttachDon(vergo));
    let rested: Vec<Uid> = ids(&g, P1, ZoneKind::Characters).into_iter().filter(|&u| g.card(u).rested).collect();
    let rested_c3 = *rested.iter().find(|&&u| g.cost(u) == 3).unwrap();
    attack_up_to_block(&mut g, vergo);
    assert_eq!(picks(&g), [rested_c3]);
    act(&mut g, Action::Pick(rested_c3));
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&rested_c3));
}

/// "[On Play] Up to 1 of your opponent's Characters with a cost of 7 or less cannot attack until
/// the start of your next turn." OP05-042 Issho. It can attack again when P0's turn starts.
#[test]
fn card_op05_042_stops_a_character_until_the_start_of_the_next_turn() {
    let mut g = base().hand(P0, &["OP05-042"]).field(P1, &[C7, "EB02-004"]).don(P0, 10, 0, 0).build();
    let (c7, c8) = (uid(&g, P1, ZoneKind::Characters, C7), uid(&g, P1, ZoneKind::Characters, "EB02-004"));
    play(&mut g, "OP05-042");
    assert_eq!(picks(&g), [c7], "cost 7 or less: the cost-8 one is out");
    act(&mut g, Action::Pick(c7));
    act(&mut g, Action::EndTurn);
    assert!(!g.decision().options.contains(&Action::Attack(c7)), "it can't attack");
    assert!(g.decision().options.contains(&Action::Attack(c8)), "the other one can");
}

/// "[DON!! x1] [When Attacking] Place up to 1 Character with a cost of 2 or less at the bottom of
/// the owner's deck." OP05-048 Bastille: any Character, also P0's own, to its owner's deck.
#[test]
fn card_op05_048_places_a_cheap_character_at_the_bottom_of_its_owners_deck() {
    let mut g = base().field(P0, &["OP05-048", C2]).field(P1, &[C2, C3]).build();
    let bastille = uid(&g, P0, ZoneKind::Characters, "OP05-048");
    act(&mut g, Action::AttachDon(bastille));
    let mine = *ids(&g, P0, ZoneKind::Characters).iter().find(|&&u| g.cost(u) == 2).unwrap();
    let theirs = *ids(&g, P1, ZoneKind::Characters).iter().find(|&&u| g.cost(u) == 2).unwrap();
    attack_up_to_block(&mut g, bastille);
    let mut got = picks(&g);
    got.sort();
    let mut want = vec![mine, theirs];
    want.sort();
    assert_eq!(got, want, "both cost-2 Characters, not the cost-3 one");
    act(&mut g, Action::Pick(theirs));
    assert_eq!(ids(&g, P1, ZoneKind::Deck).last(), Some(&theirs), "bottom of the owner's deck");
}

/// "[DON!! x1] [When Attacking] Return up to 1 Character with a cost of 3 or less to the owner's
/// hand." OP05-049 Hatcha.
#[test]
fn card_op05_049_returns_a_character_to_its_owners_hand() {
    let mut g = base().field(P0, &["OP05-049", C3]).field(P1, &[C3, C4]).build();
    let hatcha = uid(&g, P0, ZoneKind::Characters, "OP05-049");
    act(&mut g, Action::AttachDon(hatcha));
    let theirs = *ids(&g, P1, ZoneKind::Characters).iter().find(|&&u| g.cost(u) == 3).unwrap();
    attack_up_to_block(&mut g, hatcha);
    assert_eq!(picks(&g).len(), 2, "P0's cost-3 and P1's cost-3, not cost 4 and not Hatcha (cost 6)");
    act(&mut g, Action::Pick(theirs));
    assert!(ids(&g, P1, ZoneKind::Hand).contains(&theirs));
}

/// "[On Play] Place up to 1 Character with a cost of 4 or less at the bottom of the owner's deck."
/// OP05-051 Borsalino.
#[test]
fn card_op05_051_places_a_character_of_cost_four_or_less_at_the_bottom() {
    let mut g = base().hand(P0, &["OP05-051"]).field(P1, &[C4, C5]).build();
    let c4 = uid(&g, P1, ZoneKind::Characters, C4);
    play(&mut g, "OP05-051");
    assert_eq!(picks(&g), [c4]);
    act(&mut g, Action::Pick(c4));
    assert_eq!(ids(&g, P1, ZoneKind::Deck).last(), Some(&c4));
}

// ---------------------------------------------------------------------------------------------
// Look at the top, take one, the rest to the bottom

fn finalize() -> Action {
    Action::Button { kind: ButtonKind::FinalizeTopDeck, choice: -1 }
}

fn sorted(mut v: Vec<Action>) -> Vec<Action> {
    v.sort_by_key(|a| format!("{a:?}"));
    v
}

/// What every look-and-take card does once it has started: `look` cards were shown to the owner,
/// `eligible` of them may be taken; `take` is added to the hand and shown to both, the rest go to
/// the bottom in the order they were looked at, known to the owner only. With `take` of `None`
/// nothing is taken ("up to 1") and all of them go to the bottom.
fn look_and_take(g: &mut Game, look: &[Uid], eligible: &[Uid], take: Option<Uid>) {
    assert_eq!(g.shown(), look, "the owner is shown the cards");
    let mut want: Vec<Action> = eligible.iter().map(|&u| Action::Pick(u)).collect();
    want.push(Action::Button { kind: ButtonKind::SelectFriendlyTargets, choice: 0 });
    assert_eq!(sorted(g.decision().options.clone()), sorted(want), "only the cards that fit, and a way to take none");
    let hand = ids(g, P0, ZoneKind::Hand).len();
    let rest: Vec<Uid> = look.iter().copied().filter(|&u| Some(u) != take).collect();
    match take {
        Some(u) => {
            let ev = act(g, Action::Pick(u));
            assert!(ev.contains(&Event::Revealed { uid: u }), "revealed");
            assert!(ids(g, P0, ZoneKind::Hand).contains(&u));
            assert_eq!(g.card(u).known, [Knowledge::FULL; 2], "both know the card taken");
        }
        None => press(g, ButtonKind::SelectFriendlyTargets),
    }
    assert_eq!(ids(g, P0, ZoneKind::Hand).len(), hand + usize::from(take.is_some()));
    act(g, finalize());
    let deck = ids(g, P0, ZoneKind::Deck);
    assert_eq!(deck[deck.len() - rest.len()..], rest[..], "the rest at the bottom, in the order they were looked at");
    for &u in &rest {
        assert_eq!(g.card(u).known, [Knowledge::FULL, Knowledge::NONE], "the owner alone knows it");
    }
    assert!(g.shown().is_empty());
}

fn deck_of(list: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = list.iter().map(|s| (*s).to_owned()).collect();
    v.resize(14, FILLER.to_owned());
    v
}

/// Builds the game with `cards` on top of P0's deck and `source` in hand or on the field.
fn look_game(cards: &[&str], hand: &[&str], field: &[&str]) -> Game {
    let deck = deck_of(cards);
    let deck: Vec<&str> = deck.iter().map(String::as_str).collect();
    base().deck(P0, &deck).hand(P0, hand).field(P0, field).build()
}

fn top(g: &Game, n: usize) -> Vec<Uid> {
    ids(g, P0, ZoneKind::Deck)[..n].to_vec()
}

/// "[On Play] Look at 5 cards from the top of your deck; reveal up to 1 {Straw Hat Crew} type card
/// other than [Nami] and add it to your hand. Then, place the rest at the bottom of your deck in
/// any order." OP01-016 Nami. Another Nami is {Straw Hat Crew} too, and still stays.
#[test]
fn card_op01_016_takes_a_straw_hat_card_other_than_nami() {
    for take in [Some(1), Some(4), None] {
        let mut g = look_game(&[FILLER, "OP02-028", "EB02-017", FILLER, "OP02-033"], &["OP01-016"], &[]);
        let look = top(&g, 5);
        play(&mut g, "OP01-016");
        look_and_take(&mut g, &look, &[look[1], look[4]], take.map(|i| look[i]));
    }
}

/// "[On Play] Look at up to 5 cards from the top of your deck; reveal up to 1 red Character with a
/// cost of 1 and add it to your hand. Then, place the rest at the bottom of your deck in any
/// order." OP02-005 Curly Dadan. Red and cost 1: a red cost-3 and a green cost-1 card don't fit.
#[test]
fn card_op02_005_takes_a_red_character_of_cost_one() {
    let mut g = look_game(&["OP05-012", "OP01-036", "EB01-005", FILLER, FILLER], &["OP02-005"], &[]);
    let look = top(&g, 5);
    play(&mut g, "OP02-005");
    look_and_take(&mut g, &look, &[look[2]], Some(look[2]));
}

/// "[On Play] Look at 5 cards from the top of your deck; reveal up to 1 {Revolutionary Army} type
/// card other than [Belo Betty] and add it to your hand. ..." OP05-015 Belo Betty.
#[test]
fn card_op05_015_takes_a_revolutionary_army_card_other_than_belo_betty() {
    let mut g = look_game(&["EB03-056", "OP05-012", FILLER, "EB05-041", FILLER], &["OP05-015"], &[]);
    let look = top(&g, 5);
    play(&mut g, "OP05-015");
    look_and_take(&mut g, &look, &[look[1], look[3]], Some(look[3]));
}

/// "[On Play] Look at 5 cards from the top of your deck; reveal up to 1 {Kid Pirates} type card
/// other than [Killer] and add it to your hand. ..." OP05-064 Killer.
#[test]
fn card_op05_064_takes_a_kid_pirates_card_other_than_killer() {
    let mut g = look_game(&["OP01-039", "OP01-053", "ST02-011", FILLER, FILLER], &["OP05-064"], &[]);
    let look = top(&g, 5);
    play(&mut g, "OP05-064");
    look_and_take(&mut g, &look, &[look[1], look[2]], Some(look[1]));
}

/// "[Main] Look at 3 cards from the top of your deck; reveal up to 1 {Straw Hat Crew}, {Kid
/// Pirates}, or {Heart Pirates} type card and add it to your hand. Then, place the rest at the
/// bottom of your deck in any order. [Trigger] Activate this card's [Main] effect." OP05-076. The
/// Event pays its DON!! and goes to the trash first.
#[test]
fn card_op05_076_looks_at_three_for_a_straw_hat_kid_or_heart_card() {
    let mut g = look_game(&["OP02-028", "OP01-053", "OP01-045"], &["OP05-076"], &[]);
    let look = top(&g, 3);
    let event = uid(&g, P0, ZoneKind::Hand, "OP05-076");
    activate(&mut g, event);
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&event), "trashed before the look");
    assert_eq!(g.don(P0).active, 9, "1 DON!! paid");
    look_and_take(&mut g, &look, &look, Some(look[2]));
}

/// "[Activate: Main] You may trash 1 card from your hand and rest this Stage: Look at 3 cards from
/// the top of your deck; reveal up to 1 {Revolutionary Army} type card and add it to your hand. ..."
/// OP05-021 Revolutionary Army General Headquarters. The trash and the rest are paid before the
/// look, and the Stage can't be used again while it is rested.
#[test]
fn card_op05_021_trashes_and_rests_before_it_looks() {
    let mut g = look_game(&["OP05-012", "OP02-028", FILLER], &[FILLER], &["OP05-021"]);
    let look = top(&g, 3);
    let stage = uid(&g, P0, ZoneKind::Stage, "OP05-021");
    let card = ids(&g, P0, ZoneKind::Hand)[0];
    activate(&mut g, stage);
    assert_eq!(picks(&g), [card], "the price is a hand card");
    act(&mut g, Action::Pick(card));
    assert!(g.card(stage).rested && ids(&g, P0, ZoneKind::Trash).contains(&card));
    look_and_take(&mut g, &look, &[look[0]], Some(look[0]));
    assert!(!offered(&g, stage, 0), "rested");
}

/// With an empty hand the price can't be paid, and a price that can't be paid can't be paid at all
/// (CR 8-3-1-3). The sim doesn't list the ability (27640: `TrashX` needs that many cards in the
/// hand), and neither does the engine. With one card in the hand it is listed.
#[test]
fn card_op05_021_is_not_offered_with_an_empty_hand() {
    let g = look_game(&["OP05-012"], &[], &["OP05-021"]);
    let stage = uid(&g, P0, ZoneKind::Stage, "OP05-021");
    assert!(!offered(&g, stage, 0));
    let g = look_game(&["OP05-012"], &[FILLER], &["OP05-021"]);
    assert!(offered(&g, stage_of(&g), 0));
}

fn stage_of(g: &Game) -> Uid {
    uid(g, P0, ZoneKind::Stage, "OP05-021")
}

/// "[Activate: Main] ➀ (You may rest the specified number of DON!! cards in your cost area.) You
/// may rest this Character: Look at 5 cards from the top of your deck; reveal up to 1
/// {Donquixote Pirates} type card and add it to your hand. ..." OP05-034 Baby 5.
#[test]
fn card_op05_034_pays_one_don_and_rests_before_it_looks() {
    let mut g = look_game(&["OP05-035", FILLER, "OP12-111", FILLER, FILLER], &[], &["OP05-034"]);
    let look = top(&g, 5);
    let baby = uid(&g, P0, ZoneKind::Characters, "OP05-034");
    activate(&mut g, baby);
    assert!(g.card(baby).rested && g.don(P0).active == 9);
    look_and_take(&mut g, &look, &[look[0], look[2]], Some(look[2]));
    let g = base().field(P0, &["OP05-034"]).don(P0, 0, 10, 0).build();
    let baby = uid(&g, P0, ZoneKind::Characters, "OP05-034");
    assert!(!offered(&g, baby, 0), "no active DON!!: not offered");
}

/// "[On Play] Look at 5 cards from the top of your deck and place them at the top or bottom of the
/// deck in any order." OP05-055 X. Drake, and [Blocker]. Nobody is told what the cards are.
#[test]
fn card_op05_055_places_the_five_cards_top_or_bottom() {
    let mut g = look_game(&["OP02-028", "OP05-012", "OP01-053", FILLER, "OP12-111"], &["OP05-055"], &[]);
    let look = top(&g, 5);
    let drake = uid(&g, P0, ZoneKind::Hand, "OP05-055");
    act(&mut g, Action::Deploy(drake));
    assert!(has_blocker(&g, drake));
    assert_eq!(g.shown(), look);
    let d = g.decision().clone();
    assert!(d.labels.iter().any(|l| l.contains("TopDeckToBottom")) && d.labels.iter().any(|l| l.contains("TopDeckToTop")));
    press_labeled(&mut g, "TopDeckToBottom");
    act(&mut g, finalize());
    let deck = ids(&g, P0, ZoneKind::Deck);
    assert_eq!(deck[deck.len() - 5..], look[..], "all five at the bottom, in the order they were looked at");
}

/// The owner alone sees what the look shows: the same game with two of the unseen cards swapped
/// tells the opponent the same at every step.
#[test]
fn the_opponent_cannot_tell_which_cards_were_looked_at() {
    let run = |cards: &[&str]| {
        let mut g = look_game(cards, &["OP01-016"], &[]);
        let mut views = vec![g.view(P1)];
        let look = top(&g, 5);
        play(&mut g, "OP01-016");
        views.push(g.view(P1));
        act(&mut g, Action::Pick(look[1]));
        views.push(g.view(P1));
        act(&mut g, finalize());
        views.push(g.view(P1));
        views
    };
    let one = run(&[FILLER, "OP02-028", C2, "OP01-018", C3]);
    let two = run(&[FILLER, "OP02-028", C3, "OP01-018", C2]);
    assert_eq!(one, two);
}

// ---------------------------------------------------------------------------------------------
// A price, then the effect

fn is_rested(g: &Game, u: Uid) -> bool {
    g.card(u).rested
}

/// "[Activate: Main] You may rest this Character: Rest up to 1 of your opponent's Characters with a
/// cost of 3 or less." OP05-025 Gladius. He rests first, then a cost-3 card is picked; a cost-4 card
/// can't be.
#[test]
fn card_op05_025_rests_himself_then_a_cheap_character() {
    let mut g = base().field(P0, &["OP05-025"]).field(P1, &[C3, C4]).build();
    let (gladius, c3) = (uid(&g, P0, ZoneKind::Characters, "OP05-025"), uid(&g, P1, ZoneKind::Characters, C3));
    activate(&mut g, gladius);
    assert!(is_rested(&g, gladius), "the price is paid before the pick");
    assert_eq!(picks(&g), [c3]);
    act(&mut g, Action::Pick(c3));
    assert!(is_rested(&g, c3));
    assert!(!offered(&g, gladius, 0), "rested, he can't pay again");
}

/// Nobody to pick is no reason not to rest him: the sim doesn't offer the old action without a
/// target only for the settings at 27655 and 27663, and `RestOpponentCharacter` isn't one of them.
/// "Up to 1" also lets the player pick nobody, after paying.
#[test]
fn card_op05_025_may_rest_for_nothing() {
    let mut g = base().field(P0, &["OP05-025"]).field(P1, &[C4]).build();
    let gladius = uid(&g, P0, ZoneKind::Characters, "OP05-025");
    assert!(offered(&g, gladius, 0));
    activate(&mut g, gladius);
    assert!(picks(&g).is_empty());
    press(&mut g, ButtonKind::SelectEnemyCharacters);
    assert!(is_rested(&g, gladius));
}

/// "[Activate: Main] You may trash this Character: Rest up to 1 of your opponent's Characters with a
/// cost of 3 or less." OP05-027 Trafalgar Law. He is in the trash before the pick (CR 8-3-1: the
/// price comes first), also with a full field, where the sim trashes him with the pick.
#[test]
fn card_op05_027_is_trashed_before_the_pick() {
    let mut g = base().field(P0, &["OP05-027", C2, C2, C2, C2]).field(P1, &[C3]).build();
    let (law, c3) = (uid(&g, P0, ZoneKind::Characters, "OP05-027"), uid(&g, P1, ZoneKind::Characters, C3));
    activate(&mut g, law);
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&law), "trashed while the pick is open");
    assert_eq!(picks(&g), [c3]);
    act(&mut g, Action::Pick(c3));
    assert!(is_rested(&g, c3));
}

/// "[Activate: Main] You may trash this Character: K.O. up to 1 of your opponent's rested
/// Characters with a cost of 2 or less." OP05-028 Donquixote Doflamingo. With nobody to K.O. he is
/// offered all the same, and trashes himself for nothing (the sim lists it then too).
#[test]
fn card_op05_028_is_offered_with_no_rested_target() {
    let mut g = base().field(P0, &["OP05-028"]).field(P1, &[C2]).rested_field(P1, &[C3]).build();
    let doffy = uid(&g, P0, ZoneKind::Characters, "OP05-028");
    assert!(offered(&g, doffy, 0), "no rested Character of cost 2 or less, still offered");
    activate(&mut g, doffy);
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&doffy));
    assert!(picks(&g).is_empty());
    press(&mut g, ButtonKind::SelectEnemyCharacters);
    assert_eq!(ids(&g, P1, ZoneKind::Characters).len(), 2, "nobody was K.O.'d");
    let mut g = base().field(P0, &["OP05-028"]).rested_field(P1, &[C2, C3]).build();
    let (doffy, c2) = (uid(&g, P0, ZoneKind::Characters, "OP05-028"), *ids(&g, P1, ZoneKind::Characters).iter().find(|&&u| g.cost(u) == 2).unwrap());
    activate(&mut g, doffy);
    assert_eq!(picks(&g), [c2]);
    act(&mut g, Action::Pick(c2));
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&c2));
}

/// "[Activate: Main] ➀ (You may rest the specified number of DON!! cards in your cost area.) You may
/// rest this Character: Play up to 1 {Donquixote Pirates} type Character card with a cost of 2 or
/// less from your hand." OP05-033 Baby 5. With five Characters one is trashed to make room, and she
/// herself, rested and paid, is among them.
#[test]
fn card_op05_033_plays_a_donquixote_character_and_may_trash_herself_to_make_room() {
    let mut g = base().field(P0, &["OP05-033", C2, C2, C2, C2]).hand(P0, &["OP12-111", "OP05-035", FILLER]).build();
    let (baby, dq) = (uid(&g, P0, ZoneKind::Characters, "OP05-033"), uid(&g, P0, ZoneKind::Hand, "OP12-111"));
    activate(&mut g, baby);
    assert!(is_rested(&g, baby) && g.don(P0).active == 9, "rested and 1 DON!! paid before the pick");
    assert_eq!(picks(&g), [dq], "cost 2 or less and {{Donquixote Pirates}}: not Bellamy (3), not Mohji");
    act(&mut g, Action::Pick(dq));
    assert!(picks(&g).contains(&baby), "five Characters: one must go, Baby 5 may");
    act(&mut g, Action::Pick(baby));
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&baby) && ids(&g, P0, ZoneKind::Characters).contains(&dq));
}

/// "[Activate: Main] [Once Per Turn] You may trash 1 card from your hand: Draw 1 card." OP05-041
/// Sakazuki (Leader). Declined at the price it isn't used up; used, it isn't offered again that
/// turn, and it is next turn.
#[test]
fn leader_op05_041_trashes_then_draws_once_a_turn() {
    let mut g = base_for(["OP05-041", BUGGY]).hand(P0, &[FILLER, C2]).deck(P0, &[C3, C4, C5]).build();
    let sakazuki = leader(&g, P0);
    activate(&mut g, sakazuki);
    let first = ids(&g, P0, ZoneKind::Hand)[0];
    press(&mut g, ButtonKind::Cancel);
    assert!(offered(&g, sakazuki, 0), "declined at the price: not used up");
    activate(&mut g, sakazuki);
    act(&mut g, Action::Pick(first));
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&first));
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 2, "trashed 1, drew 1");
    assert!(!offered(&g, sakazuki, 0), "once per turn");
    act(&mut g, Action::EndTurn);
    act(&mut g, Action::EndTurn);
    assert!(offered(&g, sakazuki, 0), "again in the next turn");
}

/// With nothing in the hand there is nothing to trash: the sim doesn't list the action (27640), and
/// the engine doesn't either (CR 8-3-1-3).
#[test]
fn leader_op05_041_is_not_offered_with_an_empty_hand() {
    let g = base_for(["OP05-041", BUGGY]).build();
    let sakazuki = leader(&g, P0);
    assert!(!offered(&g, sakazuki, 0));
}

/// "[When Attacking] Give up to 1 of your opponent's Characters −1 cost during this turn."
/// OP05-041 Sakazuki.
#[test]
fn leader_op05_041_cuts_a_cost_when_attacking() {
    let mut g = base_for(["OP05-041", BUGGY]).field(P1, &[C3]).build();
    let (sakazuki, c3) = (leader(&g, P0), uid(&g, P1, ZoneKind::Characters, C3));
    attack_up_to_block(&mut g, sakazuki);
    assert_eq!(picks(&g), [c3]);
    act(&mut g, Action::Pick(c3));
    assert_eq!(g.cost(c3), 2);
}

/// "[On Play] You may trash 1 card from your hand: Add up to 1 DON!! card from your DON!! deck and
/// rest it." OP05-073 Miss Doublefinger. Trash, then the player decides whether to add the DON!!.
#[test]
fn card_op05_073_trashes_a_card_for_a_rested_don() {
    for add in [true, false] {
        let mut g = base().hand(P0, &["OP05-073", FILLER]).don(P0, 6, 0, 4).build();
        play(&mut g, "OP05-073");
        let card = ids(&g, P0, ZoneKind::Hand)[0];
        assert!(has_button(&g, ButtonKind::Cancel), "the price may be declined");
        act(&mut g, Action::Pick(card));
        assert!(ids(&g, P0, ZoneKind::Trash).contains(&card));
        press_labeled(&mut g, if add { "1RestedDon" } else { "0RestedDon" });
        assert_eq!((g.don(P0).rested, g.don(P0).deck), if add { (5, 3) } else { (4, 4) }, "4 rested for the cost, 1 more added");
    }
}

// ---------------------------------------------------------------------------------------------
// [Trigger] and [Counter]

/// P1's cost-5 Character (7000 power) is about to attack P0's Leader. P0's top Life card is `card`,
/// `hand` and `field` are P0's, `don` of P0's 10 DON!! are on the field and the rest in the deck.
fn trigger_game(card: &str, hand: &[&str], field: &[&str], don: u8) -> Game {
    trigger_game_vs(card, hand, field, don, &[])
}

/// [`trigger_game`] with more of P1's Characters beside the attacker.
fn trigger_game_vs(card: &str, hand: &[&str], field: &[&str], don: u8, theirs: &[&str]) -> Game {
    let mut they = vec![C5];
    they.extend_from_slice(theirs);
    base().turn(4, P1).life(P0, &[card, FILLER]).hand(P0, hand).field(P0, field).field(P1, &they).don(P0, don, 0, 10 - don).build()
}

/// The attack, as far as P0's [Trigger] question.
fn hit_to_trigger(g: &mut Game) {
    let attacker = uid(g, P1, ZoneKind::Characters, C5);
    attack_up_to_block(g, attacker);
    for _ in 0..8 {
        if g.decision().labels.iter().any(|l| l.contains("[Trigger]") || l.contains("to your hand")) {
            return;
        }
        if has_button(g, ButtonKind::NoBlocker) {
            press(g, ButtonKind::NoBlocker);
        } else if has_button(g, ButtonKind::ResolveAttack) {
            press(g, ButtonKind::ResolveAttack);
        } else {
            break;
        }
    }
    panic!("no [Trigger] question: {:?}", g.decision().labels);
}

/// Returns the first DON!! the question offers.
fn pick_a_don(g: &mut Game) {
    let a = g
        .decision()
        .options
        .iter()
        .copied()
        .find(|a| matches!(a, Action::PickDon(_)))
        .unwrap_or_else(|| panic!("no DON!! offered: {:?}", g.decision().labels));
    act(g, a);
}

fn trigger_offered(g: &Game) -> bool {
    g.decision().labels.iter().any(|l| l.contains("Activate the [Trigger]"))
}

/// "[Trigger] DON!! −1 (You may return the specified number of DON!! cards from your field to your
/// DON!! deck.): Play this card." OP05-073. With a DON!! on the field it is paid and the card is
/// played; with none the price can't be paid.
#[test]
fn card_op05_073_trigger_returns_a_don_and_plays_itself() {
    let mut g = trigger_game("OP05-073", &[], &[], 1);
    let card = uid(&g, P0, ZoneKind::Life, "OP05-073");
    hit_to_trigger(&mut g);
    press_labeled(&mut g, "Activate the [Trigger]");
    pick_a_don(&mut g);
    assert!(ids(&g, P0, ZoneKind::Characters).contains(&card), "played: {:?}", g.decision().labels);
    assert_eq!(g.don(P0).deck, 10, "the DON!! went back to the deck");
    let mut g = trigger_game("OP05-073", &[], &[], 0);
    let card = uid(&g, P0, ZoneKind::Life, "OP05-073");
    hit_to_trigger(&mut g);
    if trigger_offered(&g) {
        press_labeled(&mut g, "Activate the [Trigger]");
    }
    assert!(!ids(&g, P0, ZoneKind::Characters).contains(&card), "no DON!! to return: not played");
}

/// P1's cost-5 Character attacks P0's Leader and P0 holds `event` and a card to pay with. Stops in
/// the Counter Step.
fn counter_game(event: &str) -> Game {
    let mut g = base().turn(4, P1).hand(P0, &[event, FILLER]).field(P0, &[C2]).field(P1, &[C5]).build();
    let attacker = uid(&g, P1, ZoneKind::Characters, C5);
    attack_up_to_block(&mut g, attacker);
    press(&mut g, ButtonKind::NoBlocker);
    g
}

/// The [Counter] of OP03-072, OP03-097, OP04-016 and OP05-037, all with the same words: "[Counter]
/// You may trash 1 card from your hand: Up to 1 of your Leader or Character cards gains +3000 power
/// during this battle." The price comes first, then the card is chosen from all of P0's Leader and
/// Characters; the boost ends with the battle. The sim gives it to the attacked card only
/// (`iCounterAmount`, 21399), and where another card is chosen it changes nothing.
#[test]
fn the_old_counter_events_trash_a_card_and_boost_any_own_card_for_the_battle() {
    for id in ["OP03-072", "OP03-097", "OP04-016", "OP05-037"] {
        let mut g = counter_game(id);
        let (event, pay) = (uid(&g, P0, ZoneKind::Hand, id), uid(&g, P0, ZoneKind::Hand, FILLER));
        let (lead, c2) = (leader(&g, P0), uid(&g, P0, ZoneKind::Characters, C2));
        let before = g.power(lead);
        assert!(picks(&g).contains(&event), "{id}: offered in the Counter Step");
        act(&mut g, Action::Pick(event));
        assert!(ids(&g, P0, ZoneKind::Trash).contains(&event), "{id}: the Event is paid first");
        assert!(has_button(&g, ButtonKind::Cancel), "{id}: the price may be declined");
        assert_eq!(picks(&g), [pay], "{id}: the price is a hand card");
        act(&mut g, Action::Pick(pay));
        assert!(ids(&g, P0, ZoneKind::Trash).contains(&pay), "{id}: both cards are in the trash");
        let mut targets = picks(&g);
        targets.sort();
        let mut want = vec![lead, c2];
        want.sort();
        assert_eq!(targets, want, "{id}: Leader or Character, whichever is not the attacked one too");
        act(&mut g, Action::Pick(lead));
        assert_eq!(g.power(lead), before + 3000, "{id}");
        press(&mut g, ButtonKind::ResolveAttack);
        assert_eq!(g.zone(P0, ZoneKind::Life).len(), 2, "{id}: 8000 against 7000, no damage");
        assert_eq!(g.power(lead), before, "{id}: the boost ended with the battle");
    }
}

/// A boost that goes to a card that isn't attacked does nothing to the battle.
#[test]
fn a_counter_boost_on_a_card_that_is_not_attacked_changes_nothing() {
    let mut g = counter_game("OP03-072");
    let (event, pay) = (uid(&g, P0, ZoneKind::Hand, "OP03-072"), uid(&g, P0, ZoneKind::Hand, FILLER));
    let (lead, c2) = (leader(&g, P0), uid(&g, P0, ZoneKind::Characters, C2));
    act(&mut g, Action::Pick(event));
    act(&mut g, Action::Pick(pay));
    act(&mut g, Action::Pick(c2));
    assert_eq!(g.power(lead), 5000);
    press(&mut g, ButtonKind::ResolveAttack);
    assert_eq!(g.zone(P0, ZoneKind::Life).len(), 1, "the Leader was hit: 7000 against 5000");
}

/// "[Trigger] You may trash 1 card from your hand: Play this card." OP05-105 Satori. The card itself
/// is no card to trash (it is in the trash in the engine, in the hand in the sim, which counts one
/// more for it, 27643): with an empty hand the price can't be paid.
#[test]
fn card_op05_105_trigger_trashes_a_hand_card_and_plays_itself() {
    let mut g = trigger_game("OP05-105", &[FILLER], &[], 10);
    let (satori, pay) = (uid(&g, P0, ZoneKind::Life, "OP05-105"), uid(&g, P0, ZoneKind::Hand, FILLER));
    hit_to_trigger(&mut g);
    press_labeled(&mut g, "Activate the [Trigger]");
    assert_eq!(picks(&g), [pay], "the price is the hand card");
    act(&mut g, Action::Pick(pay));
    assert!(ids(&g, P0, ZoneKind::Characters).contains(&satori) && ids(&g, P0, ZoneKind::Trash).contains(&pay));
    let mut g = trigger_game("OP05-105", &[], &[], 10);
    let satori = uid(&g, P0, ZoneKind::Life, "OP05-105");
    hit_to_trigger(&mut g);
    assert!(!trigger_offered(&g), "the sim doesn't list it (27643) and the price can't be paid: {:?}", g.decision().labels);
    assert!(!ids(&g, P0, ZoneKind::Characters).contains(&satori), "no hand card: not played");
}

/// "[Trigger] Add up to 1 DON!! card from your DON!! deck and set it as active." OP03-072. The old
/// card adds it at once; the text says "up to 1", so the engine asks, as OP05-077 does.
#[test]
fn card_op03_072_trigger_adds_an_active_don_if_wanted() {
    for add in [true, false] {
        let mut g = trigger_game("OP03-072", &[], &[], 5);
        hit_to_trigger(&mut g);
        press_labeled(&mut g, "Activate the [Trigger]");
        press_labeled(&mut g, if add { "1ActiveDon" } else { "0ActiveDon" });
        assert_eq!((g.don(P0).active, g.don(P0).deck), if add { (6, 4) } else { (5, 5) });
    }
}

/// "[Trigger] Draw 1 card. Then, K.O. up to 1 of your opponent's Characters with a cost of 1 or
/// less." OP03-097 Six King Pistol.
#[test]
fn card_op03_097_trigger_draws_then_kos_a_cost_one_character() {
    let mut g = trigger_game_vs("OP03-097", &[], &[], 10, &[FILLER, C2]);
    let cheap = uid(&g, P1, ZoneKind::Characters, FILLER);
    hit_to_trigger(&mut g);
    press_labeled(&mut g, "Activate the [Trigger]");
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 1, "drew first");
    assert_eq!(picks(&g), [cheap], "cost 1 or less");
    act(&mut g, Action::Pick(cheap));
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&cheap));
}

/// "[Trigger] Give up to 1 of your opponent's Leader or Character cards −3000 power during this
/// turn." OP04-016 Bad Manners Kick Course.
#[test]
fn card_op04_016_trigger_cuts_a_leader_or_character() {
    let mut g = trigger_game("OP04-016", &[], &[], 10);
    let (attacker, their_leader) = (uid(&g, P1, ZoneKind::Characters, C5), leader(&g, P1));
    hit_to_trigger(&mut g);
    press_labeled(&mut g, "Activate the [Trigger]");
    let mut got = picks(&g);
    got.sort();
    let mut want = vec![attacker, their_leader];
    want.sort();
    assert_eq!(got, want);
    act(&mut g, Action::Pick(attacker));
    assert_eq!(g.power(attacker), 4000);
}

/// "[Trigger] Rest up to 1 of your opponent's Characters with a cost of 4 or less." OP05-037.
#[test]
fn card_op05_037_trigger_rests_a_cheap_character() {
    let mut g = trigger_game_vs("OP05-037", &[], &[], 10, &[C4, C5]);
    let cheap = uid(&g, P1, ZoneKind::Characters, C4);
    hit_to_trigger(&mut g);
    press_labeled(&mut g, "Activate the [Trigger]");
    assert_eq!(picks(&g), [cheap], "cost 4 or less, active: not the attacker");
    act(&mut g, Action::Pick(cheap));
    assert!(is_rested(&g, cheap));
}

/// "[Main] You may rest 2 of your Characters: Draw 2 cards." OP01-055 You Can Be My Samurai!!!
/// The Event is paid (1 DON!!), two Characters rest, then 2 cards are drawn. With one Character the
/// price can't be paid.
#[test]
fn card_op01_055_rests_two_characters_to_draw_two() {
    let mut g = base().hand(P0, &["OP01-055"]).field(P0, &[FILLER, C2, C3]).build();
    let event = uid(&g, P0, ZoneKind::Hand, "OP01-055");
    activate(&mut g, event);
    assert_eq!(g.don(P0).active, 9);
    let chars = ids(&g, P0, ZoneKind::Characters);
    assert_eq!(sorted(picks(&g).iter().map(|&u| Action::Pick(u)).collect()).len(), 3);
    act(&mut g, Action::Pick(chars[0]));
    act(&mut g, Action::Pick(chars[1]));
    assert!(is_rested(&g, chars[0]) && is_rested(&g, chars[1]) && !is_rested(&g, chars[2]));
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 2, "drew 2");
    let mut g = base().hand(P0, &["OP01-055"]).field(P0, &[FILLER]).build();
    let event = uid(&g, P0, ZoneKind::Hand, "OP01-055");
    if offered(&g, event, 0) {
        activate(&mut g, event);
    }
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), if ids(&g, P0, ZoneKind::Trash).contains(&event) { 0 } else { 1 });
}

// ---------------------------------------------------------------------------------------------
// Conditions and draws

/// "[On Play] Draw 2 cards and trash 2 cards from your hand." OP03-044 Kaya. No way out.
#[test]
fn card_op03_044_draws_two_and_trashes_two() {
    let mut g = base().hand(P0, &["OP03-044", FILLER]).build();
    play(&mut g, "OP03-044");
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 3, "drew 2");
    assert!(!has_button(&g, ButtonKind::Cancel), "the trash is required");
    let hand = ids(&g, P0, ZoneKind::Hand);
    act(&mut g, Action::Pick(hand[0]));
    act(&mut g, Action::Pick(hand[1]));
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 1);
    assert_eq!(ids(&g, P0, ZoneKind::Trash).len(), 2);
}

/// "[On Play] Draw 1 card if you have 5 or less cards in your hand." OP05-050 Hina. Counted after
/// she leaves the hand: 5 draw, 6 don't.
#[test]
fn card_op05_050_draws_with_five_cards_or_fewer_in_hand() {
    for (others, draws) in [(5, true), (6, false)] {
        let mut hand = vec!["OP05-050"];
        hand.extend(vec![FILLER; others]);
        let mut g = base().hand(P0, &hand).build();
        play(&mut g, "OP05-050");
        assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), others + usize::from(draws), "{others} cards left in hand");
    }
}

/// "[When Attacking] If you have 3 or less Life cards, add up to 1 DON!! card from your DON!! deck
/// and set it as active." OP05-067 Zorojuro: 3 Life, yes; 4, no.
#[test]
fn card_op05_067_adds_a_don_with_three_life_cards_or_fewer() {
    for (life, adds) in [(3, true), (4, false)] {
        let mut g = base().field(P0, &["OP05-067"]).life(P0, &vec![FILLER; life]).don(P0, 5, 0, 5).build();
        let zoro = uid(&g, P0, ZoneKind::Characters, "OP05-067");
        attack_up_to_block(&mut g, zoro);
        if adds {
            press_labeled(&mut g, "1ActiveDon");
        }
        assert_eq!(g.don(P0).active, if adds { 6 } else { 5 }, "{life} Life cards");
    }
}

/// "[Blocker] ... [On Play]/[On K.O.] Up to 1 of your {Dressrosa} type Characters gains +2000 power
/// during this turn." OP05-090 Riku Doldo the Third. A {Dressrosa} Character, and he is one himself.
#[test]
fn card_op05_090_boosts_a_dressrosa_character_on_play() {
    let mut g = base().hand(P0, &["OP05-090"]).field(P0, &["EB03-030", C2]).build();
    let (viola, riku) = (uid(&g, P0, ZoneKind::Characters, "EB03-030"), uid(&g, P0, ZoneKind::Hand, "OP05-090"));
    act(&mut g, Action::Deploy(riku));
    assert!(has_blocker(&g, riku));
    let c2 = uid(&g, P0, ZoneKind::Characters, C2);
    assert!(picks(&g).contains(&viola) && picks(&g).contains(&riku), "a {{Dressrosa}} Character, he is one too");
    assert!(!picks(&g).contains(&c2), "not a vanilla Character of another type");
    let before = g.power(viola);
    act(&mut g, Action::Pick(viola));
    assert_eq!(g.power(viola), before + 2000);
}
