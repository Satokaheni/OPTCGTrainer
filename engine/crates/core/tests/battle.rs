//! Battles: attack, target, block, counter, damage, Life, Triggers and the win. Rule numbers are
//! from `data/rules/comprehensive_rules.txt` (v1.2.1). Cards come from `vanilla_db`: Leaders `L1`
//! (5000 power, 5 Life) and `L2` (5000, 4 Life); Characters `C<n>` (cost n, 1000 power per cost
//! plus 1000); `K2` (2000 Counter), `B1` ([Blocker], 3000) and `T1` (a [Trigger], 2000).

use optcg_cards::testing::real_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::events::Event;
use optcg_core::keywords;
use optcg_core::phase::Phase;
use optcg_core::testing::{Scenario, uid, vanilla_db};
use optcg_core::{EndReason, Game, Outcome, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;

const NO_BLOCKER: Action = Action::Button {
    kind: ButtonKind::NoBlocker,
    choice: -1,
};
const RESOLVE: Action = Action::Button {
    kind: ButtonKind::ResolveAttack,
    choice: -1,
};
const NO_TRIGGER: Action = Action::Button {
    kind: ButtonKind::NoTrigger,
    choice: -1,
};
const TRIGGER: Action = Action::Button {
    kind: ButtonKind::Trigger,
    choice: -1,
};

/// Turn 3, P0's main phase (battles are allowed from turn 3), each seat with a deck so that
/// nobody loses at the first rule check.
fn base() -> Scenario {
    Scenario::new(vanilla_db(), ["L1", "L2"])
        .turn(3, P0)
        .deck(P0, &["C1", "C1", "C1"])
        .deck(P1, &["C1", "C1", "C1"])
}

fn act(g: &mut Game, a: Action) -> Vec<Event> {
    g.apply(&a)
        .unwrap_or_else(|e| panic!("{a:?} was refused: {e}"))
}

fn ids(g: &Game, seat: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone(seat, z).into_iter().map(|(u, _)| u).collect()
}

fn leader(g: &Game, seat: Seat) -> Uid {
    ids(g, seat, ZoneKind::Leader)[0]
}

fn options(g: &Game) -> Vec<Action> {
    g.decision().options.clone()
}

/// Declares an attack and picks its target, leaving the game at the Block Step.
fn attack(g: &mut Game, attacker: Uid, target: Uid) -> Vec<Event> {
    let mut ev = act(g, Action::Attack(attacker));
    ev.extend(act(g, Action::Pick(target)));
    ev
}

/// A whole battle where nobody blocks or counters.
fn clash(g: &mut Game, attacker: Uid, target: Uid) -> Vec<Event> {
    let mut ev = attack(g, attacker, target);
    ev.extend(act(g, NO_BLOCKER));
    ev.extend(act(g, RESOLVE));
    ev
}

/// CR 7-1, 7-1-1-1, 7-1-1-2: the attacker rests, then the target is the Leader or a rested
/// Character. No Cancel: a declared attack stands (the bridge hides the sim's Cancel too).
#[test]
fn attack_targets_leader_or_rested_characters() {
    let mut g = base()
        .field(P0, &["C2"])
        .field(P1, &["C3"])
        .rested_field(P1, &["C4"])
        .build();
    let (c2, lead0, lead1) = (
        uid(&g, P0, ZoneKind::Characters, "C2"),
        leader(&g, P0),
        leader(&g, P1),
    );
    let (active, rested) = (
        uid(&g, P1, ZoneKind::Characters, "C3"),
        uid(&g, P1, ZoneKind::Characters, "C4"),
    );
    assert!(options(&g).contains(&Action::Attack(c2)));
    assert!(options(&g).contains(&Action::Attack(lead0)));

    let events = act(&mut g, Action::Attack(c2));
    assert!(events.contains(&Event::Rested { uid: c2 }));
    assert!(
        g.card(c2).rested,
        "CR 7-1-1-1: attacking rests the attacker"
    );
    assert_eq!(g.decision().phase, Phase::AttackTarget);
    assert_eq!(g.decision().actor, P0);
    assert_eq!((g.attacker(), g.defender()), (Some(c2), None));
    assert_eq!(
        options(&g),
        [Action::Pick(lead1), Action::Pick(rested)],
        "the Leader and the rested Character, nothing else"
    );

    let refused = g
        .apply(&Action::Pick(active))
        .expect_err("an active Character can't be attacked");
    assert_eq!(refused.why.rule, "not_rested");
    let refused = g
        .apply(&Action::Pick(lead0))
        .expect_err("your own Leader isn't a target");
    assert_eq!(refused.why.rule, "bad_target");
}

/// CR 7-1-1-2: with no Rush and nothing rested, the Leader is the only target.
#[test]
fn only_the_leader_is_a_target_when_nothing_is_rested() {
    let mut g = base().field(P0, &["C2"]).field(P1, &["C3", "C4"]).build();
    let lead1 = leader(&g, P1);
    let lead0 = leader(&g, P0);
    act(&mut g, Action::Attack(lead0));
    assert_eq!(options(&g), [Action::Pick(lead1)]);
    assert_eq!(g.defender(), None, "the target is chosen, not yet attacked");
}

/// D002: the sim offers Attack for a card that can reach nothing and then cancels it. We don't.
/// A card played this turn reaches nothing (CR 3-7-4), whatever the opponent has rested, and
/// every Attack we do offer leads to a target choice with at least one target.
#[test]
fn no_attack_offered_without_target() {
    let mut g = base()
        .hand(P0, &["C1"])
        .field(P0, &["C2"])
        .rested_field(P1, &["C3"])
        .don(P0, 1, 0, 9)
        .build();
    let c1 = uid(&g, P0, ZoneKind::Hand, "C1");
    act(&mut g, Action::Deploy(c1));
    assert!(g.attack_targets(c1).is_empty());
    assert!(!options(&g).contains(&Action::Attack(c1)));
    assert_eq!(
        g.why_not(&Action::Attack(c1)).map(|w| w.rule),
        Some("summoning_sick")
    );

    let c2 = uid(&g, P0, ZoneKind::Characters, "C2");
    assert!(!g.attack_targets(c2).is_empty());
    for a in options(&g) {
        if let Action::Attack(who) = a {
            let mut copy = g.full_copy();
            act(&mut copy, Action::Attack(who));
            assert!(
                !options(&copy).is_empty(),
                "Attack({who}) was offered with no target to pick"
            );
        }
    }
}

/// CR 7-1-2-1, 10-1-4-1: an active Blocker rests to take the place of the card being attacked, once
/// per battle.
#[test]
fn blocker_redirects_and_rests() {
    let mut g = base()
        .field(P1, &["B1", "C2"])
        .rested_field(P1, &["B1"])
        .life(P1, &["C1", "C1"])
        .build();
    let (lead0, lead1) = (leader(&g, P0), leader(&g, P1));
    let blocker = uid(&g, P1, ZoneKind::Characters, "B1");
    attack(&mut g, lead0, lead1);

    assert_eq!(g.decision().phase, Phase::Blocker);
    assert_eq!(g.decision().actor, P1, "the player being attacked decides");
    assert_eq!(
        options(&g),
        [NO_BLOCKER, Action::Pick(blocker)],
        "not the rested Blocker, not the Character without [Blocker]"
    );

    let events = act(&mut g, Action::Pick(blocker));
    assert!(events.contains(&Event::Blocked { blocker }));
    assert!(g.card(blocker).rested, "blocking rests the Blocker");
    assert_eq!(g.defender(), Some(blocker), "it takes the target's place");
    assert_eq!(g.decision().phase, Phase::Counter);
    assert_eq!(options(&g), [RESOLVE], "only one block per battle");

    // The Blocker (3000) loses to the Leader (5000): it is K.O.'d and the Leader takes nothing.
    let events = act(&mut g, RESOLVE);
    assert!(events.contains(&Event::KOd { uid: blocker }));
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&blocker));
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 2);
    assert_eq!(g.decision().phase, Phase::Main);
    assert!(g.card(lead0).rested);
}

/// CR 7-1-2: with nothing able to block, the player still gets the Block Step choice.
#[test]
fn no_blocker_button_always_offered() {
    let mut g = base().field(P1, &["C2"]).rested_field(P1, &["C3"]).build();
    let (lead0, lead1) = (leader(&g, P0), leader(&g, P1));
    attack(&mut g, lead0, lead1);
    assert_eq!(g.decision().phase, Phase::Blocker);
    assert_eq!(options(&g), [NO_BLOCKER]);

    act(&mut g, NO_BLOCKER);
    assert_eq!(g.decision().phase, Phase::Counter);
    assert_eq!(g.decision().actor, P1);
    assert_eq!(options(&g), [RESOLVE]);
    assert_eq!(g.defender(), Some(lead1));
}

/// A rested Character that is attacked can't also block: [Blocker] needs the card to be active.
#[test]
fn a_rested_blocker_cannot_block_for_itself() {
    let mut g = base().rested_field(P1, &["B1"]).field(P0, &["C2"]).build();
    let (c2, b1) = (
        uid(&g, P0, ZoneKind::Characters, "C2"),
        uid(&g, P1, ZoneKind::Characters, "B1"),
    );
    attack(&mut g, c2, b1);
    assert_eq!(options(&g), [NO_BLOCKER]);
}

/// CR 7-1-3-1-1: a Character with a [Counter] is trashed from hand for its value, any number of
/// times, and the value is added to the defender's power for this battle.
#[test]
fn counter_adds_hand_counter_and_trashes_card() {
    let mut g = base()
        .hand(P1, &["K2", "K2", "C1"])
        .life(P1, &["C1", "C1", "C1"])
        .build();
    let (lead0, lead1) = (leader(&g, P0), leader(&g, P1));
    let hand = ids(&g, P1, ZoneKind::Hand);
    let (k_a, k_b, plain) = (hand[0], hand[1], hand[2]);
    assert_eq!(g.hand_counter(k_a), 2000);
    assert_eq!(g.hand_counter(plain), 0);

    attack(&mut g, lead0, lead1);
    act(&mut g, NO_BLOCKER);
    assert_eq!(g.decision().phase, Phase::Counter);
    assert_eq!(
        options(&g),
        [RESOLVE, Action::Pick(k_a), Action::Pick(k_b)],
        "only cards with a counter value"
    );

    let events = act(&mut g, Action::Pick(k_a));
    assert!(events.contains(&Event::Countered {
        uid: k_a,
        amount: 2000
    }));
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&k_a));
    assert_eq!(
        g.card(k_a).known.map(|k| k.identity),
        [true, true],
        "a trashed card is open to both seats"
    );
    assert_eq!(g.view(P0).counter_amount, 2000);
    assert_eq!(g.view(P1).counter_amount, 2000);
    assert_eq!(g.decision().phase, Phase::Counter, "repeatable");
    assert_eq!(options(&g), [RESOLVE, Action::Pick(k_b)]);

    // 5000 against 5000 + 2000: the attack fails.
    act(&mut g, RESOLVE);
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 3, "no damage");
    assert_eq!(g.view(P0).counter_amount, 0, "the total is for this battle");
    assert_eq!(g.decision().phase, Phase::Main);

    // Two counters stack: 4000 more than the attacker can pay.
    let mut g = base()
        .hand(P1, &["K2", "K2"])
        .life(P1, &["C1", "C1"])
        .build();
    let (lead0, lead1) = (leader(&g, P0), leader(&g, P1));
    let hand = ids(&g, P1, ZoneKind::Hand);
    attack(&mut g, lead0, lead1);
    act(&mut g, NO_BLOCKER);
    act(&mut g, Action::Pick(hand[0]));
    act(&mut g, Action::Pick(hand[1]));
    assert_eq!(g.view(P1).counter_amount, 4000);
    assert_eq!(options(&g), [RESOLVE]);
}

fn life_after(g: &Game, seat: Seat) -> usize {
    ids(g, seat, ZoneKind::Life).len()
}

/// CR 7-1-4-1, 7-1-4-1-1, 7-1-4-1-2, 7-1-4-2: the attacker wins on greater or equal power; a
/// Leader takes 1 damage, a Character is K.O.'d, and a lost attack does nothing.
#[test]
fn resolve_attack_compares_power() {
    // Leader against Leader, 5000 each: equal power wins.
    let mut g = base().life(P1, &["C1", "C1"]).build();
    let (lead0, lead1) = (leader(&g, P0), leader(&g, P1));
    let events = clash(&mut g, lead0, lead1);
    assert!(events.contains(&Event::PowersCompared {
        attacker: lead0,
        defender: lead1,
        attacker_power: 5000,
        defender_power: 5000
    }));
    assert_eq!(life_after(&g, P1), 1);
    assert_eq!(g.decision().phase, Phase::Main);
    assert_eq!((g.attacker(), g.defender()), (None, None));

    // Character against a rested Character: 3000 against 3000 K.O.s it, 2000 against 3000 doesn't.
    for (mine, wins) in [("C2", true), ("C1", false)] {
        let mut g = base()
            .field(P0, &[mine])
            .rested_field(P1, &["C2"])
            .life(P1, &["C1"])
            .build();
        let (atk, def) = (
            ids(&g, P0, ZoneKind::Characters)[0],
            ids(&g, P1, ZoneKind::Characters)[0],
        );
        let events = clash(&mut g, atk, def);
        assert_eq!(events.contains(&Event::KOd { uid: def }), wins, "{mine}");
        assert_eq!(
            ids(&g, P1, ZoneKind::Trash).contains(&def),
            wins,
            "CR 10-2-1-2: a K.O.'d Character goes to its owner's trash"
        );
        assert_eq!(
            life_after(&g, P1),
            1,
            "a Character fight never damages Life"
        );
        assert!(g.card(atk).rested, "the attacker stays rested");
        assert_eq!(g.decision().phase, Phase::Main);
    }
}

/// CR 7-1-4-1-1-2: the top Life card goes to its owner's hand and only the owner learns it.
#[test]
fn leader_damage_moves_top_life_to_hand() {
    let mut g = base().life(P1, &["C3", "C2", "C1"]).build();
    let (lead0, lead1) = (leader(&g, P0), leader(&g, P1));
    let life = ids(&g, P1, ZoneKind::Life);
    let events = clash(&mut g, lead0, lead1);

    assert_eq!(ids(&g, P1, ZoneKind::Life), life[1..], "the top card left");
    assert_eq!(ids(&g, P1, ZoneKind::Hand), [life[0]]);
    assert!(
        events.contains(&Event::Moved {
            uid: life[0],
            from: ZoneKind::Life,
            to: ZoneKind::Hand,
            visible_to: [false, true]
        }),
        "a hidden move: only the owner sees which card"
    );
    assert_eq!(
        g.card(life[0]).known.map(|k| k.identity),
        [false, true],
        "the attacker never learns the card"
    );
    let told = |seat: Seat| {
        events
            .iter()
            .map(|e| e.describe(&g, seat))
            .collect::<Vec<_>>()
            .join(" ")
    };
    assert!(told(P1).contains("Char 3"), "{}", told(P1));
    assert!(!told(P0).contains("Char 3"), "{}", told(P0));
    assert_eq!(g.view(P0).opp_known_hand.len(), 0);
    assert_eq!(g.view(P0).opp.hand_count, 1);
}

/// CR 7-1-4-1-1-2, 10-1-5: a Life card with [Trigger] may be revealed and its Trigger activated
/// instead of going to hand; the card is trashed after. One without [Trigger] is just added.
#[test]
fn life_trigger_prompt_only_for_trigger_cards() {
    // The top card has no Trigger: no prompt.
    let mut g = base().life(P1, &["C1", "T1"]).build();
    let (lead0, lead1) = (leader(&g, P0), leader(&g, P1));
    clash(&mut g, lead0, lead1);
    assert_eq!(g.decision().phase, Phase::Main, "no Trigger, no prompt");

    // The top card has one: P1 chooses, and the card isn't in hand yet.
    let build = || base().life(P1, &["T1", "C1"]).build();
    let mut g = build();
    let (lead0, lead1) = (leader(&g, P0), leader(&g, P1));
    let t1 = ids(&g, P1, ZoneKind::Life)[0];
    clash(&mut g, lead0, lead1);
    assert_eq!(g.decision().phase, Phase::LifeTrigger);
    assert_eq!(g.decision().actor, P1);
    assert_eq!(options(&g), [NO_TRIGGER, TRIGGER]);
    assert!(ids(&g, P1, ZoneKind::Hand).is_empty(), "still not in hand");
    assert_eq!(
        g.card(t1).known.map(|k| k.identity),
        [false, true],
        "the owner looked at it, the attacker didn't"
    );

    // Declined: it is added to hand, hidden from the attacker.
    let events = act(&mut g, NO_TRIGGER);
    assert_eq!(ids(&g, P1, ZoneKind::Hand), [t1]);
    assert_eq!(g.card(t1).known.map(|k| k.identity), [false, true]);
    assert!(events.contains(&Event::Moved {
        uid: t1,
        from: ZoneKind::Life,
        to: ZoneKind::Hand,
        visible_to: [false, true]
    }));
    assert_eq!(g.decision().phase, Phase::Main);
    assert_eq!(g.decision().actor, P0, "the turn player carries on");

    // Activated: revealed to both, then trashed.
    let mut g = build();
    let (lead0, lead1) = (leader(&g, P0), leader(&g, P1));
    clash(&mut g, lead0, lead1);
    let events = act(&mut g, TRIGGER);
    assert!(events.contains(&Event::Revealed { uid: t1 }));
    assert_eq!(ids(&g, P1, ZoneKind::Trash), [t1]);
    assert!(ids(&g, P1, ZoneKind::Hand).is_empty());
    assert_eq!(g.card(t1).known.map(|k| k.identity), [true, true]);
    assert_eq!(life_after(&g, P1), 1);
    assert_eq!(g.decision().phase, Phase::Main);
    assert!(
        events
            .iter()
            .any(|e| e.describe(&g, P0).contains("Trigger One")),
        "a revealed card is named to the attacker"
    );
}

/// Before the prompt the attacker's view hides what the Life card is.
#[test]
fn the_trigger_prompt_does_not_show_the_card_to_the_attacker() {
    let mut g = base().life(P1, &["T1", "C1"]).build();
    let (lead0, lead1) = (leader(&g, P0), leader(&g, P1));
    clash(&mut g, lead0, lead1);
    let seen = format!("{:?}", g.view(P0));
    let t1 = ids(&g, P1, ZoneKind::Life)[0];
    assert!(!seen.contains(&format!("uid: {t1}")), "{seen}");
}

/// CR 7-1-4-1-1-1: an attack that hits a Leader with 0 Life wins the game.
#[test]
fn zero_life_damage_loses() {
    let mut g = base().field(P0, &["C4", "C5"]).life(P1, &["C1"]).build();
    let (a, b) = (
        uid(&g, P0, ZoneKind::Characters, "C4"),
        uid(&g, P0, ZoneKind::Characters, "C5"),
    );
    let lead1 = leader(&g, P1);

    clash(&mut g, a, lead1);
    assert_eq!(life_after(&g, P1), 0);
    assert!(
        g.outcome().is_none(),
        "taking the last Life card is not a loss"
    );

    let events = clash(&mut g, b, lead1);
    let won = Outcome {
        winner: Some(P0),
        reason: EndReason::LifeOut,
    };
    assert_eq!(g.outcome(), Some(won));
    assert!(events.contains(&Event::GameOver(won)));
    assert_eq!(g.decision().phase, Phase::GameOver);
    assert!(g.decision().options.is_empty());
    assert_eq!(
        g.why_not(&Action::EndTurn).map(|w| w.rule),
        Some("game_over")
    );
}

/// CR 6-5-5-2: DON!! given to a card add 1000 power each, during their owner's turn only.
#[test]
fn don_power_only_on_owners_turn() {
    let mut g = base().field(P0, &["C2"]).don(P0, 2, 0, 8).build();
    let (c2, lead0) = (ids(&g, P0, ZoneKind::Characters)[0], leader(&g, P0));
    assert_eq!(g.power(c2), 3000);
    act(&mut g, Action::AttachDon(c2));
    act(&mut g, Action::AttachDon(c2));
    assert_eq!(g.card(c2).don, 2);
    assert_eq!(g.power(c2), 5000, "own turn: +2000");
    assert_eq!(g.view(P0).me.characters[0].power, 5000);
    assert_eq!(g.view(P1).opp.characters[0].power, 5000);
    assert_eq!(g.power(lead0), 5000, "no DON!! there");

    act(&mut g, Action::EndTurn);
    assert_eq!(g.turn_player(), P1);
    assert_eq!(
        g.card(c2).don,
        2,
        "the DON!! stays until its owner's Refresh"
    );
    assert_eq!(g.power(c2), 3000, "the other turn: printed power");
    assert_eq!(g.view(P0).me.characters[0].power, 3000);
    assert_eq!(g.view(P1).opp.characters[0].power, 3000);
}

/// The extra power decides a battle on the attacker's turn.
#[test]
fn attached_don_lets_the_attacker_win() {
    let mut g = base()
        .field(P0, &["C2"])
        .life(P1, &["C1", "C1"])
        .don(P0, 2, 0, 8)
        .build();
    let (c2, lead1) = (ids(&g, P0, ZoneKind::Characters)[0], leader(&g, P1));
    clash(&mut g, c2, lead1);
    assert_eq!(life_after(&g, P1), 2, "3000 against 5000 fails");

    let mut g = base()
        .field(P0, &["C2"])
        .life(P1, &["C1", "C1"])
        .don(P0, 2, 0, 8)
        .build();
    let (c2, lead1) = (ids(&g, P0, ZoneKind::Characters)[0], leader(&g, P1));
    act(&mut g, Action::AttachDon(c2));
    act(&mut g, Action::AttachDon(c2));
    clash(&mut g, c2, lead1);
    assert_eq!(life_after(&g, P1), 1, "5000 against 5000 hits");
}

/// The views show current power and cost from the readers, not the printed values.
#[test]
fn view_uses_the_power_and_cost_readers() {
    let mut g = base()
        .field(P0, &["C3"])
        .hand(P0, &["C2"])
        .don(P0, 1, 0, 9)
        .build();
    let c3 = ids(&g, P0, ZoneKind::Characters)[0];
    let c2 = ids(&g, P0, ZoneKind::Hand)[0];
    act(&mut g, Action::AttachDon(c3));
    let v = g.view(P0);
    assert_eq!(v.me.characters[0].power, g.power(c3));
    assert_eq!(v.me.characters[0].power, 5000);
    assert_eq!(v.my_hand[0].cost, g.cost(c2));
    assert_eq!(v.my_hand[0].power, g.power(c2));
    assert_eq!(g.cost(c3), 3);
}

/// `[Blocker]` is a passive effect, unconditional or with conditions the passive check reads.
#[test]
fn blocker_is_unconditional_and_typed() {
    let g = base().field(P1, &["B1", "C2"]).build();
    let (b1, c2) = (
        uid(&g, P1, ZoneKind::Characters, "B1"),
        uid(&g, P1, ZoneKind::Characters, "C2"),
    );
    assert!(keywords::has_blocker(&g, b1));
    assert!(!keywords::has_blocker(&g, c2));

    let db = real_db();
    let def = |id: &str| db.def(db.idx(id).unwrap_or_else(|| panic!("no card {id}")));
    assert!(
        def("EB01-017").unsupported.is_empty(),
        "Blueno is exactly a passive [Blocker]: {:?}",
        def("EB01-017").unsupported
    );
    assert!(
        !def("OP06-113").unsupported.is_empty(),
        "Raki gains [Blocker] only with another Character of a type; the condition isn't implemented"
    );
    // `data/card_text.jsonl:963`, OP06-054 Borsalino: "If you have 5 or less cards in your hand,
    // this Character gains [Blocker]." `:919` OP06-010 Douglas Bullet: "If your Leader has the
    // {FILM} type, this Character gains [Blocker]."
    for id in ["OP06-054", "OP06-010"] {
        assert!(
            def(id).unsupported.is_empty(),
            "{id}: {:?}",
            def(id).unsupported
        );
    }
    let borsalino = |hand: usize| {
        let g = Scenario::new(real_db(), ["OP17-039", "OP09-042"])
            .deck(P0, &["OP06-054"])
            .deck(P1, &["OP06-054"])
            .hand(P1, &vec!["OP06-054"; hand])
            .field(P1, &["OP06-054"])
            .build();
        let b = g.zone(P1, ZoneKind::Characters)[0].0;
        keywords::has_blocker(&g, b)
    };
    assert!(borsalino(5));
    assert!(!borsalino(6));
    let bullet = |leader: &str| {
        let g = Scenario::new(real_db(), ["OP17-039", leader])
            .deck(P0, &["OP06-010"])
            .deck(P1, &["OP06-010"])
            .field(P1, &["OP06-010"])
            .build();
        let b = g.zone(P1, ZoneKind::Characters)[0].0;
        keywords::has_blocker(&g, b)
    };
    assert!(bullet("OP02-072"), "Z is {{FILM}}");
    assert!(!bullet("OP09-042"), "Buggy is not {{FILM}}");

    let g = Scenario::new(real_db(), ["OP17-039", "OP09-042"])
        .deck(P0, &["EB01-017"])
        .deck(P1, &["EB01-017"])
        .field(P1, &["EB01-017"])
        .build();
    let blueno = uid(&g, P1, ZoneKind::Characters, "EB01-017");
    assert!(keywords::has_blocker(&g, blueno));
}

/// CR 6-5-6-1: no battle on a player's first turn, so no Attack is offered.
#[test]
fn no_attack_is_offered_on_the_first_turns() {
    for turn in [1, 2] {
        let g = base().turn(turn, P0).field(P0, &["C2"]).build();
        assert!(
            g.decision()
                .options
                .iter()
                .all(|a| !matches!(a, Action::Attack(_))),
            "CR 6-5-6-1, turn {turn}"
        );
    }
}

/// CR 7-1-4-1-1-2: the battle goes on through the Trigger choice, until 7-1-5.
#[test]
fn trigger_prompt_keeps_the_battle() {
    let mut g = base().life(P1, &["T1", "C1"]).build();
    let (lead0, lead1) = (leader(&g, P0), leader(&g, P1));
    clash(&mut g, lead0, lead1);
    assert_eq!(g.phase(), Phase::LifeTrigger);
    assert_eq!((g.attacker(), g.defender()), (Some(lead0), Some(lead1)));
    for s in Seat::BOTH {
        let copy = g.seat_copy(s, 7);
        assert_eq!(
            (copy.attacker(), copy.defender()),
            (Some(lead0), Some(lead1))
        );
    }
    act(&mut g, NO_TRIGGER);
    assert_eq!((g.attacker(), g.defender()), (None, None));
}

/// The phase tells the attacker the hit Life card has a [Trigger], so the attacker's copy deals
/// that place a card with one: the copy offers the same choice and accepts it.
#[test]
fn attacker_copy_at_trigger_prompt_keeps_a_trigger_card_on_top() {
    let mut g = base()
        .deck(P1, &["C1", "C2", "C3"])
        .hand(P1, &["C4", "C5"])
        .life(P1, &["T1", "C1", "C2"])
        .build();
    let (lead0, lead1) = (leader(&g, P0), leader(&g, P1));
    clash(&mut g, lead0, lead1);
    assert_eq!(g.phase(), Phase::LifeTrigger);
    assert!(options(&g).contains(&TRIGGER));
    for seed in 0..200u64 {
        let mut c = g.seat_copy(P0, 0xABCDEF ^ seed);
        assert_eq!(c.phase(), Phase::LifeTrigger);
        assert_eq!(options(&c), options(&g), "seed {seed}");
        c.apply(&TRIGGER)
            .unwrap_or_else(|e| panic!("seed {seed}: {e}"));
    }
}

/// The owner sees the Life card they are deciding about; the attacker doesn't, until it is
/// revealed.
#[test]
fn trigger_card_is_shown_to_its_owner_only() {
    let mut g = base().life(P1, &["T1", "C1"]).build();
    let (lead0, lead1) = (leader(&g, P0), leader(&g, P1));
    clash(&mut g, lead0, lead1);
    let t1 = vanilla_db().idx("T1");
    assert_eq!(g.view(P1).trigger, t1);
    assert_eq!(g.view(P0).trigger, None);
    act(&mut g, NO_TRIGGER);
    assert_eq!(g.view(P1).trigger, None);
}

/// A Character counter from hand always boosts the card in the battle and is never asked about:
/// the Leader being attacked, with Characters on the field, is boosted and the Characters aren't.
#[test]
fn character_counter_boosts_the_attacked_leader_and_asks_nothing() {
    let mut g = base()
        .field(P1, &["C2", "C3"])
        .hand(P1, &["K2", "K2"])
        .life(P1, &["C1", "C1", "C1"])
        .build();
    let (lead0, lead1) = (leader(&g, P0), leader(&g, P1));
    let hand = ids(&g, P1, ZoneKind::Hand);
    let (k_a, k_b) = (hand[0], hand[1]);
    let c2 = uid(&g, P1, ZoneKind::Characters, "C2");
    let c3 = uid(&g, P1, ZoneKind::Characters, "C3");
    attack(&mut g, lead0, lead1);
    act(&mut g, NO_BLOCKER);

    let events = act(&mut g, Action::Pick(k_a));
    assert!(events.contains(&Event::Countered {
        uid: k_a,
        amount: 2000
    }));
    assert_eq!(events.len(), 2, "the trash and the counter, nothing else: {events:?}");
    assert_eq!(g.decision().actor, P1);
    assert_eq!(g.decision().phase, Phase::Counter);
    assert_eq!(options(&g), [RESOLVE, Action::Pick(k_b)], "the Counter Step again");
    assert_eq!(g.view(P1).counter_amount, 2000);
    assert_eq!(g.power(c2), 3000);
    assert_eq!(g.power(c3), 4000);

    let events = act(&mut g, RESOLVE);
    assert!(events.contains(&Event::PowersCompared {
        attacker: lead0,
        defender: lead1,
        attacker_power: 5000,
        defender_power: 7000
    }));
    assert_eq!(life_after(&g, P1), 3, "the attack failed");
}

/// The same when a Character is the one attacked: it gets the boost, the Leader and the other
/// Character don't.
#[test]
fn character_counter_boosts_the_attacked_character_and_asks_nothing() {
    let mut g = base()
        .field(P1, &["C3"])
        .rested_field(P1, &["C2"])
        .hand(P1, &["K2", "K2"])
        .life(P1, &["C1", "C1", "C1"])
        .build();
    let (lead0, lead1) = (leader(&g, P0), leader(&g, P1));
    let hand = ids(&g, P1, ZoneKind::Hand);
    let (k_a, k_b) = (hand[0], hand[1]);
    let c2 = uid(&g, P1, ZoneKind::Characters, "C2");
    let c3 = uid(&g, P1, ZoneKind::Characters, "C3");
    attack(&mut g, lead0, c2);
    act(&mut g, NO_BLOCKER);

    let events = act(&mut g, Action::Pick(k_a));
    assert!(events.contains(&Event::Countered {
        uid: k_a,
        amount: 2000
    }));
    assert_eq!(events.len(), 2, "the trash and the counter, nothing else: {events:?}");
    assert_eq!(g.decision().phase, Phase::Counter);
    assert_eq!(options(&g), [RESOLVE, Action::Pick(k_b)], "the Counter Step again");
    assert_eq!(g.view(P1).counter_amount, 2000);
    assert_eq!(g.power(lead1), 5000);
    assert_eq!(g.power(c3), 4000);

    let events = act(&mut g, RESOLVE);
    assert!(events.contains(&Event::PowersCompared {
        attacker: lead0,
        defender: c2,
        attacker_power: 5000,
        defender_power: 5000
    }));
    assert_eq!(g.power(c3), 4000);
}

/// A blocked attack: the Blocker has taken the attacked card's place, so it gets the boost.
#[test]
fn character_counter_boosts_the_blocker_and_asks_nothing() {
    let mut g = base()
        .field(P1, &["B1", "C2"])
        .hand(P1, &["K2"])
        .life(P1, &["C1", "C1"])
        .build();
    let (lead0, lead1) = (leader(&g, P0), leader(&g, P1));
    let b1 = uid(&g, P1, ZoneKind::Characters, "B1");
    let c2 = uid(&g, P1, ZoneKind::Characters, "C2");
    let k2 = uid(&g, P1, ZoneKind::Hand, "K2");
    attack(&mut g, lead0, lead1);
    act(&mut g, Action::Pick(b1));

    let events = act(&mut g, Action::Pick(k2));
    assert!(events.contains(&Event::Countered {
        uid: k2,
        amount: 2000
    }));
    assert_eq!(events.len(), 2, "the trash and the counter, nothing else: {events:?}");
    assert_eq!(g.decision().phase, Phase::Counter);
    assert_eq!(options(&g), [RESOLVE], "the Counter Step again");
    assert_eq!(g.view(P1).counter_amount, 2000);
    assert_eq!(g.power(c2), 3000);
    assert_eq!(g.power(lead1), 5000);

    let events = act(&mut g, RESOLVE);
    assert!(events.contains(&Event::PowersCompared {
        attacker: lead0,
        defender: b1,
        attacker_power: 5000,
        defender_power: 5000
    }));
    assert_eq!(life_after(&g, P1), 2, "the Leader was not hit");
}
