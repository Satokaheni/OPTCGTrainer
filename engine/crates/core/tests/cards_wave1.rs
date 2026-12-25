//! Wave 1 pieces, each with a real card and its own words (`data/card_text.jsonl`): the three
//! targets `PowerXOrLess`, `ActiveOnly` and `RestedOnly`, the conditions `details.LifeXOrLess` and
//! `proc.DonX`, then the effects. Sim lines are from 1.46b `GameplayLogicScript.cs`.

use optcg_cards::testing::{real_db, test_db};
use optcg_cards::{CardDb, repo_path};
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::events::Event;
use optcg_core::EndReason;
use optcg_core::phase::Phase;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{ActedStep, Game, Seat, Uid, ZoneKind};
use serde_json::json;

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
/// Mohji, a vanilla cost-1 Character.
const FILLER: &str = "OP02-060";
/// Vanilla Characters by power: Otama 0, Mr.1 1000, Nami 2000, Doma 3000, Koala 4000, Marco 5000.
const OTAMA: &str = "OP01-006";
const MR1: &str = "OP02-063";
const NAMI: &str = "OP01-016";
const DOMA: &str = "EB01-005";
const KOALA: &str = "EB05-041";
const MARCO: &str = "OP01-023";
/// Rocks and Buggy, two Leaders with no ability that these tests touch.
const ROCKS: &str = "OP17-039";
const BUGGY: &str = "OP09-042";

fn button(kind: ButtonKind) -> Action {
    Action::Button { kind, choice: -1 }
}

fn base() -> Scenario {
    base_for([ROCKS, BUGGY])
}

fn base_for(leaders: [&str; 2]) -> Scenario {
    let deck = [FILLER; 8];
    Scenario::new(real_db(), leaders)
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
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

/// The cards the player may pick now, in the order they are offered.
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

/// Presses the offered button of `kind`, whatever its choice number.
fn press(g: &mut Game, kind: ButtonKind) {
    let b = g
        .decision()
        .options
        .iter()
        .copied()
        .find(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind))
        .unwrap_or_else(|| panic!("no {kind:?} button in {:?}", g.decision().options));
    act(g, b);
}

fn refused(g: &mut Game, a: Action) -> bool {
    g.clone().apply(&a).is_err()
}

fn play(g: &mut Game, id: &str) -> Vec<Event> {
    let card = uid(g, P0, ZoneKind::Hand, id);
    act(g, Action::Deploy(card))
}

/// `data/card_text.jsonl`, EB02-027 Vista: "[On Play] Place up to 1 of your opponent's Characters
/// with 1000 power or less at the bottom of the owner's deck." The power is read now (sim 4409),
/// when the choice is offered and again when it is made.
#[test]
fn card_eb02_027_offers_only_enemy_characters_with_1000_power_or_less() {
    let mut g = base()
        .hand(P0, &["EB02-027"])
        .field(P0, &[MR1])
        .field(P1, &[MR1, NAMI, OTAMA, MARCO])
        .build();
    let theirs = ids(&g, P1, ZoneKind::Characters);
    play(&mut g, "EB02-027");
    assert_eq!(
        picks(&g),
        [theirs[0], theirs[2]],
        "1000 and 0 power: not 2000 or 5000, and not their own Mr.1"
    );
    assert!(refused(&mut g, Action::Pick(theirs[1])), "Nami has 2000");
    act(&mut g, Action::Pick(theirs[0]));
    assert_eq!(ids(&g, P1, ZoneKind::Deck).last(), Some(&theirs[0]));
    assert!(done(&g));
}

/// Power now, not printed power: an effect's -3000 makes Nami (2000) one Vista may take, and
/// +3000 on Mr.1 makes it one it may not (sim `CardPower` through 4409). OP08-019: "[Main] Give up
/// to 1 of your opponent's Characters -3000 power during this turn. Then, up to 1 of your
/// Characters gains +3000 power during this turn."
#[test]
fn card_eb02_027_reads_the_power_an_effect_left() {
    let mut g = base()
        .hand(P0, &["OP08-019", "EB02-027"])
        .field(P0, &[DOMA])
        .field(P1, &[NAMI, MR1, MARCO])
        .build();
    let (nami, mr1) = {
        let c = ids(&g, P1, ZoneKind::Characters);
        (c[0], c[1])
    };
    let event = uid(&g, P0, ZoneKind::Hand, "OP08-019");
    act(&mut g, Action::Activate { card: event, choice: 0 });
    act(&mut g, Action::Pick(nami));
    let own = ids(&g, P0, ZoneKind::Characters)[0];
    act(&mut g, Action::Pick(own));
    assert_eq!(g.power(nami), -1000, "negative power is allowed");
    play(&mut g, "EB02-027");
    assert_eq!(picks(&g), [nami, mr1], "-1000 and 1000 are both 1000 or less");
}

/// DON!! counts in its owner's turn only (sim 26863): during the opponent's turn the Character with
/// 2 DON!! is 3000, in its own turn 5000. EB02-007: "[Trigger] K.O. up to 1 of your opponent's
/// Characters with 4000 power or less." Here it is used in the opponent's turn, from Life.
#[test]
fn card_eb02_007_trigger_counts_the_given_don_in_the_turn_of_its_owner() {
    let mut g = base()
        .turn(4, P1)
        .life(P0, &["EB02-007", FILLER])
        .field(P1, &[DOMA, KOALA, MARCO])
        .build();
    let (doma, koala, marco) = {
        let c = ids(&g, P1, ZoneKind::Characters);
        (c[0], c[1], c[2])
    };
    act(&mut g, Action::AttachDon(doma));
    act(&mut g, Action::AttachDon(doma));
    assert_eq!(g.power(doma), 5000, "3000 and 2 DON!! in its owner's turn");
    let (mine, theirs) = (leader(&g, P1), leader(&g, P0));
    act(&mut g, Action::Attack(mine));
    act(&mut g, Action::Pick(theirs));
    act(&mut g, button(ButtonKind::NoBlocker));
    act(&mut g, button(ButtonKind::ResolveAttack));
    assert_eq!(g.phase(), Phase::LifeTrigger);
    act(&mut g, button(ButtonKind::Trigger));
    assert_eq!(
        picks(&g),
        [koala],
        "4000 is in; Doma has 5000 now and Marco 5000"
    );
    let _ = marco;
}

/// The same Doma in the other player's turn: its DON!! count for nothing, so EB02-007's [Main],
/// "K.O. up to 1 of your opponent's Characters with 3000 power or less", may take it.
#[test]
fn card_eb02_007_main_ignores_don_given_to_the_opponents_character() {
    let mut g = base()
        .turn(4, P1)
        .hand(P0, &["EB02-007"])
        .field(P1, &[DOMA, MARCO])
        .build();
    let (doma, marco) = {
        let c = ids(&g, P1, ZoneKind::Characters);
        (c[0], c[1])
    };
    act(&mut g, Action::AttachDon(doma));
    act(&mut g, Action::AttachDon(doma));
    assert_eq!(g.power(doma), 5000);
    act(&mut g, Action::EndTurn);
    assert_eq!(g.turn_player(), P0);
    assert_eq!(g.power(doma), 3000, "the DON!! count in their owner's turn only");
    let event = uid(&g, P0, ZoneKind::Hand, "EB02-007");
    act(&mut g, Action::Activate { card: event, choice: 0 });
    let mine = leader(&g, P0);
    act(&mut g, Action::Pick(mine));
    press(&mut g, ButtonKind::SelectFriendlyTargets);
    assert_eq!(picks(&g), [doma], "3000 is in, Marco's 5000 is not");
    let _ = marco;
}

fn cancel() -> Action {
    button(ButtonKind::Cancel)
}

/// `data/card_text.jsonl`, EB01-004 Koza: "[When Attacking] You may give your 1 active Leader
/// -5000 power during this turn: Give up to 1 of your opponent's Characters -3000 power during
/// this turn." The Leader must be active (sim 4546); a rested Leader leaves only Cancel.
#[test]
fn card_eb01_004_needs_an_active_leader_to_pay_with() {
    let attack = |rested: bool| {
        let mut s = base().field(P0, &["EB01-004"]).field(P1, &[DOMA]);
        if rested {
            s = s.rest_leader(P0);
        }
        let mut g = s.build();
        let koza = ids(&g, P0, ZoneKind::Characters)[0];
        let theirs = leader(&g, P1);
        act(&mut g, Action::Attack(koza));
        act(&mut g, Action::Pick(theirs));
        g
    };
    let mut g = attack(false);
    let (mine, doma) = (leader(&g, P0), ids(&g, P1, ZoneKind::Characters)[0]);
    assert_eq!(picks(&g), [mine]);
    act(&mut g, Action::Pick(mine));
    assert_eq!(picks(&g), [doma]);
    act(&mut g, Action::Pick(doma));
    assert_eq!((g.power(mine), g.power(doma)), (0, 0));

    let g = attack(true);
    assert!(picks(&g).is_empty(), "a rested Leader can't pay");
    assert_eq!(g.decision().options, [cancel()]);
}

/// `data/card_text.jsonl`, EB01-016 Bingou: "[Activate: Main] You may rest this Character: K.O. up to
/// 1 of your opponent's rested Characters with a cost of 1 or less." Only a rested one (sim 4550).
#[test]
fn card_eb01_016_may_only_ko_a_rested_character() {
    let mut g = base()
        .field(P0, &["EB01-016"])
        .field(P1, &[FILLER])
        .rested_field(P1, &[MR1, MARCO])
        .build();
    let bingou = ids(&g, P0, ZoneKind::Characters)[0];
    let theirs = ids(&g, P1, ZoneKind::Characters);
    act(&mut g, Action::Activate { card: bingou, choice: 0 });
    assert_eq!(picks(&g), [theirs[1]], "Mohji is active, Marco costs 3");
    assert!(refused(&mut g, Action::Pick(theirs[0])));
    act(&mut g, Action::Pick(theirs[1]));
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&theirs[1]));
    assert!(g.card(bingou).rested, "the price was paid");
}

/// No effect asks anything: the player is back at the Main Phase.
fn done(g: &Game) -> bool {
    g.decision().options.contains(&Action::EndTurn)
}

fn hand_size(g: &Game, seat: Seat) -> usize {
    ids(g, seat, ZoneKind::Hand).len()
}

/// Attacks `target` with `attacker` and answers no Blocker, so the Counter Step waits.
fn to_counter_step(g: &mut Game, attacker: Uid, target: Uid) {
    act(g, Action::Attack(attacker));
    act(g, Action::Pick(target));
    act(g, button(ButtonKind::NoBlocker));
    assert_eq!(g.phase(), Phase::Counter);
}

/// `data/card_text.jsonl`, P-047 Monkey.D.Luffy (Leader): "[DON!! x1] [When Attacking] Draw 1 card
/// if you have 3 or less cards in your hand." Without a DON!! given to it nothing is queued (sim
/// 2776, 3244); the 4th card in hand stops the draw as before.
#[test]
fn card_p_047_needs_a_don_given_to_the_leader() {
    let attack = |don: u8, hand: usize| {
        let mut g = base_for(["P-047", BUGGY]).hand(P0, &vec![FILLER; hand]).build();
        let (me, them) = (leader(&g, P0), leader(&g, P1));
        for _ in 0..don {
            act(&mut g, Action::AttachDon(me));
        }
        act(&mut g, Action::Attack(me));
        act(&mut g, Action::Pick(them));
        hand_size(&g, P0)
    };
    assert_eq!(attack(0, 3), 3, "no DON!! given: the effect isn't queued");
    assert_eq!(attack(1, 3), 4);
    assert_eq!(attack(2, 3), 4, "x1 is at least 1");
    assert_eq!(attack(1, 4), 4, "the hand condition still holds");
}

/// `data/card_text.jsonl`, ST21-004 Jewelry Bonney: "[DON!! x2] [On K.O.] Draw 1 card." The sim
/// reads the DON!! when it queues the effect, with the card still on the field (`ResolvePendingKOs`
/// 14829); by the time it resolves the card is in the trash with no DON!! and nothing asks again.
#[test]
fn card_st21_004_on_ko_is_read_with_its_don_still_given() {
    let ko = |don: u8| {
        let mut g = base().field(P0, &["ST21-004"]).field(P1, &[MARCO]).build();
        let bonney = ids(&g, P0, ZoneKind::Characters)[0];
        let (me, them) = (leader(&g, P0), leader(&g, P1));
        for _ in 0..don {
            act(&mut g, Action::AttachDon(bonney));
        }
        // Resting it by an attack that fails, so the opponent's Leader may attack it.
        act(&mut g, Action::Attack(bonney));
        act(&mut g, Action::Pick(them));
        act(&mut g, button(ButtonKind::NoBlocker));
        act(&mut g, button(ButtonKind::ResolveAttack));
        act(&mut g, Action::EndTurn);
        assert_eq!(g.turn_player(), P1);
        let before = hand_size(&g, P0);
        act(&mut g, Action::Attack(them));
        act(&mut g, Action::Pick(bonney));
        act(&mut g, button(ButtonKind::NoBlocker));
        act(&mut g, button(ButtonKind::ResolveAttack));
        assert!(ids(&g, P0, ZoneKind::Trash).contains(&bonney), "K.O.'d at 3000");
        let _ = me;
        (hand_size(&g, P0) - before, g.don(P0).rested)
    };
    assert_eq!(ko(2), (1, 2), "drew 1, and the 2 DON!! came back rested");
    assert_eq!(ko(1).0, 0, "one DON!! is short");
    assert_eq!(ko(0).0, 0);
}

/// `data/card_text.jsonl`, EB02-003 Tony Tony.Chopper: "[DON!! x2] [Opponent's Turn] This Character
/// gains +2000 power." A passive in force only while 2 DON!! are given, so it ends when they go.
#[test]
fn card_eb02_003_gains_power_in_the_opponents_turn_with_2_don() {
    let power_in_their_turn = |don: u8| {
        let mut g = base().field(P0, &["EB02-003"]).build();
        let chopper = ids(&g, P0, ZoneKind::Characters)[0];
        assert_eq!(g.power(chopper), 3000);
        for _ in 0..don {
            act(&mut g, Action::AttachDon(chopper));
        }
        act(&mut g, Action::EndTurn);
        g.power(chopper)
    };
    assert_eq!(power_in_their_turn(0), 3000);
    assert_eq!(power_in_their_turn(1), 3000);
    assert_eq!(power_in_their_turn(2), 5000);
}

/// `data/card_text.jsonl`, ST29-001 Monkey.D.Luffy (Leader): "[When Attacking] If you have 2 or less
/// Life cards, draw 1 card and trash 1 card from your hand." Step 1 is required: with 3 Life the
/// effect ends there, with no draw and nothing to trash (sim 4071, 735-747).
#[test]
fn card_st29_001_draws_and_trashes_at_2_or_less_life() {
    let attack = |life: usize| {
        let mut g = base_for(["ST29-001", BUGGY])
            .life(P0, &vec![FILLER; life])
            .hand(P0, &[MR1, NAMI])
            .build();
        let (me, them) = (leader(&g, P0), leader(&g, P1));
        act(&mut g, Action::Attack(me));
        act(&mut g, Action::Pick(them));
        g
    };
    for life in [3, 4] {
        let g = attack(life);
        assert_eq!(hand_size(&g, P0), 2, "{life} Life: nothing drawn");
        assert_eq!(g.phase(), Phase::Blocker, "and nothing to trash");
    }
    for life in [0, 1, 2] {
        let mut g = attack(life);
        assert_eq!(hand_size(&g, P0), 3, "{life} Life: drew 1");
        let hand = ids(&g, P0, ZoneKind::Hand);
        assert_eq!(picks(&g), hand, "and now trashes 1 of 3");
        act(&mut g, Action::Pick(hand[0]));
        assert_eq!(hand_size(&g, P0), 2);
        assert!(ids(&g, P0, ZoneKind::Trash).contains(&hand[0]));
    }
}

/// `data/card_text.jsonl`, OP07-115: "[Counter] If you have 2 or less Life cards, up to 1 of your
/// Leader or Character cards gains +3000 power during this battle." In the opponent's turn the
/// Life that counts is its owner's (sim 4071 reads the effect's player, `aca.iPlayerID`).
#[test]
fn card_op07_115_counter_counts_its_owners_life_in_the_opponents_turn() {
    let counter = |life: usize| {
        let mut g = base()
            .turn(4, P1)
            .hand(P0, &["OP07-115"])
            .life(P0, &vec![FILLER; life])
            .life(P1, &[FILLER, FILLER, FILLER, FILLER, FILLER])
            .field(P1, &[MARCO])
            .build();
        let event = uid(&g, P0, ZoneKind::Hand, "OP07-115");
        let (me, marco) = (leader(&g, P0), ids(&g, P1, ZoneKind::Characters)[0]);
        to_counter_step(&mut g, marco, me);
        act(&mut g, Action::Pick(event));
        (g, me)
    };
    let (mut g, me) = counter(2);
    assert_eq!(picks(&g), [me]);
    act(&mut g, Action::Pick(me));
    assert_eq!(g.power(me), 8000);
    let (g, me) = counter(3);
    assert_eq!(g.power(me), 5000, "3 Life: the step is skipped");
    assert!(picks(&g).is_empty());
}

/// The dump lines of `ids`, with `edit` applied to each card's definition.
fn dump_db(ids: &[&str], edit: impl Fn(&str, &mut serde_json::Value)) -> std::sync::Arc<CardDb> {
    let dump = std::fs::read_to_string(repo_path("data/cards_dump.jsonl")).expect("the dump");
    let mut lines = String::new();
    for line in dump.lines().map(|l| l.trim_start_matches('\u{feff}')) {
        let Some((id, text)) = line.split_once('\t') else {
            continue;
        };
        if ids.contains(&id) {
            let mut v: serde_json::Value = serde_json::from_str(text).expect("a dump line");
            edit(id, &mut v["cardDefinition"]);
            lines.push_str(&format!("{id}\t{v}\n"));
        }
    }
    test_db(&lines)
}

fn don_of(g: &Game, seat: Seat) -> (u8, u8, u8) {
    let d = g.don(seat);
    (d.active, d.rested, d.deck)
}

/// `data/card_text.jsonl`, EB01-007 Yamato: "[Activate: Main] [Once Per Turn] Give up to 1 rested
/// DON!! card to your Leader or 1 of your Characters." One rested DON!! leaves the cost area for the
/// card (sim `AttachRestedDon_Internal` 10680), and gives +1000 in its owner's turn.
#[test]
fn card_eb01_007_gives_a_rested_don_to_the_chosen_card() {
    let mut g = base()
        .field(P0, &["EB01-007", MR1])
        .don(P0, 6, 2, 2)
        .build();
    let (yamato, mr1) = {
        let c = ids(&g, P0, ZoneKind::Characters);
        (c[0], c[1])
    };
    let me = leader(&g, P0);
    act(&mut g, Action::Activate { card: yamato, choice: 0 });
    assert_eq!(picks(&g), [me, yamato, mr1], "Leader and Characters of its owner");
    let ev = act(&mut g, Action::Pick(mr1));
    assert_eq!(g.card(mr1).don, 1);
    assert_eq!(don_of(&g, P0), (6, 1, 2), "a rested one went; active ones were not touched");
    assert_eq!(g.power(mr1), 2000);
    assert!(ev.contains(&Event::RestedDonAttached { target: mr1, by: P0 }));
    assert!(done(&g));
}

/// With no rested DON!! nothing is asked and nothing is given (sim 1498: no error).
#[test]
fn card_eb01_007_with_no_rested_don_asks_nothing() {
    let mut g = base().field(P0, &["EB01-007"]).don(P0, 10, 0, 0).build();
    let yamato = ids(&g, P0, ZoneKind::Characters)[0];
    act(&mut g, Action::Activate { card: yamato, choice: 0 });
    assert!(done(&g));
    assert_eq!(g.card(yamato).don + g.card(leader(&g, P0)).don, 0);
    assert_eq!(don_of(&g, P0), (10, 0, 0));
}

/// `data/card_text.jsonl`, EB02-049 Monkey.D.Garp: "[On Play] Give up to 2 rested DON!! cards to 1 of
/// your Leader." Two steps of one card each; the 5 DON!! paid for him lie rested by then.
#[test]
fn card_eb02_049_gives_two_rested_don_to_the_leader_in_two_steps() {
    let mut g = base().hand(P0, &["EB02-049"]).don(P0, 5, 0, 5).build();
    let me = leader(&g, P0);
    play(&mut g, "EB02-049");
    assert_eq!(picks(&g), [me]);
    act(&mut g, Action::Pick(me));
    assert_eq!(picks(&g), [me], "the second step, for the same Leader");
    act(&mut g, Action::Pick(me));
    assert_eq!((g.card(me).don, g.don(P0).rested), (2, 3));
    assert!(done(&g));
}

/// `data/card_text.jsonl`, OP08-001 Tony Tony.Chopper (Leader): "[Activate: Main] [Once Per Turn]
/// Give up to 3 of your {Animal} or {Drum Kingdom} type Characters up to 1 rested DON!! card each."
/// The cards chosen are capped by the rested DON!!: with 2, a third isn't asked for (sim 32024).
#[test]
fn card_op08_001_gives_up_to_one_rested_don_to_each_animal() {
    let animals = ["OP01-010", "OP01-015", "EB02-001"];
    let run = |rested: u8| {
        let mut g = base_for(["OP08-001", BUGGY])
            .field(P0, &[animals[0], animals[1], animals[2], MARCO])
            .don(P0, 10 - rested, rested, 0)
            .build();
        let (me, chars) = (leader(&g, P0), ids(&g, P0, ZoneKind::Characters));
        act(&mut g, Action::Activate { card: me, choice: 0 });
        (g, chars)
    };
    let (mut g, chars) = run(2);
    assert_eq!(picks(&g), chars[..3], "the Animals, not Marco");
    act(&mut g, Action::Pick(chars[0]));
    act(&mut g, Action::Pick(chars[2]));
    assert!(done(&g), "2 rested DON!!: 2 cards, no third");
    assert_eq!(chars.iter().map(|&c| g.card(c).don).collect::<Vec<_>>(), [1, 0, 1, 0]);
    assert_eq!(don_of(&g, P0), (8, 0, 0));

    let (mut g, chars) = run(5);
    for &c in &chars[..3] {
        act(&mut g, Action::Pick(c));
    }
    assert_eq!(chars.iter().map(|&c| g.card(c).don).collect::<Vec<_>>(), [1, 1, 1, 0]);
    assert_eq!(g.don(P0).rested, 2);
}

/// `data/card_text.jsonl`, OP08-066 Charlotte Brulee: "[On K.O.] Add up to 1 DON!! card from your
/// DON!! deck and rest it." Used in the opponent's turn, it is the owner's DON!! deck that gives
/// (sim 1063, the effect's player). EB01-036 Minochihuahua asks "0 or 1" first. 
#[test]
fn card_op08_066_on_ko_adds_a_rested_don_in_the_opponents_turn() {
    let ko = |don: (u8, u8, u8)| {
        let mut g = base()
            .turn(4, P1)
            .rested_field(P0, &["OP08-066"])
            .field(P1, &[MARCO])
            .don(P0, don.0, don.1, don.2)
            .build();
        let brulee = ids(&g, P0, ZoneKind::Characters)[0];
        let (mine, theirs) = (leader(&g, P0), leader(&g, P1));
        act(&mut g, Action::Attack(theirs));
        act(&mut g, Action::Pick(brulee));
        act(&mut g, button(ButtonKind::NoBlocker));
        let ev = act(&mut g, button(ButtonKind::ResolveAttack));
        assert!(ev.iter().any(|e| matches!(e, Event::KOd { uid } if *uid == brulee)));
        assert_eq!(g.decision().actor, P0, "its owner answers");
        act(&mut g, button(ButtonKind::UseV3OnPlay));
        let _ = mine;
        g
    };
    let g = ko((7, 1, 2));
    assert_eq!(don_of(&g, P0), (7, 2, 1), "P0 gained 1 rested");
    assert_eq!(don_of(&g, P1), (10, 0, 0));
    let g = ko((10, 0, 0));
    assert_eq!(don_of(&g, P0), (10, 0, 0), "an empty DON!! deck gives nothing");
}

/// "Up to n" with fewer than n in the DON!! deck gives what is there (sim 1065 `Min`). The card is
/// EB01-036 with its setting raised to 3, and an {Impel Down} Leader (EB01-021).
#[test]
fn gain_rested_don_gives_what_the_deck_has() {
    let db = dump_db(&["EB01-021", BUGGY, "EB01-036", FILLER], |id, def| {
        if id == "EB01-036" {
            def["actionV3s"][1]["steps"][1]["effect"]["GainRestedDon"] = json!(3);
        }
    });
    let mut g = Scenario::new(db, ["EB01-021", BUGGY])
        .turn(4, P1)
        .rested_field(P0, &["EB01-036"])
        .field(P1, &[FILLER])
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 8, 0, 2)
        .don(P1, 10, 0, 0)
        .build();
    let (mino, theirs) = (ids(&g, P0, ZoneKind::Characters)[0], leader(&g, P1));
    act(&mut g, Action::Attack(theirs));
    act(&mut g, Action::Pick(mino));
    act(&mut g, button(ButtonKind::NoBlocker));
    act(&mut g, button(ButtonKind::ResolveAttack));
    assert_eq!(g.decision().actor, P0);
    let labels = g.decision().labels.clone();
    assert_eq!(labels.len(), 2, "{labels:?}");
    act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: 1 });
    assert_eq!(don_of(&g, P0), (8, 2, 0), "2 of the 3 asked for");
}

fn trash_of(g: &Game, seat: Seat) -> Vec<Uid> {
    ids(g, seat, ZoneKind::Trash)
}

/// `data/card_text.jsonl`, EB02-046 Hildon: "[On Play] Trash 2 cards from the top of your deck and
/// give up to 1 of your opponent's Characters -1 cost during this turn." As an effect it trashes
/// the first card first (sim `MillCard_Internal` 23020), and both players know the cards after.
#[test]
fn card_eb02_046_trashes_the_top_two_and_shows_them() {
    let mut g = base()
        .hand(P0, &["EB02-046"])
        .deck(P0, &[MR1, NAMI, DOMA, FILLER])
        .field(P1, &[MARCO])
        .build();
    let deck = ids(&g, P0, ZoneKind::Deck);
    let ev = play(&mut g, "EB02-046");
    assert_eq!(trash_of(&g, P0), [deck[0], deck[1]], "the first card first");
    assert_eq!(ids(&g, P0, ZoneKind::Deck), [deck[2], deck[3]]);
    for &c in &deck[..2] {
        assert_eq!(g.card(c).known, [optcg_core::knowledge::Knowledge::FULL; 2]);
        assert!(ev.iter().any(|e| matches!(e, Event::Moved { uid, to: ZoneKind::Trash, visible_to: [true, true], .. } if *uid == c)));
    }
    let marco = ids(&g, P1, ZoneKind::Characters)[0];
    assert_eq!(picks(&g), [marco], "then the cost step");
    act(&mut g, Action::Pick(marco));
    assert_eq!(g.cost(marco), 2);
}

/// As an effect it takes what is there: the last card goes, and the player whose deck is empty
/// loses at the next check, as `EmptyDeckCheck` does (sim 32433), while the effect has still to be
/// answered.
#[test]
fn card_eb02_046_with_one_card_left_trashes_it_and_the_deck_runs_out() {
    let mut g = base()
        .hand(P0, &["EB02-046"])
        .deck(P0, &[MR1])
        .field(P1, &[MARCO])
        .build();
    let only = ids(&g, P0, ZoneKind::Deck)[0];
    play(&mut g, "EB02-046");
    assert_eq!(trash_of(&g, P0), [only]);
    let out = g.outcome().expect("the game is over");
    assert_eq!((out.winner, out.reason), (Some(P1), EndReason::DeckOut));
}

/// `data/card_text.jsonl`, EB01-051 Finger Pistol: "[Main] You may trash 2 cards from the top of
/// your deck: K.O. up to 1 of your opponent's Characters with a cost of 5 or less." The trash is
/// the price, so with fewer than 2 cards the Event isn't offered (CR 8-3-1-3, D025); the sim pays
/// what is there and goes on.
#[test]
fn card_eb01_051_is_a_price_of_two_cards() {
    let scene = |deck: &[&str]| {
        let g = base()
            .hand(P0, &["EB01-051"])
            .deck(P0, deck)
            .field(P1, &[MR1])
            .build();
        let event = uid(&g, P0, ZoneKind::Hand, "EB01-051");
        (g, event)
    };
    let (mut g, event) = scene(&[DOMA, NAMI, FILLER]);
    let deck = ids(&g, P0, ZoneKind::Deck);
    act(&mut g, Action::Activate { card: event, choice: 0 });
    assert_eq!(g.decision().options, [cancel(), button(ButtonKind::UseV3OnPlay)]);
    act(&mut g, button(ButtonKind::UseV3OnPlay));
    assert_eq!(trash_of(&g, P0), [event, deck[0], deck[1]]);
    let mr1 = ids(&g, P1, ZoneKind::Characters)[0];
    act(&mut g, Action::Pick(mr1));
    assert!(trash_of(&g, P1).contains(&mr1));

    let (mut g, event) = scene(&[DOMA, NAMI, FILLER]);
    act(&mut g, Action::Activate { card: event, choice: 0 });
    act(&mut g, cancel());
    assert_eq!(ids(&g, P0, ZoneKind::Deck).len(), 3, "Cancel: nothing trashed");

    let (mut g, event) = scene(&[DOMA]);
    assert!(
        g.decision().options.contains(&Action::Activate { card: event, choice: 0 }),
        "an Event may be used when 1 card can't pay for 2: nothing happens (CR 8-5-2)"
    );
    assert!(g.why_not(&Action::Activate { card: event, choice: 0 }).is_none());
    act(&mut g, Action::Activate { card: event, choice: 0 });
    assert_eq!(ids(&g, P0, ZoneKind::Deck).len(), 1, "nothing was trashed from the deck");
    assert!(trash_of(&g, P0) == [event] && !trash_of(&g, P1).contains(&ids(&g, P1, ZoneKind::Characters)[0]), "paid, nothing K.O.'d");
    let (g, event) = scene(&[DOMA, NAMI]);
    assert!(
        g.decision().options.contains(&Action::Activate { card: event, choice: 0 }),
        "exactly 2 can"
    );
}

/// The same card's [Trigger], "Activate this card's [Main] effect", is not offered a step it
/// can't pay: with 1 card in the deck the price step is a no (CR 8-3-1-3, D025), nothing is
/// trashed and nothing is K.O.'d.
#[test]
fn card_eb01_051_trigger_with_one_card_in_the_deck_does_nothing() {
    let run = |deck: &[&str]| {
        let mut g = base()
            .turn(4, P1)
            .life(P0, &["EB01-051", FILLER])
            .deck(P0, deck)
            .field(P1, &[MARCO])
            .field(P0, &[MR1])
            .build();
        let (mine, theirs) = (leader(&g, P1), leader(&g, P0));
        act(&mut g, Action::Attack(mine));
        act(&mut g, Action::Pick(theirs));
        act(&mut g, button(ButtonKind::NoBlocker));
        act(&mut g, button(ButtonKind::ResolveAttack));
        act(&mut g, button(ButtonKind::Trigger));
        g
    };
    let g = run(&[DOMA]);
    assert_eq!(ids(&g, P0, ZoneKind::Deck).len(), 1);
    assert_eq!(ids(&g, P1, ZoneKind::Characters).len(), 1, "no K.O.");
    assert!(done(&g));
    let g = run(&[DOMA, NAMI]);
    assert_eq!(g.decision().options, [cancel(), button(ButtonKind::UseV3OnPlay)]);
}

/// A vanilla cost-10 Character with 12000 power.
const KAIDO: &str = "OP01-094";
/// A {Navy} Leader (Monkey.D.Garp).
const NAVY: &str = "OP02-002";

/// `data/card_text.jsonl`, EB04-042 Alpha: "[On Play] You may trash 3 cards from the top of your deck:
/// Give up to 1 of your opponent's Characters -1 cost during this turn." The step that asks "use
/// this?" is the price itself, so with 2 cards in the deck nothing is asked (D025).
#[test]
fn card_eb04_042_asks_only_when_the_deck_can_pay() {
    let run = |deck: usize| {
        let mut g = base()
            .hand(P0, &["EB04-042"])
            .deck(P0, &vec![FILLER; deck])
            .field(P1, &[MR1])
            .build();
        play(&mut g, "EB04-042");
        g
    };
    let g = run(2);
    assert!(done(&g), "no question, no cost change");
    assert_eq!(ids(&g, P0, ZoneKind::Deck).len(), 2);
    let mut g = run(5);
    assert_eq!(g.decision().options, [cancel(), button(ButtonKind::UseV3OnPlay)]);
    act(&mut g, button(ButtonKind::UseV3OnPlay));
    assert_eq!(ids(&g, P0, ZoneKind::Deck).len(), 2);
    assert_eq!(trash_of(&g, P0).len(), 3);
}

/// `data/card_text.jsonl`, OP10-023 Issho: "[On Play] If your Leader has the {Navy} type, rest up to 2
/// of your opponent's Characters with a cost of 5 or less." A Character that is rested already is
/// skipped (sim 1556); the choice still offers it, and not the cost-10 one.
#[test]
fn card_op10_023_rests_up_to_two_and_skips_a_rested_one() {
    let setup = |leader: &str| {
        base_for([leader, BUGGY])
            .hand(P0, &["OP10-023"])
            .field(P1, &[MR1, NAMI, KAIDO])
            .rested_field(P1, &[MARCO])
            .build()
    };
    let mut g = setup(NAVY);
    let theirs = ids(&g, P1, ZoneKind::Characters);
    play(&mut g, "OP10-023");
    assert_eq!(picks(&g), [theirs[0], theirs[1], theirs[3]]);
    act(&mut g, Action::Pick(theirs[0]));
    let ev = act(&mut g, Action::Pick(theirs[3]));
    assert!(g.card(theirs[0]).rested && !g.card(theirs[1]).rested && !g.card(theirs[2]).rested);
    assert_eq!(
        ev.iter().filter(|e| matches!(e, Event::RestedByEffect { .. })).count(),
        1,
        "only Mr.1 was rested by it"
    );
    assert!(ev.contains(&Event::RestedByEffect { uid: theirs[0] }));
    assert!(done(&g));

    let mut g = setup(BUGGY);
    play(&mut g, "OP10-023");
    assert!(done(&g), "not a {{Navy}} Leader: nothing is asked");
}

/// `data/card_text.jsonl`, OP06-041 The Ark Noah: "[On Play] Rest all of your opponent's
/// Characters." All of them at once, the active ones (sim 1556, `AutoAllMatchingTargets`).
#[test]
fn card_op06_041_rests_every_active_opposing_character() {
    let mut g = base()
        .hand(P0, &["OP06-041"])
        .field(P0, &[DOMA])
        .field(P1, &[MR1, NAMI, KAIDO])
        .rested_field(P1, &[MARCO])
        .build();
    let theirs = ids(&g, P1, ZoneKind::Characters);
    let ev = play(&mut g, "OP06-041");
    assert!(theirs.iter().all(|&c| g.card(c).rested));
    assert!(!g.card(ids(&g, P0, ZoneKind::Characters)[0]).rested, "their own isn't touched");
    let rested: Vec<Uid> = ev
        .iter()
        .filter_map(|e| match *e {
            Event::RestedByEffect { uid } => Some(uid),
            _ => None,
        })
        .collect();
    assert_eq!(rested, theirs[..3], "the active three, in the order they stand");
    assert!(done(&g));
}

/// `data/card_text.jsonl`, OP07-019 Jewelry Bonney (Leader): "[On Your Opponent's Attack] [Once Per
/// Turn] You may rest 1 of your DON!! cards: Rest up to 1 of your opponent's Leader or Character
/// cards." In the opponent's turn, and only an active card (sim 4546).
#[test]
fn card_op07_019_rests_an_active_card_when_attacked() {
    let mut g = base_for(["OP07-019", ROCKS])
        .turn(4, P1)
        .field(P1, &[DOMA, NAMI])
        .don(P0, 5, 0, 5)
        .build();
    let (them, doma, nami) = {
        let c = ids(&g, P1, ZoneKind::Characters);
        (leader(&g, P1), c[0], c[1])
    };
    let me = leader(&g, P0);
    act(&mut g, Action::Attack(doma));
    act(&mut g, Action::Pick(me));
    assert_eq!(g.decision().actor, P0);
    assert_eq!(g.decision().options, [cancel(), button(ButtonKind::UseV3OnPlay)]);
    act(&mut g, button(ButtonKind::UseV3OnPlay));
    assert_eq!(g.don(P0).rested, 1, "the price");
    assert_eq!(picks(&g), [them, nami], "the attacker Doma is rested already");
    act(&mut g, Action::Pick(nami));
    assert!(g.card(nami).rested);
    assert_eq!(g.phase(), Phase::Blocker, "the attack goes on");
}

/// Marco (OP17-015, a {Whitebeard Pirates} Character) and a vanilla Stage.
const MARCO_WB: &str = "OP17-015";
const STAGE: &str = "OP02-048";
const BRULEE: &str = "OP08-066";
const TANAKA: &str = "OP07-008";

/// P1's Leader hits P0's Leader and the top Life card of P0 is `life_top`, whose [Trigger] P0 uses.
fn use_trigger(life_top: &str, field: &[&str], stage: Option<&str>) -> Game {
    let mut mine = field.to_vec();
    mine.extend(stage);
    let mut g = base()
        .turn(4, P1)
        .life(P0, &[life_top, FILLER, FILLER])
        .field(P0, &mine)
        .field(P1, &[KAIDO])
        .build();
    let (a, d) = (leader(&g, P1), leader(&g, P0));
    act(&mut g, Action::Attack(a));
    act(&mut g, Action::Pick(d));
    act(&mut g, button(ButtonKind::NoBlocker));
    act(&mut g, button(ButtonKind::ResolveAttack));
    assert_eq!(g.phase(), Phase::LifeTrigger);
    act(&mut g, button(ButtonKind::Trigger));
    g
}

/// `data/card_text.jsonl`, OP07-008 Mr. Tanaka: "[Trigger] Play this card." The card is in no area
/// while its [Trigger] runs (CR 10-1-5-3, D010); it is played from there, and stays on the field
/// when the effects settle instead of being trashed with the rest.
#[test]
fn card_op07_008_trigger_plays_the_card_from_no_area() {
    let mut g = use_trigger(TANAKA, &[DOMA], None);
    assert!(done(&g), "nothing to ask with room");
    let tanaka = uid(&g, P0, ZoneKind::Characters, TANAKA);
    assert_eq!(ids(&g, P0, ZoneKind::Characters).len(), 2);
    assert!(trash_of(&g, P0).is_empty());
    assert_eq!(ids(&g, P0, ZoneKind::Life).len(), 2);
    assert!(g.card(tanaka).sick, "played this turn");
    let _ = &mut g;
}

/// With 5 Characters the player first picks one of them to trash, or Cancels (sim 31914): not a
/// K.O., so Charlotte Brulee's [On K.O.] doesn't start, and the DON!! given to it go back rested.
#[test]
fn card_op07_008_with_a_full_field_trashes_a_character_first() {
    let field = [BRULEE, DOMA, MR1, NAMI, KOALA];
    let mut g = use_trigger(TANAKA, &field, None);
    let mine = ids(&g, P0, ZoneKind::Characters);
    assert_eq!(g.decision().options[0], cancel());
    assert_eq!(picks(&g), mine);
    let ev = act(&mut g, Action::Pick(mine[0]));
    assert!(trash_of(&g, P0).contains(&mine[0]));
    assert!(!ev.iter().any(|e| matches!(e, Event::KOd { .. })));
    assert!(done(&g), "no [On K.O.] question");
    assert_eq!(ids(&g, P0, ZoneKind::Characters).len(), 5);
    assert!(ids(&g, P0, ZoneKind::Characters).contains(&uid(&g, P0, ZoneKind::Characters, TANAKA)));
    assert_eq!(g.don(P0).deck, 0);

    let mut g = use_trigger(TANAKA, &field, None);
    act(&mut g, cancel());
    assert_eq!(ids(&g, P0, ZoneKind::Characters), mine, "nothing changed");
    assert_eq!(trash_of(&g, P0).len(), 1, "the [Trigger] card is trashed, as it always is");
}

/// `data/card_text.jsonl`, OP06-041 The Ark Noah: "[Trigger] Play this card." A Stage replaces the
/// Stage in play, with nothing to choose (CR 3-8-5-1).
#[test]
fn card_op06_041_trigger_replaces_the_stage_in_play() {
    let g = use_trigger("OP06-041", &[DOMA], Some(STAGE));
    let ark = uid(&g, P0, ZoneKind::Stage, "OP06-041");
    assert_eq!(ids(&g, P0, ZoneKind::Stage), [ark]);
    assert_eq!(trash_of(&g, P0).len(), 1, "the old Stage");
    assert!(done(&g));
    let theirs = ids(&g, P1, ZoneKind::Characters)[0];
    assert!(g.card(theirs).rested, "its [On Play] rested the active Characters");
}

/// `data/card_text.jsonl`, OP17-015 Marco: "[On K.O.] You may trash 1 card with a type including
/// "Whitebeard Pirates" from your hand: Play this Character card from your trash." The card is in
/// the trash when the effect resolves (sim 26126 `MoveTrashCardToDeploy`).
#[test]
fn card_op17_015_on_ko_plays_itself_back_from_the_trash() {
    let ko = |hand: &[&str]| {
        let mut g = base()
            .turn(4, P1)
            .hand(P0, hand)
            .rested_field(P0, &[MARCO_WB])
            .field(P1, &[KAIDO])
            .build();
        let (kaido, marco) = (ids(&g, P1, ZoneKind::Characters)[0], ids(&g, P0, ZoneKind::Characters)[0]);
        act(&mut g, Action::Attack(kaido));
        act(&mut g, Action::Pick(marco));
        act(&mut g, button(ButtonKind::NoBlocker));
        act(&mut g, button(ButtonKind::ResolveAttack));
        (g, marco)
    };
    let (mut g, marco) = ko(&[DOMA, FILLER]);
    assert_eq!(trash_of(&g, P0), [marco], "K.O.'d first");
    assert_eq!(picks(&g), [ids(&g, P0, ZoneKind::Hand)[0]], "only a Whitebeard card pays");
    let doma = picks(&g)[0];
    let ev = act(&mut g, Action::Pick(doma));
    assert_eq!(ids(&g, P0, ZoneKind::Characters), [marco]);
    assert_eq!(trash_of(&g, P0), [doma]);
    assert!(ev.contains(&Event::Played { uid: marco, from: ZoneKind::Trash }));
    assert!(!g.card(marco).rested, "DeploysRested is off");

    let (mut g, marco) = ko(&[FILLER]);
    assert!(picks(&g).is_empty());
    act(&mut g, cancel());
    assert_eq!(trash_of(&g, P0), [marco]);
}

/// "An effect that plays itself twice, or whose card has left the place, does nothing" (sim 1334):
/// the second DeploySelf finds the card on the field. It asks no Character to trash either, though
/// the field is full by then (the sim asks for a card it doesn't then play; the engine doesn't).
#[test]
fn deploying_itself_twice_plays_it_once_and_asks_nothing() {
    let db = dump_db(&[ROCKS, BUGGY, TANAKA, FILLER, DOMA], |id, def| {
        if id == TANAKA {
            let again = def["actionV3s"][1]["steps"][0].clone();
            def["actionV3s"][1]["steps"].as_array_mut().unwrap().push(again);
        }
    });
    let mut g = Scenario::new(db, [ROCKS, BUGGY])
        .turn(4, P1)
        .life(P0, &[TANAKA, FILLER, FILLER])
        .field(P0, &[DOMA, DOMA, DOMA, DOMA])
        .field(P1, &[DOMA])
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .build();
    let (a, d) = (leader(&g, P1), leader(&g, P0));
    act(&mut g, Action::Attack(a));
    act(&mut g, Action::Pick(d));
    act(&mut g, button(ButtonKind::NoBlocker));
    act(&mut g, button(ButtonKind::ResolveAttack));
    act(&mut g, button(ButtonKind::Trigger));
    assert!(done(&g));
    assert_eq!(ids(&g, P0, ZoneKind::Characters).len(), 5);
    assert_eq!(trash_of(&g, P0).len(), 0);
}

// The nine Leaders -----------------------------------------------------------------------------

/// A {FILM} Character (OP01-005 Uta) and a {Thriller Bark Pirates} Character of cost 1 (Perona).
const FILM_UTA: &str = "OP01-005";
const PERONA: &str = "OP01-077";

fn attack_with_leader(g: &mut Game) {
    let (me, them) = (leader(g, P0), leader(g, P1));
    act(g, Action::Attack(me));
    act(g, Action::Pick(them));
}

/// `data/card_text.jsonl`, OP06-001 Uta (Leader): "[When Attacking] You may trash 1 {FILM} type card
/// from your hand: Give up to 1 of your opponent's Characters -2000 power during this turn. Then,
/// add up to 1 DON!! card from your DON!! deck and rest it." The last is a choice of 0 or 1, and
/// the button says what it does in plain words.
#[test]
fn leader_op06_001_trashes_a_film_card_to_shrink_a_character_and_add_a_rested_don() {
    let run = |add: i8| {
        let mut g = base_for(["OP06-001", BUGGY])
            .hand(P0, &[FILM_UTA, FILLER])
            .field(P1, &[DOMA])
            .don(P0, 7, 0, 3)
            .build();
        let (film, doma) = (ids(&g, P0, ZoneKind::Hand)[0], ids(&g, P1, ZoneKind::Characters)[0]);
        attack_with_leader(&mut g);
        assert_eq!(picks(&g), [film], "only the {{FILM}} card pays");
        act(&mut g, Action::Pick(film));
        act(&mut g, Action::Pick(doma));
        assert_eq!(g.power(doma), 1000);
        assert_eq!(g.decision().labels, ["Choose Choice.0RestedDon", "Choose Choice.1RestedDon"]);
        act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: add });
        g
    };
    let g = run(1);
    assert_eq!(don_of(&g, P0), (7, 1, 2));
    assert_eq!(g.phase(), Phase::Blocker);
    let g = run(0);
    assert_eq!(don_of(&g, P0), (7, 0, 3), "up to 1: none is allowed");
    assert_eq!(g.phase(), Phase::Blocker);
}

/// `data/card_text.jsonl`, OP06-021 Perona (Leader): "[Activate: Main] [Once Per Turn] Choose one:
/// Rest up to 1 of your opponent's Characters with a cost of 4 or less. / Give up to 1 of your
/// opponent's Characters -1 cost during this turn." The rest takes an active one only (sim 4546).
#[test]
fn leader_op06_021_chooses_between_resting_and_a_cost_cut() {
    let scene = || {
        base_for(["OP06-021", BUGGY])
            .field(P1, &[MR1, NAMI, KAIDO])
            .rested_field(P1, &[DOMA])
            .build()
    };
    let mut g = scene();
    let (me, theirs) = (leader(&g, P0), ids(&g, P1, ZoneKind::Characters));
    act(&mut g, Action::Activate { card: me, choice: 0 });
    assert_eq!(g.decision().options.len(), 3, "Cancel and the two choices");
    act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: 0 });
    assert_eq!(picks(&g), [theirs[0], theirs[1]], "not the cost-10 one, not the rested one");
    act(&mut g, Action::Pick(theirs[0]));
    assert!(g.card(theirs[0]).rested);
    assert_eq!(g.cost(theirs[1]), 1, "the second branch didn't run");
    assert!(done(&g));
    assert!(!g.decision().options.contains(&Action::Activate { card: me, choice: 0 }), "once per turn");

    let mut g = scene();
    act(&mut g, Action::Activate { card: me, choice: 0 });
    act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: 1 });
    act(&mut g, Action::Pick(theirs[2]));
    assert_eq!(g.cost(theirs[2]), 9);
    assert!(!g.card(theirs[2]).rested);
}

/// `data/card_text.jsonl`, OP06-080 Gecko Moria (Leader): "[DON!! x1] [When Attacking] You may rest
/// 2 of your DON!! cards and trash 1 card from your hand: Trash 2 cards from the top of your deck
/// and play up to 1 {Thriller Bark Pirates} type Character card with a cost of 4 or less from your
/// trash." A DON!! given to the Leader is needed to start it.
#[test]
fn leader_op06_080_mills_two_and_plays_a_thriller_bark_character_from_the_trash() {
    let scene = || {
        base_for(["OP06-080", BUGGY])
            .hand(P0, &[FILLER])
            .deck(P0, &[PERONA, MR1, FILLER, FILLER, FILLER])
            .don(P0, 6, 0, 4)
            .build()
    };
    let mut g = scene();
    attack_with_leader(&mut g);
    assert_eq!(g.phase(), Phase::Blocker, "no DON!! given to the Leader: nothing starts");

    let mut g = scene();
    let (me, perona) = (leader(&g, P0), ids(&g, P0, ZoneKind::Deck)[0]);
    act(&mut g, Action::AttachDon(me));
    attack_with_leader(&mut g);
    assert_eq!(g.decision().options, [cancel(), button(ButtonKind::UseV3OnPlay)]);
    act(&mut g, button(ButtonKind::UseV3OnPlay));
    assert_eq!(g.don(P0).rested, 2);
    let card = ids(&g, P0, ZoneKind::Hand)[0];
    act(&mut g, Action::Pick(card));
    assert_eq!(trash_of(&g, P0).len(), 3, "the hand card and the 2 from the deck");
    assert_eq!(picks(&g), [perona], "Perona is the only {{Thriller Bark Pirates}} card in the trash");
    act(&mut g, Action::Pick(perona));
    assert_eq!(ids(&g, P0, ZoneKind::Characters), [perona]);
    assert!(!trash_of(&g, P0).contains(&perona));
}

/// `data/card_text.jsonl`, OP07-079 Rob Lucci (Leader): "[When Attacking] You may trash 2 cards
/// from the top of your deck: Give up to 1 of your opponent's Characters -1 cost during this turn."
/// With 1 card in the deck the price can't be paid and nothing is asked (CR 8-3-1-3, D025).
#[test]
fn leader_op07_079_pays_2_cards_from_the_deck_to_cut_a_cost() {
    let scene = |deck: &[&str]| {
        base_for(["OP07-079", BUGGY]).deck(P0, deck).field(P1, &[NAMI]).build()
    };
    let mut g = scene(&[MR1, DOMA, FILLER]);
    let nami = ids(&g, P1, ZoneKind::Characters)[0];
    attack_with_leader(&mut g);
    assert_eq!(g.decision().options, [cancel(), button(ButtonKind::UseV3OnPlay)]);
    act(&mut g, button(ButtonKind::UseV3OnPlay));
    assert_eq!(trash_of(&g, P0).len(), 2);
    act(&mut g, Action::Pick(nami));
    assert_eq!(g.cost(nami), 0);

    let mut g = scene(&[MR1]);
    attack_with_leader(&mut g);
    assert_eq!(g.phase(), Phase::Blocker, "not asked");
    assert_eq!(ids(&g, P0, ZoneKind::Deck).len(), 1);
}

/// `data/card_text.jsonl`, ST11-001 Uta (Leader): "[DON!! x1] [When Attacking] [Once Per Turn]
/// Reveal 1 card from the top of your deck and add up to 1 {FILM} type card to your hand. Then,
/// place the rest at the bottom of your deck."
#[test]
fn leader_st11_001_needs_a_don_to_reveal_the_top_card() {
    let run = |top: &str, don: u8| {
        let mut g = base_for(["ST11-001", BUGGY]).deck(P0, &[top, FILLER, FILLER]).build();
        let (me, card) = (leader(&g, P0), ids(&g, P0, ZoneKind::Deck)[0]);
        for _ in 0..don {
            act(&mut g, Action::AttachDon(me));
        }
        attack_with_leader(&mut g);
        // "Add up to 1 {FILM} type card": the player takes it, or may leave it.
        if g.decision().options.contains(&Action::Pick(card)) {
            act(&mut g, Action::Pick(card));
        } else if let Some(i) = g.decision().labels.iter().position(|l| l == "Done choosing") {
            let done = g.decision().options[i];
            act(&mut g, done);
        }
        if g.decision().options.contains(&button(ButtonKind::FinalizeTopDeck)) {
            act(&mut g, button(ButtonKind::FinalizeTopDeck));
        }
        (g, card)
    };
    let (g, film) = run(FILM_UTA, 1);
    assert!(ids(&g, P0, ZoneKind::Hand).contains(&film), "the {{FILM}} card went to hand");
    let (g, other) = run(MR1, 1);
    assert_eq!(ids(&g, P0, ZoneKind::Deck).last(), Some(&other), "another card goes to the bottom");
    let (g, top) = run(FILM_UTA, 0);
    assert_eq!(ids(&g, P0, ZoneKind::Deck)[0], top, "no DON!! given: nothing was revealed");
    assert_eq!(g.phase(), Phase::Blocker);
}

/// The cards trashed from the deck are known to both from then on: both views list them in the
/// trash, neither counts them among the cards it can't account for, and a seat copy keeps them.
#[test]
fn milled_cards_are_known_to_both_in_the_views_and_the_seat_copies() {
    let mut g = base()
        .hand(P0, &["EB02-046"])
        .deck(P0, &[MR1, NAMI, DOMA, KOALA])
        .field(P1, &[MARCO])
        .build();
    let db = g.db().clone();
    let (mr1, nami) = (db.idx(MR1).unwrap(), db.idx(NAMI).unwrap());
    play(&mut g, "EB02-046");
    for seat in [P0, P1] {
        let v = g.view(seat);
        let side = if seat == P0 { &v.me } else { &v.opp };
        assert_eq!(side.trash, [mr1, nami], "{seat:?} sees the cards, in the order they went");
        assert_eq!(side.deck_count, 2);
        let pool = if seat == P0 { &v.my_pool } else { &v.opp_pool };
        assert_eq!(pool.get(&mr1).copied().unwrap_or(0), 0, "{seat:?} can account for Mr.1");
        assert_eq!(pool.get(&nami).copied().unwrap_or(0), 0);
        let copy = g.seat_copy(seat, 11);
        let in_trash: Vec<_> = copy.zone(P0, ZoneKind::Trash).into_iter().map(|(_, c)| c).collect();
        assert_eq!(in_trash, [mr1, nami], "a seat copy keeps the open cards");
        assert_eq!(copy.view(seat), g.view(seat));
    }
}

/// `data/card_text.jsonl`, OP11-098 Blue Hole: "[Main] You may trash 3 cards from the top of your
/// deck: K.O. up to 1 of your opponent's Characters with a cost of 2 or less." The data offers it
/// as a choice between Cancel and Mill. An Event whose price the deck can't pay is used all the same,
/// and nothing happens (CR 8-5-2, D025).
#[test]
fn card_op11_098_is_offered_to_any_deck() {
    let offered = |deck: usize| {
        let g = base()
            .hand(P0, &["OP11-098"])
            .deck(P0, &vec![FILLER; deck])
            .field(P1, &[MR1])
            .build();
        let event = uid(&g, P0, ZoneKind::Hand, "OP11-098");
        g.decision().options.contains(&Action::Activate { card: event, choice: 0 })
    };
    assert!(offered(2));
    assert!(offered(3));
    assert!(offered(5));
}

/// "Then, you may trash 1 card from the top of your deck" is the effect, not a price: OP03-054
/// with its mill raised to 2 and 1 card in the deck trashes that one (sim 877 `Min`).
#[test]
fn an_optional_mill_after_the_effect_takes_what_is_there() {
    let db = dump_db(&[ROCKS, BUGGY, "OP03-054", FILLER, MARCO], |id, def| {
        if id == "OP03-054" {
            def["actionV3s"][0]["steps"][3]["effect"]["MillDeck"] = json!(2);
        }
    });
    let mut g = Scenario::new(db, [ROCKS, BUGGY])
        .turn(4, P1)
        .hand(P0, &["OP03-054"])
        .deck(P0, &[FILLER; 1])
        .deck(P1, &[FILLER; 8])
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .field(P1, &[MARCO])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .build();
    let (event, marco, me) = (
        uid(&g, P0, ZoneKind::Hand, "OP03-054"),
        ids(&g, P1, ZoneKind::Characters)[0],
        leader(&g, P0),
    );
    to_counter_step(&mut g, marco, me);
    act(&mut g, Action::Pick(event));
    act(&mut g, Action::Pick(me));
    assert_eq!(g.decision().options.len(), 2, "No mill, or Mill");
    act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: 1 });
    assert_eq!(trash_of(&g, P0).len(), 2, "the Event and the one card there was");
}

fn acted_steps(g: &mut Game, id: &str) -> Vec<u8> {
    let card = g.db().idx(id).expect("a card");
    let taken = g.take_acted();
    let mut steps: Vec<u8> = taken
        .into_iter()
        .filter(|a: &ActedStep| a.card == card)
        .map(|a| a.step)
        .collect();
    steps.sort_unstable();
    steps
}

/// A step that only pays doesn't count as acting (the replay reads this to see what a card's effect
/// did): resting one's own Leader, or trashing cards from the top of the deck as the price of what
/// follows. The same mill as the effect itself counts. OP10-095 Roronoa Zoro: "[On Play] You may
/// rest 1 of your {Dressrosa} type Leader or Stage cards: K.O. up to 1 of your opponent's
/// Characters with a cost of 4 or less. Then, trash 2 cards from the top of your deck."
#[test]
fn a_rest_of_ones_own_card_and_a_mill_that_pays_are_prices_and_never_acted() {
    let mut g = base_for(["EB01-040", BUGGY])
        .hand(P0, &["OP10-095"])
        .field(P1, &[MR1])
        .build();
    g.set_track_acts(true);
    let (me, mr1) = (leader(&g, P0), ids(&g, P1, ZoneKind::Characters)[0]);
    play(&mut g, "OP10-095");
    act(&mut g, Action::Pick(me));
    act(&mut g, Action::Pick(mr1));
    assert!(g.card(me).rested && trash_of(&g, P0).len() == 2);
    assert_eq!(acted_steps(&mut g, "OP10-095"), [1, 2], "not step 0, which rested the Leader");

    let mut g = base_for(["OP07-079", BUGGY]).field(P1, &[NAMI]).build();
    g.set_track_acts(true);
    attack_with_leader(&mut g);
    act(&mut g, button(ButtonKind::UseV3OnPlay));
    let target = ids(&g, P1, ZoneKind::Characters)[0];
    act(&mut g, Action::Pick(target));
    assert_eq!(trash_of(&g, P0).len(), 2);
    assert_eq!(acted_steps(&mut g, "OP07-079"), [2], "the mill that paid is step 1");

    let mut g = base().hand(P0, &["EB02-046"]).field(P1, &[MARCO]).build();
    g.set_track_acts(true);
    play(&mut g, "EB02-046");
    let target = ids(&g, P1, ZoneKind::Characters)[0];
    act(&mut g, Action::Pick(target));
    assert_eq!(acted_steps(&mut g, "EB02-046"), [0, 1], "a mill that is the effect acts");
}
