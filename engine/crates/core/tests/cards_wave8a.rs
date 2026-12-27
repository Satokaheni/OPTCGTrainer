//! Wave 8a pieces, each tested with a real card's own words. Sim lines are 1.46b
//! `GameplayLogicScript.cs`. A line that starts `data/card_text_1.46b.jsonl` quotes the card. A test
//! that names a check (`1.9`) or a numbered test means `reports/wave8a-check.md`.

use optcg_cards::testing::set_db;
use optcg_core::actions::{Action, ButtonKind, DonSpot};
use optcg_core::events::Event;
use optcg_core::keywords::{has_blocker, has_rush_characters};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
/// One colour (blue), <Slash>.
const ROCKS: &str = "OP17-039";
/// Green and yellow, <Wisdom>.
const ROBIN: &str = "EB05-010";
/// Red and green, <Strike>, {Straw Hat Crew}.
const LUFFY: &str = "OP13-001";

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

fn has_button(g: &Game, kind: ButtonKind) -> bool {
    g.decision().options.iter().any(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind))
}

fn press_offered(g: &mut Game, kind: ButtonKind) -> Vec<Event> {
    let a = g
        .decision()
        .options
        .iter()
        .copied()
        .find(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind))
        .unwrap_or_else(|| panic!("no {kind:?} button in {:?}", g.decision().options));
    act(g, a)
}

fn choose(g: &mut Game, choice: i8) -> Vec<Event> {
    act(g, Action::Button { kind: ButtonKind::V3Choice, choice })
}

fn play(g: &mut Game, seat: Seat, id: &str) -> Vec<Event> {
    let card = uid(g, seat, ZoneKind::Hand, id);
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

/// The attacked player blocks with nothing and resolves the attack.
fn to_damage(g: &mut Game) {
    if has_button(g, ButtonKind::NoBlocker) {
        press_offered(g, ButtonKind::NoBlocker);
    }
    press_offered(g, ButtonKind::ResolveAttack);
}

/// P0's `attacker` attacks P1's Leader: the target is picked, so the attack's effects are queued.
fn attack_leader(g: &mut Game, attacker: Uid) {
    let them = leader(g, P1);
    act(g, Action::Attack(attacker));
    act(g, Action::Pick(them));
}

// ---------------------------------------------------------------------------------------------
// proc.LeaderColorCountOrMore

/// `data/card_text_1.46b.jsonl`, EB03-044 Black Maria: "If your Leader is multicolored, this Character
/// gains [Blocker]." The passive reads the colours printed on the owner's Leader, live (sim 3316,
/// `LeaderColorCount` 27522).
#[test]
fn eb03_044_has_blocker_only_with_a_multicolored_leader() {
    for (lead, blocker) in [(ROBIN, true), (LUFFY, true), (ROCKS, false)] {
        let g = base_for([lead, ROCKS]).field(P0, &["EB03-044"]).build();
        let maria = uid(&g, P0, ZoneKind::Characters, "EB03-044");
        assert_eq!(has_blocker(&g, maria), blocker, "Leader {lead}");
    }
}

/// OP14-108 Silvers Rayleigh: "[On Play] If your Leader is multicolored and your opponent has 3 or
/// less Life cards, K.O. up to 1 of your opponent's Characters with 7000 base power or less." The
/// colours are read when the ability is queued (sim 3040): a one-colour Leader asks nothing.
#[test]
fn op14_108_on_play_needs_a_multicolored_leader() {
    for (lead, asked) in [(ROBIN, true), (ROCKS, false)] {
        let mut g = base_for([lead, ROCKS]).hand(P0, &["OP14-108"]).field(P1, &[FILLER]).build();
        let victim = uid(&g, P1, ZoneKind::Characters, FILLER);
        play(&mut g, P0, "OP14-108");
        assert_eq!(picks(&g).contains(&victim), asked, "Leader {lead}");
        if !asked {
            assert!(g.decision().options.contains(&Action::EndTurn), "nothing is asked: back in the Main Phase");
        }
    }
}

// ---------------------------------------------------------------------------------------------
// proc.LeaderStrikeTypeRequired

/// EB05-055 Nami: "[Your Turn] [On Play] If your Leader has the <Wisdom> attribute, add up to 1 card
/// from the top of your deck to the top of your Life cards." Read once, when queued (sim 2996): with
/// the <Wisdom> Robin the choice 0 or 1 is asked; with the <Strike> Luffy nothing is.
#[test]
fn eb05_055_asks_only_with_a_wisdom_leader() {
    for (lead, asked) in [(ROBIN, true), (LUFFY, false)] {
        let mut g = base_for([lead, ROCKS]).hand(P0, &["EB05-055"]).build();
        play(&mut g, P0, "EB05-055");
        assert_eq!(has_button(&g, ButtonKind::V3Choice), asked, "Leader {lead}");
        if asked {
            let life = ids(&g, P0, ZoneKind::Life).len();
            choose(&mut g, 1);
            assert_eq!(ids(&g, P0, ZoneKind::Life).len(), life + 1, "1 card added to the Life cards");
        } else {
            assert!(g.decision().options.contains(&Action::EndTurn));
        }
    }
}

/// ST32-004 Silvers Rayleigh: "If your Leader has the <Slash> attribute, this Character gains [Rush:
/// Character]." A passive, read live (sim 3296): the <Slash> Rocks gives it, the <Wisdom> Robin
/// doesn't. ST32-005 Zoro's [On Play] has the same condition.
#[test]
fn st32_004_and_005_read_the_leaders_slash_attribute() {
    for (lead, slash) in [(ROCKS, true), (ROBIN, false)] {
        let mut g = base_for([lead, ROCKS]).hand(P0, &["ST32-004", "ST32-005"]).build();
        play(&mut g, P0, "ST32-004");
        let rayleigh = uid(&g, P0, ZoneKind::Characters, "ST32-004");
        assert_eq!(has_rush_characters(&g, rayleigh), slash, "Leader {lead}");
        while !g.decision().options.contains(&Action::EndTurn) {
            press_offered(&mut g, ButtonKind::SelectEnemyCharacters);
        }
        play(&mut g, P0, "ST32-005");
        assert_eq!(g.decision().options.contains(&Action::EndTurn), !slash, "Zoro's [On Play] asks with a <Slash> Leader only: {lead}");
    }
}

// ---------------------------------------------------------------------------------------------
// details.LessThanXAvailableDon

/// OP13-001 Monkey.D.Luffy: "[DON!! x1] [On Your Opponent's Attack] If you have 5 or less active DON!!
/// cards, you may rest any number of your DON!! cards." The count is the active DON!! of the cost
/// area when the effect resolves (sim 3999, `AvailableDon` 9071); a DON!! given to a card is neither
/// active nor rested (CR 4-4-2), so 5 active with 2 given still asks.
#[test]
fn op13_001_asks_only_with_five_or_fewer_active_don() {
    for (active, given, asked) in [(5u8, 1u8, true), (6, 1, false), (0, 1, true), (5, 2, true), (6, 2, false)] {
        let mut g = base_for([ROCKS, LUFFY])
            .field(P0, &[FILLER])
            .don(P1, active, 0, 10 - active)
            .leader_don(P1, given)
            .build();
        let attacker = uid(&g, P0, ZoneKind::Characters, FILLER);
        attack_leader(&mut g, attacker);
        let asked_now = g.decision().actor == P1 && has_button(&g, ButtonKind::SelectFriendlyTargets);
        assert_eq!(asked_now, asked, "{active} active, {given} given");
        if asked && active > 0 {
            assert!(don_picks(&g).contains(&DonSpot::Active { seat: P1, held: false }), "an active DON!! may be rested");
        }
        if !asked {
            assert!(has_button(&g, ButtonKind::NoBlocker), "nothing is asked: the Block Step");
        }
    }
}

// ---------------------------------------------------------------------------------------------
// targetOverrides: TargetCount, FriendlyOnly, ActiveOnly, Leader, OnlyStrikeTypes

/// `data/card_text_1.46b.jsonl`, ST32-001 Kin'emon (the attribute is <Slash> in the data; the text file
/// lost the word): "[On Play] You may rest your <Slash> attribute Leader or 1 of your DON!! cards: Draw 2
/// cards and trash 1 card from your hand." The step's main target is an active DON!!; its override is the
/// owner's active <Slash> Leader (sim 4230-4241: a card passes the override or the main target). Test 14.
#[test]
fn kinemon_rests_slash_leader() {
    // An active <Slash> Leader, and no active DON!! once Kin'emon is paid for.
    let mut g = base_for([ROCKS, ROCKS]).hand(P0, &["ST32-001", FILLER]).don(P0, 1, 0, 9).build();
    play(&mut g, P0, "ST32-001");
    let me = leader(&g, P0);
    assert_eq!(picks(&g), [me], "only the <Slash> Leader can pay");
    assert!(don_picks(&g).is_empty(), "no active DON!! is left");
    assert!(has_button(&g, ButtonKind::Cancel), "the price may be declined");
    let hand = ids(&g, P0, ZoneKind::Hand).len();
    act(&mut g, Action::Pick(me));
    assert!(g.card(me).rested, "the Leader is rested");
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), hand + 2, "then 2 cards are drawn");
    let one = picks(&g)[0];
    act(&mut g, Action::Pick(one));
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), hand + 1, "and 1 is trashed");

    // A rested Leader can't pay: Cancel only.
    let mut g = base_for([ROCKS, ROCKS]).hand(P0, &["ST32-001"]).don(P0, 1, 0, 9).rest_leader(P0).build();
    play(&mut g, P0, "ST32-001");
    assert!(picks(&g).is_empty() && don_picks(&g).is_empty(), "{:?}", g.decision().options);
    assert_eq!(g.decision().options, [button(ButtonKind::Cancel)]);

    // Luffy's <Strike> Leader can't pay either; an active DON!! can.
    let mut g = base_for([LUFFY, ROCKS]).hand(P0, &["ST32-001"]).don(P0, 2, 0, 8).build();
    play(&mut g, P0, "ST32-001");
    assert!(picks(&g).is_empty(), "not the <Strike> Leader: {:?}", g.decision().options);
    assert_eq!(don_picks(&g), [DonSpot::Active { seat: P0, held: false }]);
}

// ---------------------------------------------------------------------------------------------
// effect.BuffCombatXPerPrevTargets

/// OP13-001 Monkey.D.Luffy: "... you may rest any number of your DON!! cards. For every DON!! card rested
/// this way, this Leader or up to 1 of your {Straw Hat Crew} type Characters gains +2000 power during
/// this battle." The count is the step before's picks, DON!! included (sim 1832, 17104; check 1.3). With
/// 0 rested the buff target is still asked and gets +0 (check 2.3). Test 10.
#[test]
fn luffy_leader_counts_rested_don() {
    for rest in [3usize, 0] {
        let mut g = base_for([ROCKS, LUFFY]).field(P0, &[FILLER]).don(P1, 5, 0, 5).leader_don(P1, 1).build();
        let attacker = uid(&g, P0, ZoneKind::Characters, FILLER);
        attack_leader(&mut g, attacker);
        for _ in 0..rest {
            act(&mut g, Action::PickDon(DonSpot::Active { seat: P1, held: false }));
        }
        press_offered(&mut g, ButtonKind::SelectFriendlyTargets);
        assert_eq!(g.don(P1).active as usize, 5 - rest, "{rest} DON!! rested");
        let luffy = leader(&g, P1);
        assert!(picks(&g).contains(&luffy), "the buff target is asked with {rest} rested: {:?}", g.decision().options);
        let before = g.power(luffy);
        act(&mut g, Action::Pick(luffy));
        assert_eq!(g.power(luffy) - before, 2000 * rest as i32, "{rest} rested");
    }
}

/// ST16-002 Gordon: "You may trash any number of {Music} type cards from your hand. Your Leader or 1 of
/// your Characters gains +1000 power during this battle for every card trashed." Two trashed give +2000
/// to the one card chosen, never +1000 to two (Q&A); a non-{Music} card isn't offered. Test 11.
#[test]
fn buff_counts_step_before_only() {
    let mut g = base_for([ROCKS, ROCKS])
        .field(P0, &[FILLER])
        .field(P1, &["ST16-002"])
        .hand(P1, &["P-057", "P-058", FILLER])
        .build();
    let attacker = uid(&g, P0, ZoneKind::Characters, FILLER);
    attack_leader(&mut g, attacker);
    let filler = uid(&g, P1, ZoneKind::Hand, FILLER);
    assert!(!picks(&g).contains(&filler), "only {{Music}} cards may be trashed");
    for id in ["P-057", "P-058"] {
        let card = uid(&g, P1, ZoneKind::Hand, id);
        act(&mut g, Action::Pick(card));
    }
    press_offered(&mut g, ButtonKind::SelectTrashTargets);
    let them = leader(&g, P1);
    let gordon = uid(&g, P1, ZoneKind::Characters, "ST16-002");
    assert!(picks(&g).contains(&them) && picks(&g).contains(&gordon));
    act(&mut g, Action::Pick(them));
    assert_eq!(g.power(them), 5000 + 2000, "+1000 for each of the 2 trashed");
    assert_eq!(g.card(gordon).power_this_battle, 0, "one target only");
}

/// P-051 Shanks: "[When Attacking] You may trash any number of cards from your hand. This Character
/// gains +1000 power during this battle for every card trashed." The buff takes the card itself with no
/// question (`AutoSelf`); 0 trashed is +0.
#[test]
fn p_051_gains_1000_for_each_card_trashed() {
    for n in [2usize, 0] {
        let mut g = base_for([ROCKS, ROCKS]).field(P0, &["P-051"]).hand(P0, &[FILLER, FILLER, FILLER]).build();
        let shanks = uid(&g, P0, ZoneKind::Characters, "P-051");
        attack_leader(&mut g, shanks);
        let hand = ids(&g, P0, ZoneKind::Hand);
        for &card in &hand[..n] {
            act(&mut g, Action::Pick(card));
        }
        press_offered(&mut g, ButtonKind::SelectTrashTargets);
        assert_eq!(g.card(shanks).power_this_battle, 1000 * n as i32, "{n} trashed");
    }
}

// ---------------------------------------------------------------------------------------------
// effect.AddToLifeIsHidden

/// OP16-119 Marshall.D.Teach: "[On Play] Look at 3 cards from the top of your deck; add up to 1 card to
/// the top of your Life cards. Then, place the rest at the bottom of your deck in any order." The card
/// comes from the look list (sim 2468, `MoveDeckCardToLife`), face down: its owner looked at it and
/// knows it, the opponent doesn't (check 1.8). Test 16.
#[test]
fn teach_life_card_known_to_owner() {
    let mut g = base_for([ROCKS, ROCKS])
        .hand(P0, &["OP16-119"])
        .deck(P0, &["OP01-016", "EB05-055", "OP14-108", FILLER, FILLER])
        .build();
    let (life, deck) = (ids(&g, P0, ZoneKind::Life).len(), ids(&g, P0, ZoneKind::Deck).len());
    play(&mut g, P0, "OP16-119");
    let looked = picks(&g);
    assert_eq!(looked.len(), 3, "the three looked at may be added: {:?}", g.decision().options);
    let added = looked[1];
    act(&mut g, Action::Pick(added));
    while g.decision().actor == P0 && !g.decision().options.contains(&Action::EndTurn) {
        let a = g.decision().options[0];
        act(&mut g, a);
    }
    assert_eq!(ids(&g, P0, ZoneKind::Life).len(), life + 1, "Life +1");
    assert_eq!(ids(&g, P0, ZoneKind::Life)[0], added, "on top");
    assert_eq!(ids(&g, P0, ZoneKind::Deck).len(), deck - 1, "deck -1");
    assert!(!g.card(added).face_up);
    assert!(g.card(added).known[P0.index()].identity, "its owner looked at it");
    assert!(!g.card(added).known[P1.index()].identity, "the opponent wasn't shown it");
}

/// OP16-119 again: "add up to 1": none added moves nothing to the Life cards.
#[test]
fn teach_may_add_nothing() {
    let mut g = base_for([ROCKS, ROCKS]).hand(P0, &["OP16-119"]).build();
    let life = ids(&g, P0, ZoneKind::Life).len();
    play(&mut g, P0, "OP16-119");
    press_offered(&mut g, ButtonKind::SelectFriendlyTargets);
    while g.decision().actor == P0 && !g.decision().options.contains(&Action::EndTurn) {
        let a = g.decision().options[0];
        act(&mut g, a);
    }
    assert_eq!(ids(&g, P0, ZoneKind::Life).len(), life);
}

// ---------------------------------------------------------------------------------------------
// proc.YourCharacterMatchingTargetKOd and target.NotBlocker

/// P1's turn: P1 (Marshall.D.Teach, a {Blackbeard Pirates} Leader) holds OP09-098 Black Hole ("negate the
/// effect of up to 1 of your opponent's Characters during this turn. Then, if that Character has a cost
/// of 4 or less, K.O. it."); P0 is Robin.
fn robin_against_black_hole(p0_field: &[&str]) -> Game {
    base_for([ROBIN, "OP09-081"]).turn(3, P1).field(P0, p0_field).hand(P1, &["OP09-098"]).build()
}

/// P1's Black Hole negates `victim` and K.O.s it. Returns whether Robin's Leader effect was then asked of P0.
fn black_hole(g: &mut Game, victim: Uid) -> bool {
    let hole = uid(g, P1, ZoneKind::Hand, "OP09-098");
    act(g, Action::Activate { card: hole, choice: 0 });
    act(g, Action::Pick(victim));
    assert!(!ids(g, P0, ZoneKind::Characters).contains(&victim), "K.O.'d");
    g.decision().actor == P0 && has_button(g, ButtonKind::V3Choice)
}

/// EB05-010 Nico Robin: "[Once Per Turn] When one of your Characters with the <Wisdom> attribute and
/// without [Blocker] is K.O.'d, add up to 1 card from the top of your deck to the top of your Life
/// cards." [Blocker] is read while the K.O.'d card is still on the field (sim 28567, 17437). The three
/// official answers: EB01-057 Shirahoshi's [Blocker] negated: offered; EB04-057 Vegapunk's [Blocker] from
/// its [DON!! x1], negated: offered; a [Blocker] an effect gave can't be negated: not offered (OP12-012
/// Buggy's gift stands for OP07-103 Chopper's [Trigger], whose `GainBlocker` isn't built). Test 17.
#[test]
fn robin_leader_ko_filter() {
    // A printed [Blocker], negated.
    let mut g = robin_against_black_hole(&["EB01-057"]);
    let shirahoshi = uid(&g, P0, ZoneKind::Characters, "EB01-057");
    assert!(black_hole(&mut g, shirahoshi), "negated [Blocker]: offered");
    let life = ids(&g, P0, ZoneKind::Life).len();
    choose(&mut g, 1);
    assert_eq!(ids(&g, P0, ZoneKind::Life).len(), life + 1);

    // Vegapunk with a DON!! given in P0's turn, negated in P1's.
    let mut g = base_for([ROBIN, "OP09-081"]).field(P0, &["EB04-057"]).hand(P1, &["OP09-098"]).build();
    let vegapunk = uid(&g, P0, ZoneKind::Characters, "EB04-057");
    act(&mut g, Action::AttachDon(vegapunk));
    assert!(has_blocker(&g, vegapunk), "[DON!! x1]: [Blocker]");
    act(&mut g, Action::EndTurn);
    assert_eq!(g.card(vegapunk).don, 1, "the DON!! stays given in P1's turn");
    assert!(black_hole(&mut g, vegapunk), "negated [Blocker] of [DON!! x1]: offered");

    // A <Wisdom> Character with [Blocker], K.O.'d in battle without negation: not offered.
    let mut g = base_for([ROBIN, ROCKS]).turn(3, P1).rested_field(P0, &["EB01-057"]).field(P1, &[FILLER]).build();
    let shirahoshi = uid(&g, P0, ZoneKind::Characters, "EB01-057");
    let attacker = uid(&g, P1, ZoneKind::Characters, FILLER);
    act(&mut g, Action::Attack(attacker));
    act(&mut g, Action::Pick(shirahoshi));
    to_damage(&mut g);
    assert!(!ids(&g, P0, ZoneKind::Characters).contains(&shirahoshi));
    assert!(!has_button(&g, ButtonKind::V3Choice), "[Blocker] in force: not offered");

    // EB01-041 Crocus (<Wisdom>, no [Blocker]) K.O.'d in battle: offered; with [Blocker] given by OP12-012
    // Buggy in P0's turn, not offered.
    for gift in [false, true] {
        let mut g = base_for([ROBIN, ROCKS]).hand(P0, &["OP12-012"]).field(P0, &["EB01-041"]).field(P1, &["EB01-041"]).build();
        let crocus = uid(&g, P0, ZoneKind::Characters, "EB01-041");
        if gift {
            play(&mut g, P0, "OP12-012");
            act(&mut g, Action::Pick(crocus));
            assert!(has_blocker(&g, crocus), "Buggy gave [Blocker]");
        }
        act(&mut g, Action::Attack(crocus));
        let them = leader(&g, P1);
        act(&mut g, Action::Pick(them));
        while !g.decision().options.contains(&Action::EndTurn) {
            let a = g.decision().options[0];
            act(&mut g, a);
        }
        act(&mut g, Action::EndTurn);
        let theirs = uid(&g, P1, ZoneKind::Characters, "EB01-041");
        act(&mut g, Action::Attack(theirs));
        act(&mut g, Action::Pick(crocus));
        to_damage(&mut g);
        assert!(!ids(&g, P0, ZoneKind::Characters).contains(&crocus), "8000 against 8000: K.O.'d");
        assert_eq!(g.decision().actor == P0 && has_button(&g, ButtonKind::V3Choice), !gift, "gift {gift}");
    }
}

/// OP18-041 Ms. All Sunday: "When your Character with a type including "Baroque Works" and 3000 base power
/// or more is K.O.'d, draw 1 card, and your opponent trashes 1 card from their hand." Only the owner's
/// Characters (`FriendlyOnly`, relative to the Leader's owner): the opponent's {Baroque Works} Character
/// K.O.'d starts nothing. Test 17.
#[test]
fn all_sunday_watches_only_her_own_characters() {
    // P0's OP02-053 Crocodile ({Baroque Works}, 7000) K.O.'d in P1's battle.
    let mut g = base_for(["OP18-041", ROCKS]).turn(3, P1).rested_field(P0, &["OP02-053"]).field(P1, &["EB01-041"]).hand(P1, &[FILLER]).build();
    let croc = uid(&g, P0, ZoneKind::Characters, "OP02-053");
    let attacker = uid(&g, P1, ZoneKind::Characters, "EB01-041");
    let hand = ids(&g, P0, ZoneKind::Hand).len();
    act(&mut g, Action::Attack(attacker));
    act(&mut g, Action::Pick(croc));
    to_damage(&mut g);
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), hand + 1, "drew 1");
    assert_eq!(g.decision().actor, P1, "the opponent picks the card they trash");
    let theirs = uid(&g, P1, ZoneKind::Hand, FILLER);
    act(&mut g, Action::Pick(theirs));
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&theirs));

    // The opponent's Crocodile K.O.'d by P0's attack: nothing.
    let mut g = base_for(["OP18-041", ROCKS]).rested_field(P1, &["OP02-053"]).field(P0, &["EB01-041"]).build();
    let croc = uid(&g, P1, ZoneKind::Characters, "OP02-053");
    let attacker = uid(&g, P0, ZoneKind::Characters, "EB01-041");
    let hand = ids(&g, P0, ZoneKind::Hand).len();
    act(&mut g, Action::Attack(attacker));
    act(&mut g, Action::Pick(croc));
    to_damage(&mut g);
    assert!(!ids(&g, P1, ZoneKind::Characters).contains(&croc));
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), hand, "nothing drawn");
    assert!(g.decision().options.contains(&Action::EndTurn));
}

// ---------------------------------------------------------------------------------------------
// effect.QueueUpEndOfTurnAction and proc.QueuedEndOfTurn

/// P0 (Luffy) plays `namis` OP14-031 Nami ("[On Play] Rest up to 2 of your opponent's Characters with a
/// cost of 8 or less. Then, set up to 5 of your DON!! cards as active at the end of this turn.") and EB01-041
/// Crocus attacks P1, whose top Life card is OP16-119 Teach ("[Trigger] Negate the effect of up to 1 of your
/// opponent's Characters during this turn. Then, K.O. up to 1 of your opponent's Characters with a cost of 5
/// or less."). The [Trigger] negates `negate` and K.O.s `ko` (indexes into P0's Nami). Returns the game in
/// P0's Main Phase after the battle, and P0's Nami.
fn nami_then_teach(namis: usize, negate: Option<usize>, ko: Option<usize>) -> (Game, Vec<Uid>) {
    let mut g = base_for([LUFFY, ROCKS])
        .hand(P0, &vec!["OP14-031"; namis])
        .field(P0, &["EB01-041", "EB01-022"])
        .life(P1, &["OP16-119", FILLER])
        .build();
    for _ in 0..namis {
        play(&mut g, P0, "OP14-031");
        press_offered(&mut g, ButtonKind::SelectEnemyCharacters);
    }
    let nami: Vec<Uid> = ids(&g, P0, ZoneKind::Characters).into_iter().filter(|&u| g.card(u).card == g.db().idx("OP14-031").unwrap()).collect();
    assert_eq!(nami.len(), namis);
    let crocus = uid(&g, P0, ZoneKind::Characters, "EB01-041");
    attack_leader(&mut g, crocus);
    to_damage(&mut g);
    press_offered(&mut g, ButtonKind::Trigger);
    match negate {
        Some(i) => act(&mut g, Action::Pick(nami[i])),
        None => press_offered(&mut g, ButtonKind::SelectEnemyCharacters),
    };
    match ko {
        Some(i) => act(&mut g, Action::Pick(nami[i])),
        None => press_offered(&mut g, ButtonKind::SelectEnemyCharacters),
    };
    assert!(g.decision().options.contains(&Action::EndTurn), "back in the Main Phase: {:?}", g.decision());
    (g, nami)
}

/// Check 1.4 and test 12: the action Nami queued runs at the end of the turn though she was negated after
/// queueing it (the sim lifts the negation, 24692; the delayed effect was made when the effect resolved).
#[test]
fn negated_nami_still_sets_don_active() {
    let (mut g, nami) = nami_then_teach(1, Some(0), None);
    assert!(g.card(nami[0]).silenced, "the [Trigger] negated her");
    let rested = g.don(P0).rested;
    assert!(rested >= 4, "she was paid for with 4 DON!!");
    act(&mut g, Action::EndTurn);
    assert_eq!(g.decision().actor, P0, "the queued action asks: {:?}", g.decision());
    assert!(don_picks(&g).contains(&DonSpot::Rested { seat: P0, held: false }));
    let k = rested.min(5);
    for _ in 0..k {
        act(&mut g, Action::PickDon(DonSpot::Rested { seat: P0, held: false }));
    }
    if has_button(&g, ButtonKind::SelectFriendlyTargets) {
        press_offered(&mut g, ButtonKind::SelectFriendlyTargets);
    }
    assert_eq!(g.don(P0).rested, rested - k, "up to 5 set active");
}

/// Q&A OP06-006 and test 13: the queued action runs after its card left the field; two Nami give two
/// actions, which the turn player orders; both come after the [End of Your Turn] effects (EB01-022 Inazuma),
/// as the sim's `TryToFinalizeEndTurn` 24959 has it (CR 6-6-1-2).
#[test]
fn queued_nami_runs_after_leaving_field() {
    let (mut g, nami) = nami_then_teach(1, None, Some(0));
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&nami[0]), "K.O.'d by the [Trigger]");
    act(&mut g, Action::EndTurn);
    assert_eq!(g.decision().actor, P0, "{:?}", g.decision());
    assert!(don_picks(&g).contains(&DonSpot::Rested { seat: P0, held: false }), "the DON!! are still offered");

    let (mut g, _) = nami_then_teach(2, None, None);
    let ev = act(&mut g, Action::EndTurn);
    let started: Vec<Uid> = ev.iter().filter_map(|e| match e { Event::EffectStarted { uid, .. } => Some(*uid), _ => None }).collect();
    let inazuma = uid(&g, P0, ZoneKind::Characters, "EB01-022");
    assert_eq!(started, [inazuma], "the [End of Your Turn] effect first, then the order question");
    let order: Vec<Action> = g.decision().options.iter().copied().filter(|a| matches!(a, Action::Pick(p) if *p >= 1_000_000)).collect();
    assert_eq!(order.len(), 2, "two queued actions: the turn player orders them: {:?}", g.decision());
    act(&mut g, order[1]);
    press_offered(&mut g, ButtonKind::SelectFriendlyTargets);
    assert!(has_button(&g, ButtonKind::SelectFriendlyTargets), "the second one asks too");
    press_offered(&mut g, ButtonKind::SelectFriendlyTargets);
    assert_eq!(g.turn_player(), P1, "then the turn ends");
}

// ---------------------------------------------------------------------------------------------
// effect.DealDamage

/// P0's EB01-041 Crocus (8000) attacks P1's rested EB03-055 Nico Robin (8000), K.O.s her in P0's turn, and
/// P1 says yes to her "[Opponent's Turn] [On K.O.] You may deal 1 damage to your opponent."
fn robin_kod_in_battle(p0_life: &[&str]) -> (Game, Vec<Event>) {
    let mut g = base_for([ROCKS, ROCKS])
        .field(P0, &["EB01-041"])
        .rested_field(P1, &["EB03-055"])
        .life(P0, p0_life)
        .build();
    let crocus = uid(&g, P0, ZoneKind::Characters, "EB01-041");
    let robin = uid(&g, P1, ZoneKind::Characters, "EB03-055");
    act(&mut g, Action::Attack(crocus));
    act(&mut g, Action::Pick(robin));
    to_damage(&mut g);
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&robin), "K.O.'d");
    assert_eq!(g.decision().actor, P1, "her [On K.O.] asks: {:?}", g.decision());
    let ev = press_offered(&mut g, ButtonKind::UseV3OnPlay);
    (g, ev)
}

/// EB03-055's damage: the top Life card goes to the hand, one card (no [Banish], no [Double Attack], no
/// Counter Step: Q&A EB03-055); the step it was dealt in goes on (the K.O.'s [On K.O.] step, then Main).
#[test]
fn robin_on_ko_deals_one_damage() {
    let (g, ev) = robin_kod_in_battle(&[FILLER, FILLER]);
    assert_eq!(ids(&g, P0, ZoneKind::Life).len(), 1, "Life -1");
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 1, "hand +1");
    assert!(ev.iter().any(|e| matches!(e, Event::Damaged { seat } if *seat == P0)));
    assert!(!ev.iter().any(|e| matches!(e, Event::BattleEnded)), "no battle is ended by it");
    assert!(g.decision().options.contains(&Action::EndTurn), "back in P0's Main Phase");
}

/// Q&A EB03-055: the opponent at 0 Life loses to the damage.
#[test]
fn robin_on_ko_wins_against_no_life() {
    let (g, _) = robin_kod_in_battle(&[]);
    assert_eq!(g.outcome().map(|o| o.winner), Some(Some(P1)));
}

/// Zach's ruling (2026-12-26, "It should happen like the sim does for that scenario"; it replaces ruling 13 for effect
/// damage) and test 8: the Life card that effect damage takes goes to the hand (`DealDamage` 1133-1150), the dealing
/// effect ends, and then its owner is asked about its [Trigger] (`QueueUpV3Trigger` 11523, `OfferTriggerOutOfOrder`
/// 32863). The card is known to its owner only until then. Used: revealed, it leaves the hand for no area, its [Trigger]
/// resolves, and it is trashed (D010). Refused: it stays in the hand, unrevealed. The K.O.'s step stands until then.
#[test]
fn effect_damage_trigger_after_dealing_effect() {
    let (mut g, ev) = robin_kod_in_battle(&["EB05-052", FILLER]);
    let robin = ids(&g, P1, ZoneKind::Trash)[0];
    let gloriosa = ids(&g, P0, ZoneKind::Hand)[0];
    let moved = ev.iter().position(|e| matches!(e, Event::Moved { uid, to: ZoneKind::Hand, .. } if *uid == gloriosa)).expect("to the hand");
    let ended = ev.iter().position(|e| matches!(e, Event::EffectEnded { uid } if *uid == robin)).expect("Robin's effect ended first");
    assert!(moved < ended, "{ev:?}");
    assert_eq!(g.decision().actor, P0, "{:?}", g.decision());
    assert!(has_button(&g, ButtonKind::TriggerOutOfOrder) && has_button(&g, ButtonKind::NoTriggerOutOfOrder));
    assert_eq!(g.trigger_chance(), Some(gloriosa), "the card in the hand is asked about");
    assert!(g.card(gloriosa).known[P0.index()].identity && !g.card(gloriosa).known[P1.index()].identity);
    assert!(g.battle_over(), "still the K.O.'s step");
    let ev = press_offered(&mut g, ButtonKind::TriggerOutOfOrder);
    assert!(ev.iter().any(|e| matches!(e, Event::Revealed { uid } if *uid == gloriosa)));
    assert!(!ids(&g, P0, ZoneKind::Hand).contains(&gloriosa) && !ids(&g, P0, ZoneKind::Trash).contains(&gloriosa), "in no area while its [Trigger] resolves");
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 2, "Gloriosa's [Trigger]: drew 2");
    let one = picks(&g)[0];
    let ev = act(&mut g, Action::Pick(one));
    assert!(ev.iter().any(|e| matches!(e, Event::Moved { uid, to: ZoneKind::Trash, .. } if *uid == gloriosa)), "trashed: {ev:?}");
    assert!(!ev.iter().any(|e| matches!(e, Event::BattleEnded)), "no second end of a battle");
    assert!(g.decision().options.contains(&Action::EndTurn));

    // Refused: it stays in the hand, unrevealed.
    let (mut g, _) = robin_kod_in_battle(&["EB05-052", FILLER]);
    let gloriosa = ids(&g, P0, ZoneKind::Hand)[0];
    let ev = press_offered(&mut g, ButtonKind::NoTriggerOutOfOrder);
    assert_eq!(ids(&g, P0, ZoneKind::Hand), [gloriosa]);
    assert!(!g.card(gloriosa).known[P1.index()].identity, "not revealed");
    assert!(!ev.iter().any(|e| matches!(e, Event::Revealed { .. } | Event::Moved { .. })), "nothing moves: {ev:?}");
    assert!(g.decision().options.contains(&Action::EndTurn));
}

/// Made-up cards for effect damage. `TRIG`: a Character whose [Trigger] trashes itself and draws 1 card (as a [Trigger]
/// card's data writes it). `DEAL`: [On Play] deal 1 damage to your opponent, then draw 1 card. `DEAL2`: [On Play] deal 1
/// damage to your opponent, then deal 1 damage again.
fn effect_damage_db() -> std::sync::Arc<optcg_cards::CardDb> {
    use serde_json::json;
    let step = |effect: serde_json::Value| json!({ "details": {}, "target": [], "effect": effect });
    let trig = json!({ "cardType": 1, "characterName": "Trig", "cardCost": 1, "cardPower": 1000, "actionV3s": [
        { "proc": { "Trigger": true }, "steps": [step(json!({ "TrashSelf": true })), step(json!({ "DrawCards": 1 }))] }
    ] });
    let deal = json!({ "cardType": 1, "characterName": "Deal", "cardCost": 1, "cardPower": 1000, "actionV3s": [
        { "proc": { "OnPlay": true }, "steps": [step(json!({ "DealDamage": true })), step(json!({ "DrawCards": 1 }))] }
    ] });
    let deal2 = json!({ "cardType": 1, "characterName": "Deal Twice", "cardCost": 1, "cardPower": 1000, "actionV3s": [
        { "proc": { "OnPlay": true }, "steps": [step(json!({ "DealDamage": true })), step(json!({ "DealDamage": true }))] }
    ] });
    let ko = json!({ "details": {}, "target": [{ "TargetCount": 1, "DeployedCharacter": true, "EnemyOnly": true }], "effect": { "KOCard": true } });
    let deal_ko = json!({ "cardType": 1, "characterName": "Deal and K.O.", "cardCost": 1, "cardPower": 1000, "actionV3s": [
        { "proc": { "OnPlay": true }, "steps": [step(json!({ "DealDamage": true })), ko] }
    ] });
    let file = std::fs::read_to_string(optcg_cards::repo_path("data/1.46b/cards.jsonl")).expect("the card data");
    let mut lines = String::new();
    for line in file.lines() {
        if line.split_once('\t').is_some_and(|(id, _)| [ROCKS, FILLER, "EB03-055"].contains(&id)) {
            lines.push_str(line);
            lines.push('\n');
        }
    }
    for (id, def) in [("TRIG", trig), ("DEAL", deal), ("DEAL2", deal2), ("DEALKO", deal_ko)] {
        lines.push_str(&format!("{id}\t{}\n", json!({ "cardDefinition": def })));
    }
    optcg_cards::testing::test_db(&lines)
}

/// P0 plays `dealer` against P1's Life `p1_life`: the events of the play.
fn deal_with(dealer: &str, p1_life: &[&str]) -> (Game, Vec<Event>) {
    let deck = [FILLER; 8];
    let mut g = Scenario::new(effect_damage_db(), [ROCKS, ROCKS])
        .deck(P0, &deck)
        .deck(P1, &deck)
        .hand(P0, &[dealer])
        .life(P0, &[FILLER])
        .life(P1, p1_life)
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .build();
    let ev = play(&mut g, P0, dealer);
    (g, ev)
}

fn drew(ev: &[Event], seat: Seat) -> Option<usize> {
    ev.iter().position(|e| matches!(e, Event::Drew { seat: s, .. } if *s == seat))
}

/// The player who isn't taking the turn clicks even a lone waiting effect (sim `CreateActionChoices` 33814): the
/// question of P1's card in P0's turn is started by that click.
fn click_lone(g: &mut Game) -> Vec<Event> {
    let order: Vec<Action> = g.decision().options.iter().copied().filter(|a| matches!(a, Action::Pick(p) if *p >= 1_000_000)).collect();
    match order[..] {
        [one] if g.decision().options.len() == 1 => act(g, one),
        _ => Vec::new(),
    }
}

/// "Deal 1 damage, then draw 1 card", in the sim's order: the card goes to the hand, the dealer draws, the effect ends,
/// and only then is the [Trigger] asked (it proves the question waits for the whole dealing effect).
#[test]
fn the_trigger_of_effect_damage_is_asked_after_the_rest_of_the_effect() {
    let (mut g, ev) = deal_with("DEAL", &["TRIG", FILLER]);
    let trig = ids(&g, P1, ZoneKind::Hand)[0];
    assert!(drew(&ev, P0).is_some(), "the dealer drew before the question: {ev:?}");
    click_lone(&mut g);
    assert_eq!(g.trigger_chance(), Some(trig), "{:?}", g.decision());
    assert_eq!(g.decision().actor, P1);
    let ev = press_offered(&mut g, ButtonKind::TriggerOutOfOrder);
    assert!(drew(&ev, P1).is_some(), "then the [Trigger] drew: {ev:?}");
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&trig));
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 1);
    assert!(g.decision().options.contains(&Action::EndTurn));
}

/// An effect-damage [Trigger] question beside another effect of the same player, set off in the same effect: P0's made-up
/// "deal 1 damage, then K.O. up to 1 of your opponent's Characters" takes P1's TRIG into the hand and K.O.s P1's EB03-055,
/// whose [On K.O.] waits too. Both are P1's at the same number, and P1 orders them as the sim lets it: the question has no
/// [Trigger]'s priority (`InvalidV3ActionChoice` 22328 skips a chance; `InvalidTriggerChanceChoice` 22352).
#[test]
fn an_effect_damage_trigger_is_ordered_with_its_owners_other_effect() {
    let deck = [FILLER; 8];
    let mut g = Scenario::new(effect_damage_db(), [ROCKS, ROCKS])
        .deck(P0, &deck)
        .deck(P1, &deck)
        .hand(P0, &["DEALKO"])
        .life(P0, &[FILLER, FILLER])
        .life(P1, &["TRIG", FILLER])
        .field(P1, &["EB03-055"])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .build();
    let robin = uid(&g, P1, ZoneKind::Characters, "EB03-055");
    play(&mut g, P0, "DEALKO");
    act(&mut g, Action::Pick(robin));
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&robin), "K.O.'d: {:?}", g.decision().labels);
    assert_eq!(g.decision().actor, P1, "{:?}", g.decision().labels);
    let order: Vec<Action> = g.decision().options.iter().copied().filter(|a| matches!(a, Action::Pick(p) if *p >= 1_000_000)).collect();
    assert_eq!(order.len(), 2, "both may go first: {:?}", g.decision().labels);
}

/// Two damages in one effect, in the sim's order: both cards go to the hand while the effect runs, then both questions
/// wait together, and their owner picks which comes first (each `QueueUpV3Trigger` at the same number). It proves the
/// second damage no longer waits for the first [Trigger].
#[test]
fn two_damages_in_one_effect_ask_both_triggers_after_it() {
    let (mut g, ev) = deal_with("DEAL2", &["TRIG", "TRIG", FILLER]);
    let hand = ids(&g, P1, ZoneKind::Hand);
    assert_eq!(hand.len(), 2, "both damages dealt first: {ev:?}");
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 1);
    assert_eq!(g.trigger_chance(), None, "the order is asked first: {:?}", g.decision().labels);
    assert_eq!(g.decision().actor, P1);
    let order: Vec<Action> = g.decision().options.iter().copied().filter(|a| matches!(a, Action::Pick(p) if *p >= 1_000_000)).collect();
    assert_eq!(order.len(), 2, "{:?}", g.decision().labels);
    act(&mut g, order[1]);
    let second = g.trigger_chance().expect("one is asked");
    press_offered(&mut g, ButtonKind::NoTriggerOutOfOrder);
    click_lone(&mut g);
    let first = g.trigger_chance().expect("then the other");
    assert_ne!(first, second);
    press_offered(&mut g, ButtonKind::TriggerOutOfOrder);
    assert!(ids(&g, P1, ZoneKind::Hand).contains(&second) && ids(&g, P1, ZoneKind::Trash).contains(&first));
    assert!(g.decision().options.contains(&Action::EndTurn));
}

// ---------------------------------------------------------------------------------------------
// proc.PreTakeDamage and effect.EndCombat (rulings 1 and 2)

const GLORIOSA: &str = "EB05-052";

/// P0 attacks P1's Leader with `attacker`; P1 has `p1_field` (Gloriosa among them) and counters with the
/// cards of `counter`. Returns the events up to the moment the damage would be dealt.
fn attack_into_gloriosa(attacker: &str, p1_field: &[&str], counter: &[&str], p1_life: &[&str]) -> (Game, Vec<Event>) {
    let mut g = base_for([ROCKS, ROBIN])
        .field(P0, &[attacker])
        .field(P1, p1_field)
        .hand(P1, counter)
        .life(P1, p1_life)
        .build();
    let a = uid(&g, P0, ZoneKind::Characters, attacker);
    attack_leader(&mut g, a);
    press_offered(&mut g, ButtonKind::NoBlocker);
    for id in counter {
        let c = uid(&g, P1, ZoneKind::Hand, id);
        act(&mut g, Action::Pick(c));
    }
    let ev = press_offered(&mut g, ButtonKind::ResolveAttack);
    (g, ev)
}

/// Two replacements of one player wait at one number: the player picks which goes first (the first).
fn first_of_two(g: &mut Game) {
    let order: Vec<Action> = g.decision().options.iter().copied().filter(|a| matches!(a, Action::Pick(p) if *p >= 1_000_000)).collect();
    assert_eq!(order.len(), 2, "both Gloriosa are listed: {:?}", g.decision());
    act(g, order[0]);
}

fn asked_gloriosa(g: &Game) -> bool {
    g.decision().actor == P1 && has_button(g, ButtonKind::UseV3OnPlay) && has_button(g, ButtonKind::Cancel)
}

fn compared(ev: &[Event]) -> Vec<(i32, i32)> {
    ev.iter()
        .filter_map(|e| match e {
            Event::PowersCompared { attacker_power, defender_power, .. } => Some((*attacker_power, *defender_power)),
            _ => None,
        })
        .collect()
}

/// `data/card_text_1.46b.jsonl`, EB05-052 Gloriosa: "If you would take damage, you may trash this Character
/// instead." Asked once, before the first damage of OP18-106 Doberman's [Double Attack] (Q&A EB05-052: one
/// use stops both): refused, 2 damage; used, no damage, no power comparison, and the turn goes on. Test 1.
#[test]
fn gloriosa_asked_once_with_double_attack() {
    let (mut g, ev) = attack_into_gloriosa("OP18-106", &[GLORIOSA], &[], &[FILLER, FILLER, FILLER]);
    assert!(asked_gloriosa(&g), "{:?}", g.decision());
    assert!(compared(&ev).is_empty(), "no power comparison while she is asked");
    let ev = press_offered(&mut g, ButtonKind::Cancel);
    assert_eq!(compared(&ev), [(7000, 5000)]);
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 1, "refused: both damages");
    assert!(!asked_gloriosa(&g), "asked once");

    let (mut g, _) = attack_into_gloriosa("OP18-106", &[GLORIOSA], &[], &[FILLER, FILLER, FILLER]);
    let gloriosa = uid(&g, P1, ZoneKind::Characters, GLORIOSA);
    let ev = press_offered(&mut g, ButtonKind::UseV3OnPlay);
    assert!(compared(&ev).is_empty(), "used: no power comparison");
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&gloriosa), "she is trashed");
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 3, "no damage at all");
    assert!(g.decision().options.contains(&Action::EndTurn), "the battle is over: P0's Main Phase");
}

/// Check 1.1 and test 2: once she is used the defender is asked nothing more (no Counter, no ResolveAttack),
/// and the battle ends once.
#[test]
fn gloriosa_used_ends_battle_without_counter_step() {
    let (mut g, mut ev) = attack_into_gloriosa("EB01-041", &[GLORIOSA], &[], &[FILLER, FILLER]);
    ev.extend(press_offered(&mut g, ButtonKind::UseV3OnPlay));
    assert_eq!(ev.iter().filter(|e| matches!(e, Event::BattleEnded)).count(), 1);
    assert!(!has_button(&g, ButtonKind::ResolveAttack));
    assert_eq!(g.decision().actor, P0);
    assert!(g.decision().options.contains(&Action::EndTurn));
}

/// G 28950 and test 3: she is asked only when the attack wins. 6000 against 5000 plus a 2000 counter fails:
/// no question. 8000 against the same wins: asked, and refused, the counter still counts in the comparison.
#[test]
fn gloriosa_not_asked_when_attack_fails() {
    let (g, ev) = attack_into_gloriosa("EB03-002", &[GLORIOSA], &["EB03-002"], &[FILLER, FILLER]);
    assert!(!asked_gloriosa(&g));
    assert_eq!(compared(&ev), [(6000, 7000)]);
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 2);

    let (mut g, ev) = attack_into_gloriosa("EB01-041", &[GLORIOSA], &["EB03-002"], &[FILLER, FILLER]);
    assert!(asked_gloriosa(&g));
    assert!(compared(&ev).is_empty());
    let ev = press_offered(&mut g, ButtonKind::Cancel);
    assert_eq!(compared(&ev), [(8000, 7000)], "the counter is still counted");
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 1);
}

/// Check 1.7 and test 4: two Gloriosa. The first refused, the second is asked; the second used, no damage.
/// Both refused: the damage, once.
#[test]
fn two_gloriosas_refuse_then_use() {
    let (mut g, _) = attack_into_gloriosa("EB01-041", &[GLORIOSA, GLORIOSA], &[], &[FILLER, FILLER]);
    first_of_two(&mut g);
    press_offered(&mut g, ButtonKind::Cancel);
    assert!(asked_gloriosa(&g), "the second is asked");
    press_offered(&mut g, ButtonKind::UseV3OnPlay);
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 2, "no damage");
    assert_eq!(ids(&g, P1, ZoneKind::Characters).len(), 1);

    let (mut g, _) = attack_into_gloriosa("EB01-041", &[GLORIOSA, GLORIOSA], &[], &[FILLER, FILLER]);
    first_of_two(&mut g);
    press_offered(&mut g, ButtonKind::Cancel);
    press_offered(&mut g, ButtonKind::Cancel);
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 1, "one damage");
    assert_eq!(ids(&g, P1, ZoneKind::Characters).len(), 2);
}

/// CR 8-1-3-4-3 and test 5 (entry D088): the first used, nothing is left to replace; the second isn't asked
/// and stays on the field. The sim asks her, and using her trashes her for nothing.
#[test]
fn two_gloriosas_second_not_asked_after_use() {
    let (mut g, _) = attack_into_gloriosa("EB01-041", &[GLORIOSA, GLORIOSA], &[], &[FILLER, FILLER]);
    first_of_two(&mut g);
    press_offered(&mut g, ButtonKind::UseV3OnPlay);
    assert!(!asked_gloriosa(&g));
    assert_eq!(ids(&g, P1, ZoneKind::Characters).len(), 1, "the second stays");
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 2);
    assert!(g.decision().options.contains(&Action::EndTurn));
}

/// P0's EB01-059 Kingdom Come K.O.s P1's EB03-055 Robin in P0's Main Phase; P1 says yes to her [On K.O.];
/// P0 has Gloriosa.
fn robin_kod_by_kingdom_come(p0_life: &[&str]) -> Game {
    let mut g = base_for([ROCKS, ROCKS])
        .hand(P0, &["EB01-059"])
        .field(P0, &[GLORIOSA])
        .field(P1, &["EB03-055"])
        .life(P0, p0_life)
        .build();
    let kc = uid(&g, P0, ZoneKind::Hand, "EB01-059");
    let robin = uid(&g, P1, ZoneKind::Characters, "EB03-055");
    act(&mut g, Action::Activate { card: kc, choice: 0 });
    act(&mut g, Action::Pick(robin));
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&robin));
    press_offered(&mut g, ButtonKind::UseV3OnPlay);
    g
}

/// CR 8-1-3-4-1, ruling 1 and test 6 (entry D087): Gloriosa refused against EB03-055's damage, the damage is
/// dealt: Life -1, hand +1; at 0 Life the dealer wins. Used, the game goes on. The sim drops the damage.
#[test]
fn gloriosa_refused_against_robin_on_ko_takes_damage() {
    let mut g = robin_kod_by_kingdom_come(&[FILLER, FILLER]);
    assert_eq!(g.decision().actor, P0, "Gloriosa's owner is asked: {:?}", g.decision());
    let hand = ids(&g, P0, ZoneKind::Hand).len();
    press_offered(&mut g, ButtonKind::Cancel);
    assert_eq!(ids(&g, P0, ZoneKind::Life).len(), 1);
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), hand + 1);

    let mut g = robin_kod_by_kingdom_come(&[]);
    press_offered(&mut g, ButtonKind::Cancel);
    assert_eq!(g.outcome().map(|o| o.winner), Some(Some(P1)), "no Life: the dealer wins");

    let mut g = robin_kod_by_kingdom_come(&[]);
    press_offered(&mut g, ButtonKind::UseV3OnPlay);
    assert!(g.outcome().is_none(), "used: the game goes on");
}

/// Ruling 1, check 1.6 and test 7: used against effect damage, she ends no battle: in the Main Phase the step
/// stays Main, after a battle K.O. of EB03-055 it stays that K.O.'s step until it settles.
#[test]
fn gloriosa_used_against_effect_damage_keeps_step() {
    let mut g = robin_kod_by_kingdom_come(&[FILLER]);
    let ev = press_offered(&mut g, ButtonKind::UseV3OnPlay);
    assert!(!ev.iter().any(|e| matches!(e, Event::BattleEnded)));
    assert_eq!(ids(&g, P0, ZoneKind::Life).len(), 1, "no damage");
    assert!(g.decision().options.contains(&Action::EndTurn));

    let mut g = base_for([ROCKS, ROCKS])
        .field(P0, &["EB01-041", GLORIOSA])
        .rested_field(P1, &["EB03-055"])
        .life(P0, &[FILLER])
        .build();
    let crocus = uid(&g, P0, ZoneKind::Characters, "EB01-041");
    let robin = uid(&g, P1, ZoneKind::Characters, "EB03-055");
    act(&mut g, Action::Attack(crocus));
    act(&mut g, Action::Pick(robin));
    to_damage(&mut g);
    press_offered(&mut g, ButtonKind::UseV3OnPlay);
    assert!(g.battle_over(), "the K.O.'s step, while Gloriosa is asked");
    let ev = press_offered(&mut g, ButtonKind::UseV3OnPlay);
    assert!(!ev.iter().any(|e| matches!(e, Event::BattleEnded)), "no battle is ended again");
    assert_eq!(ids(&g, P0, ZoneKind::Life).len(), 1);
    assert!(g.decision().options.contains(&Action::EndTurn));
}

// ---------------------------------------------------------------------------------------------
// OP06-014 Ratchet follows its print (ruling 10, `engine/cards/by-text.jsonl`)

/// `data/card_text_1.46b.jsonl`, OP06-014 Ratchet: "[On Your Opponent's Attack] You may trash any number of
/// {FILM} type cards from your hand. Your Leader or 1 of your Characters gains +1000 power during this battle
/// for every card trashed." The data has no type on the trash, so the sim takes any hand card; the print
/// takes {FILM} cards only (OP14-031 Nami is {FILM}, OP02-060 Mohji isn't). With none trashed the buff step
/// is skipped (`HasPreviousTargets`).
#[test]
fn ratchet_trashes_only_film_cards() {
    let mut g = base_for([ROCKS, ROCKS])
        .field(P0, &["EB01-041"])
        .field(P1, &["OP06-014"])
        .hand(P1, &["OP14-031", FILLER])
        .build();
    let crocus = uid(&g, P0, ZoneKind::Characters, "EB01-041");
    attack_leader(&mut g, crocus);
    let film = uid(&g, P1, ZoneKind::Hand, "OP14-031");
    let mohji = uid(&g, P1, ZoneKind::Hand, FILLER);
    assert_eq!(picks(&g), [film], "only the {{FILM}} card may be trashed");
    act(&mut g, Action::Pick(film));
    press_offered(&mut g, ButtonKind::SelectTrashTargets);
    let them = leader(&g, P1);
    act(&mut g, Action::Pick(them));
    assert_eq!(g.card(them).power_this_battle, 1000, "+1000 for the one trashed");
    assert!(ids(&g, P1, ZoneKind::Hand).contains(&mohji));

    let mut g = base_for([ROCKS, ROCKS]).field(P0, &["EB01-041"]).field(P1, &["OP06-014"]).hand(P1, &[FILLER]).build();
    let crocus = uid(&g, P0, ZoneKind::Characters, "EB01-041");
    attack_leader(&mut g, crocus);
    press_offered(&mut g, ButtonKind::SelectTrashTargets);
    assert!(has_button(&g, ButtonKind::NoBlocker), "none trashed: no buff is asked");
}

/// `data/card_text_1.46b.jsonl`, OP13-066 Silvers Rayleigh: "[On Play] ... Then, add up to 1 DON!! card from your
/// DON!! deck and set it as active at the end of this turn." Zach's answer (2026-12-26): "End of turn, active".
/// Nothing is added when the [On Play] resolves; at the end of the turn one active DON!! comes from the DON!!
/// deck, as the sim's data has it (its queued action, `GainActiveDon`), and none from an empty DON!! deck.
#[test]
fn op13_066_adds_an_active_don_at_the_end_of_the_turn() {
    for deck in [1u8, 0] {
        let mut g = base_for([ROCKS, ROCKS]).hand(P0, &["OP13-066"]).don(P0, 9 - deck, 0, deck + 1).leader_don(P0, 1).build();
        let on_field = g.don_on_field(P0);
        play(&mut g, P0, "OP13-066");
        press_offered(&mut g, ButtonKind::SelectEnemyCharacters);
        assert!(g.decision().options.contains(&Action::EndTurn), "the [On Play] is done");
        assert_eq!(g.don_on_field(P0), on_field, "no DON!! added when the [On Play] resolves");
        let active = g.don(P0).active;
        act(&mut g, Action::EndTurn);
        assert_eq!(g.decision().actor, P0, "the queued action asks at the end of the turn: {:?}", g.decision());
        choose(&mut g, 1);
        assert_eq!(g.don(P0).deck, 0, "DON!! deck {deck}");
        assert_eq!(g.don(P0).active, active + deck, "{deck} active DON!! added");
        assert_eq!(g.turn_player(), P1, "then the turn ends");
    }
}

/// Check 2.4 (f): "why not" names what stops the Leader from paying Kin'emon's price: rested, or not <Slash>.
#[test]
fn why_not_says_why_the_leader_cannot_pay_for_kinemon() {
    let mut g = base_for([ROCKS, ROCKS]).hand(P0, &["ST32-001"]).don(P0, 1, 0, 9).rest_leader(P0).build();
    play(&mut g, P0, "ST32-001");
    let me = leader(&g, P0);
    let why = g.why_not(&Action::Pick(me)).expect("refused");
    assert!(why.text.contains("rested"), "{}", why.text);

    let mut g = base_for([LUFFY, ROCKS]).hand(P0, &["ST32-001"]).don(P0, 2, 0, 8).build();
    play(&mut g, P0, "ST32-001");
    let me = leader(&g, P0);
    let why = g.why_not(&Action::Pick(me)).expect("refused");
    assert!(why.text.contains("<Slash>"), "{}", why.text);
}

// ---------------------------------------------------------------------------------------------
// Fix round 1

/// Recording rec11 run 1 game 0, decision 125: OP17-071 attacks and K.O.s a <Wisdom> Character with no [On K.O.]
/// of its own; only EB05-010 Robin's Leader effect waits for it. The sim ends the battle before it queues the Leader's
/// effect (`QueueUpOnKOActions` 27474 calls `ResolveAction` when nothing of the card's own waits, 27421 then queues
/// `QueueUpCharacterKOdEffects`), so Robin's question is asked with no attacker; a K.O.'d card's own [On K.O.] keeps the
/// battle's cards named until it is done.
#[test]
fn the_battle_is_over_when_only_a_leaders_watcher_waits() {
    let mut g = base_for([ROBIN, ROCKS]).turn(3, P1).rested_field(P0, &["EB01-041"]).field(P1, &["EB01-041"]).build();
    let mine = uid(&g, P0, ZoneKind::Characters, "EB01-041");
    let theirs = uid(&g, P1, ZoneKind::Characters, "EB01-041");
    act(&mut g, Action::Attack(theirs));
    act(&mut g, Action::Pick(mine));
    to_damage(&mut g);
    assert!(g.decision().actor == P0 && has_button(&g, ButtonKind::V3Choice), "Robin's question: {:?}", g.decision());
    assert_eq!(g.attacker(), None, "the battle is over");
    assert!(!g.battle_over());
}
