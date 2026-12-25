//! Round 2 of the cards that follow their printed text where the sim's data says something else
//! (`engine/cards/by-text.jsonl`, D068, D069, D074). Each test quotes the card's words, then shows what
//! they forbid and what they allow. No recording can show what the sim's data leaves out, so these tests
//! are the proof for the cards the engine now plays more than the sim does. A line that starts
//! `data/card_text_1.46b.jsonl` quotes the card.

use optcg_cards::testing::set_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::events::Event;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const MR1: &str = "OP02-063";
const MARCO: &str = "OP01-023";
const YAMA: &str = "EB01-018";
const BLUENO: &str = "EB01-017";
const ROCKS: &str = "OP17-039";
const BUGGY: &str = "OP09-042";

fn act(g: &mut Game, a: Action) -> Vec<Event> {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}; offered {:?}", g.decision().labels))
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
    let a = g
        .decision()
        .options
        .iter()
        .copied()
        .find(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind))
        .unwrap_or_else(|| panic!("no {kind:?} button in {:?}", g.decision().labels));
    act(g, a);
}

fn done_offered(g: &Game) -> bool {
    g.decision().labels.iter().any(|l| l == "Done choosing")
}

fn choices(g: &Game) -> Vec<i8> {
    g.decision()
        .options
        .iter()
        .filter_map(|a| match *a {
            Action::Button { kind: ButtonKind::V3Choice, choice } => Some(choice),
            _ => None,
        })
        .collect()
}

/// Presses the buttons that only confirm: "use this effect" and the end of a choice of targets.
fn go_on(g: &mut Game) {
    for _ in 0..4 {
        let o = g.decision().options.clone();
        let confirm = o.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay, .. }));
        match confirm {
            Some(a) => act(g, a),
            None => break,
        };
    }
}

fn base_for(leaders: [&str; 2]) -> Scenario {
    let deck = [FILLER; 12];
    Scenario::new(set_db("1.46b"), leaders)
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[FILLER, FILLER, FILLER])
        .life(P1, &[FILLER, FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

fn base() -> Scenario {
    base_for([ROCKS, BUGGY])
}

/// P1's Character attacks P0's Leader; the damage reveals P0's top Life card, which is asked as a
/// [Trigger]. The game waits at that question.
fn to_trigger(s: Scenario, others: &[&str]) -> Game {
    let mut field = vec![YAMA];
    field.extend_from_slice(others);
    let mut g = s.turn(4, P1).field(P1, &field).build();
    let (attacker, me) = (uid(&g, P1, ZoneKind::Characters, YAMA), leader(&g, P0));
    act(&mut g, Action::Attack(attacker));
    act(&mut g, Action::Pick(me));
    press(&mut g, ButtonKind::NoBlocker);
    press(&mut g, ButtonKind::ResolveAttack);
    g
}

/// The same attack, up to the Counter Step, where P0's Events of the hand may be used.
fn to_counter(s: Scenario) -> Game {
    let mut g = s.turn(4, P1).field(P1, &[MARCO]).build();
    let (attacker, me) = (ids(&g, P1, ZoneKind::Characters)[0], leader(&g, P0));
    act(&mut g, Action::Attack(attacker));
    act(&mut g, Action::Pick(me));
    press(&mut g, ButtonKind::NoBlocker);
    g
}

// ---------------------------------------------------------------------------------------------
// OP07-042 Gecko Moria

/// `data/card_text_1.46b.jsonl`, OP07-042 Gecko Moria: "[Once Per Turn] If your Leader has the {The Seven
/// Warlords of the Sea} type and this Character would be removed from the field by your opponent's effect,
/// you may place 1 of your Characters other than [Gecko Moria] at the bottom of the owner's deck instead."
/// The data asks for no Leader type and not whose effect it is.
#[test]
fn op07_042_replaces_only_under_a_warlords_leader_and_only_for_an_opponents_effect() {
    let asked = |leader_of_moria: &str, own: bool| {
        let who = if own { P1 } else { P0 };
        let mut g = base_for([ROCKS, leader_of_moria])
            .turn(if own { 4 } else { 3 }, who)
            .hand(who, &["ST03-009"])
            .field(P1, &["OP07-042", FILLER])
            .build();
        let moria = uid(&g, P1, ZoneKind::Characters, "OP07-042");
        let doflamingo = uid(&g, who, ZoneKind::Hand, "ST03-009");
        act(&mut g, Action::Deploy(doflamingo));
        act(&mut g, Action::Pick(moria));
        g.effect().is_some_and(|e| e.card == moria)
    };
    assert!(asked("OP06-080", false), "a {{The Seven Warlords of the Sea}} Leader, the opponent's effect");
    assert!(!asked(BUGGY, false), "another Leader type");
    assert!(!asked("OP06-080", true), "its owner's own effect");
}

// ---------------------------------------------------------------------------------------------
// OP07-006 Stelly

/// `data/card_text_1.46b.jsonl`, OP07-006 Sterry: "[On Play] You may give your 1 active Leader -5000 power
/// during this turn: Draw 1 card and trash 1 card from your hand." Once the price is paid, the card is drawn
/// and one must be trashed: there is no way out between them.
#[test]
fn op07_006_trashes_the_card_it_must_after_the_draw() {
    let mut g = base().hand(P0, &["OP07-006", FILLER]).build();
    let stelly = uid(&g, P0, ZoneKind::Hand, "OP07-006");
    act(&mut g, Action::Deploy(stelly));
    go_on(&mut g);
    let me = leader(&g, P0);
    act(&mut g, Action::Pick(me));
    assert_eq!(picks(&g).len(), 2, "the card in hand and the card drawn: {:?}", g.decision().labels);
    assert!(!has_button(&g, ButtonKind::Cancel), "no way out after the draw: {:?}", g.decision().labels);
    assert!(!done_offered(&g), "{:?}", g.decision().labels);
    let first = picks(&g)[0];
    act(&mut g, Action::Pick(first));
    assert_eq!(ids(&g, P0, ZoneKind::Trash), [first]);
}

// ---------------------------------------------------------------------------------------------
// OP10-051 Hack

/// `data/card_text_1.46b.jsonl`, OP10-051 Hack: "[DON!! x1] [When Attacking] Look at 3 cards from the top of
/// your deck; reveal up to 1 {Revolutionary Army} type Character card and add it to your hand." The data
/// takes a Revolutionary Army Event too.
#[test]
fn op10_051_takes_a_character_and_no_event() {
    let mut g = base().field(P0, &["OP10-051"]).deck(P0, &["OP15-054", "OP10-051", FILLER, FILLER, FILLER]).build();
    let hack = uid(&g, P0, ZoneKind::Characters, "OP10-051");
    let (event, character) = (uid(&g, P0, ZoneKind::Deck, "OP15-054"), uid(&g, P0, ZoneKind::Deck, "OP10-051"));
    act(&mut g, Action::AttachDon(hack));
    act(&mut g, Action::Attack(hack));
    let them = leader(&g, P1);
    act(&mut g, Action::Pick(them));
    assert!(picks(&g).contains(&character), "the Character is offered: {:?}", g.decision().labels);
    assert!(!picks(&g).contains(&event), "the Event of the same type is not");
}

// ---------------------------------------------------------------------------------------------
// OP10-028 Kouzuki Momonosuke

/// `data/card_text_1.46b.jsonl`, OP10-028: "[Activate: Main] You may rest 2 of your DON!! cards and trash this
/// Character: Look at 5 cards from the top of your deck; reveal up to 2 {The Akazaya Nine} type cards and add
/// them to your hand. Then, place the rest at the bottom of your deck in any order." Once the 5 are looked at,
/// the rest goes to the bottom: no way out in between.
#[test]
fn op10_028_has_no_way_out_before_the_rest_goes_to_the_bottom() {
    let mut g = base().field(P0, &["OP10-028"]).deck(P0, &["OP01-032", FILLER, FILLER, FILLER, FILLER, FILLER]).build();
    let momonosuke = uid(&g, P0, ZoneKind::Characters, "OP10-028");
    act(&mut g, Action::Activate { card: momonosuke, choice: 0 });
    go_on(&mut g);
    assert!(picks(&g).contains(&uid(&g, P0, ZoneKind::Deck, "OP01-032")), "{:?}", g.decision().labels);
    assert!(!has_button(&g, ButtonKind::Cancel), "{:?}", g.decision().labels);
}

// ---------------------------------------------------------------------------------------------
// OP06-055 Garp

/// `data/card_text_1.46b.jsonl`, OP06-055 Monkey.D.Garp: "[DON!! x2] [When Attacking] If you have 4 or less
/// cards in your hand, your opponent cannot activate [Blocker] during this battle." For this battle only:
/// the mark ends with it.
#[test]
fn op06_055_stops_the_blockers_for_this_battle_only() {
    let battle = |hand: usize| {
        let mut g = base().field(P0, &["OP06-055"]).field(P1, &[BLUENO]).hand(P0, &vec![FILLER; hand]).build();
        let garp = uid(&g, P0, ZoneKind::Characters, "OP06-055");
        let blueno = uid(&g, P1, ZoneKind::Characters, BLUENO);
        act(&mut g, Action::AttachDon(garp));
        act(&mut g, Action::AttachDon(garp));
        act(&mut g, Action::Attack(garp));
        let them = leader(&g, P1);
        act(&mut g, Action::Pick(them));
        let offered = picks(&g).contains(&blueno);
        press(&mut g, ButtonKind::NoBlocker);
        press(&mut g, ButtonKind::ResolveAttack);
        (offered, g.card(garp).unblockable || g.card(garp).unblockable_battle)
    };
    assert_eq!(battle(4), (false, false), "no Blocker this battle, and nothing left of it after");
    assert_eq!(battle(5), (true, false), "5 cards in hand: the Blocker may be activated");
}

// ---------------------------------------------------------------------------------------------
// OP06-013 and EB05-025: a [Trigger] that activates the [On Play] effect

/// `data/card_text_1.46b.jsonl`, OP06-013 Monkey.D.Luffy: "[Trigger] Activate this card's [On Play] effect." The
/// [On Play] look is stopped while the owner's [On Play] effects are negated (the official answer on OP09-081
/// with OP08-106 Nami); the Leader holds that mark (OP09-081's [Activate: Main]): see `effects::by_text_tests`.
#[test]
fn op06_013_trigger_looks_at_the_deck_when_nothing_negates_it() {
    for id in ["OP06-013", "EB05-025"] {
        let mut g = to_trigger(base().life(P0, &[id, FILLER, FILLER]).deck(P0, &["OP06-013", "OP07-062", FILLER, FILLER, FILLER]), &[]);
        press(&mut g, ButtonKind::Trigger);
        assert!(!g.shown().is_empty(), "{id}: the look begins: {:?}", g.decision().labels);
    }
}

// ---------------------------------------------------------------------------------------------
// OP18-058 This Kingdom is Doomed

/// `data/card_text_1.46b.jsonl`, OP18-058: "[Main] You may return 1 of your Characters to the owner's hand: Place
/// up to 1 Character with a cost of 4 or less at the bottom of the owner's deck." No owner is named: one of
/// your own Characters may go there too.
#[test]
fn op18_058_may_place_a_character_of_its_own_player() {
    let mut g = base().hand(P0, &["OP18-058"]).field(P0, &[FILLER, MR1]).field(P1, &[MARCO]).build();
    let event = uid(&g, P0, ZoneKind::Hand, "OP18-058");
    let (mohji, mr1, marco) = (uid(&g, P0, ZoneKind::Characters, FILLER), uid(&g, P0, ZoneKind::Characters, MR1), uid(&g, P1, ZoneKind::Characters, MARCO));
    act(&mut g, Action::Activate { card: event, choice: 0 });
    act(&mut g, Action::Pick(mohji));
    go_on(&mut g);
    let found = picks(&g);
    assert!(found.contains(&marco) && found.contains(&mr1), "the opponent's and one's own: {found:?}");
}

// ---------------------------------------------------------------------------------------------
// OP12-104 Sentomaru

/// `data/card_text_1.46b.jsonl`, OP12-104 Sentomaru: "[Trigger] K.O. up to 1 of your opponent's Characters with a
/// cost of 4 or less." "Up to 1": the player may K.O. none.
#[test]
fn op12_104_may_ko_none() {
    let mut g = to_trigger(base().life(P0, &["OP12-104", FILLER, FILLER]), &[FILLER]);
    press(&mut g, ButtonKind::Trigger);
    let target = uid(&g, P1, ZoneKind::Characters, FILLER);
    assert!(picks(&g).contains(&target), "{:?}", g.decision().labels);
    assert!(done_offered(&g), "the player may K.O. nothing: {:?}", g.decision().labels);
}

// ---------------------------------------------------------------------------------------------
// OP11-061 Gum-Gum Jet Culverin

/// `data/card_text_1.46b.jsonl`, OP11-061: "[Trigger] Place up to 1 Character with a cost of 1 or less at the
/// bottom of the owner's deck." Either side's Character.
#[test]
fn op11_061_trigger_takes_either_sides_character() {
    let mut g = to_trigger(base().life(P0, &["OP11-061", FILLER, FILLER]).field(P0, &[MR1]), &[FILLER]);
    press(&mut g, ButtonKind::Trigger);
    let (own, theirs) = (uid(&g, P0, ZoneKind::Characters, MR1), uid(&g, P1, ZoneKind::Characters, FILLER));
    let found = picks(&g);
    assert!(found.contains(&own) && found.contains(&theirs), "{found:?}");
}

// ---------------------------------------------------------------------------------------------
// P-136 Usopp

/// `data/card_text_checks.jsonl`, P-136 Usopp: "[Activate: Main] You may rest this Character: Give up to 1 rested
/// DON!! card to your {Straw Hat Crew} type Leader or 1 of your Characters." The type is the Leader's; any
/// Character of yours may take it.
#[test]
fn p_136_gives_a_don_to_any_character_and_to_a_straw_hat_leader_only() {
    let given_to = |leader_id: &str| {
        let mut g = Scenario::new(set_db("1.46b"), [leader_id, BUGGY])
            .turn(3, P0)
            .deck(P0, &[FILLER; 8])
            .deck(P1, &[FILLER; 8])
            .don(P0, 6, 4, 0)
            .field(P0, &["P-136", FILLER])
            .build();
        let usopp = uid(&g, P0, ZoneKind::Characters, "P-136");
        act(&mut g, Action::Activate { card: usopp, choice: 0 });
        go_on(&mut g);
        let found = picks(&g);
        (found.contains(&uid(&g, P0, ZoneKind::Characters, FILLER)), found.contains(&leader(&g, P0)))
    };
    assert_eq!(given_to(ROCKS), (true, false), "a Character that isn't a Straw Hat; a Leader that isn't");
    assert_eq!(given_to("OP01-001"), (true, true), "a {{Straw Hat Crew}} Leader");
}

// ---------------------------------------------------------------------------------------------
// OP08-017 I'd Never Shoot You!!!!

/// `data/card_text_1.46b.jsonl`, OP08-017: "[Counter] Up to 1 of your Leader or Character cards gains +4000 power
/// during this battle. Then, give up to 1 of your opponent's Leader or Character cards -1000 power during this
/// turn." The Leader may be given it too.
#[test]
fn op08_017_may_give_the_opponents_leader_the_power() {
    let mut g = to_counter(base().hand(P0, &["OP08-017"]).field(P1, &[FILLER]));
    let event = uid(&g, P0, ZoneKind::Hand, "OP08-017");
    act(&mut g, Action::Pick(event));
    go_on(&mut g);
    let me = leader(&g, P0);
    act(&mut g, Action::Pick(me));
    assert!(picks(&g).contains(&leader(&g, P1)), "{:?}", g.decision().labels);
}

// ---------------------------------------------------------------------------------------------
// ST11-001 Uta

/// `data/card_text_1.46b.jsonl`, ST11-001 Uta: "[DON!! x1] [When Attacking] [Once Per Turn] Reveal 1 card from
/// the top of your deck and add up to 1 {FILM} type card to your hand. Then, place the rest at the bottom of
/// your deck." "Up to 1": the revealed {FILM} card may stay.
#[test]
fn st11_001_may_leave_the_film_card() {
    let attack = |take: bool| {
        let mut g = Scenario::new(set_db("1.46b"), ["ST11-001", BUGGY])
            .turn(3, P0)
            .deck(P0, &["OP06-013", FILLER, FILLER, FILLER, FILLER])
            .deck(P1, &[FILLER; 8])
            .don(P0, 10, 0, 0)
            .build();
        let uta = leader(&g, P0);
        act(&mut g, Action::AttachDon(uta));
        act(&mut g, Action::Attack(uta));
        let them = leader(&g, P1);
        act(&mut g, Action::Pick(them));
        let film = uid(&g, P0, ZoneKind::Deck, "OP06-013");
        assert!(picks(&g).contains(&film) && done_offered(&g), "{:?}", g.decision().labels);
        if take {
            act(&mut g, Action::Pick(film));
        } else {
            let done = g.decision().options[g.decision().labels.iter().position(|l| l == "Done choosing").expect("done")];
            act(&mut g, done);
        }
        ids(&g, P0, ZoneKind::Hand).contains(&film)
    };
    assert!(attack(true));
    assert!(!attack(false));
}

// ---------------------------------------------------------------------------------------------
// OP07-076 and OP03-054: [Trigger]s that ask

/// `data/card_text_1.46b.jsonl`, OP07-076 Slow-Slow Beam Sword: "[Trigger] Add up to 1 DON!! card from your DON!!
/// deck and set it as active." "Up to 1": the player may add none.
#[test]
fn op07_076_trigger_adds_up_to_one_don() {
    let triggered = |add: bool| {
        let mut g = to_trigger(base().life(P0, &["OP07-076", FILLER, FILLER]).don(P0, 5, 0, 5), &[]);
        press(&mut g, ButtonKind::Trigger);
        assert_eq!(choices(&g).len(), 2, "add 0 or 1: {:?}", g.decision().labels);
        act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: i8::from(add) });
        g.don(P0).active
    };
    assert_eq!(triggered(true), 6);
    assert_eq!(triggered(false), 5);
}

/// `data/card_text_1.46b.jsonl`, OP03-054 Usopp's Rubber Band of Doom!!!: "[Trigger] Draw 1 card and you may trash
/// 1 card from the top of your deck." The official answer: the player decides to trash it or not.
#[test]
fn op03_054_trigger_trashes_the_top_card_only_if_the_player_wants() {
    let triggered = |trash: bool| {
        let mut g = to_trigger(base().life(P0, &["OP03-054", FILLER, FILLER]), &[]);
        let before = ids(&g, P0, ZoneKind::Deck).len();
        press(&mut g, ButtonKind::Trigger);
        assert_eq!(choices(&g).len(), 2, "{:?}", g.decision().labels);
        act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: i8::from(trash) });
        before - ids(&g, P0, ZoneKind::Deck).len()
    };
    assert_eq!(triggered(true), 2, "the draw and the trash");
    assert_eq!(triggered(false), 1, "the draw alone");
}

// ---------------------------------------------------------------------------------------------
// OP07-055 and OP10-113: the price of a [Trigger]

/// `data/card_text_1.46b.jsonl`, OP07-055 Snake Dance: "[Trigger] You may return 1 of your Characters to the owner's
/// hand: Return up to 1 of your opponent's Characters with a cost of 5 or less to the owner's hand." The price is
/// paid or the effect isn't used: no "Done choosing" that skips it.
#[test]
fn op07_055_trigger_price_cannot_be_skipped() {
    let mut g = to_trigger(base().life(P0, &["OP07-055", FILLER, FILLER]).field(P0, &[MR1]), &[FILLER]);
    press(&mut g, ButtonKind::Trigger);
    let (mine, theirs) = (uid(&g, P0, ZoneKind::Characters, MR1), uid(&g, P1, ZoneKind::Characters, FILLER));
    assert!(picks(&g).contains(&mine), "{:?}", g.decision().labels);
    assert!(!done_offered(&g), "{:?}", g.decision().labels);
    act(&mut g, Action::Pick(mine));
    assert!(picks(&g).contains(&theirs), "paid: the opponent's Character may be returned");
}

/// `data/card_text_1.46b.jsonl`, OP10-113 Roronoa Zoro: "[Trigger] You may trash 1 card from your hand: If your
/// Leader has the {Supernovas} type, play this card." The same price.
#[test]
fn op10_113_trigger_price_cannot_be_skipped() {
    let mut g = to_trigger(base().life(P0, &["OP10-113", FILLER, FILLER]).hand(P0, &[FILLER]), &[]);
    press(&mut g, ButtonKind::Trigger);
    assert!(!done_offered(&g), "{:?}", g.decision().labels);
}

// ---------------------------------------------------------------------------------------------
// The nine "Your Leader gains ..."

/// `data/card_text_1.46b.jsonl`, OP13-058 Phoenix Pyreapple: "[Counter] Your Leader gains +3000 power during this
/// battle." The words name the Leader, not "up to 1": it can't be declined. And OP16-019 Let's Show 'Em What We're
/// Made Of!!: "[Trigger] Your Leader gains +1000 power during this turn."
#[test]
fn your_leader_gains_cannot_be_declined() {
    let mut g = to_counter(base().hand(P0, &["OP13-058"]));
    let event = uid(&g, P0, ZoneKind::Hand, "OP13-058");
    act(&mut g, Action::Pick(event));
    go_on(&mut g);
    assert!(!done_offered(&g) && picks(&g).contains(&leader(&g, P0)), "the [Counter]: {:?}", g.decision().labels);

    let mut g = to_trigger(base().life(P0, &["OP16-019", FILLER, FILLER]), &[]);
    press(&mut g, ButtonKind::Trigger);
    assert!(!done_offered(&g), "the [Trigger]: {:?}", g.decision().labels);
}

// ---------------------------------------------------------------------------------------------
// OP08-054, OP10-071 and EB03-018: a test from the words, both cases of each

/// `data/card_text_checks.jsonl`, OP08-054: "[Counter] Up to 1 of your Leader or Character cards gains +3000 power
/// during this battle. Then, reveal 1 card from the top of your deck and play up to 1 Character card with a type
/// including "Whitebeard Pirates" and a cost of 3 or less. Then, place the rest at the top or bottom of your deck."
/// The card is revealed to both players, whether or not it can be played.
#[test]
fn op08_054_reveals_the_top_card_to_both_and_plays_it_only_if_it_fits() {
    for (top, plays) in [(MARCO, true), (FILLER, false)] {
        let mut g = to_counter(base().hand(P0, &["OP08-054"]).deck(P0, &[top, FILLER, FILLER, FILLER]));
        let event = uid(&g, P0, ZoneKind::Hand, "OP08-054");
        let card = ids(&g, P0, ZoneKind::Deck)[0];
        act(&mut g, Action::Pick(event));
        go_on(&mut g);
        let lead = leader(&g, P0);
        act(&mut g, Action::Pick(lead));
        go_on(&mut g);
        assert!(g.card(card).known.iter().all(|k| k.identity), "{top}: both players are shown the card");
        assert_eq!(picks(&g).contains(&card), plays, "{top}: it can be played only if it is a Whitebeard Pirates Character of cost 3 or less");
    }
}

/// `data/card_text_1.46b.jsonl`, OP10-071 Donquixote Doflamingo: "[On Your Opponent's Attack] [Once Per Turn] You
/// may rest 1 of your DON!! cards: Add up to 1 DON!! card from your DON!! deck and set it as active." "Up to 1": the
/// player may add none, and then only the price is paid.
#[test]
fn op10_071_may_add_one_don_or_none_after_resting_one() {
    for add in [true, false] {
        let mut g = base().field(P0, &["OP10-071"]).don(P0, 5, 0, 5).turn(4, P1).field(P1, &[YAMA]).build();
        let attacker = uid(&g, P1, ZoneKind::Characters, YAMA);
        act(&mut g, Action::Attack(attacker));
        let me = leader(&g, P0);
        act(&mut g, Action::Pick(me));
        go_on(&mut g);
        assert_eq!(choices(&g), [0, 1], "add none or add 1");
        assert_eq!((g.don(P0).active, g.don(P0).rested, g.don(P0).deck), (4, 1, 5), "the price is paid first");
        act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: i8::from(add) });
        let want = if add { (5, 1, 4) } else { (4, 1, 5) };
        assert_eq!((g.don(P0).active, g.don(P0).rested, g.don(P0).deck), want, "add {add}");
        assert!(g.effect().is_none(), "add {add}");
    }
}

/// `data/card_text_1.46b.jsonl`, EB03-018 Tashigi: "[Opponent's Turn] This Character cannot be K.O.'d by your
/// opponent's effects and gains [Blocker]." Only the opponent's effects, and only in the opponent's turn.
#[test]
fn eb03_018_is_immune_to_the_opponents_effects_in_their_turn_only() {
    let g = base().field(P0, &["EB03-018", FILLER]).turn(4, P1).build();
    let (tashigi, other) = (uid(&g, P0, ZoneKind::Characters, "EB03-018"), uid(&g, P0, ZoneKind::Characters, FILLER));
    assert!(g.immune_to_noncombat_ko(tashigi, P1), "the opponent's effect, in the opponent's turn");
    assert!(!g.immune_to_noncombat_ko(tashigi, P0), "its owner's own effect may K.O. it");
    assert!(!g.immune_to_noncombat_ko(other, P1), "another Character");
    let g = base().field(P0, &["EB03-018"]).turn(3, P0).build();
    let tashigi = uid(&g, P0, ZoneKind::Characters, "EB03-018");
    assert!(!g.immune_to_noncombat_ko(tashigi, P1), "not in its owner's turn");
}
