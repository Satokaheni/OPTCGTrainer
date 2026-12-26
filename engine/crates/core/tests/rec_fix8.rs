//! Rec-fix 8: five cards that follow their printed text where the sim's data says something else (D069, D074, D068),
//! and Zach's ruling on EB05-048 Hedgehog Stinger (D085). Each test quotes the card's words, then shows both cases.
//! Quotes are from `data/card_text_1.46b.jsonl`.

use optcg_cards::testing::set_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const ROCKS: &str = "OP17-039";
const BUGGY: &str = "OP09-042";
const YAMA: &str = "EB01-018";
const MARCO: &str = "OP01-023";
/// Printed cost 4, type Baroque Works.
const FINGER: &str = "OP05-073";
/// Printed cost 4.
const THATCH: &str = "OP08-045";
const HAKUBA: &str = "OP05-087";
const LUFFY: &str = "OP10-118";

fn act(g: &mut Game, a: Action) {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}; offered {:?}", g.decision().labels));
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

fn done_offered(g: &Game) -> bool {
    g.decision().labels.iter().any(|l| l == "Done choosing")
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

/// Presses the buttons that only confirm: "use this effect".
fn go_on(g: &mut Game) {
    for _ in 0..4 {
        let confirm = g.decision().options.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay, .. }));
        match confirm {
            Some(a) => act(g, a),
            None => break,
        }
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

// ---------------------------------------------------------------------------------------------
// ST38-013 Mr.5(Gem)

/// ST38-013 Mr.5(Gem), `data/card_text_1.46b.jsonl`: "[On Play] If your Leader's type includes "Baroque Works" and your
/// opponent has 2 or more Characters with a base cost of 4 or more, K.O. up to 1 of your opponent's Characters with a
/// cost of 5 or less." The data checks the Leader only. Returns the opponent's Characters offered to K.O., or `None`
/// where the effect doesn't start.
fn mr5(leader_id: &str, theirs: &[&str]) -> Option<Vec<Uid>> {
    let mut g = base_for([leader_id, BUGGY]).hand(P0, &["ST38-013"]).field(P1, theirs).build();
    let card = uid(&g, P0, ZoneKind::Hand, "ST38-013");
    act(&mut g, Action::Deploy(card));
    go_on(&mut g);
    g.effect().map(|_| picks(&g))
}

#[test]
fn st38_013_needs_two_characters_of_base_cost_four_or_more() {
    assert_eq!(mr5("ST38-001", &[]), None, "none");
    assert_eq!(mr5("ST38-001", &[FINGER]), None, "one of printed cost 4");
    assert_eq!(mr5("ST38-001", &[FINGER, "OP02-063"]), None, "one of printed cost 4 and one of printed cost 1");
    assert_eq!(mr5("ST38-001", &[FINGER, MARCO]), None, "one of printed cost 4 and one of printed cost 3");
    let both = mr5("ST38-001", &[FINGER, THATCH]).expect("two of printed cost 4: asked");
    assert_eq!(both.len(), 2, "both cost 5 or less: {both:?}");
}

#[test]
fn st38_013_still_needs_the_leader_type() {
    assert_eq!(mr5(BUGGY, &[FINGER, THATCH]), None, "a Leader without \"Baroque Works\"");
}

// ---------------------------------------------------------------------------------------------
// OP10-048 Sai

/// OP10-048 Sai, `data/card_text_1.46b.jsonl`: "[On Play] You may rest 1 of your {Dressrosa} type Leader or Stage cards:
/// Return up to 1 of your opponent's Characters with a cost of 1 or less to the owner's hand." The data puts it at the bottom of the deck.
#[test]
fn op10_048_returns_the_character_to_its_owners_hand() {
    let mut g = base_for(["OP04-039", BUGGY]).hand(P0, &["OP10-048"]).field(P1, &[FILLER]).build();
    let (sai, victim) = (uid(&g, P0, ZoneKind::Hand, "OP10-048"), uid(&g, P1, ZoneKind::Characters, FILLER));
    let (hand, deck) = (ids(&g, P1, ZoneKind::Hand).len(), ids(&g, P1, ZoneKind::Deck).len());
    act(&mut g, Action::Deploy(sai));
    go_on(&mut g);
    let me = leader(&g, P0);
    if picks(&g).contains(&me) {
        act(&mut g, Action::Pick(me));
    }
    act(&mut g, Action::Pick(victim));
    assert!(g.effect().is_none(), "{:?}", g.decision().labels);
    assert!(ids(&g, P1, ZoneKind::Hand).contains(&victim), "in the owner's hand");
    assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), hand + 1);
    assert_eq!(ids(&g, P1, ZoneKind::Deck).len(), deck, "not in the deck");
}

#[test]
fn op10_048_still_takes_only_a_cost_of_one_or_less() {
    let mut g = base_for(["OP04-039", BUGGY]).hand(P0, &["OP10-048"]).field(P1, &[FILLER, MARCO]).build();
    let (sai, cheap, dear) = (uid(&g, P0, ZoneKind::Hand, "OP10-048"), uid(&g, P1, ZoneKind::Characters, FILLER), uid(&g, P1, ZoneKind::Characters, MARCO));
    act(&mut g, Action::Deploy(sai));
    go_on(&mut g);
    let me = leader(&g, P0);
    if picks(&g).contains(&me) {
        act(&mut g, Action::Pick(me));
    }
    assert!(picks(&g).contains(&cheap) && !picks(&g).contains(&dear), "{:?}", g.decision().labels);
}

// ---------------------------------------------------------------------------------------------
// OP15-095 Gum-Gum Storm

/// OP15-095 Gum-Gum Storm, `data/card_text_1.46b.jsonl`: "[Main] You may rest 1 of your DON!! cards: If you have 15 or
/// more cards in your trash, up to 1 of your {Straw Hat Crew} type Leader or Character cards gains +3000 power during
/// this turn." The data's target is the Characters only.
fn storm_targets(leader_id: &str) -> (Game, Vec<Uid>) {
    let mut g = base_for([leader_id, BUGGY]).hand(P0, &["OP15-095"]).field(P0, &["OP10-042", FILLER]).trash(P0, &[FILLER; 15]).build();
    let event = uid(&g, P0, ZoneKind::Hand, "OP15-095");
    act(&mut g, Action::Activate { card: event, choice: 0 });
    go_on(&mut g);
    let found = picks(&g);
    (g, found)
}

#[test]
fn op15_095_may_give_the_power_to_a_straw_hat_crew_leader() {
    let (g, found) = storm_targets("EB02-010");
    let (me, usopp, other) = (leader(&g, P0), uid(&g, P0, ZoneKind::Characters, "OP10-042"), uid(&g, P0, ZoneKind::Characters, FILLER));
    assert!(found.contains(&me), "a {{Straw Hat Crew}} Leader: {found:?}");
    assert!(found.contains(&usopp), "a {{Straw Hat Crew}} Character");
    assert!(!found.contains(&other), "a Character of another type");
}

#[test]
fn op15_095_refuses_a_leader_of_another_type() {
    let (g, found) = storm_targets(BUGGY);
    assert!(!found.contains(&leader(&g, P0)), "{found:?}");
    assert!(found.contains(&uid(&g, P0, ZoneKind::Characters, "OP10-042")));
}

// ---------------------------------------------------------------------------------------------
// OP10-118 Monkey.D.Luffy

/// OP10-118 Monkey.D.Luffy, `data/card_text_1.46b.jsonl`: "Once per turn, this Character cannot be K.O.'d by your
/// opponent's effects." His owner's own effect K.O.s him (Hakuba's price, [DON!! x1] [When Attacking]: "You may K.O. 1
/// of your Characters other than this Character"): he is K.O.'d.
#[test]
fn op10_118_is_k_od_by_an_effect_of_his_own_owner() {
    let mut g = base().turn(3, P1).field(P1, &[HAKUBA, LUFFY]).build();
    let (hakuba, luffy) = (uid(&g, P1, ZoneKind::Characters, HAKUBA), uid(&g, P1, ZoneKind::Characters, LUFFY));
    act(&mut g, Action::AttachDon(hakuba));
    act(&mut g, Action::Attack(hakuba));
    let them = leader(&g, P0);
    act(&mut g, Action::Pick(them));
    go_on(&mut g);
    assert!(picks(&g).contains(&luffy), "{:?}", g.decision().labels);
    act(&mut g, Action::Pick(luffy));
    for _ in 0..8 {
        if g.effect().is_none() {
            break;
        }
        let o = g.decision().options.clone();
        let a = o.iter().copied().find(|a| !matches!(a, Action::Button { kind: ButtonKind::Cancel, .. })).unwrap_or(o[0]);
        act(&mut g, a);
    }
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&luffy), "K.O.'d: his owner's own effect is not covered");
    assert!(!ids(&g, P1, ZoneKind::Characters).contains(&luffy));
}

/// A battle K.O. is not an effect: it is not covered, even the first of the turn.
#[test]
fn op10_118_is_k_od_in_battle() {
    let mut g = base().turn(4, P1).rested_field(P0, &[LUFFY]).field(P1, &[YAMA]).build();
    let (luffy, yama) = (uid(&g, P0, ZoneKind::Characters, LUFFY), uid(&g, P1, ZoneKind::Characters, YAMA));
    act(&mut g, Action::AttachDon(yama));
    act(&mut g, Action::Attack(yama));
    act(&mut g, Action::Pick(luffy));
    press(&mut g, ButtonKind::NoBlocker);
    press(&mut g, ButtonKind::ResolveAttack);
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&luffy), "8000 against 7000: K.O.'d");
}

// ---------------------------------------------------------------------------------------------
// EB05-048 Hedgehog Stinger and OP12-117 Slam Gibson, [Counter]

/// EB05-048 [Counter] and OP12-117 [Counter], `data/card_text_1.46b.jsonl`: "Your Leader
/// gains +3000 power during this battle." No "up to": it can't be declined (D068, as OP13-058).
#[test]
fn your_leader_gains_cannot_be_declined_for_eb05_048_and_op12_117() {
    for id in ["EB05-048", "OP12-117"] {
        let mut g = base().turn(4, P1).hand(P0, &[id]).field(P1, &[MARCO]).build();
        let attacker = ids(&g, P1, ZoneKind::Characters)[0];
        let me = leader(&g, P0);
        act(&mut g, Action::Attack(attacker));
        act(&mut g, Action::Pick(me));
        press(&mut g, ButtonKind::NoBlocker);
        let event = uid(&g, P0, ZoneKind::Hand, id);
        act(&mut g, Action::Pick(event));
        go_on(&mut g);
        assert!(!done_offered(&g), "{id}: {:?}", g.decision().labels);
        assert!(picks(&g).contains(&me), "{id}: the Leader is the one to choose: {:?}", g.decision().labels);
    }
}

// ---------------------------------------------------------------------------------------------
// Fix round 2: the board must not mark a DON!! "chosen" that a "return 1 or more DON!!" step already returned

/// OP09-076 Roronoa Zoro, `data/card_text_1.46b.jsonl`: "[On Play] You may return 1 or more DON!! cards from your field to your
/// DON!! deck: Add up to 1 DON!! card from your DON!! deck and set it as active." The first DON!! is the "DON!! -1" step, the
/// others the "1 or more" step (`OptionalReturnDon`). Each DON!! picked goes back at once, so the table shows it gone and
/// nothing is "chosen" for the board to mark: a mark covers the one DON!! of that kind left and hides it from the mouse.
#[test]
fn a_return_of_don_leaves_nothing_marked_as_chosen() {
    let mut g = base().hand(P0, &["OP09-076"]).don(P0, 6, 0, 4).build();
    let zoro = uid(&g, P0, ZoneKind::Hand, "OP09-076");
    act(&mut g, Action::Deploy(zoro));
    go_on(&mut g);
    let first = g.decision().options.iter().copied().find(|a| matches!(a, Action::PickDon(optcg_core::DonSpot::Active { .. }))).expect("an active DON!!");
    act(&mut g, first);
    let rested = g.decision().options.iter().copied().find(|a| matches!(a, Action::PickDon(optcg_core::DonSpot::Rested { .. }))).expect("a rested DON!! is offered");
    let before = g.don(P0);
    act(&mut g, rested);
    assert_eq!((g.don(P0).rested, g.don(P0).deck), (before.rested - 1, before.deck + 1), "returned at once");
    let step = g.effect_step(P0).expect("the step goes on");
    assert!(step.chosen_dons.is_empty(), "nothing is marked chosen: {:?}", step.chosen_dons);
}
