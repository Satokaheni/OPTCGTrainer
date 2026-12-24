//! The Rocks and Buggy cards that need passives, their conditions, replacement ("instead")
//! effects and turn history, plus the decks' coverage. Each test cites the card's line in
//! `data/card_text.jsonl`.

use optcg_cards::repo_path;

use optcg_cards::testing::real_db;
use optcg_cards::{check_deck, load_deck};
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::events::Event;
use optcg_core::keywords;
use optcg_core::phase::Phase;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const ROCKS: &str = "OP17-039";
const BUGGY: &str = "OP09-042";
/// Mohji, a vanilla cost-1 Character with a 1000 Counter.
const FILLER: &str = "OP02-060";
/// Vanilla Characters of base cost 5 (Vergo) and 6 (Dracule Mihawk).
const VERGO: &str = "OP01-065";
const MIHAWK6: &str = "OP02-055";
/// Vanilla cost-7 Hina, 8000 power.
const HINA: &str = "EB05-026";
const KYO: &str = "OP17-045";

fn button(kind: ButtonKind) -> Action {
    Action::Button { kind, choice: -1 }
}

fn cancel() -> Action {
    button(ButtonKind::Cancel)
}

fn base(leaders: [&str; 2]) -> Scenario {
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

fn offers(g: &Game, a: Action) -> bool {
    g.decision().options.contains(&a)
}

/// `data/card_text.jsonl:2767`, ST25-001 Alvida: "If you have 2 or more Characters with a base cost
/// of 5 or more, this Character gains +1 cost." CR 2-2-4-1: "this Character" is the card in the
/// Character area, so in hand she still costs 4, as in the sim (`V3PassiveInEffect` 3471).
#[test]
fn card_st25_001_gains_1_cost_with_two_base_cost_5_characters() {
    let g = base([BUGGY, ROCKS])
        .field(P0, &["ST25-001", VERGO, MIHAWK6])
        .build();
    let alvida = uid(&g, P0, ZoneKind::Characters, "ST25-001");
    assert_eq!(g.cost(alvida), 5);

    let g = base([BUGGY, ROCKS]).field(P0, &["ST25-001", VERGO]).build();
    let alvida = uid(&g, P0, ZoneKind::Characters, "ST25-001");
    assert_eq!(
        g.cost(alvida),
        4,
        "one Character of base cost 5 is not enough"
    );

    let g = base([BUGGY, ROCKS])
        .hand(P0, &["ST25-001"])
        .field(P0, &[VERGO, MIHAWK6])
        .don(P0, 4, 0, 6)
        .build();
    let alvida = uid(&g, P0, ZoneKind::Hand, "ST25-001");
    assert_eq!(
        g.cost(alvida),
        4,
        "in hand she is a Character card, not a Character"
    );
    assert!(offers(&g, Action::Deploy(alvida)));
}

/// `data/card_text.jsonl:2767`, ST25-001: "[On Play] If your Leader is [Buggy], draw 3 cards and
/// trash 2 cards from your hand." The data's ally-cost settings on this On Play are read only by
/// passives (sim `CanUseV3Action` 2777 checks `AllyCostOrMore`, not `AllyBaseCostOrMore`).
#[test]
fn card_st25_001_on_play_with_a_buggy_leader_draws_3_and_trashes_2() {
    let mut g = base([BUGGY, ROCKS]).hand(P0, &["ST25-001"]).build();
    let alvida = uid(&g, P0, ZoneKind::Hand, "ST25-001");
    act(&mut g, Action::Deploy(alvida));
    let hand = ids(&g, P0, ZoneKind::Hand);
    assert_eq!(hand.len(), 3);
    assert_eq!(
        sorted(&g.decision().options),
        picks_and(&[], &hand),
        "the trash is required"
    );
    act(&mut g, Action::Pick(hand[0]));
    act(&mut g, Action::Pick(hand[2]));
    assert_eq!(ids(&g, P0, ZoneKind::Hand), [hand[1]]);
    assert_eq!(ids(&g, P0, ZoneKind::Trash), [hand[0], hand[2]]);
    assert_eq!(g.phase(), Phase::Main);

    let mut g = base([ROCKS, BUGGY]).hand(P0, &["ST25-001"]).build();
    let alvida = uid(&g, P0, ZoneKind::Hand, "ST25-001");
    act(&mut g, Action::Deploy(alvida));
    assert!(
        ids(&g, P0, ZoneKind::Hand).is_empty(),
        "not a [Buggy] Leader"
    );
}

/// `data/card_text.jsonl:2768`, ST25-002 Cabaji: "If you have 2 or more Characters with a base cost
/// of 5 or more, this Character gains [Blocker] and +1 cost. [Opponent's Turn] This Character gains
/// +5000 power."
#[test]
fn card_st25_002_blocker_and_cost_with_two_big_allies_and_5000_on_the_opponents_turn() {
    let g = base([BUGGY, ROCKS])
        .field(P0, &["ST25-002", VERGO, MIHAWK6])
        .build();
    let cabaji = uid(&g, P0, ZoneKind::Characters, "ST25-002");
    assert!(keywords::has_blocker(&g, cabaji));
    assert_eq!(g.cost(cabaji), 5);
    assert_eq!(g.power(cabaji), 1000, "his own turn");

    let g = base([BUGGY, ROCKS])
        .turn(4, P1)
        .field(P0, &["ST25-002", VERGO])
        .build();
    let cabaji = uid(&g, P0, ZoneKind::Characters, "ST25-002");
    assert!(!keywords::has_blocker(&g, cabaji));
    assert_eq!(g.cost(cabaji), 4);
    assert_eq!(g.power(cabaji), 6000, "the opponent's turn");
}

/// `data/card_text.jsonl:2771`, ST25-005 Mohji: the same [Blocker] and +1 cost condition. "[On
/// K.O.] If your Leader is [Buggy] and you have 3 or less cards in your hand, draw 1 card."
#[test]
fn card_st25_005_on_ko_draws_with_a_buggy_leader_and_3_or_less_in_hand() {
    let g = base([BUGGY, ROCKS])
        .field(P0, &["ST25-005", VERGO, MIHAWK6])
        .build();
    let mohji = uid(&g, P0, ZoneKind::Characters, "ST25-005");
    assert!(keywords::has_blocker(&g, mohji));
    assert_eq!(g.cost(mohji), 5);

    for (leader_card, hand, drawn) in [(BUGGY, 3, 1), (BUGGY, 4, 0), (ROCKS, 3, 0)] {
        let mut g = base([leader_card, ROCKS])
            .turn(4, P1)
            .hand(P0, &vec![FILLER; hand])
            .rested_field(P0, &["ST25-005"])
            .field(P1, &[HINA])
            .build();
        let mohji = uid(&g, P0, ZoneKind::Characters, "ST25-005");
        let hina = uid(&g, P1, ZoneKind::Characters, HINA);
        act(&mut g, Action::Attack(hina));
        act(&mut g, Action::Pick(mohji));
        act(&mut g, button(ButtonKind::NoBlocker));
        act(&mut g, button(ButtonKind::ResolveAttack));
        assert_eq!(ids(&g, P0, ZoneKind::Trash), [mohji]);
        assert_eq!(
            ids(&g, P0, ZoneKind::Hand).len(),
            hand + drawn,
            "{leader_card} with {hand} in hand"
        );
    }
}

/// `data/card_text.jsonl:1314` OP09-048 Dracule Mihawk and `:2266` OP17-046 Gloriosa: [Blocker].
#[test]
fn card_op09_048_and_op17_046_are_blockers() {
    let g = base([BUGGY, ROCKS])
        .field(P0, &["OP09-048", "OP17-046", FILLER])
        .build();
    for id in ["OP09-048", "OP17-046"] {
        assert!(keywords::has_blocker(
            &g,
            uid(&g, P0, ZoneKind::Characters, id)
        ));
    }
    assert!(!keywords::has_blocker(
        &g,
        uid(&g, P0, ZoneKind::Characters, FILLER)
    ));
}

/// `data/card_text.jsonl:2834`, ST33-004 Borsalino: "During the turn in which a card in your hand is
/// trashed by an effect, give this card in your hand −3 cost. [Blocker]" Counters don't count.
#[test]
fn card_st33_004_costs_3_less_in_hand_after_an_effect_trashes_from_hand() {
    let mut g = base([BUGGY, ROCKS])
        .hand(P0, &["ST33-004", "OP09-048"])
        .build();
    let borsalino = uid(&g, P0, ZoneKind::Hand, "ST33-004");
    let mihawk = uid(&g, P0, ZoneKind::Hand, "OP09-048");
    assert_eq!(g.cost(borsalino), 6);
    act(&mut g, Action::Deploy(mihawk));
    let drawn = *ids(&g, P0, ZoneKind::Hand).last().expect("drew");
    act(&mut g, Action::Pick(drawn));
    assert_eq!(g.cost(borsalino), 3);
    assert_eq!(g.don(P0).active, 4);
    act(&mut g, Action::EndTurn);
    assert_eq!(g.cost(borsalino), 6, "a new turn");

    let mut g = base([BUGGY, ROCKS])
        .turn(4, P1)
        .hand(P0, &["ST33-004", FILLER])
        .field(P1, &[HINA])
        .build();
    let borsalino = uid(&g, P0, ZoneKind::Hand, "ST33-004");
    let counter = uid(&g, P0, ZoneKind::Hand, FILLER);
    let hina = uid(&g, P1, ZoneKind::Characters, HINA);
    act(&mut g, Action::Attack(hina));
    let me = leader(&g, P0);
    act(&mut g, Action::Pick(me));
    act(&mut g, button(ButtonKind::NoBlocker));
    act(&mut g, Action::Pick(counter));
    assert_eq!(ids(&g, P0, ZoneKind::Trash), [counter]);
    assert_eq!(g.cost(borsalino), 6, "a counter is not an effect");

    let g = base([BUGGY, ROCKS]).field(P0, &["ST33-004"]).build();
    assert!(keywords::has_blocker(
        &g,
        uid(&g, P0, ZoneKind::Characters, "ST33-004")
    ));
}

/// `data/card_text.jsonl:2338`, OP17-118 Rocks.D.Xebec: "If you only have Characters without a
/// Counter, this card in your hand has a +2000 Counter." OP17-118 Q&A: with no Characters it has
/// none.
#[test]
fn card_op17_118_has_a_2000_counter_while_every_character_lacks_one() {
    for (field, counter) in [(vec![KYO], 2000), (vec![KYO, FILLER], 0), (vec![], 0)] {
        let g = base([ROCKS, BUGGY])
            .hand(P0, &["OP17-118"])
            .field(P0, &field)
            .build();
        let xebec = uid(&g, P0, ZoneKind::Hand, "OP17-118");
        assert_eq!(g.hand_counter(xebec), counter, "field {field:?}");
    }
}

/// `data/card_text.jsonl:2417`, P-084 Buggy: "This Character cannot attack. If your Leader is
/// [Buggy], all Characters with a cost of 3 or 4 cannot attack." Both players' Characters, by
/// their current cost: Alvida at cost 5 may attack.
#[test]
fn card_p_084_stops_itself_and_cost_3_or_4_characters_attacking() {
    const KRIEG: &str = "OP01-066";
    const MOCHA: &str = "OP01-081";
    const BELLAMY: &str = "OP01-076";
    let g = base([BUGGY, ROCKS])
        .field(P0, &["P-084", KRIEG, MOCHA, BELLAMY])
        .build();
    let id = |c| uid(&g, P0, ZoneKind::Characters, c);
    assert!(!offers(&g, Action::Attack(id("P-084"))));
    assert_eq!(
        g.why_not(&Action::Attack(id("P-084"))).map(|w| w.rule),
        Some("cant_attack")
    );
    assert!(!offers(&g, Action::Attack(id(KRIEG))));
    assert!(!offers(&g, Action::Attack(id(MOCHA))));
    assert!(offers(&g, Action::Attack(id(BELLAMY))));
    assert!(offers(&g, Action::Attack(leader(&g, P0))));

    let g = base([BUGGY, ROCKS])
        .turn(4, P1)
        .field(P0, &["P-084"])
        .field(P1, &[KRIEG, BELLAMY])
        .build();
    assert!(!offers(
        &g,
        Action::Attack(uid(&g, P1, ZoneKind::Characters, KRIEG))
    ));
    assert!(offers(
        &g,
        Action::Attack(uid(&g, P1, ZoneKind::Characters, BELLAMY))
    ));

    let g = base([ROCKS, BUGGY]).field(P0, &["P-084", KRIEG]).build();
    assert!(!offers(
        &g,
        Action::Attack(uid(&g, P0, ZoneKind::Characters, "P-084"))
    ));
    assert!(
        offers(&g, Action::Attack(uid(&g, P0, ZoneKind::Characters, KRIEG))),
        "not a [Buggy] Leader"
    );

    let g = base([BUGGY, ROCKS])
        .field(P0, &["P-084", "ST25-001", VERGO, MIHAWK6])
        .build();
    let alvida = uid(&g, P0, ZoneKind::Characters, "ST25-001");
    assert_eq!(g.cost(alvida), 5);
    assert!(offers(&g, Action::Attack(alvida)));
}

/// `data/card_text.jsonl:2264`, OP17-044 Captain John: "If your Leader's type includes "Rocks
/// Pirates" and this Character is rested, your opponent cannot attack any card other than the
/// Character [Captain John]."
#[test]
fn card_op17_044_rested_john_is_the_only_attack_target() {
    let build = |p1_leader: &str, rested_john: bool| {
        let s = base([BUGGY, p1_leader])
            .field(P0, &[HINA])
            .rested_field(P1, &[FILLER]);
        let s = if rested_john {
            s.rested_field(P1, &[FILLER, "OP17-044"])
        } else {
            s.rested_field(P1, &[FILLER]).field(P1, &["OP17-044"])
        };
        let mut g = s.build();
        let hina = uid(&g, P0, ZoneKind::Characters, HINA);
        act(&mut g, Action::Attack(hina));
        g
    };
    let g = build(ROCKS, true);
    let john = uid(&g, P1, ZoneKind::Characters, "OP17-044");
    assert_eq!(g.decision().options, [Action::Pick(john)]);
    assert_eq!(
        g.why_not(&Action::Pick(leader(&g, P1))).map(|w| w.rule),
        Some("only_attack_name")
    );

    let g = build(ROCKS, false);
    let filler = uid(&g, P1, ZoneKind::Characters, FILLER);
    assert_eq!(
        sorted(&g.decision().options),
        picks_and(&[], &[leader(&g, P1), filler]),
        "an active John locks nothing and can't be attacked"
    );

    let g = build(BUGGY, true);
    let john = uid(&g, P1, ZoneKind::Characters, "OP17-044");
    let filler = uid(&g, P1, ZoneKind::Characters, FILLER);
    assert_eq!(
        sorted(&g.decision().options),
        picks_and(&[], &[leader(&g, P1), filler, john]),
        "not a Rocks Pirates Leader"
    );
}

/// The official answer on OP17-044 (OP17 Q&A): with P-067 Eustass "Captain" Kid rested too, under
/// a Rocks Pirates Leader, the opponent may attack either of them, and nothing else.
#[test]
fn card_op17_044_with_p_067_both_can_be_attacked() {
    let mut g = base([BUGGY, ROCKS])
        .field(P0, &[HINA])
        .rested_field(P1, &[FILLER, "OP17-044", "P-067"])
        .build();
    let hina = uid(&g, P0, ZoneKind::Characters, HINA);
    act(&mut g, Action::Attack(hina));
    let (john, kid) = (uid(&g, P1, ZoneKind::Characters, "OP17-044"), uid(&g, P1, ZoneKind::Characters, "P-067"));
    assert_eq!(sorted(&g.decision().options), picks_and(&[], &[john, kid]));
    assert_eq!(g.why_not(&Action::Pick(leader(&g, P1))).map(|w| w.rule), Some("only_attack_name"));
}

/// `data/card_text.jsonl:2264`, OP17-044: "[Activate: Main] You may rest this Character: Draw 1
/// card and trash 1 card from your hand."
#[test]
fn card_op17_044_activate_rests_john_draws_1_and_trashes_1() {
    let mut g = base([ROCKS, BUGGY]).field(P0, &["OP17-044"]).build();
    let john = uid(&g, P0, ZoneKind::Characters, "OP17-044");
    let activate = Action::Activate {
        card: john,
        choice: 1,
    };
    act(&mut g, activate);
    assert!(g.card(john).rested);
    let hand = ids(&g, P0, ZoneKind::Hand);
    assert_eq!(hand.len(), 1);
    assert_eq!(g.decision().options, [Action::Pick(hand[0])]);
    act(&mut g, Action::Pick(hand[0]));
    assert_eq!(ids(&g, P0, ZoneKind::Trash), hand);

    let g = base([ROCKS, BUGGY]).rested_field(P0, &["OP17-044"]).build();
    let john = uid(&g, P0, ZoneKind::Characters, "OP17-044");
    assert!(!offers(
        &g,
        Action::Activate {
            card: john,
            choice: 1
        }
    ));
}

/// `data/card_text.jsonl:2274`, OP17-054 Stussy: "[Activate: Main] You may rest 3 of your DON!!
/// cards and this Character: ..." Offered only while Stussy is active.
#[test]
fn card_op17_054_activate_is_offered_while_stussy_is_active() {
    let g = base([ROCKS, BUGGY]).field(P0, &["OP17-054"]).build();
    let stussy = uid(&g, P0, ZoneKind::Characters, "OP17-054");
    assert!(offers(
        &g,
        Action::Activate {
            card: stussy,
            choice: 1
        }
    ));
}

/// `data/card_text.jsonl:2268`, OP17-048 Shiki: "[Rush: Character]" (CR 10-1-1-2): on the turn it is
/// played it may attack Characters, not the Leader. With no rested Character to attack, Attack
/// isn't offered at all (D002).
#[test]
fn card_op17_048_rush_attacks_only_characters_on_its_first_turn() {
    let mut g = base([ROCKS, BUGGY])
        .hand(P0, &["OP17-048"])
        .rested_field(P1, &[FILLER])
        .build();
    let shiki = uid(&g, P0, ZoneKind::Hand, "OP17-048");
    let target = uid(&g, P1, ZoneKind::Characters, FILLER);
    act(&mut g, Action::Deploy(shiki));
    assert!(offers(&g, Action::Attack(shiki)));
    act(&mut g, Action::Attack(shiki));
    assert_eq!(g.decision().options, [Action::Pick(target)]);
    assert_eq!(
        g.why_not(&Action::Pick(leader(&g, P1))).map(|w| w.rule),
        Some("rush_character")
    );

    let mut g = base([ROCKS, BUGGY]).hand(P0, &["OP17-048"]).build();
    let shiki = uid(&g, P0, ZoneKind::Hand, "OP17-048");
    act(&mut g, Action::Deploy(shiki));
    assert!(!offers(&g, Action::Attack(shiki)));
    assert_eq!(
        g.why_not(&Action::Attack(shiki)).map(|w| w.rule),
        Some("no_target")
    );
}

/// ST33-004's −3 is a real cost: after an effect trashes from hand, 3 active DON!! play it.
#[test]
fn card_st33_004_is_deployable_at_3_don_after_an_effect_trashes_from_hand() {
    let mut g = base([BUGGY, ROCKS])
        .hand(P0, &["ST33-004", "OP09-048"])
        .don(P0, 9, 0, 1)
        .build();
    let borsalino = uid(&g, P0, ZoneKind::Hand, "ST33-004");
    let mihawk = uid(&g, P0, ZoneKind::Hand, "OP09-048");
    act(&mut g, Action::Deploy(mihawk));
    assert_eq!(g.don(P0).active, 3);
    let drawn = *ids(&g, P0, ZoneKind::Hand).last().expect("drew");
    assert!(!offers(&g, Action::Deploy(borsalino)), "not while Mihawk's effect resolves");
    act(&mut g, Action::Pick(drawn));
    assert!(offers(&g, Action::Deploy(borsalino)));
    act(&mut g, Action::Deploy(borsalino));
    assert!(ids(&g, P0, ZoneKind::Characters).contains(&borsalino));
    assert_eq!(g.don(P0).active, 0, "it cost 3");
}

/// `data/card_text.jsonl:2265`, OP17-045 Kyo: "If one of your Characters would be removed from the
/// field by your opponent's effect, you may trash 2 cards from your hand instead." OP09-051 Buggy
/// places one of them at the bottom of the deck; Kyo's owner is asked first.
#[test]
fn card_op17_045_trashes_2_from_hand_instead_of_a_removal() {
    let setup = |p1_hand: &[&str]| {
        let mut g = base([BUGGY, ROCKS])
            .hand(P0, &["OP09-051"])
            .hand(P1, p1_hand)
            .field(P1, &[KYO, FILLER])
            .build();
        let buggy = uid(&g, P0, ZoneKind::Hand, "OP09-051");
        let target = uid(&g, P1, ZoneKind::Characters, FILLER);
        act(&mut g, Action::Deploy(buggy));
        act(&mut g, Action::Pick(target));
        (g, buggy, target)
    };
    let (mut g, buggy, target) = setup(&[HINA, VERGO, MIHAWK6]);
    let hand = ids(&g, P1, ZoneKind::Hand);
    assert_eq!(g.decision().actor, P1, "Kyo's owner decides");
    act(&mut g, Action::Pick(optcg_core::effects::ORDER_BASE));
    assert!(
        ids(&g, P0, ZoneKind::Characters).contains(&buggy),
        "Buggy's effect stepped aside before its next step"
    );
    assert_eq!(
        sorted(&g.decision().options),
        picks_and(&[cancel()], &hand),
        "the replacement is optional"
    );
    act(&mut g, Action::Pick(hand[0]));
    act(&mut g, Action::Pick(hand[2]));
    assert!(
        ids(&g, P1, ZoneKind::Characters).contains(&target),
        "the Character stays"
    );
    assert_eq!(ids(&g, P1, ZoneKind::Trash), [hand[0], hand[2]]);
    assert_eq!(
        ids(&g, P0, ZoneKind::Deck).last(),
        Some(&buggy),
        "then Buggy's effect goes on"
    );
    assert_eq!((g.decision().actor, g.phase()), (P0, Phase::Main));

    let (mut g, _, target) = setup(&[HINA, VERGO]);
    act(&mut g, Action::Pick(optcg_core::effects::ORDER_BASE));
    act(&mut g, cancel());
    assert_eq!(
        ids(&g, P1, ZoneKind::Deck).last(),
        Some(&target),
        "declined"
    );
    assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), 2);

    // OP17-045 Q&A: with fewer than 2 cards in hand the replacement can't be chosen.
    let (g, _, target) = setup(&[HINA]);
    assert_eq!(g.decision().actor, P0);
    assert!(ids(&g, P1, ZoneKind::Deck).contains(&target));
}

/// Sim `CreateActionChoices` 32507: with two or more effects waiting, the player who isn't taking
/// the turn is shown the effect cards to click even when they may start only one; just the turn
/// player's lone choice starts at once. The recordings have Kyo's replacement asked this way 238
/// times, with the opponent's removing effect waiting behind it. While the replacement resolves,
/// the table names the Character it would save among the effect's targets (the sim's save queue,
/// `bridge/StateWriter.cs` `Effect`).
#[test]
fn the_non_turn_player_clicks_their_only_waiting_effect_and_the_saved_card_is_a_target() {
    let mut g = base([BUGGY, ROCKS])
        .hand(P0, &["OP09-051"])
        .hand(P1, &[HINA, VERGO])
        .field(P1, &[KYO, FILLER])
        .build();
    let buggy = uid(&g, P0, ZoneKind::Hand, "OP09-051");
    let kyo = uid(&g, P1, ZoneKind::Characters, KYO);
    let target = uid(&g, P1, ZoneKind::Characters, FILLER);
    act(&mut g, Action::Deploy(buggy));
    act(&mut g, Action::Pick(target));
    assert_eq!(g.decision().actor, P1);
    assert_eq!(g.action_choices(), [kyo]);
    assert_eq!(g.decision().options, [Action::Pick(optcg_core::effects::ORDER_BASE)]);
    act(&mut g, Action::Pick(optcg_core::effects::ORDER_BASE));
    let hand = ids(&g, P1, ZoneKind::Hand);
    assert_eq!(sorted(&g.decision().options), picks_and(&[cancel()], &hand));
    assert_eq!(g.effect().map(|e| (e.card, e.targets)), Some((kyo, vec![target])));
    act(&mut g, Action::Pick(hand[0]));
    assert_eq!(g.effect().map(|e| e.targets), Some(vec![hand[0], target]));
}

/// The dump lines of `ids`, with `edit` applied to each card's definition.
fn dump_db(ids: &[&str], edit: impl Fn(&str, &mut serde_json::Value)) -> std::sync::Arc<optcg_cards::CardDb> {
    let dump = std::fs::read_to_string(repo_path("data/cards_dump.jsonl")).expect("the dump");
    let mut lines = String::new();
    for line in dump.lines().map(|l| l.trim_start_matches('\u{feff}')) {
        let Some((id, json)) = line.split_once('\t') else { continue };
        if ids.contains(&id) {
            let mut v: serde_json::Value = serde_json::from_str(json).expect("a dump line");
            edit(id, &mut v["cardDefinition"]);
            lines.push_str(&format!("{id}\t{v}\n"));
        }
    }
    optcg_cards::testing::test_db(&lines)
}

/// CR 8-1-3-4-5: a replacement that can't be carried out isn't offered, whether or not the data
/// marks its step required. Kyo with its step made optional, and 1 card in hand, still can't trash 2.
#[test]
fn a_replacement_that_cant_be_carried_out_is_not_offered_even_when_its_step_is_optional() {
    let db = dump_db(&[BUGGY, ROCKS, KYO, "OP09-051", FILLER, HINA], |id, def| {
        if id == KYO {
            def["actionV3s"][0]["steps"][0]["details"]["Required"] = false.into();
        }
    });
    let deck = [FILLER; 8];
    let build = |p1_hand: &[&str]| {
        let mut g = Scenario::new(db.clone(), [BUGGY, ROCKS])
            .turn(3, P0)
            .deck(P0, &deck)
            .deck(P1, &deck)
            .life(P0, &[FILLER, FILLER])
            .life(P1, &[FILLER, FILLER])
            .don(P0, 10, 0, 0)
            .hand(P0, &["OP09-051"])
            .hand(P1, p1_hand)
            .field(P1, &[KYO, FILLER])
            .build();
        let buggy = uid(&g, P0, ZoneKind::Hand, "OP09-051");
        let target = uid(&g, P1, ZoneKind::Characters, FILLER);
        act(&mut g, Action::Deploy(buggy));
        act(&mut g, Action::Pick(target));
        (g, target)
    };
    let (g, _) = build(&[HINA, HINA]);
    assert_eq!(g.decision().actor, P1, "with 2 cards Kyo is asked");
    let (g, target) = build(&[HINA]);
    assert_eq!(g.decision().actor, P0, "with 1 card it isn't");
    assert!(ids(&g, P1, ZoneKind::Deck).contains(&target));
}

/// OP17-045: only the opponent's effects. Gloriosa's own On Play bottoms its owner's Character.
#[test]
fn card_op17_045_ignores_its_owners_own_effects() {
    let mut g = base([ROCKS, BUGGY])
        .hand(P0, &["OP17-046", HINA, VERGO])
        .field(P0, &[KYO, FILLER])
        .build();
    let gloriosa = uid(&g, P0, ZoneKind::Hand, "OP17-046");
    let mine = uid(&g, P0, ZoneKind::Characters, FILLER);
    act(&mut g, Action::Deploy(gloriosa));
    act(&mut g, Action::Pick(mine));
    assert_eq!(ids(&g, P0, ZoneKind::Deck).last(), Some(&mine));
    assert_eq!(g.phase(), Phase::Main);
}

/// `data/card_text.jsonl:2769`, ST25-003 Crocodile & Mihawk: "[Once Per Turn] If your {Cross Guild}
/// type Character would be removed from the field by your opponent's effect, you may trash 1 card
/// from your hand instead." OP17-056 returns a Character to its owner's hand.
#[test]
fn card_st25_003_once_per_turn_trashes_1_instead_for_a_cross_guild_character() {
    let build = || {
        let g = base([BUGGY, ROCKS])
            .turn(4, P1)
            .field(P0, &["ST25-003", "ST25-002", FILLER])
            .hand(P0, &[HINA, VERGO])
            .hand(P1, &["OP17-056", "OP17-056"])
            .build();
        let events = ids(&g, P1, ZoneKind::Hand);
        (g, events)
    };
    let bounce = |g: &mut Game, event: Uid, target: Uid| {
        act(
            g,
            Action::Activate {
                card: event,
                choice: 0,
            },
        );
        act(g, button(ButtonKind::UseV3OnPlay));
        act(g, Action::Pick(target));
    };

    let (mut g, events) = build();
    let filler = uid(&g, P0, ZoneKind::Characters, FILLER);
    bounce(&mut g, events[0], filler);
    assert_eq!(
        ids(&g, P0, ZoneKind::Hand).len(),
        3,
        "not {{Cross Guild}}: no choice"
    );
    assert_eq!(g.decision().actor, P1);

    let (mut g, events) = build();
    let cabaji = uid(&g, P0, ZoneKind::Characters, "ST25-002");
    bounce(&mut g, events[0], cabaji);
    assert_eq!(g.decision().actor, P0);
    let hand = ids(&g, P0, ZoneKind::Hand);
    assert_eq!(sorted(&g.decision().options), picks_and(&[cancel()], &hand));
    act(&mut g, Action::Pick(hand[0]));
    assert!(ids(&g, P0, ZoneKind::Characters).contains(&cabaji));
    assert_eq!(ids(&g, P0, ZoneKind::Trash), [hand[0]]);
    assert_eq!((g.decision().actor, g.phase()), (P1, Phase::Main));

    bounce(&mut g, events[1], cabaji);
    assert!(
        ids(&g, P0, ZoneKind::Hand).contains(&cabaji),
        "once per turn: the second removal goes through"
    );
    assert_eq!(g.decision().actor, P1);
}

/// ST25-003 Q&A (`data/rules/qa/ST25.txt:60-67`): one card trashed from hand saves both Cross Guild
/// Characters an opponent's effect removes at the same time. Here Gravity Blade (OP06-058) puts
/// Cabaji and Alvida at the bottom of the deck together.
#[test]
fn card_st25_003_one_trash_saves_both_characters_removed_together() {
    let mut g = base([BUGGY, ROCKS])
        .turn(4, P1)
        .field(P0, &["ST25-003", "ST25-002", "ST25-001"])
        .hand(P0, &[HINA, VERGO])
        .hand(P1, &["OP06-058"])
        .build();
    let tiger = uid(&g, P1, ZoneKind::Hand, "OP06-058");
    let cabaji = uid(&g, P0, ZoneKind::Characters, "ST25-002");
    let alvida = uid(&g, P0, ZoneKind::Characters, "ST25-001");
    act(&mut g, Action::Activate { card: tiger, choice: 0 });
    act(&mut g, Action::Pick(cabaji));
    act(&mut g, Action::Pick(alvida));
    assert_eq!(g.decision().actor, P0, "the replacement is asked once");
    let hand = ids(&g, P0, ZoneKind::Hand);
    assert_eq!(sorted(&g.decision().options), picks_and(&[cancel()], &hand));
    act(&mut g, Action::Pick(hand[0]));
    let field = ids(&g, P0, ZoneKind::Characters);
    assert!(field.contains(&cabaji) && field.contains(&alvida), "both stay: {field:?}");
    assert_eq!(ids(&g, P0, ZoneKind::Trash), [hand[0]], "one card paid for both");
    assert_eq!((g.decision().actor, g.phase()), (P1, Phase::Main));
}

/// A declined replacement lets the waiting removals happen, the last one queued first, as the sim's
/// `ResolvePendingDeckBottoms` 13635 walks its save queue from the end. CR 3-1-7 and the OP06-058
/// Q&A still give the owner the order of the Characters Gravity Blade puts at the bottom of their
/// deck (D013): the laid-out order is the sim's, so Finalize keeps Cabaji at the very bottom
/// (recording 147, moves 106-110), and the opponent knows which cards they are but not the order.
#[test]
fn declined_replacement_lets_the_owner_order_the_bottomed_characters() {
    let build = || {
        let mut g = base([BUGGY, ROCKS])
            .turn(4, P1)
            .field(P0, &["ST25-003", "ST25-002", "ST25-001"])
            .hand(P0, &[HINA, VERGO])
            .hand(P1, &["OP06-058"])
            .build();
        let tiger = uid(&g, P1, ZoneKind::Hand, "OP06-058");
        let cabaji = uid(&g, P0, ZoneKind::Characters, "ST25-002");
        let alvida = uid(&g, P0, ZoneKind::Characters, "ST25-001");
        act(&mut g, Action::Activate { card: tiger, choice: 0 });
        act(&mut g, Action::Pick(cabaji));
        act(&mut g, Action::Pick(alvida));
        act(&mut g, cancel());
        (g, cabaji, alvida)
    };
    let hidden_order = optcg_core::knowledge::Knowledge {
        identity: true,
        position: false,
    };

    let (mut g, cabaji, alvida) = build();
    assert_eq!(g.decision().actor, P0, "the owner orders them");
    assert_eq!(
        sorted(&g.decision().options),
        picks_and(&[button(ButtonKind::FinalizeTopDeck)], &[cabaji, alvida])
    );
    act(&mut g, button(ButtonKind::FinalizeTopDeck));
    let deck = ids(&g, P0, ZoneKind::Deck);
    assert_eq!(deck[deck.len() - 2..], [alvida, cabaji], "as laid out, the sim's order");
    assert_eq!((g.decision().actor, g.phase()), (P1, Phase::Main));
    for u in [cabaji, alvida] {
        assert_eq!(g.card(u).known[P1.index()], hidden_order);
    }

    let (mut g, cabaji, alvida) = build();
    act(&mut g, Action::Pick(cabaji));
    let deck = ids(&g, P0, ZoneKind::Deck);
    assert_eq!(deck[deck.len() - 2..], [cabaji, alvida], "the owner's own order");
    assert_eq!((g.decision().actor, g.phase()), (P1, Phase::Main));
}

/// CR 8-1-3-4-3 (D018): with Kyo and Crocodile & Mihawk both covering Cabaji, once one replacement
/// saves it nothing is left to replace, so the other isn't asked.
#[test]
fn a_second_replacement_for_a_saved_removal_is_dropped() {
    let mut g = base([BUGGY, ROCKS])
        .turn(4, P1)
        .field(P0, &["ST25-003", "ST25-002", KYO])
        .hand(P0, &[HINA, VERGO, MIHAWK6])
        .hand(P1, &["OP17-056"])
        .build();
    let event = uid(&g, P1, ZoneKind::Hand, "OP17-056");
    let cabaji = uid(&g, P0, ZoneKind::Characters, "ST25-002");
    act(&mut g, Action::Activate { card: event, choice: 0 });
    act(&mut g, button(ButtonKind::UseV3OnPlay));
    act(&mut g, Action::Pick(cabaji));
    let order = g.decision().options.clone();
    assert_eq!(order.len(), 2, "both replacements wait: {order:?}");
    act(&mut g, order[0]);
    let mut prompts = 0;
    while g.decision().actor == P0 {
        prompts += 1;
        assert!(prompts <= 2, "{:?}", g.decision().options);
        let pick = g
            .decision()
            .options
            .iter()
            .copied()
            .find(|o| matches!(o, Action::Pick(u) if ids(&g, P0, ZoneKind::Hand).contains(u)))
            .unwrap_or_else(|| panic!("a hand card to trash: {:?}", g.decision().options));
        act(&mut g, pick);
    }
    assert!(ids(&g, P0, ZoneKind::Characters).contains(&cabaji), "saved");
    let trashed = ids(&g, P0, ZoneKind::Trash).len();
    assert!(trashed == 1 || trashed == 2, "one replacement ran: {trashed} trashed");
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 3 - trashed, "the other one was never asked");
    assert_eq!(g.phase(), Phase::Main);
}

/// Both decks of the first milestone pass the deck check: every card's effect data is typed.
#[test]
fn coverage_rocks_buggy_complete() {
    let db = real_db();
    for f in ["decks/rocks.txt", "decks/buggy_user.txt"] {
        let deck = load_deck(&repo_path(f), &db).expect("deck loads");
        if let Err(u) = check_deck(&deck, &db) {
            panic!("{f} is refused:\n{u}");
        }
    }
}

/// A deck of later sets is still refused, naming what it lacks.
#[test]
fn coverage_refuses_luffy() {
    let db = real_db();
    let deck = load_deck(&repo_path("decks/luffy_rg.txt"), &db).expect("deck loads");
    let refused = check_deck(&deck, &db).expect_err("Luffy's deck needs later settings");
    assert!(refused.cards.values().any(|s| !s.is_empty()), "{refused}");
}
