//! The warning before an Event that would do nothing (the new-pages plan, task 9b): `Game::event_warning`
//! says, for an option that plays an Event of the hand, whether playing it now ends with nothing happening
//! and why. It must never disagree with playing the Event (CR 8-5-2, 8-3-1-3; the official answers to
//! OP01-055, OP01-089 and OP18-117), and it must change nothing.

use std::collections::BTreeMap;

use optcg_cards::testing::set_db;
use optcg_cards::{CardIdx, CardKind};
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::effects::{EventNothing, EventWarning};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const MARCO: &str = "OP01-023";
const BUGGY: &str = "OP09-042";
const WHITEBEARD_LEADER: &str = "OP02-001";

fn tested() -> Vec<String> {
    let text = std::fs::read_to_string(optcg_cards::repo_path("engine/cards/tested-1.46b.txt")).expect("the tested list");
    text.lines().map(|l| l.trim().to_owned()).filter(|l| !l.is_empty()).collect()
}

/// Every Event of the tested list with a [Main] or a [Counter], and which of the two it has.
fn events() -> Vec<(String, bool, bool)> {
    let db = set_db("1.46b");
    let mut out = Vec::new();
    for id in tested() {
        let Some(idx) = db.idx(&id) else { continue };
        let def = db.def(idx);
        if def.kind != CardKind::Event {
            continue;
        }
        let main = def.actions.iter().any(|a| a.proc.activate_main && !a.proc.trigger);
        let counter = def.actions.iter().any(|a| a.proc.counter && !a.proc.trigger);
        if main || counter {
            out.push((id, main, counter));
        }
    }
    out
}

/// A handful of Leaders that differ in type, one per first category the set has, at most `n`.
fn leaders(n: usize) -> Vec<String> {
    let db = set_db("1.46b");
    let mut seen = Vec::new();
    let mut out = vec![WHITEBEARD_LEADER.to_owned(), "OP17-039".to_owned(), BUGGY.to_owned()];
    for i in 0..db.len() as u16 {
        let d = db.def(CardIdx(i));
        if d.kind == CardKind::Leader && out.len() < n && d.categories.first().is_some_and(|c| !seen.contains(c)) {
            seen.push(d.categories[0]);
            if !out.contains(&d.id) {
                out.push(d.id.clone());
            }
        }
    }
    out
}

/// One table: who leads, the DON!! as (active, rested), the cards of the hand besides the Event, the deck's size
/// and the Characters P0 has.
#[derive(Clone, Debug)]
struct Table {
    leader: String,
    don: (u8, u8),
    others: usize,
    deck: usize,
    field: usize,
    life: usize,
    rested_leader: bool,
}

fn tables(n_leaders: usize) -> Vec<Table> {
    let mut out = Vec::new();
    for leader in leaders(n_leaders) {
        for don in [(10, 0), (0, 10), (0, 0), (3, 0), (1, 0), (4, 0), (5, 0), (6, 0)] {
            for others in [0, 2] {
                for deck in [1, 8] {
                    for field in [0, 3] {
                        for life in [0, 3] {
                            for rested_leader in [false, true] {
                                out.push(Table { leader: leader.clone(), don, others, deck, field, life, rested_leader });
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

fn scenario(t: &Table, event: &str) -> Scenario {
    let rest = |s: Scenario| if t.rested_leader { s.rest_leader(P0) } else { s };
    rest(scenario_plain(t, event))
}

fn scenario_plain(t: &Table, event: &str) -> Scenario {
    let mut hand = vec![event];
    hand.extend(std::iter::repeat_n(FILLER, t.others));
    Scenario::new(set_db("1.46b"), [&t.leader, BUGGY])
        .turn(3, P0)
        .deck(P0, &vec![FILLER; t.deck])
        .deck(P1, &[FILLER; 8])
        .life(P0, &vec![FILLER; t.life])
        .life(P1, &[FILLER; 3])
        .don(P0, t.don.0, t.don.1, 10 - t.don.0 - t.don.1)
        .hand(P0, &hand)
        .field(P0, &vec![FILLER; t.field])
        .field(P1, &[FILLER; 3])
}

/// The table at my turn's Main Phase: the option that plays the Event from the hand, if the engine offers it.
fn main_game(t: &Table, event: &str) -> Option<(Game, Action)> {
    let g = scenario(t, event).build();
    let card = uid(&g, P0, ZoneKind::Hand, event);
    let db = set_db("1.46b");
    let def = db.def(db.idx(event).expect("the Event"));
    (0..def.actions.len() as u8)
        .map(|choice| Action::Activate { card, choice })
        .find(|a| g.decision().options.contains(a))
        .map(|a| (g, a))
}

/// The same table at the Counter Step of an attack on my Leader: the Event is played with a pick of the card.
fn counter_game(t: &Table, event: &str) -> Option<(Game, Action)> {
    let mut g = scenario(t, event).turn(4, P1).field(P1, &[MARCO, FILLER, FILLER]).build();
    let card = uid(&g, P0, ZoneKind::Hand, event);
    let attacker = g.zone(P1, ZoneKind::Characters)[0].0;
    let target = g.zone(P0, ZoneKind::Leader)[0].0;
    for a in [Action::Attack(attacker), Action::Pick(target), Action::Button { kind: ButtonKind::NoBlocker, choice: -1 }] {
        g.apply(&a).ok()?;
    }
    let a = Action::Pick(card);
    g.decision().options.contains(&a).then_some((g, a))
}

/// What the Event did, read off the game and not off the log: pay its price (the first way on at each question of
/// the owner's) and see what is left of the table. Nothing happened when the other side is as it was, no power or cost
/// of mine moved, no card of mine came into the hand or onto the field, and the other seat's DON!! are as they were.
/// The Event's trip to the trash, the log and what the price takes from me (cards, DON!!, Life) don't count.
type Table5 = (Vec<String>, Vec<(Uid, i32, i8, bool, u8)>, optcg_core::state::DonCounts, Vec<Uid>, Vec<Uid>);

fn did_nothing(g: &Game, a: &Action) -> bool {
    let table = |g: &Game| {
        let theirs: Vec<String> = ZoneKind::ALL.into_iter().map(|z| format!("{z:?}{:?}", g.zone(P1, z))).collect();
        let powers: Vec<(Uid, i32, i8, bool, u8)> = [ZoneKind::Leader, ZoneKind::Characters]
            .into_iter()
            .flat_map(|z| g.zone(P0, z))
            .map(|(u, _)| (u, g.power(u), g.cost(u), g.card(u).rested, g.card(u).don))
            .chain(g.zone(P1, ZoneKind::Characters).into_iter().chain(g.zone(P1, ZoneKind::Leader)).map(|(u, _)| (u, g.power(u), g.cost(u), g.card(u).rested, g.card(u).don)))
            .collect();
        (theirs, powers, g.don(P1), g.zone(P0, ZoneKind::Hand).into_iter().map(|c| c.0).collect::<Vec<_>>(), g.zone(P0, ZoneKind::Characters).into_iter().map(|c| c.0).collect::<Vec<_>>())
    };
    let before = table(g);
    let mut played = g.full_copy();
    played.apply(a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
    for _ in 0..16 {
        let d = played.decision();
        if d.actor != P0 || played.effect().is_none() {
            break;
        }
        let not_cancel = |o: &&Action| !matches!(o, Action::Button { kind: ButtonKind::Cancel, .. });
        let Some(next) = d.options.iter().filter(not_cancel).find(|o| matches!(o, Action::Pick(_) | Action::PickDon(_))).or_else(|| d.options.iter().find(not_cancel)).copied() else { break };
        played.apply(&next).expect("an offered answer");
    }
    let after = table(&played);
    let mine_only_left = after.3.iter().all(|u| before.3.contains(u)) && after.4.iter().all(|u| before.4.contains(u));
    let power_cost_same = |sel: bool| {
        let pick = |t: &Table5| t.1.iter().filter(|(u, ..)| (*u > 0) == sel).map(|(u, p, c, ..)| (*u, *p, *c)).collect::<Vec<_>>();
        let mut b = pick(&before);
        b.retain(|(u, ..)| pick(&after).iter().any(|(v, ..)| v == u));
        let mut a2 = pick(&after);
        a2.retain(|(u, ..)| b.iter().any(|(v, ..)| v == u));
        a2 == b
    };
    let theirs_same = before.0 == after.0 && before.2 == after.2 && before.1.iter().filter(|(u, ..)| *u < 0).eq(after.1.iter().filter(|(u, ..)| *u < 0));
    let event = match *a {
        Action::Activate { card, .. } | Action::Pick(card) => card,
        _ => 0,
    };
    // Every mark of every card (cant_attack, unblockable, silenced, cost and power changes, ...): only my own cards'
    // rested state and given DON!! may differ, by the price; the way down (a card of mine set active, DON!! given back)
    // is the effect's.
    let marks = |g: &Game| -> std::collections::BTreeMap<Uid, String> {
        let mut out = std::collections::BTreeMap::new();
        for seat in [P0, P1] {
            for z in ZoneKind::ALL {
                for (u, _) in g.zone(seat, z) {
                    if u == event {
                        continue;
                    }
                    let mut c = g.card(u).clone();
                    c.face_up = false;
                    c.looked = false;
                    c.known = Default::default();
                    if seat == P0 {
                        c.rested = false;
                        c.don = 0;
                    }
                    out.insert(u, format!("{c:?}"));
                }
            }
        }
        out
    };
    let (m1, m2) = (marks(g), marks(&played));
    let marks_same = m1.iter().all(|(u, s)| m2.get(u).is_none_or(|t| t == s));
    let rested_of = |g: &Game, z: ZoneKind| g.zone(P0, z).iter().filter(|(u, _)| g.card(*u).rested).count();
    let mine_not_freed = [ZoneKind::Leader, ZoneKind::Characters, ZoneKind::Stage]
        .into_iter()
        .all(|z| g.zone(P0, z).iter().all(|(u, _)| !g.card(*u).rested || played.card(*u).rested || !played.zone(P0, z).iter().any(|(v, _)| v == u)));
    let _ = rested_of;
    let don_not_freed = played.don(P0).rested >= g.don(P0).rested && played.don(P0).deck >= g.don(P0).deck;
    // Nothing comes into my deck or my Life (the price takes from them, an effect puts my cards there).
    let zones_same = played.zone(P0, ZoneKind::Deck).len() <= g.zone(P0, ZoneKind::Deck).len() && played.zone(P0, ZoneKind::Life).len() <= g.zone(P0, ZoneKind::Life).len();
    marks_same && zones_same && mine_not_freed && don_not_freed && theirs_same && mine_only_left && power_cost_same(true) && g.view(P0).counter_amount == played.view(P0).counter_amount
}

/// What the engine tells the player after the first answer: used only to tell which of the two reasons it is.
fn truth(g: &Game, a: &Action) -> Option<EventNothing> {
    let mut played = g.full_copy();
    let events = played.apply(a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
    let log: Vec<String> = events.iter().map(|e| e.describe(g, P0)).collect();
    if log.iter().any(|l| l.contains("condition isn't met, so nothing happens")) {
        return Some(EventNothing::Condition);
    }
    if log.iter().any(|l| l.contains("price can't be paid, so nothing happens")) {
        return Some(EventNothing::Price);
    }
    let d = played.decision();
    let only_dont = d.actor == P0
        && !d.options.is_empty()
        && d.options.iter().all(|o| matches!(o, Action::Button { kind: ButtonKind::Cancel, .. }));
    only_dont.then_some(EventNothing::NothingToPay)
}

fn state_of(g: &Game) -> String {
    let zones: Vec<String> = [P0, P1]
        .into_iter()
        .flat_map(|s| {
            [ZoneKind::Hand, ZoneKind::Deck, ZoneKind::Trash, ZoneKind::Characters, ZoneKind::Life, ZoneKind::Leader]
                .into_iter()
                .map(move |z| (s, z))
        })
        .map(|(s, z)| format!("{s:?}{z:?}{:?}", g.zone(s, z)))
        .collect();
    format!("{:?}|{:?}|{:?}|{:?}", g.decision(), g.don(P0), g.don(P1), zones)
}

/// Every Event, every table: the query says what playing says, and says it without touching the game.
#[test]
fn the_query_agrees_with_playing_it() {
    let mut said: BTreeMap<String, (bool, bool)> = BTreeMap::new();
    let mut asked = 0usize;
    let mut for_want_of_a_target: std::collections::BTreeSet<String> = Default::default();
    for (id, main, counter) in events() {
        for t in tables(8) {
            for (is_counter, game) in [(false, main.then(|| main_game(&t, &id)).flatten()), (true, counter.then(|| counter_game(&t, &id)).flatten())] {
                let Some((g, a)) = game else { continue };
                let before = state_of(&g);
                let got = g.event_warning(&a);
                assert_eq!(state_of(&g), before, "{id} {t:?}: asking changed the game");
                let nothing = did_nothing(&g, &a);
                // A warning never lies: when the query says nothing happens, the table says so.
                assert!(got.is_none() || nothing, "{id} {t:?} counter {is_counter}: the query says {got:?}, but the table changed");
                // The other way round only for want of a target (a search that finds nothing, a K.O. with none to K.O.):
                // that depends on cards the player can't see, so it is no warning, and the cards are pinned below.
                if got.is_none() && nothing {
                    for_want_of_a_target.insert(id.clone());
                }
                if let (Some(w), Some(first)) = (got, truth(&g, &a)) {
                    assert_eq!(w.why, first, "{id} {t:?}: the reason");
                }
                if let Some(w) = got {
                    assert_eq!((w.card, w.counter), (uid(&g, P0, ZoneKind::Hand, &id), is_counter), "{id}: the warning names its card and its use");
                    let e = said.entry(id.clone()).or_default();
                    if is_counter { e.1 = true } else { e.0 = true }
                }
                asked += 1;
            }
        }
    }
    assert!(for_want_of_a_target.len() > 20, "the cards that did nothing for want of a target are many: {for_want_of_a_target:?}");
    assert!(asked > 1_000, "the spread asks about many tables: {asked}");
    let main: Vec<&str> = said.iter().filter(|(_, v)| v.0).map(|(k, _)| k.as_str()).collect();
    let counter: Vec<&str> = said.iter().filter(|(_, v)| v.1).map(|(k, _)| k.as_str()).collect();
    assert_eq!(main, LISTED_MAIN, "the Events whose [Main] warns somewhere in the spread");
    assert_eq!(counter, LISTED_COUNTER, "the Events whose [Counter] warns somewhere in the spread");
}

/// The Events of the tested list that the spread sees warn: a card is listed once its first step is a price a
/// table can leave unpaid, or its first condition a Leader can fail.
const LISTED_MAIN: &[&str] = &["EB01-051",
    "EB04-019",
    "EB04-028",
    "EB04-040",
    "EB04-049",
    "EB05-020",
    "EB05-029",
    "EB05-039",
    "EB05-040",
    "EB05-049",
    "EB05-060",
    "OP01-055",
    "OP06-017",
    "OP07-077",
    "OP08-037",
    "OP08-053",
    "OP08-077",
    "OP08-097",
    "OP09-019",
    "OP09-098",
    "OP10-019",
    "OP11-038",
    "OP11-098",
    "OP12-037",
    "OP12-038",
    "OP12-058",
    "OP12-117",
    "OP13-019",
    "OP13-040",
    "OP13-057",
    "OP13-058",
    "OP13-059",
    "OP13-117",
    "OP14-037",
    "OP14-038",
    "OP14-059",
    "OP14-076",
    "OP14-096",
    "OP15-077",
    "OP15-095",
    "OP15-096",
    "OP16-020",
    "OP16-076",
    "OP16-099",
    "OP16-115",
    "OP16-117",
    "OP17-036",
    "OP17-055",
    "OP17-056",
    "OP17-077",
    "OP18-057",
    "OP18-058",
    "OP18-059",
    "OP18-096",
    "P-057",
    "P-060",
    "ST11-003",
    "ST11-004",
    "ST22-015",
    "ST22-017",
    "ST37-016",
    "ST38-015",
    "ST38-016"];
const LISTED_COUNTER: &[&str] = &["EB01-028",
    "EB03-011",
    "EB05-019",
    "EB05-049",
    "EB05-060",
    "OP02-068",
    "OP03-072",
    "OP03-097",
    "OP04-016",
    "OP05-037",
    "OP06-017",
    "OP08-115",
    "OP09-078",
    "OP11-115",
    "OP14-036",
    "OP14-078",
    "OP15-096",
    "OP16-020",
    "OP17-037",
    "OP17-076",
    "OP18-059"];

fn only(t: &Table, event: &str) -> (Game, Action) {
    main_game(t, event).unwrap_or_else(|| panic!("{event} is offered at {t:?}"))
}

fn table(leader: &str, don: (u8, u8), others: usize, deck: usize, field: usize) -> Table {
    Table { leader: leader.to_owned(), don, others, deck, field, life: 3, rested_leader: false }
}

/// `data/card_text_1.46b.jsonl`, OP08-053: "[Main] If your Leader's type includes "Whitebeard Pirates", look at 3
/// cards ..." Under another Leader it is used, and nothing happens.
#[test]
fn op08_053_under_another_leader_says_its_condition() {
    let (g, a) = only(&table(BUGGY, (10, 0), 0, 8, 0), "OP08-053");
    let card = uid(&g, P0, ZoneKind::Hand, "OP08-053");
    assert_eq!(g.event_warning(&a), Some(EventWarning { card, counter: false, why: EventNothing::Condition }));
    let (g, a) = only(&table(WHITEBEARD_LEADER, (10, 0), 0, 8, 0), "OP08-053");
    assert_eq!(g.event_warning(&a), None, "under a Whitebeard Pirates Leader it works");
}

/// EB01-051 Finger Pistol: "[Main] You may trash 2 cards from the top of your deck: K.O. ..." With a deck of one the
/// price can't be paid.
#[test]
fn eb01_051_with_a_short_deck_says_its_price() {
    let (g, a) = only(&table(BUGGY, (10, 0), 0, 1, 0), "EB01-051");
    assert_eq!(g.event_warning(&a).map(|w| w.why), Some(EventNothing::Price));
    let (g, a) = only(&table(BUGGY, (10, 0), 0, 8, 0), "EB01-051");
    assert_eq!(g.event_warning(&a), None);
}

/// OP15-077 Lightning Dragon, cost 0: "[Main] DON!! -1: Draw 1 card." With no DON!! on the field.
#[test]
fn op15_077_with_no_don_on_the_field_says_its_price() {
    let (g, a) = only(&table(BUGGY, (0, 0), 0, 8, 0), "OP15-077");
    assert_eq!(g.event_warning(&a).map(|w| w.why), Some(EventNothing::Price));
    let (g, a) = only(&table(BUGGY, (1, 0), 0, 8, 0), "OP15-077");
    assert_eq!(g.event_warning(&a), None);
}

/// OP01-055: "[Main] You may rest 2 of your Characters: Draw 2 cards." With no Character to rest the one thing
/// asked is to not use it.
#[test]
fn op01_055_with_nothing_to_rest_says_so() {
    let (g, a) = only(&table(BUGGY, (10, 0), 0, 8, 0), "OP01-055");
    assert_eq!(g.event_warning(&a).map(|w| w.why), Some(EventNothing::NothingToPay));
    let (g, a) = only(&table(BUGGY, (10, 0), 0, 8, 3), "OP01-055");
    assert_eq!(g.event_warning(&a), None);
}

/// OP09-078 Gum-Gum Giant, a [Counter]: "DON!! -2, You may trash 1 card from your hand: ..." With no other card in
/// the hand, the Counter does nothing.
#[test]
fn a_counter_event_with_nothing_to_trash_says_its_price() {
    let t = table(BUGGY, (5, 0), 0, 8, 0);
    let (g, a) = counter_game(&t, "OP09-078").expect("offered as a counter");
    let card = uid(&g, P0, ZoneKind::Hand, "OP09-078");
    assert_eq!(g.event_warning(&a), Some(EventWarning { card, counter: true, why: EventNothing::Price }));
    // With a card to pay, the price is paid and the Leader (Buggy, no {Straw Hat Crew}) stops the rest: its condition.
    let (g, a) = counter_game(&table(BUGGY, (5, 0), 2, 8, 0), "OP09-078").expect("offered as a counter");
    assert_eq!(g.event_warning(&a).map(|w| w.why), Some(EventNothing::Condition));
}

/// The query reads Events played from the hand. A Character, a Leader, an End turn or a pick of anything else never warns.
#[test]
fn nothing_else_ever_warns() {
    let t = table(BUGGY, (0, 0), 2, 8, 0);
    let g = scenario(&t, "OP15-077").hand(P0, &["OP15-077", FILLER, "OP17-045"]).build();
    for a in g.decision().options.clone() {
        let event = matches!(a, Action::Activate { card, .. } if g.card(card).card == set_db("1.46b").idx("OP15-077").unwrap());
        assert_eq!(g.event_warning(&a).is_some(), event, "{a:?}");
    }
    assert_eq!(g.event_warning(&Action::Pick(Uid::MAX)), None, "an action that isn't an option");
}

/// The warning is the same in a game where the other seat's cards are unknown: it reads only what I see.
#[test]
fn the_warning_reads_only_what_the_owner_knows() {
    for (id, t) in [("OP08-053", table(BUGGY, (10, 0), 0, 8, 0)), ("EB01-051", table(BUGGY, (10, 0), 0, 1, 0)), ("OP15-077", table(BUGGY, (0, 0), 0, 8, 0))] {
        let (g, a) = only(&t, id);
        let swapped = g.seat_copy(P0, 77);
        assert!(g.event_warning(&a).is_some(), "{id} warns in this table");
        assert_eq!(g.event_warning(&a).map(|w| (w.counter, w.why)), swapped.event_warning(&a).map(|w| (w.counter, w.why)), "{id}");
    }
}

/// OP12-016, -017 and -019 (Rayleigh's Events): "[Main] You may give 2 active DON!! cards to 1 of your [Silvers
/// Rayleigh]: ..." Zach, 2026-12-23: "you can actually still play them in real games". Without a Rayleigh and
/// with too few active DON!!, each warns. They don't load until giving DON!! to a card is built.
#[test]
#[ignore = "AttachActiveDon not built: OP12-016, OP12-017 and OP12-019 do not load yet"]
fn the_rayleigh_events_warn() {
    let db = set_db("1.46b");
    for id in ["OP12-016", "OP12-017", "OP12-019"] {
        assert!(db.idx(id).is_some_and(|i| !db.def(i).actions.is_empty()), "{id} loads");
        let (g, a) = only(&table(BUGGY, (1, 0), 0, 8, 0), id);
        assert_eq!(g.event_warning(&a).map(|w| w.why), Some(EventNothing::Price), "{id}: no Rayleigh, too few active DON!!");
    }
}

/// Review I2. EB04-028 "[Main] You may trash 1 card from your hand: If your Leader has the {Navy} type, ...": under
/// Buggy the price can be paid and the effect still does nothing, which the owner learns before paying.
#[test]
fn a_condition_after_the_colon_warns_when_the_price_can_be_paid() {
    let (g, a) = only(&table(BUGGY, (10, 0), 2, 8, 0), "EB04-028");
    assert_eq!(g.event_warning(&a).map(|w| w.why), Some(EventNothing::Condition));
    let t = table(BUGGY, (10, 0), 2, 8, 0);
    let (g, a) = counter_game(&t, "OP09-078").expect("offered as a counter");
    assert_eq!(g.event_warning(&a).map(|w| w.why), Some(EventNothing::Condition), "OP09-078 under a Leader that isn't {{Straw Hat Crew}}");
}

/// Review I2. OP15-096 "[Main] You may rest 1 of your DON!! cards: If your Leader has the {Straw Hat Crew} type, ...":
/// with no active DON!! left the price can't be paid.
#[test]
fn a_rest_price_with_no_active_don_warns() {
    let (g, a) = only(&table(BUGGY, (0, 0), 0, 8, 0), "OP15-096");
    assert_eq!(g.event_warning(&a).map(|w| w.why), Some(EventNothing::Price));
}

/// The warning never ends the Event before its "You may" price: asking changes nothing, and the question is still
/// there when it is played.
#[test]
fn the_event_is_never_ended_before_its_price_is_asked() {
    let (g, a) = only(&table(BUGGY, (10, 0), 2, 8, 0), "EB04-028");
    let mut played = g.full_copy();
    played.apply(&a).expect("plays");
    assert!(played.decision().options.iter().any(|o| !matches!(o, Action::Button { kind: ButtonKind::Cancel, .. })), "the price is still asked: {:?}", played.decision().labels);
}

/// The Leader of the 1.46b set called `name`, or with a type an Event's steps ask for.
fn leader_for(event: &str, name: Option<&str>) -> Option<String> {
    let db = set_db("1.46b");
    let def = db.def(db.idx(event)?);
    let want: Vec<u16> = def.actions.iter().flat_map(|a| a.steps.iter()).flat_map(|s| s.details.leader_category_required.iter().copied()).collect();
    (0..db.len() as u16)
        .map(CardIdx)
        .map(|i| db.def(i))
        .find(|d| {
            d.kind == CardKind::Leader
                && d.unsupported.is_empty()
                && match name {
                    Some(n) => d.name == n,
                    None => d.categories.iter().any(|c| want.contains(c)),
                }
        })
        .map(|d| d.id.clone())
}

/// Review R1. `did_nothing` must see marks and rested states too: these Events work, by a mark (can't attack, can't be
/// blocked, negated) or by setting my own Leader active, and the table's truth must say something happened. A query
/// that warned for one of them would then fail `the_query_agrees_with_playing_it`.
#[test]
fn did_nothing_sees_marks_and_rested_states() {
    let cases: [(&str, Option<String>, usize, usize); 6] = [
        ("EB04-028", leader_for("EB04-028", None), 2, 3),
        ("OP14-096", Some(BUGGY.to_owned()), 1, 3),
        ("OP13-057", Some(BUGGY.to_owned()), 1, 0),
        ("ST11-005", leader_for("ST11-005", Some("Uta")), 1, 3),
        ("ST29-016", leader_for("ST29-016", Some("Monkey.D.Luffy")), 1, 3),
        ("OP17-055", leader_for("OP17-055", Some("Rocks.D.Xebec")), 1, 3),
    ];
    for (id, leader, others, life) in cases {
        let leader = leader.unwrap_or_else(|| panic!("a Leader for {id}"));
        let t = Table { leader, don: (10, 0), others, deck: 8, field: 2, life, rested_leader: true };
        let g = scenario(&t, id).build();
        let card = uid(&g, P0, ZoneKind::Hand, id);
        let a = g.decision().options.iter().copied().find(|o| matches!(o, Action::Activate { card: c, .. } if *c == card)).unwrap_or_else(|| panic!("{id} is offered"));
        assert!(!did_nothing(&g, &a), "{id}: it works, so something happened");
        assert_eq!(g.event_warning(&a), None, "{id}: it works, so no warning");
    }
}

/// Review R3. A later step of an Event that rests DON!! none is active to pay ends the effect when it is required,
/// and is skipped (the effect goes on) when it is optional. Two made-up Events, both with a cost of 0.
#[test]
fn a_rest_price_that_isnt_required_is_skipped_and_one_that_is_ends_the_effect() {
    use optcg_cards::testing::test_db;
    use serde_json::json;
    let event = |name: &str, required: bool| {
        let step = |details: serde_json::Value, effect: serde_json::Value| json!({ "details": details, "target": [], "effect": effect });
        format!(
            "{name}\t{}\n",
            json!({ "cardDefinition": { "cardType": 2, "characterName": name, "cardCost": 0, "actionV3s": [
                { "proc": { "ActivateMain": true }, "steps": [
                    step(json!({}), json!({ "TrashSelf": true })),
                    step(json!({ "Required": required }), json!({ "DonTap": 1 })),
                    step(json!({}), json!({ "DrawCards": 1 })),
                ] }
            ] } })
        )
    };
    let lines = format!(
        "L1\t{}\nL2\t{}\nC1\t{}\n{}{}",
        json!({ "cardDefinition": { "cardType": 0, "characterName": "Leader One", "cardLife": 5, "cardPower": 5000 } }),
        json!({ "cardDefinition": { "cardType": 0, "characterName": "Leader Two", "cardLife": 4, "cardPower": 5000 } }),
        json!({ "cardDefinition": { "cardType": 1, "characterName": "Char", "cardCost": 1, "cardPower": 2000 } }),
        event("OPT", false),
        event("REQ", true)
    );
    let db = test_db(&lines);
    for (id, ends) in [("OPT", false), ("REQ", true)] {
        let g = Scenario::new(db.clone(), ["L1", "L2"])
            .turn(3, P0)
            .deck(P0, &["C1"; 5])
            .deck(P1, &["C1"; 5])
            .don(P0, 0, 0, 10)
            .hand(P0, &[id])
            .build();
        let card = uid(&g, P0, ZoneKind::Hand, id);
        let mut played = g.full_copy();
        let events = played.apply(&Action::Activate { card, choice: 0 }).expect("plays");
        let unpaid = events.iter().any(|e| matches!(e, optcg_core::Event::PriceUnpaid { .. }));
        let drew = !played.zone(P0, ZoneKind::Hand).is_empty();
        assert_eq!((unpaid, drew), (ends, !ends), "{id}");
    }
}

/// Review (round 2, OP06-058): "Place up to 2 Characters with a cost of 6 or less at the bottom of the owner's deck" can
/// send my own Characters to my deck. Only the price may take cards out of my zones: nothing may come into my deck
/// or my Life, and `did_nothing` must see my Characters leave. The other side has no Character here, so these are mine.
#[test]
fn did_nothing_sees_my_own_cards_going_to_the_deck() {
    for field in [1usize, 2] {
        let g = Scenario::new(set_db("1.46b"), [BUGGY, BUGGY])
            .turn(3, P0)
            .deck(P0, &[FILLER; 8])
            .deck(P1, &[FILLER; 8])
            .life(P0, &[FILLER; 3])
            .life(P1, &[FILLER; 3])
            .don(P0, 10, 0, 0)
            .hand(P0, &["OP06-058"])
            .field(P0, &vec![FILLER; field])
            .build();
        let card = uid(&g, P0, ZoneKind::Hand, "OP06-058");
        let a = Action::Activate { card, choice: 0 };
        assert!(g.decision().options.contains(&a), "offered");
        assert!(!did_nothing(&g, &a), "{field} Characters of mine could go to my deck: something happened");
        assert_eq!(g.event_warning(&a), None);
    }
}
