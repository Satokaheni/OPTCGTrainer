//! Wave 8a fix round 2: the review's probes of fix round 1 taken over (`reports/wave8a-fix1-review.md`, renamed without
//! `rv_`), and the tests of the C1 stack fix and ruling 14 (an auto effect's price is judged when it is activated).

use optcg_cards::testing::set_db;

use crate::actions::{Action, ButtonKind};
use crate::events::Event;
use crate::ids::{Seat, Uid, ZoneKind};
use crate::phase::Step;
use crate::state::Game;
use crate::testing::{Scenario, uid};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const ROCKS: &str = "OP17-039";
const ROBIN: &str = "EB05-010";
const GLORIOSA: &str = "EB05-052";

fn ids(g: &Game, seat: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone_uids(seat, z).to_vec()
}

fn has(g: &Game, kind: ButtonKind) -> bool {
    g.decision().options.iter().any(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind))
}

fn press(g: &mut Game, kind: ButtonKind) -> Vec<Event> {
    let a = g
        .decision()
        .options
        .iter()
        .copied()
        .find(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind))
        .unwrap_or_else(|| panic!("no {kind:?} in {:?} {:?}", g.decision().options, g.decision().labels));
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?}: {e}"))
}

fn go(g: &mut Game, a: Action) -> Vec<Event> {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?}: {e}"))
}

fn base(leaders: [&str; 2]) -> Scenario {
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

fn ended(ev: &[Event], card: Uid) -> Option<usize> {
    ev.iter().position(|e| matches!(e, Event::EffectEnded { uid } if *uid == card))
}

fn trashed(ev: &[Event], card: Uid) -> Option<usize> {
    ev.iter().position(|e| matches!(e, Event::Moved { uid, to: ZoneKind::Trash, .. } if *uid == card))
}

/// A replacement inside the used [Trigger]'s own effect, in the sim's order (Zach's ruling of 2026-12-26): P1's EB03-055
/// deals 1 damage to P0 (queued by hand); Gloriosa goes to P0's hand and Robin's effect ends before P0 is asked. P0 uses
/// her [Trigger] (draw 2, trash 1); while it resolves it would damage P1, whose Gloriosa on the field may replace that
/// (the effect steps aside as `enter_step` would). The replacement is asked first (CR 8-1-3-4), then Gloriosa's [Trigger]
/// goes on, and her card is trashed once it is done (D010). It proves fix round 2's replacement numbering on this path.
#[test]
fn a_replacement_inside_a_used_trigger_comes_first() {
    let mut g = base([ROCKS, ROCKS]).field(P1, &["EB03-055", GLORIOSA]).life(P0, &[GLORIOSA, FILLER]).build();
    let robin = uid(&g, P1, ZoneKind::Characters, "EB03-055");
    g.queue_effect(robin, 1, P1);
    let mut ev = Vec::new();
    g.run_effects(&mut ev);
    g.decision = g.decide();
    let ev = press(&mut g, ButtonKind::UseV3OnPlay);
    assert!(ended(&ev, robin).is_some(), "the dealing effect ended before the question: {ev:?}");
    let mine = g.trigger_chance().expect("asked");
    press(&mut g, ButtonKind::TriggerOutOfOrder);
    let active = g.effects.active.clone().expect("Gloriosa's [Trigger] resolves");
    assert_eq!(active.source, mine);
    assert!(g.offer_damage_save(&active, P1), "P1's Gloriosa covers it");
    g.step_aside(active.step);
    let mut ev = Vec::new();
    g.run_effects(&mut ev);
    g.decision = g.decide();
    assert_eq!(g.decision().actor, P1, "the replacement is asked first: {:?} {:?}", g.decision().labels, g.effects.pending);
    let mut ev = Vec::new();
    if let Some(&pick) = g.decision().options.iter().find(|a| matches!(a, Action::Pick(p) if *p >= crate::effects::ORDER_BASE)) {
        ev.extend(go(&mut g, pick));
    }
    assert!(has(&g, ButtonKind::Cancel), "{:?}", g.decision().labels);
    ev.extend(press(&mut g, ButtonKind::Cancel));
    assert_eq!(g.zone_of_opt(mine), None, "Gloriosa still resolves in no area");
    assert_eq!(g.decision().actor, P0, "her [Trigger] goes on: {:?}", g.decision().labels);
    let pick = g.decision().options.iter().find_map(|a| match *a {
        Action::Pick(u) => Some(u),
        _ => None,
    });
    let ev = go(&mut g, Action::Pick(pick.expect("a hand card to trash")));
    assert!(trashed(&ev, mine).is_some(), "trashed once her [Trigger] is done: {ev:?}");
}

/// The same with built cards only, in the sim's order. P1's EB03-055 deals 1 damage to P0 (queued by hand); P0's top Life
/// card is OP08-106 Nami, whose [Trigger] runs her [On Play]: "You may trash 1 card with a [Trigger] from your hand: K.O.
/// up to 1 of your opponent's Characters with a cost of 5 or less. Then, if you have 3 or less cards in your hand, draw 1
/// card." Nami goes to the hand and Robin's effect ends first; then P0 uses her, K.O.s P1's OP12-053 Borsalino, whose own
/// replacement P1 declines (asked inside Nami's [Trigger]), and Nami draws and is trashed after that.
#[test]
fn nami_trigger_against_borsalino_inside_effect_damage() {
    let mut g = base([ROCKS, ROCKS])
        .field(P1, &["EB03-055", "OP12-053"])
        .hand(P1, &[FILLER])
        .hand(P0, &[GLORIOSA])
        .life(P0, &["OP08-106", FILLER])
        .build();
    let robin = uid(&g, P1, ZoneKind::Characters, "EB03-055");
    let borsalino = uid(&g, P1, ZoneKind::Characters, "OP12-053");
    let price = uid(&g, P0, ZoneKind::Hand, GLORIOSA);
    g.queue_effect(robin, 1, P1);
    let mut ev = Vec::new();
    g.run_effects(&mut ev);
    g.decision = g.decide();
    press(&mut g, ButtonKind::UseV3OnPlay);
    assert!(g.effects.active.as_ref().is_some_and(|a| a.chance), "Robin's effect over, the question asked");
    let nami = g.trigger_chance().expect("asked");
    let mut all = press(&mut g, ButtonKind::TriggerOutOfOrder);
    let mut asked_p1 = false;
    for _ in 0..20 {
        if g.outcome().is_some() || (g.decision().options.contains(&Action::EndTurn) && g.effects.pending.is_empty()) {
            break;
        }
        let d = g.decision().clone();
        let picks: Vec<Uid> = d.options.iter().filter_map(|a| if let Action::Pick(u) = *a { Some(u) } else { None }).collect();
        let a = if d.actor == P1 && has(&g, ButtonKind::Cancel) {
            asked_p1 = true;
            Action::Button { kind: ButtonKind::Cancel, choice: -1 }
        } else if has(&g, ButtonKind::UseV3OnPlay) {
            Action::Button { kind: ButtonKind::UseV3OnPlay, choice: -1 }
        } else if picks.contains(&price) {
            Action::Pick(price)
        } else if picks.contains(&borsalino) {
            Action::Pick(borsalino)
        } else if let Some(&p) = picks.first() {
            Action::Pick(p)
        } else {
            *d.options.first().expect("an option")
        };
        all.extend(go(&mut g, a));
    }
    assert!(asked_p1, "Borsalino's replacement was asked: {all:?}");
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&borsalino), "K.O.'d: {all:?}");
    let drew = all.iter().position(|e| matches!(e, Event::Drew { seat: P0, .. }));
    let t = trashed(&all, nami);
    assert!(drew.is_some() && t.is_some() && drew < t, "Nami's draw {drew:?}, then her card trashed {t:?}: {all:?}");
    assert_eq!(ended(&all, robin), None, "Robin's effect had ended before the question");
}

/// Item 1, near case: a K.O.'d Character with its own [On K.O.] (EB05-022 Octopako, <Wisdom>, no [Blocker]: "draw 2")
/// and its owner's Leader EB05-010 Robin, whose effect waits for the same K.O. Both wait together: the battle's cards
/// stay named until both are done (the sim's `QueueUpOnKOActions` doesn't end it), its owner orders them (CR 8-6-1), and
/// the battle is over afterwards.
#[test]
fn own_on_ko_and_a_leaders_watcher_wait_together() {
    let mut g = base([ROCKS, ROBIN]).field(P0, &["EB01-041"]).rested_field(P1, &["EB05-022"]).build();
    let crocus = uid(&g, P0, ZoneKind::Characters, "EB01-041");
    let octo = uid(&g, P1, ZoneKind::Characters, "EB05-022");
    go(&mut g, Action::Attack(crocus));
    go(&mut g, Action::Pick(octo));
    if has(&g, ButtonKind::NoBlocker) {
        press(&mut g, ButtonKind::NoBlocker);
    }
    press(&mut g, ButtonKind::ResolveAttack);
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&octo));
    assert!(matches!(g.step, Step::KoResolving { .. }), "{:?}", g.step);
    assert_eq!(g.attacker(), Some(crocus));
    assert_eq!(g.decision().actor, P1, "{:?}", g.decision().labels);
    let order: Vec<Action> =
        g.decision().options.iter().copied().filter(|a| matches!(a, Action::Pick(p) if *p >= crate::effects::ORDER_BASE)).collect();
    assert_eq!(order.len(), 2, "both listed: {:?}", g.decision().labels);
    for _ in 0..8 {
        if g.decision().options.contains(&Action::EndTurn) {
            break;
        }
        let a = *g.decision().options.first().expect("an option");
        go(&mut g, a);
    }
    assert!(g.decision().options.contains(&Action::EndTurn), "{:?}", g.decision().labels);
    assert_eq!(g.attacker(), None);
    assert!(matches!(g.step, Step::Main));
}

/// Item 8: OP16-060 Sengoku has just played OP16-063 Kuzan, OP16-065 Sakazuki and OP17-059 Aramaki at once, with no DON!!
/// left on the field. By the rules the player orders their [On Play] effects (Q&A OP06-086, OP10-058) and pays a price
/// when the effect is activated (CR 8-4-1-3), so Kuzan first (2 rested DON!!) lets Sakazuki and Aramaki pay "DON!! -1"
/// (CR 8-3-1-6: any DON!! of the Leader, Character and cost areas). All three must wait to be ordered.
#[test]
fn sengoku_admirals_all_wait_for_the_order() {
    let mut g = base(["OP16-060", ROCKS]).field(P0, &["OP16-063", "OP16-065", "OP17-059"]).don(P0, 0, 0, 10).build();
    let cards = ["OP16-063", "OP16-065", "OP17-059"].map(|id| uid(&g, P0, ZoneKind::Characters, id));
    for c in cards {
        g.queue_on_play(c);
    }
    let queued: Vec<Uid> = g.effects.pending.iter().map(|p| p.source).collect();
    assert_eq!(queued.len(), 3, "the engine queues only {queued:?} of {cards:?}");
}

/// Built cards only, in the sim's order. P1's Leader is OP18-041 Ms. All Sunday ("When your Character with a type
/// including "Baroque Works" and 3000 base power or more is K.O.'d, draw 1 card, and your opponent trashes 1 card from
/// their hand"). P1's EB03-055 deals 1 damage to P0 (queued by hand): OP08-106 Nami goes to P0's hand (6 cards) and
/// Robin's effect ends; P0 uses Nami's [Trigger] (she leaves the hand: 5), pays with Gloriosa (4 left) and K.O.s P1's
/// OP14-092 Mr.3, whose own replacement P1 declines. The Leader's effect, set off inside Nami's [Trigger], waits for it
/// (CR 8-6-3): Nami checks with 4 cards and draws nothing; then P0 trashes 1: 3 cards in the end.
#[test]
fn a_leader_effect_set_off_inside_a_used_trigger_waits_for_it() {
    let mut g = base([ROCKS, "OP18-041"])
        .field(P1, &["EB03-055", "OP14-092"])
        .trash(P1, &[FILLER, FILLER, FILLER])
        .hand(P1, &[FILLER])
        .hand(P0, &[GLORIOSA, FILLER, FILLER, FILLER, FILLER])
        .life(P0, &["OP08-106", FILLER])
        .build();
    let robin = uid(&g, P1, ZoneKind::Characters, "EB03-055");
    let mr3 = uid(&g, P1, ZoneKind::Characters, "OP14-092");
    let price = uid(&g, P0, ZoneKind::Hand, GLORIOSA);
    g.queue_effect(robin, 1, P1);
    let mut ev = Vec::new();
    g.run_effects(&mut ev);
    g.decision = g.decide();
    press(&mut g, ButtonKind::UseV3OnPlay);
    g.trigger_chance().expect("asked");
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 6, "Nami in the hand with the other five");
    let mut all = press(&mut g, ButtonKind::TriggerOutOfOrder);
    for _ in 0..30 {
        if g.outcome().is_some() || (g.decision().options.contains(&Action::EndTurn) && g.effects.pending.is_empty() && g.effects.active.is_none()) {
            break;
        }
        let d = g.decision().clone();
        let picks: Vec<Uid> = d.options.iter().filter_map(|a| if let Action::Pick(u) = *a { Some(u) } else { None }).collect();
        let a = if d.actor == P1 && has(&g, ButtonKind::Cancel) {
            Action::Button { kind: ButtonKind::Cancel, choice: -1 }
        } else if has(&g, ButtonKind::UseV3OnPlay) {
            Action::Button { kind: ButtonKind::UseV3OnPlay, choice: -1 }
        } else if picks.contains(&price) {
            Action::Pick(price)
        } else if picks.contains(&mr3) {
            Action::Pick(mr3)
        } else if let Some(&p) = picks.first() {
            Action::Pick(p)
        } else {
            *d.options.first().expect("an option")
        };
        all.extend(go(&mut g, a));
    }
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&mr3), "Mr.3 K.O.'d: {all:?}");
    assert_eq!(all.iter().filter(|e| matches!(e, Event::Drew { seat: P1, .. })).count(), 1, "the Leader's effect ran: {all:?}");
    assert!(!all.iter().any(|e| matches!(e, Event::Drew { seat: P0, .. })), "Nami drew with 4 cards in hand: {all:?}");
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 3);
}

/// An effect-damage [Trigger] beside an older waiting effect, in the sim's order: P1's two EB03-055 wait together
/// (K.O.'d at once, queued by hand) in P1's own turn; P1 starts the first, whose damage puts P0's Gloriosa in the hand.
/// The question waits behind the second Robin's effect, which is older (`InvalidTriggerChanceChoice` 22352: a lower
/// number goes first; a chance has no [Trigger] priority): the second Robin is asked, deals her damage, and only then is
/// Gloriosa asked about. (Fix round 2's version of this test placed the used [Trigger] ahead of both, by ruling 13.)
#[test]
fn an_effect_damage_trigger_waits_behind_an_older_effect() {
    let mut g = base([ROCKS, ROCKS]).turn(3, P1).field(P1, &["EB03-055", "EB03-055"]).life(P0, &[GLORIOSA, FILLER, FILLER]).build();
    let robins = ids(&g, P1, ZoneKind::Characters);
    g.queue_effect(robins[0], 1, P1);
    g.queue_effect(robins[1], 1, P1);
    let mut ev = Vec::new();
    g.run_effects(&mut ev);
    g.decision = g.decide();
    let order: Vec<Action> =
        g.decision().options.iter().copied().filter(|a| matches!(a, Action::Pick(p) if *p >= crate::effects::ORDER_BASE)).collect();
    assert_eq!(order.len(), 2, "both Robins wait: {:?}", g.decision().labels);
    let mut all = go(&mut g, order[0]);
    let first = all.iter().find_map(|e| if let Event::EffectStarted { uid, .. } = e { Some(*uid) } else { None }).expect("one started");
    let second = if first == robins[0] { robins[1] } else { robins[0] };
    all.extend(press(&mut g, ButtonKind::UseV3OnPlay));
    let gloriosa = *ids(&g, P0, ZoneKind::Hand).first().expect("Gloriosa in the hand");
    assert!(ended(&all, first).is_some());
    assert_eq!(g.trigger_chance(), None, "not yet asked: {:?}", g.decision().labels);
    assert!(started(&all, second), "the older Robin goes first: {all:?}");
    all.extend(press(&mut g, ButtonKind::UseV3OnPlay));
    assert!(ended(&all, second).is_some(), "{all:?}");
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 2, "her damage too");
    if g.trigger_chance().is_none()
        && let Some(&pick) = g.decision().options.iter().find(|a| matches!(a, Action::Pick(p) if *p >= crate::effects::ORDER_BASE))
    {
        go(&mut g, pick);
    }
    assert_eq!(g.trigger_chance(), Some(gloriosa), "then Gloriosa: {:?}", g.decision().labels);
}

/// The card leaves the hand before its question comes (fix round 3): P1's two Robins as above; while Gloriosa's question
/// waits behind the second Robin's effect, she leaves P0's hand (moved to the trash by hand, as a discard of the waiting
/// effect would). The engine drops the question: a [Trigger] is used only instead of adding the card to the hand (CR
/// 10-1-5-1, 4-6-3), and she is no longer there. The sim keeps the question wherever the card is (`ClearInvalidPending`
/// 34574 skips a chance) and would resolve her [Trigger] from the trash: a question for Zach, not built.
#[test]
fn a_question_whose_card_left_the_hand_is_not_asked() {
    let mut g = base([ROCKS, ROCKS]).turn(3, P1).field(P1, &["EB03-055", "EB03-055"]).life(P0, &[GLORIOSA, FILLER, FILLER]).build();
    let robins = ids(&g, P1, ZoneKind::Characters);
    g.queue_effect(robins[0], 1, P1);
    g.queue_effect(robins[1], 1, P1);
    let mut ev = Vec::new();
    g.run_effects(&mut ev);
    g.decision = g.decide();
    let order: Vec<Action> =
        g.decision().options.iter().copied().filter(|a| matches!(a, Action::Pick(p) if *p >= crate::effects::ORDER_BASE)).collect();
    go(&mut g, order[0]);
    press(&mut g, ButtonKind::UseV3OnPlay);
    let gloriosa = *ids(&g, P0, ZoneKind::Hand).first().expect("Gloriosa in the hand");
    assert!(g.effects.pending.iter().any(|p| p.source == gloriosa), "her question waits");
    let mut ev = Vec::new();
    g.move_noted(gloriosa, ZoneKind::Trash, crate::state::Place::Last, &mut ev);
    press(&mut g, ButtonKind::UseV3OnPlay);
    assert_eq!(g.trigger_chance(), None, "{:?}", g.decision().labels);
    assert!(!g.effects.pending.iter().any(|p| p.source == gloriosa), "dropped");
    assert!(g.decision().options.contains(&Action::EndTurn), "{:?}", g.decision().labels);
}

// ------------------------------------------------------------------------------------------------
// Ruling 14: an auto effect's price is judged when it is activated, not when it is queued.

const KUZAN: &str = "OP16-063";
const SAKAZUKI: &str = "OP16-065";
const ARAMAKI: &str = "OP17-059";

/// Sengoku's three Admirals on the field with no DON!! left (all 10 in the DON!! deck), their [On Play] effects queued
/// together as Sengoku's play queues them.
fn admirals() -> (Game, [Uid; 3]) {
    let mut g = base(["OP16-060", ROCKS]).field(P0, &[KUZAN, SAKAZUKI, ARAMAKI]).don(P0, 0, 0, 10).build();
    let cards = [KUZAN, SAKAZUKI, ARAMAKI].map(|id| uid(&g, P0, ZoneKind::Characters, id));
    for c in cards {
        g.queue_on_play(c);
    }
    let mut ev = Vec::new();
    g.run_effects(&mut ev);
    g.decision = g.decide();
    (g, cards)
}

/// The order pick of `card`'s waiting effect.
fn pick_order(g: &mut Game, card: Uid) -> Vec<Event> {
    let at = g.choice_list().iter().position(|&i| g.effects.pending[i].source == card).expect("listed");
    go(g, Action::Pick(crate::effects::ORDER_BASE + at as Uid))
}

/// Plays on with the obvious answers until the turn may end: "2" for Kuzan, the first DON!! offered, the first card.
fn play_out(g: &mut Game, all: &mut Vec<Event>) {
    for _ in 0..30 {
        let d = g.decision().clone();
        if d.options.contains(&Action::EndTurn) && g.effects.active.is_none() && g.effects.pending.is_empty() {
            return;
        }
        let two = d.labels.iter().position(|l| l.contains("2RestedDon")).map(|i| d.options[i]);
        let a = two
            .or_else(|| d.options.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay, .. })))
            .or_else(|| d.options.iter().copied().find(|a| matches!(a, Action::PickDon(_))))
            .unwrap_or(d.options[0]);
        all.extend(go(g, a));
    }
    panic!("no end: {:?}", g.decision().labels);
}

fn started(ev: &[Event], card: Uid) -> bool {
    ev.iter().any(|e| matches!(e, Event::EffectStarted { uid, .. } if *uid == card))
}

/// Kuzan first: his two rested DON!! pay Sakazuki's and Aramaki's "DON!! -1" (CR 8-3-1-6: any DON!! of the field).
#[test]
fn kuzan_first_pays_sakazuki_and_aramaki() {
    let (mut g, [kuzan, sakazuki, aramaki]) = admirals();
    assert_eq!(g.choice_list().len(), 3, "all three listed: {:?}", g.decision().labels);
    let hand = ids(&g, P0, ZoneKind::Hand).len();
    let mut all = pick_order(&mut g, kuzan);
    play_out(&mut g, &mut all);
    assert!(started(&all, kuzan) && started(&all, sakazuki) && started(&all, aramaki), "{all:?}");
    assert_eq!(g.don(P0).deck, 10, "2 gained, 2 returned");
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), hand + 1, "Aramaki drew");
}

/// Sakazuki first: his price can't be paid then, so he does nothing and asks nothing; then Kuzan, and Aramaki pays.
#[test]
fn sakazuki_first_does_nothing_then_kuzan_then_aramaki_pays() {
    let (mut g, [kuzan, sakazuki, aramaki]) = admirals();
    let hand = ids(&g, P0, ZoneKind::Hand).len();
    let mut all = pick_order(&mut g, sakazuki);
    assert!(!started(&all, sakazuki), "{all:?}");
    assert_eq!(g.choice_list().len(), 2, "Kuzan and Aramaki wait: {:?}", g.decision().labels);
    all.extend(pick_order(&mut g, kuzan));
    play_out(&mut g, &mut all);
    assert!(!started(&all, sakazuki) && started(&all, aramaki), "{all:?}");
    assert_eq!(g.don(P0).deck, 9, "2 gained, 1 returned");
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), hand + 1);
}

/// A lone [On Play] whose price can't be paid does nothing and asks nothing.
#[test]
fn a_lone_unpayable_on_play_asks_nothing() {
    let mut g = base(["OP16-060", ROCKS]).field(P0, &[SAKAZUKI]).don(P0, 0, 0, 10).build();
    let sakazuki = uid(&g, P0, ZoneKind::Characters, SAKAZUKI);
    g.queue_on_play(sakazuki);
    let mut ev = Vec::new();
    g.run_effects(&mut ev);
    g.decision = g.decide();
    assert!(!started(&ev, sakazuki) && g.effects.pending.is_empty(), "{ev:?}");
    assert!(g.decision().options.contains(&Action::EndTurn), "{:?}", g.decision().labels);
}

/// An [Activate: Main] whose price can't be paid is still not offered: Kuzan's "DON!! -1" with no DON!! on the field.
#[test]
fn an_unpayable_activate_main_is_not_offered() {
    let g = base(["OP16-060", ROCKS]).field(P0, &[KUZAN]).don(P0, 0, 0, 10).build();
    let kuzan = uid(&g, P0, ZoneKind::Characters, KUZAN);
    assert!(!g.decision().options.iter().any(|a| matches!(a, Action::Activate { card, .. } if *card == kuzan)));
    let g = base(["OP16-060", ROCKS]).field(P0, &[KUZAN]).don(P0, 1, 0, 9).build();
    assert!(g.decision().options.iter().any(|a| matches!(a, Action::Activate { card, .. } if *card == kuzan)), "payable: offered");
}

/// A made-up attacker with two [When Attacking] effects: "add 1 DON!! card and rest it" and "DON!! -1: draw 1 card".
/// With no DON!! on the field both wait to be ordered; the first pays the second.
#[test]
fn a_when_attacking_price_paid_by_the_other_when_attacking() {
    use serde_json::json;
    let don_minus = json!({ "details": { "Required": true, "FullTargetsRequired": [0] },
        "target": [{ "AttachedDon": true, "DonAreaCard": true, "FriendlyOnly": true }], "effect": { "DonMinus": 1 } });
    let atk = json!({ "cardType": 1, "characterName": "Two Swings", "cardCost": 1, "cardPower": 5000, "actionV3s": [
        { "proc": { "OnAttack": true }, "steps": [{ "details": {}, "target": [], "effect": { "GainRestedDon": 1 } }] },
        { "proc": { "OnAttack": true }, "steps": [don_minus, { "details": {}, "target": [], "effect": { "DrawCards": 1 } }] }
    ] });
    let file = std::fs::read_to_string(optcg_cards::repo_path("data/1.46b/cards.jsonl")).expect("the card data");
    let mut lines = String::new();
    for line in file.lines() {
        if line.split_once('\t').is_some_and(|(id, _)| [ROCKS, FILLER].contains(&id)) {
            lines.push_str(line);
            lines.push('\n');
        }
    }
    lines.push_str(&format!("ATK2\t{}\n", json!({ "cardDefinition": atk })));
    let deck = [FILLER; 8];
    let mut g = Scenario::new(optcg_cards::testing::test_db(&lines), [ROCKS, ROCKS])
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 0, 0, 10)
        .don(P1, 10, 0, 0)
        .field(P0, &["ATK2"])
        .build();
    let atk2 = uid(&g, P0, ZoneKind::Characters, "ATK2");
    let them = ids(&g, P1, ZoneKind::Leader)[0];
    let hand = ids(&g, P0, ZoneKind::Hand).len();
    go(&mut g, Action::Attack(atk2));
    go(&mut g, Action::Pick(them));
    assert_eq!(g.choice_list().len(), 2, "both wait: {:?}", g.decision().labels);
    let first = g.choice_list().iter().position(|&i| g.effects.pending[i].action == 0).expect("the DON!! one");
    go(&mut g, Action::Pick(crate::effects::ORDER_BASE + first as Uid));
    for _ in 0..6 {
        let d = g.decision().clone();
        if d.actor == P1 {
            break;
        }
        let a = d.options.iter().copied().find(|a| matches!(a, Action::PickDon(_) | Action::Button { kind: ButtonKind::UseV3OnPlay, .. })).unwrap_or(d.options[0]);
        go(&mut g, a);
    }
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), hand + 1, "the second paid with the first's DON!! and drew");
    assert_eq!(g.don(P0).deck, 10);
}
