//! Repairs after the review of card wave 1. Sim lines are from 1.46b `GameplayLogicScript.cs`.

use optcg_cards::testing::{real_db, test_db};
use optcg_cards::{CardDb, repo_path};
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::effects::order::mill_price;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Event, Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const ROCKS: &str = "OP17-039";
const BUGGY: &str = "OP09-042";
const SHAMROCK: &str = "OP18-119";

fn base(leaders: [&str; 2]) -> Scenario {
    Scenario::new(real_db(), leaders)
        .turn(3, P0)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .life(P0, &[FILLER; 2])
        .life(P1, &[FILLER; 2])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

fn act(g: &mut Game, a: Action) -> Vec<Event> {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?}: {e}; offered {:?}", g.decision().options))
}

fn ids(g: &Game, s: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone(s, z).into_iter().map(|(u, _)| u).collect()
}

fn leader(g: &Game, s: Seat) -> Uid {
    ids(g, s, ZoneKind::Leader)[0]
}

fn picks(g: &Game) -> Vec<Uid> {
    g.decision().options.iter().filter_map(|a| if let Action::Pick(u) = *a { Some(u) } else { None }).collect()
}

fn asks_for_effect(g: &Game, kind: ButtonKind) -> bool {
    g.decision().options.iter().any(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind))
}

fn don_of(g: &Game, s: Seat) -> (u8, u8, u8) {
    let d = g.don(s);
    (d.active, d.rested, d.deck)
}

fn dump_db(ids: &[&str], edit: impl Fn(&str, &mut serde_json::Value)) -> std::sync::Arc<CardDb> {
    let dump = std::fs::read_to_string(repo_path("data/1.46b/cards.jsonl")).expect("the dump");
    let mut lines = String::new();
    for line in dump.lines().map(|l| l.trim_start_matches('\u{feff}')) {
        let Some((id, text)) = line.split_once('\t') else { continue };
        if ids.contains(&id) {
            let mut v: serde_json::Value = serde_json::from_str(text).expect("a dump line");
            edit(id, &mut v["cardDefinition"]);
            lines.push_str(&format!("{id}\t{v}\n"));
        }
    }
    test_db(&lines)
}

// C1 ------------------------------------------------------------------------------------------

/// Sim `ClearInvalidV3` 34562: a waiting ability that needs its card active (`proc.Active`) is
/// dropped once the card is rested. ST12-008 Zoro: "[DON!! x1] [When Attacking] Rest up to 1 of
/// your opponent's Characters with a cost of 6 or less." OP11-025 Ishilly: "[On Your Opponent's
/// Attack] [Once Per Turn] You may rest 1 of your DON!! cards and this Character: ..." Both wait
/// when the target is chosen, and Zoro's goes first.
fn zoro_attacks(rested_by_zoro: usize, silence: bool) -> Game {
    let mut g = base(["OP17-039", "OP09-042"])
        .field(P0, &["ST12-008", "EB05-021"])
        .field(P1, &["OP11-025", FILLER])
        .build();
    let (zoro, alvida) = {
        let c = ids(&g, P0, ZoneKind::Characters);
        (c[0], c[1])
    };
    let theirs = ids(&g, P1, ZoneKind::Characters);
    let attacker = if silence { alvida } else { zoro };
    if !silence {
        act(&mut g, Action::AttachDon(zoro));
    }
    act(&mut g, Action::Attack(attacker));
    let target = leader(&g, P1);
    act(&mut g, Action::Pick(target));
    act(&mut g, Action::Pick(theirs[rested_by_zoro]));
    g
}

#[test]
fn a_rested_card_loses_the_waiting_ability_that_needs_it_active() {
    let g = zoro_attacks(0, false);
    let ishilly = ids(&g, P1, ZoneKind::Characters)[0];
    assert!(g.card(ishilly).rested);
    assert!(
        !asks_for_effect(&g, ButtonKind::UseV3OnPlay),
        "the rested Ishilly is asked for its price: {:?} {:?}",
        g.decision().actor,
        g.decision().labels
    );
}

#[test]
fn an_active_card_keeps_its_waiting_ability() {
    let g = zoro_attacks(1, false);
    let ishilly = ids(&g, P1, ZoneKind::Characters)[0];
    assert!(!g.card(ishilly).rested);
    assert!(asks_for_effect(&g, ButtonKind::UseV3OnPlay), "{:?}", g.decision().labels);
}

/// A negated card's waiting ability is dropped too (the first line of `ClearInvalidV3`): EB05-021
/// Alvida negates up to 1 Character, and Ishilly doesn't ask.
#[test]
fn a_negated_card_asks_nothing() {
    let g = zoro_attacks(0, true);
    let ishilly = ids(&g, P1, ZoneKind::Characters)[0];
    assert!(g.card(ishilly).silenced);
    assert!(!asks_for_effect(&g, ButtonKind::UseV3OnPlay), "{:?}", g.decision().labels);
}

// C2 ------------------------------------------------------------------------------------------

/// OP10-039 Twister Star: "[Main] If your Leader has the {ODYSSEY} type, look at 5 cards from the
/// top of your deck; reveal up to 2 {ODYSSEY} type Character cards and add them to your hand. Then,
/// place the rest at the bottom of your deck in any order." Its last step has `StartTopDeck: 5` and
/// `TopDeckToDeckBottom`: it puts back, and looks at nothing. Only the five cards the player looked
/// at are ever known to them: in the game, the view, the seat copy.
#[test]
fn twister_star_shows_only_the_five_cards_it_looked_at() {
    let deck: Vec<String> = (0..12).map(|i| format!("OP02-0{}", 60 + i)).collect();
    let deck: Vec<&str> = deck.iter().map(String::as_str).collect();
    let mut g = base(["OP09-022", BUGGY]).hand(P0, &["OP10-039"]).deck(P0, &deck).build();
    let looked: Vec<Uid> = ids(&g, P0, ZoneKind::Deck)[..5].to_vec();
    let before: usize = g.view(P0).my_pool.values().map(|&n| usize::from(n)).sum();
    let card = uid(&g, P0, ZoneKind::Hand, "OP10-039");
    act(&mut g, Action::Activate { card, choice: 0 });
    for _ in 0..6 {
        if g.effect().is_none() {
            break;
        }
        let b = g
            .decision()
            .options
            .iter()
            .copied()
            .find(|a| matches!(a, Action::Button { kind, .. } if *kind != ButtonKind::Cancel))
            .expect("a button");
        act(&mut g, b);
    }
    assert!(g.effect().is_none());
    let known = |g: &Game| -> Vec<Uid> {
        ids(g, P0, ZoneKind::Deck).into_iter().filter(|&u| g.card(u).known[0].identity).collect()
    };
    let mut known_now = known(&g);
    known_now.sort();
    let mut expected = looked.clone();
    expected.sort();
    assert_eq!(known_now, expected, "the cards known to the player are the 5 looked at");
    let pool: usize = g.view(P0).my_pool.values().map(|&n| usize::from(n)).sum();
    assert_eq!(pool, before - 5, "the view accounts for 5 cards of the deck");
    let copy = g.seat_copy(P0, 5);
    assert_eq!(known(&copy).len(), 5, "the seat copy knows the same 5");
    let theirs = g.seat_copy(P1, 5);
    assert!(ids(&theirs, P0, ZoneKind::Deck).iter().all(|&u| !theirs.card(u).known[1].identity), "the opponent knows none");
}

// I4 ------------------------------------------------------------------------------------------

/// EB06-024 Buggy: the choice "you trash 3 / the opponent trashes 3" jumps to a step that ends the
/// ability (`EndAfterStep`): the mill is the effect itself, not a price (D025).
#[test]
fn a_mill_that_ends_its_branch_is_an_effect() {
    let db = optcg_cards::testing::set_db("1.46b");
    let def = db.def(db.idx("EB06-024").expect("the card"));
    assert!(!def.actions.is_empty());
    for a in &def.actions {
        for i in 0..a.steps.len() {
            assert_eq!(mill_price(a, i), 0, "step {i}");
        }
    }
}

/// The mills that are a price are the ones the text writes as "you may trash N cards from the top
/// of your deck:" before a colon.
#[test]
fn the_mills_that_are_prices_are_the_ones_the_text_says() {
    let db = optcg_cards::testing::set_db("1.46b");
    let mut named = Vec::new();
    for i in 0..db.len() {
        let def = db.def(optcg_cards::CardIdx(i as u16));
        if def.actions.iter().any(|a| (0..a.steps.len()).any(|s| mill_price(a, s) > 0)) {
            named.push(def.id.clone());
        }
    }
    named.sort();
    assert_eq!(
        named,
        ["EB01-051", "EB04-042", "EB04-049", "OP07-079", "OP11-098", "OP12-090", "OP15-088", "ST35-003"]
    );
}

// M1 ------------------------------------------------------------------------------------------

/// OP15-026 Jango: "[Activate: Main] You may trash this Character: Give up to 1 of your opponent's
/// rested DON!! cards to 1 of your opponent's Characters." The line names who acted.
#[test]
fn the_line_of_a_rested_don_given_to_the_opponent_names_who_acted() {
    let mut g = base([ROCKS, BUGGY]).field(P0, &["OP15-026"]).field(P1, &[FILLER]).don(P1, 5, 5, 0).build();
    let jango = uid(&g, P0, ZoneKind::Characters, "OP15-026");
    act(&mut g, Action::Activate { card: jango, choice: 1 });
    let t = ids(&g, P1, ZoneKind::Characters)[0];
    let ev = act(&mut g, Action::Pick(t));
    assert_eq!(g.card(t).don, 1);
    let line = |g: &Game, who: Seat| -> String {
        ev.iter().map(|e| e.describe(g, who)).find(|l| l.contains("rested DON!!")).expect("a line")
    };
    assert_eq!(line(&g, P0), "You gave 1 of your opponent's rested DON!! to Mohji.");
    assert_eq!(line(&g, P1), "Your opponent gave 1 of your rested DON!! to Mohji.");
}

/// EB01-007 Yamato gives a rested DON!! of its own player to its own card: the plain line.
#[test]
fn the_line_of_a_rested_don_given_to_ones_own_card_stays_plain() {
    let mut g = base([ROCKS, BUGGY]).field(P0, &["EB01-007", FILLER]).don(P0, 6, 4, 0).build();
    let yamato = ids(&g, P0, ZoneKind::Characters)[0];
    act(&mut g, Action::Activate { card: yamato, choice: 0 });
    let t = ids(&g, P0, ZoneKind::Characters)[1];
    let ev = act(&mut g, Action::Pick(t));
    let l = ev.iter().map(|e| e.describe(&g, P0)).find(|l| l.contains("rested DON!!")).expect("a line");
    assert_eq!(l, "You gave 1 rested DON!! to Mohji.");
}

// M3 ------------------------------------------------------------------------------------------

/// ST01-001 Monkey.D.Luffy: "[Activate: Main] [Once Per Turn] Give this Leader or 1 of your
/// Characters up to 1 rested DON!! card."
#[test]
fn leader_st01_001_gives_a_rested_don_to_itself_or_a_character() {
    let mut g = base(["ST01-001", BUGGY]).field(P0, &[FILLER]).don(P0, 6, 2, 2).build();
    let (me, mohji) = (leader(&g, P0), ids(&g, P0, ZoneKind::Characters)[0]);
    act(&mut g, Action::Activate { card: me, choice: 0 });
    assert_eq!(picks(&g), [me, mohji]);
    act(&mut g, Action::Pick(mohji));
    assert_eq!(g.card(mohji).don, 1);
    assert_eq!(don_of(&g, P0), (6, 1, 2), "a rested one went");
    assert!(g.apply(&Action::Activate { card: me, choice: 0 }).is_err(), "once per turn");
}

#[test]
fn leader_st01_001_with_every_don_rested_or_given_asks_nothing_more_than_it_has() {
    let mut g = base(["ST01-001", BUGGY]).don(P0, 0, 10, 0).build();
    let me = leader(&g, P0);
    act(&mut g, Action::Activate { card: me, choice: 0 });
    while !picks(&g).is_empty() {
        act(&mut g, Action::Pick(me));
    }
    assert_eq!(g.card(me).don, 1);
    assert_eq!(don_of(&g, P0), (0, 9, 0), "all rested: one goes");
    let mut g = base(["ST01-001", BUGGY]).don(P0, 0, 0, 10).build();
    let me = leader(&g, P0);
    act(&mut g, Action::Activate { card: me, choice: 0 });
    assert!(g.effect().is_none());
    assert_eq!(g.card(me).don, 0);
}

// Two at once ---------------------------------------------------------------------------------

/// OP18-119 Saint Shamrock: "[On K.O.] You may trash 1 card from your hand: Play this Character
/// card from your trash." Two K.O.'d at once (OP06-019 with a count of 2 and no power limit) are
/// two waiting abilities, each paid with a card of its own and played back once.

#[test]
fn two_cards_that_play_themselves_at_once_are_both_played_back() {
    let db = dump_db(&[ROCKS, BUGGY, SHAMROCK, FILLER, "OP06-019"], |id, def| {
        if id == "OP06-019" {
            for s in def["actionV3s"][0]["steps"].as_array_mut().unwrap() {
                if s["effect"]["KOCard"] == true {
                    s["target"][0]["TargetCount"] = serde_json::json!(2);
                    s["target"][0]["PowerXOrLess"] = serde_json::json!(99000);
                }
            }
        }
    });
    let mut g = Scenario::new(db, [ROCKS, BUGGY])
        .turn(4, P1)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .life(P0, &[FILLER; 2])
        .life(P1, &[FILLER; 2])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .hand(P0, &[FILLER, FILLER])
        .hand(P1, &["OP06-019"])
        .field(P0, &[SHAMROCK, SHAMROCK])
        .build();
    let marcos = ids(&g, P0, ZoneKind::Characters);
    let seal = uid(&g, P1, ZoneKind::Hand, "OP06-019");
    act(&mut g, Action::Activate { card: seal, choice: 0 });
    for _ in 0..20 {
        let d = g.decision();
        if d.options.contains(&Action::EndTurn) {
            break;
        }
        let next = d
            .options
            .iter()
            .copied()
            .find(|a| matches!(a, Action::Pick(_)))
            .or_else(|| d.options.iter().copied().find(|a| matches!(a, Action::Button { kind, .. } if *kind != ButtonKind::Cancel)))
            .unwrap_or_else(|| panic!("nothing to do: {:?} {:?}", d.options, d.labels));
        act(&mut g, next);
    }
    let mut back = ids(&g, P0, ZoneKind::Characters);
    back.sort();
    let mut was = marcos.clone();
    was.sort();
    assert_eq!(back, was, "both are on the field again");
    assert_eq!(ids(&g, P0, ZoneKind::Trash).len(), 2, "each was paid with a card");
    assert!(ids(&g, P0, ZoneKind::Hand).is_empty());
}
