//! Cards that follow their printed text where the sim's data says something else
//! (`engine/cards/by-text.jsonl`). Each test quotes the card's words, then shows what they forbid and
//! what they allow. A line that starts `data/card_text_1.46b.jsonl` quotes the card.

use optcg_cards::testing::set_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::events::Event;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const NAMI: &str = "EB02-017";
const ROCKS: &str = "OP17-039";
const BUGGY: &str = "OP09-042";

fn act(g: &mut Game, a: Action) -> Vec<Event> {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}"))
}

fn ids(g: &Game, seat: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone(seat, z).into_iter().map(|(u, _)| u).collect()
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
        .unwrap_or_else(|| panic!("no {kind:?} button in {:?}", g.decision().options));
    act(g, a);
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

fn choose(g: &mut Game, n: i8) {
    act(g, Action::Button { kind: ButtonKind::V3Choice, choice: n });
}

fn pay_don(g: &mut Game) {
    let spot = g
        .decision()
        .options
        .iter()
        .find_map(|a| match *a {
            Action::PickDon(s) => Some(s),
            _ => None,
        })
        .expect("a DON!! to pick");
    act(g, Action::PickDon(spot));
}

fn has_don_pick(g: &Game) -> bool {
    g.decision().options.iter().any(|a| matches!(a, Action::PickDon(_)))
}

/// Presses the buttons that only confirm: "use this effect" and the end of a choice of targets.
fn go_on(g: &mut Game) {
    for _ in 0..4 {
        let o = g.decision().options.clone();
        let confirm = o.iter().copied().find(|a| {
            matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay | ButtonKind::SelectTargets | ButtonKind::SelectEnemyCharacters | ButtonKind::SelectFriendlyTargets, .. })
        });
        match confirm {
            Some(a) => act(g, a),
            None => break,
        };
    }
}

fn play(g: &mut Game, id: &str) {
    let card = uid(g, P0, ZoneKind::Hand, id);
    act(g, Action::Deploy(card));
}

fn activate(g: &mut Game, id: &str, zone: ZoneKind) {
    let card = uid(g, P0, zone, id);
    act(g, Action::Activate { card, choice: 0 });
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

fn leader(g: &Game, seat: Seat) -> Uid {
    ids(g, seat, ZoneKind::Leader)[0]
}

// ---------------------------------------------------------------------------------------------
// OP07-062 Reiju

/// `data/card_text_1.46b.jsonl`, OP07-062 Reiju: "[On Play] If the number of DON!! cards on your field is equal to
/// or less than the number on your opponent's field, return up to 1 of your {The Vinsmoke Family} type Characters
/// with a cost of 1 to the owner's hand." The data lets any cost go. A cost of 2 or 3 isn't offered, a cost of 1
/// is, and she may return herself.
#[test]
fn card_op07_062_returns_only_a_vinsmoke_family_character_with_a_cost_of_1() {
    let mut g = base().hand(P0, &["OP07-062"]).field(P0, &["OP06-063", "OP03-102", "OP06-064", FILLER]).build();
    let on = |g: &Game, id: &str| uid(g, P0, ZoneKind::Characters, id);
    play(&mut g, "OP07-062");
    let offered = picks(&g);
    assert!(offered.contains(&on(&g, "OP06-063")), "Vinsmoke Sora, cost 1");
    assert!(offered.contains(&on(&g, "OP07-062")), "Reiju herself, cost 1");
    assert!(!offered.contains(&on(&g, "OP03-102")), "Sanji, cost 2");
    assert!(!offered.contains(&on(&g, "OP06-064")), "Niji, cost 3");
    assert!(!offered.contains(&on(&g, FILLER)), "a cost of 1, but not of the type");
    let sora = on(&g, "OP06-063");
    act(&mut g, Action::Pick(sora));
    go_on(&mut g);
    assert!(ids(&g, P0, ZoneKind::Hand).contains(&sora), "returned to the hand");
}

// ---------------------------------------------------------------------------------------------
// OP14-048 Shiryu

/// `data/card_text_1.46b.jsonl`, OP14-048 Shiryu: "[On Play] Return up to 1 of your opponent's Characters to the
/// owner's hand. Then, trash all cards from your hand." The data names no side. Only the opponent's Characters are
/// offered, and the button keeps the name the sim gives it (`SelectTargets`), which the recordings use.
#[test]
fn card_op14_048_returns_only_an_opponents_character_and_then_trashes_the_hand() {
    let mut g = base().hand(P0, &["OP14-048", FILLER, FILLER]).field(P0, &[FILLER]).field(P1, &[NAMI, FILLER]).build();
    play(&mut g, "OP14-048");
    let (own, shiryu) = (uid(&g, P0, ZoneKind::Characters, FILLER), uid(&g, P0, ZoneKind::Characters, "OP14-048"));
    let theirs = ids(&g, P1, ZoneKind::Characters);
    let offered = picks(&g);
    assert!(!offered.contains(&own) && !offered.contains(&shiryu), "none of their own: {offered:?}");
    assert!(theirs.iter().all(|u| offered.contains(u)), "all of the opponent's: {offered:?}");
    assert!(has_button(&g, ButtonKind::SelectTargets), "the sim's name for the button");
    assert!(!has_button(&g, ButtonKind::SelectEnemyCharacters));
    act(&mut g, Action::Pick(theirs[0]));
    go_on(&mut g);
    assert_eq!(ids(&g, P1, ZoneKind::Characters).len(), 1);
    assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), 1, "returned");
    assert!(ids(&g, P0, ZoneKind::Hand).is_empty(), "the hand is trashed");
}

/// With no Character of the opponent's nothing can be returned, and the hand is still trashed.
#[test]
fn card_op14_048_trashes_the_hand_when_the_opponent_has_no_character() {
    let mut g = base().hand(P0, &["OP14-048", FILLER, FILLER]).field(P0, &[FILLER]).build();
    play(&mut g, "OP14-048");
    assert!(picks(&g).is_empty(), "no own Character is offered either: {:?}", picks(&g));
    go_on(&mut g);
    assert!(ids(&g, P0, ZoneKind::Hand).is_empty());
    assert_eq!(ids(&g, P0, ZoneKind::Characters).len(), 2, "nothing of theirs was returned, nothing of ours");
}

// ---------------------------------------------------------------------------------------------
// ST34-005 Baron Tamago & Pekoms

/// `data/card_text_1.46b.jsonl`, ST34-005: "[When Attacking] DON!! -1: K.O. up to 1 of your opponent's Characters
/// with 2000 base power or less." The data names no side: an own Character of 2000 is not offered, the
/// opponent's is, and a 3000 one isn't.
#[test]
fn card_st34_005_kos_only_an_opponents_character_of_2000_base_power_or_less() {
    let mut g = base().field(P0, &["ST34-005", NAMI]).field(P1, &[NAMI, FILLER]).build();
    let tamago = uid(&g, P0, ZoneKind::Characters, "ST34-005");
    act(&mut g, Action::Attack(tamago));
    let target = leader(&g, P1);
    act(&mut g, Action::Pick(target));
    while has_don_pick(&g) {
        pay_don(&mut g);
    }
    let (own, theirs, big) = (uid(&g, P0, ZoneKind::Characters, NAMI), uid(&g, P1, ZoneKind::Characters, NAMI), uid(&g, P1, ZoneKind::Characters, FILLER));
    let offered = picks(&g);
    assert!(offered.contains(&theirs), "the opponent's 2000: {offered:?}");
    assert!(!offered.contains(&own), "their own 2000 is not offered");
    assert!(!offered.contains(&big), "3000 is too much");
    assert!(has_button(&g, ButtonKind::SelectTargets), "the sim's name for the button");
}

// ---------------------------------------------------------------------------------------------
// ST07-009 Charlotte Mont-d'or

/// `data/card_text_1.46b.jsonl`, ST07-009: "[Activate: Main] You may rest this Character and add 1 card from the
/// top or bottom of your Life cards to your hand: K.O. up to 1 of your opponent's Characters with a cost of 3 or
/// less." After the top and after the bottom card, only the opponent's Characters are offered.
#[test]
fn card_st07_009_kos_only_an_opponents_character_after_either_life_card() {
    for button in [0, 1] {
        let mut g = base().field(P0, &["ST07-009", FILLER]).field(P1, &[FILLER]).build();
        activate(&mut g, "ST07-009", ZoneKind::Characters);
        assert_eq!(choices(&g), vec![0, 1], "bottom and top");
        choose(&mut g, button);
        let (own, theirs) = (uid(&g, P0, ZoneKind::Characters, FILLER), uid(&g, P1, ZoneKind::Characters, FILLER));
        let offered = picks(&g);
        assert_eq!(offered, vec![theirs], "button {button}: {offered:?}");
        assert!(!offered.contains(&own));
        assert!(has_button(&g, ButtonKind::SelectTargets), "the sim's name for the button");
        assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 1, "a Life card was added");
    }
}

// ---------------------------------------------------------------------------------------------
// EB05-006 Miss Buckingham Stussy

/// `data/card_text_1.46b.jsonl`, EB05-006: "[Activate: Main] [Once Per Turn] You may add 1 card from the top of your
/// Life cards to your hand: Choose one: +3000 power / -4000 power." The data also offers the bottom card. Only the
/// top one is a button, and it keeps its number, 1.
#[test]
fn card_eb05_006_takes_only_the_top_life_card() {
    for (life, buff) in [(2, 1), (1, 0)] {
        let mut g = base().life(P0, &vec![FILLER; life]).field(P0, &["EB05-006", FILLER]).field(P1, &[FILLER]).build();
        let top = ids(&g, P0, ZoneKind::Life)[0];
        activate(&mut g, "EB05-006", ZoneKind::Characters);
        assert_eq!(choices(&g), vec![1], "only the top Life card, with {life} Life");
        choose(&mut g, 1);
        assert!(ids(&g, P0, ZoneKind::Hand).contains(&top), "the top card");
        assert_eq!(choices(&g), vec![0, 1], "-4000 and +3000");
        choose(&mut g, buff);
        let target = uid(&g, if buff == 1 { P0 } else { P1 }, ZoneKind::Characters, FILLER);
        let before = g.power(target);
        act(&mut g, Action::Pick(target));
        go_on(&mut g);
        assert_eq!(g.power(target), before + if buff == 1 { 3000 } else { -4000 });
    }
}

// ---------------------------------------------------------------------------------------------
// OP08-032 Milky

/// `data/card_text_1.46b.jsonl`, OP08-032 Milky: "[Activate: Main] You may rest this Character: If your Leader has
/// the {Minks} type, set up to 1 of your DON!! cards as active." The price is paid first (CR 8-4-1-3), and what
/// follows an "if" that isn't fulfilled isn't resolved (CR 8-3-3): under another Leader she rests and no DON!! turns.
#[test]
fn card_op08_032_rests_and_sets_no_don_active_under_a_leader_without_the_minks_type() {
    let mut g = base().don(P0, 5, 3, 2).field(P0, &["OP08-032"]).build();
    activate(&mut g, "OP08-032", ZoneKind::Characters);
    assert!(g.card(uid(&g, P0, ZoneKind::Characters, "OP08-032")).rested, "the price is paid");
    assert!(!has_don_pick(&g), "no DON!! to choose: {:?}", g.decision().options);
    assert_eq!((g.don(P0).active, g.don(P0).rested), (5, 3));
}

#[test]
fn card_op08_032_sets_a_don_active_under_a_minks_leader() {
    let mut g = base_for(["OP08-021", BUGGY]).don(P0, 5, 3, 2).field(P0, &["OP08-032"]).build();
    activate(&mut g, "OP08-032", ZoneKind::Characters);
    assert!(has_don_pick(&g), "a rested DON!! to set active: {:?}", g.decision().options);
    pay_don(&mut g);
    go_on(&mut g);
    assert_eq!((g.don(P0).active, g.don(P0).rested), (6, 2));
}

// ---------------------------------------------------------------------------------------------
// EB03-029 Insolent Fool!! Stand Down!!

const HANCOCK_LEADER: &str = "OP14-041";
const KUJA: &str = "OP12-014";

/// `data/card_text_1.46b.jsonl`, EB03-029: "[Main] You may rest 4 of your DON!! cards: If your Leader is [Boa Hancock],
/// play up to 1 {Amazon Lily} or {Kuja Pirates} type Character card with a cost of 6 or less from your hand."
/// Under another Leader the 4 DON!! are rested for nothing and the Event is trashed (the same as a live card whose
/// "if" follows its price); nothing is asked.
#[test]
fn card_eb03_029_plays_nothing_under_a_leader_that_is_not_boa_hancock() {
    let mut g = base().hand(P0, &["EB03-029", KUJA]).build();
    activate(&mut g, "EB03-029", ZoneKind::Hand);
    press(&mut g, ButtonKind::UseV3OnPlay);
    assert_eq!(g.don(P0).rested, 5, "the Event's cost and the 4");
    assert!(picks(&g).is_empty(), "nothing is asked: {:?}", g.decision().options);
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 1, "the Kuja card stays in the hand");
    assert!(ids(&g, P0, ZoneKind::Characters).is_empty());
    assert_eq!(ids(&g, P0, ZoneKind::Trash).len(), 1, "the Event");
}

#[test]
fn card_eb03_029_plays_a_kuja_pirates_character_under_boa_hancock() {
    let mut g = base_for([HANCOCK_LEADER, BUGGY]).hand(P0, &["EB03-029", KUJA]).build();
    activate(&mut g, "EB03-029", ZoneKind::Hand);
    press(&mut g, ButtonKind::UseV3OnPlay);
    let kuja = uid(&g, P0, ZoneKind::Hand, KUJA);
    assert!(picks(&g).contains(&kuja), "{:?}", g.decision().options);
    act(&mut g, Action::Pick(kuja));
    go_on(&mut g);
    assert_eq!(ids(&g, P0, ZoneKind::Characters).len(), 1);
}

// ---------------------------------------------------------------------------------------------
// OP12-058 ...I Will Make Whitebeard the King of the Pirates

const IZOU: &str = "OP03-003";

/// `data/card_text_1.46b.jsonl`, OP12-058: "[Main] If your Leader's type includes "Whitebeard Pirates", reveal 1 card
/// from the top of your deck. If that card is a Character card with a type including "Whitebeard Pirates" and a
/// cost of 9 or less, you may play that card. If you do, that Character gains [Rush] during this turn." Under
/// another Leader the Event is trashed and its 9 DON!! are rested, and no card is revealed.
#[test]
fn card_op12_058_reveals_nothing_under_a_leader_without_the_whitebeard_pirates_type() {
    let mut g = base().hand(P0, &["OP12-058"]).deck(P0, &[IZOU, FILLER, FILLER]).build();
    activate(&mut g, "OP12-058", ZoneKind::Hand);
    go_on(&mut g);
    assert_eq!(g.don(P0).rested, 9, "the cost of the Event");
    assert!(choices(&g).is_empty(), "no revealed card to confirm: {:?}", g.decision().options);
    assert!(g.shown().is_empty());
    assert!(ids(&g, P0, ZoneKind::Characters).is_empty());
    assert_eq!(ids(&g, P0, ZoneKind::Trash).len(), 1, "the Event");
}

#[test]
fn card_op12_058_plays_a_revealed_whitebeard_pirates_character_with_rush() {
    let mut g = base_for(["ST22-001", BUGGY]).hand(P0, &["OP12-058"]).deck(P0, &[IZOU, FILLER, FILLER]).build();
    activate(&mut g, "OP12-058", ZoneKind::Hand);
    go_on(&mut g);
    assert_eq!(choices(&g), vec![0], "confirm the revealed card");
    choose(&mut g, 0);
    let izou = uid(&g, P0, ZoneKind::Deck, IZOU);
    assert!(picks(&g).contains(&izou), "{:?}", g.decision().options);
    act(&mut g, Action::Pick(izou));
    go_on(&mut g);
    let izou = uid(&g, P0, ZoneKind::Characters, IZOU);
    assert!(!g.card(izou).sick, "[Rush] this turn: it may attack");
}

// ---------------------------------------------------------------------------------------------
// EB03-037 Lim

/// `data/card_text_1.46b.jsonl`, EB03-037 Lim: "[On Play] If you have 7 or more DON!! cards on your field, all of your
/// {ODYSSEY} type Leader and Character cards gain +1000 power until the end of your opponent's next End Phase." The
/// data gives every Leader +1000. A Leader without the type stays as it is; her {ODYSSEY} Characters gain it.
#[test]
fn card_eb03_037_gives_only_an_odyssey_leader_and_characters_1000_power() {
    let mut g = base().hand(P0, &["EB03-037"]).field(P0, &["OP10-033", FILLER]).build();
    let (nami, filler, rocks) = (uid(&g, P0, ZoneKind::Characters, "OP10-033"), uid(&g, P0, ZoneKind::Characters, FILLER), leader(&g, P0));
    let (n0, f0, r0) = (g.power(nami), g.power(filler), g.power(rocks));
    play(&mut g, "EB03-037");
    go_on(&mut g);
    assert_eq!(g.power(rocks), r0, "a Leader with another type");
    assert_eq!(g.power(nami), n0 + 1000, "an {{ODYSSEY}} Character");
    assert_eq!(g.power(filler), f0, "another type");
    let lim = uid(&g, P0, ZoneKind::Characters, "EB03-037");
    assert_eq!(g.power(lim), 5000 + 1000, "she is one");
}

#[test]
fn card_eb03_037_gives_an_odyssey_leader_1000_power() {
    let mut g = base_for(["OP09-022", BUGGY]).hand(P0, &["EB03-037"]).build();
    let lead = leader(&g, P0);
    let before = g.power(lead);
    play(&mut g, "EB03-037");
    go_on(&mut g);
    assert_eq!(g.power(lead), before + 1000);
}

// ---------------------------------------------------------------------------------------------
// P-060 Tot Musica

/// `data/card_text_1.46b.jsonl`, P-060 Tot Musica: "[Main] You may rest 1 of your [Uta] cards: Rest up to 2 of your
/// opponent's DON!! cards." The data names no side, so the opponent's [Uta] could pay. Only one's own is offered.
#[test]
fn card_p_060_asks_for_one_of_your_own_uta_cards_and_never_the_opponents() {
    let mut g = base_for(["OP06-001", BUGGY]).hand(P0, &["P-060"]).field(P1, &["OP09-002"]).build();
    activate(&mut g, "P-060", ZoneKind::Hand);
    go_on(&mut g);
    let (mine, theirs) = (leader(&g, P0), uid(&g, P1, ZoneKind::Characters, "OP09-002"));
    let offered = picks(&g);
    assert!(offered.contains(&mine), "{:?}", g.decision().options);
    assert!(!offered.contains(&theirs), "the opponent's [Uta] can't pay");
}

#[test]
fn card_p_060_is_not_offered_when_only_the_opponent_has_an_uta() {
    let mut g = base().hand(P0, &["P-060"]).field(P1, &["OP09-002"]).build();
    let theirs = uid(&g, P1, ZoneKind::Characters, "OP09-002");
    activate(&mut g, "P-060", ZoneKind::Hand);
    go_on(&mut g);
    assert!(!picks(&g).contains(&theirs), "the opponent's [Uta] can't pay: {:?}", g.decision().options);
}
