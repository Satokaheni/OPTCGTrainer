//! The load check, and for every matcher one test that shows it excuses its case and one that shows
//! it refuses a near miss.

mod common;

use std::collections::BTreeSet;
use std::fs;
use std::sync::OnceLock;

use common::*;
use optcg_conform::differences::{
    DiffError, Differences, EngineEffect, LeftOut, MATCHERS, MatchCtx, Ordering, Site, d013_answer,
};
use optcg_conform::load::RecordedGame;
use optcg_core::effects::ORDER_BASE;
use optcg_core::{Action, EndReason, Outcome, Seat};
use serde_json::{Value, json};

fn db_ref() -> &'static optcg_cards::CardDb {
    static DB: OnceLock<std::sync::Arc<optcg_cards::CardDb>> = OnceLock::new();
    DB.get_or_init(db)
}

fn shared() -> &'static Differences {
    static D: OnceLock<Differences> = OnceLock::new();
    D.get_or_init(diffs)
}

fn ids_in_md(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|l| l.strip_prefix("## D"))
        .map(|rest| format!("D{}", rest.chars().take_while(char::is_ascii_digit).collect::<String>()))
        .collect()
}

#[test]
fn ids_agree_across_three_places() {
    let json_ids: BTreeSet<String> = shared().entries().iter().map(|e| e.id.clone()).collect();
    let md = fs::read_to_string(diffs_path().with_file_name("differences.md")).expect("differences.md");
    assert_eq!(json_ids, ids_in_md(&md));
    let matcher_ids: BTreeSet<String> = MATCHERS.iter().map(|(id, _)| (*id).to_owned()).collect();
    let needing: BTreeSet<String> = shared()
        .entries()
        .iter()
        .filter(|e| e.kind != "reading")
        .map(|e| e.id.clone())
        .collect();
    assert_eq!(matcher_ids, needing, "one matcher per entry that excuses anything");
    assert_eq!(MATCHERS.len(), matcher_ids.len(), "never two matchers for one id");
    for reading in shared().entries().iter().filter(|e| e.kind == "reading") {
        assert!(!matcher_ids.contains(&reading.id), "{} excuses nothing", reading.id);
    }
}

/// The real two files, copied, with one entry added to both and no matcher for it.
fn doctored(kind: &str, heading: bool, json_entry: bool) -> Result<Differences, DiffError> {
    let dir = temp_dir(&format!("diffs-{kind}-{heading}-{json_entry}"));
    let mut entries: Vec<Value> =
        serde_json::from_str(&fs::read_to_string(diffs_path()).expect("json")).expect("json parses");
    if json_entry {
        entries.push(json!({
            "id": "D999", "kind": kind, "title": "x", "cards": [], "source": "x",
            "date": "2026-11-14", "status": "provisional"
        }));
    }
    fs::write(dir.join("known_differences.json"), serde_json::to_string(&entries).unwrap()).unwrap();
    let mut md = fs::read_to_string(diffs_path().with_file_name("differences.md")).expect("md");
    if heading {
        md.push_str("\n## D999 A made-up difference\n");
    }
    fs::write(dir.join("differences.md"), md).unwrap();
    Differences::load(&dir.join("known_differences.json"))
}

#[test]
fn missing_matcher_fails_load() {
    match doctored("rule_fix", true, true) {
        Err(DiffError::MissingMatcher(ids)) => assert_eq!(ids, ["D999"]),
        other => panic!("expected a missing matcher, got {other:?}"),
    }
    // A reading needs none.
    assert!(doctored("reading", true, true).is_ok());
}

#[test]
fn heading_and_json_must_match() {
    assert!(matches!(doctored("reading", false, true), Err(DiffError::Headings { .. })));
    assert!(matches!(doctored("reading", true, false), Err(DiffError::Headings { .. })));
    assert!(doctored("reading", false, false).is_ok());
}

fn never(_: &MatchCtx) -> bool {
    false
}

#[test]
fn a_matcher_for_an_entry_that_excuses_nothing_fails_load() {
    let entries: Vec<Value> =
        serde_json::from_str(&fs::read_to_string(diffs_path()).unwrap()).unwrap();
    let md = fs::read_to_string(diffs_path().with_file_name("differences.md")).unwrap();
    // D005 is a reading; give it a matcher.
    let mut matchers = MATCHERS.to_vec();
    matchers.push(("D005", never));
    let err = Differences::from_parts(entries.clone(), &md, matchers).expect_err("a matcher on a reading");
    assert!(matches!(err, DiffError::MatcherOnReading(ref ids) if ids == &["D005"]), "{err:?}");
    // And one for an id that isn't there.
    let mut matchers = MATCHERS.to_vec();
    matchers.push(("D998", never));
    let err = Differences::from_parts(entries, &md, matchers).expect_err("an orphan matcher");
    assert!(matches!(err, DiffError::OrphanMatcher(ref ids) if ids == &["D998"]), "{err:?}");
}

// ---------------------------------------------------------------------------------------------
// Matchers. Each case holds what a matcher is shown, so a test changes one thing at a time.

#[derive(Clone)]
struct Case {
    rec: RecordedGame,
    index: usize,
    recorded: Value,
    engine: Value,
    options: Vec<Action>,
    effect: Option<EngineEffect>,
    trigger: Option<EngineEffect>,
    outcome: Option<Outcome>,
    ordering: Option<Ordering>,
    boosts: Vec<(i32, i32)>,
}

impl Case {
    fn new(game: i64, index: usize) -> Case {
        let rec = saved(game);
        let table = optcg_simfmt::normalize(&rec.moves[index].state, rec.version);
        Case {
            rec,
            index,
            recorded: table.clone(),
            engine: table,
            options: Vec::new(),
            effect: None,
            trigger: None,
            outcome: None,
            ordering: None,
            boosts: Vec::new(),
        }
    }

    fn ctx(&self, site: Site<'static>) -> MatchCtx<'_> {
        MatchCtx {
            db: db_ref(),
            rec: &self.rec,
            index: self.index,
            recorded_table: &self.recorded,
            engine_table: &self.engine,
            engine_options: &self.options,
            engine_effect: self.effect.as_ref(),
            resolving_trigger: self.trigger.as_ref(),
            outcome: self.outcome,
            ordering: self.ordering.as_ref(),
            battle_boosts: &self.boosts,
            site,
        }
    }

    fn who(&self, site: Site) -> Option<&'static str> {
        let db = db();
        let ctx = MatchCtx {
            db: &db,
            rec: &self.rec,
            index: self.index,
            recorded_table: &self.recorded,
            engine_table: &self.engine,
            engine_options: &self.options,
            engine_effect: self.effect.as_ref(),
            resolving_trigger: self.trigger.as_ref(),
            outcome: self.outcome,
            ordering: self.ordering.as_ref(),
            battle_boosts: &self.boosts,
            site,
        };
        shared().excuse(&ctx)
    }

    /// The engine's table with `what` taken as the recording has it.
    fn adjusted(&self, what: LeftOut) -> Value {
        let db = db();
        let ctx = MatchCtx {
            db: &db,
            rec: &self.rec,
            index: self.index,
            recorded_table: &self.recorded,
            engine_table: &self.engine,
            engine_options: &self.options,
            engine_effect: self.effect.as_ref(),
            resolving_trigger: self.trigger.as_ref(),
            outcome: self.outcome,
            ordering: self.ordering.as_ref(),
            battle_boosts: &self.boosts,
            site: Site::LeftOut(what),
        };
        what.adjust(&ctx)
    }
}

fn ability(card: i64) -> Value {
    json!({"kind": "ability", "choice": 0, "card": card})
}

/// Game 1000006 move 7: Zach (seat 0, leader Buggy OP09-042) at the main phase.
fn buggy_main() -> Case {
    let mut c = Case::new(1000006, 7);
    assert_eq!(c.recorded["phase"], "PlayerTurn_Action");
    assert_eq!(c.recorded["players"][0]["leader"]["id"], "OP09-042");
    set_active_don(&mut c, 3);
    c
}

fn set_active_don(c: &mut Case, n: u64) {
    c.recorded["players"][0]["don_active"] = json!(n);
    c.engine["players"][0]["don_active"] = json!(n);
}

#[test]
fn d001_excuses_buggys_ability_below_five_active_don() {
    let c = buggy_main();
    let a = ability(1);
    assert_eq!(c.who(Site::RecordedExtra { action: &a }), Some("D001"));
    assert_eq!(c.who(Site::Forbidden { action: &a }), Some("D001"));
}

#[test]
fn d001_refuses_five_active_don_another_leader_or_another_card() {
    let a = ability(1);
    let mut c = buggy_main();
    set_active_don(&mut c, 5);
    assert_eq!(c.who(Site::RecordedExtra { action: &a }), None, "5 active DON!! pay for it");
    assert_eq!(c.who(Site::Forbidden { action: &a }), None);

    let mut c = buggy_main();
    c.recorded["players"][0]["leader"]["id"] = json!("OP17-039");
    assert_eq!(c.who(Site::RecordedExtra { action: &a }), None, "another leader's ability");

    let c = buggy_main();
    let character = c.recorded["players"][0]["characters"][0]["uid"].as_i64().expect("a character");
    assert_eq!(c.who(Site::RecordedExtra { action: &ability(character) }), None);

    let mut c = buggy_main();
    c.recorded["phase"] = json!("Attack_WaitOnBlocker");
    assert_eq!(c.who(Site::RecordedExtra { action: &a }), None, "only a main phase button");
    let not_an_ability = json!({"kind": "attack", "card": 1});
    assert_eq!(buggy_main().who(Site::RecordedExtra { action: &not_an_ability }), None);
}

/// Game 1000006: moves 7 and 8 hold the same board; a changed table follows from a real move.
fn with_next(mut c: Case, chosen: Value, next: Value) -> Case {
    c.rec.moves[c.index].actions = vec![chosen];
    c.rec.moves[c.index].chosen = 0;
    c.rec.moves[c.index + 1].state = next;
    c
}

#[test]
fn d001_skips_a_pick_that_changed_nothing() {
    let c = buggy_main();
    let a = ability(1);
    let same = c.recorded.clone();
    let c = with_next(c, a, same);
    assert_eq!(c.who(Site::NoEffectPick), Some("D001"));
}

#[test]
fn d001_does_not_skip_a_pick_that_changed_the_table_or_that_the_sim_says_did() {
    let c = buggy_main();
    let a = ability(1);
    let mut changed = c.recorded.clone();
    changed["players"][0]["don_rested"] = json!(2);
    let c2 = with_next(c.clone(), a.clone(), changed);
    assert_eq!(c2.who(Site::NoEffectPick), None, "the table changed");

    let same = c.recorded.clone();
    let mut c3 = with_next(c, a, same);
    c3.rec.moves[c3.index + 1].last_noop = Some(false);
    assert_eq!(c3.who(Site::NoEffectPick), None, "the sim's own check says it did something");
    c3.rec.moves[c3.index + 1].last_noop = Some(true);
    assert_eq!(c3.who(Site::NoEffectPick), Some("D001"));
}

fn rush_table(sick: bool, opp_rested: bool, attacker_id: &str) -> Case {
    let mut c = Case::new(1000006, 7);
    let card = |uid: i64, id: &str, sick: bool, rested: bool| {
        json!({"uid": uid, "id": id, "power": 7000, "cost": 5, "rested": rested, "face_up": true,
               "don": 0, "sick": sick, "silenced": false})
    };
    c.recorded["players"][0]["characters"] = json!([card(460, attacker_id, sick, false)]);
    c.recorded["players"][1]["characters"] = json!([card(-30, "OP17-040", false, opp_rested)]);
    c.engine = c.recorded.clone();
    c
}

#[test]
fn d002_excuses_attack_by_a_rush_character_with_nothing_rested_to_hit() {
    let c = rush_table(true, false, "OP17-048");
    let a = json!({"kind": "attack", "card": 460});
    assert_eq!(c.who(Site::RecordedExtra { action: &a }), Some("D002"));
    assert_eq!(c.who(Site::Forbidden { action: &a }), Some("D002"));
    let mut empty = rush_table(true, false, "OP17-048");
    empty.recorded["players"][1]["characters"] = json!([]);
    assert_eq!(empty.who(Site::RecordedExtra { action: &a }), Some("D002"), "no Character at all");
}

#[test]
fn d002_refuses_a_target_a_played_before_attacker_or_another_card() {
    let a = json!({"kind": "attack", "card": 460});
    let c = rush_table(true, true, "OP17-048");
    assert_eq!(c.who(Site::RecordedExtra { action: &a }), None, "a rested Character is a target");
    let c = rush_table(false, false, "OP17-048");
    assert_eq!(c.who(Site::RecordedExtra { action: &a }), None, "it could reach the Leader");
    let c = rush_table(true, false, "OP17-045");
    assert_eq!(c.who(Site::RecordedExtra { action: &a }), None, "no [Rush: Character] on Kyo");
    let leader = json!({"kind": "attack", "card": 1});
    assert_eq!(
        rush_table(true, false, "OP17-048").who(Site::RecordedExtra { action: &leader }),
        None,
        "the Leader isn't a Character"
    );
}

#[test]
fn d002_skips_a_pick_that_changed_nothing() {
    let c = rush_table(true, false, "OP17-048");
    let a = json!({"kind": "attack", "card": 460});
    let same = c.recorded.clone();
    let c = with_next(c, a, same);
    assert_eq!(c.who(Site::NoEffectPick), Some("D002"));
}

// D003 ---------------------------------------------------------------------------------------

fn finalize() -> Value {
    json!({"kind": "button", "button": "FinalizeTopDeck", "choice": -1})
}

fn ordering_case(card: &str) -> Case {
    let mut c = Case::new(1000006, 7);
    c.rec.moves[7].actions = vec![finalize()];
    c.effect = Some(EngineEffect {
        card: 30,
        card_id: card.to_owned(),
    });
    c
}

#[test]
fn d003_excuses_the_arranging_picks_the_bridge_never_lists_for_either_seat() {
    for human in [Some(Seat::P0), Some(Seat::P1), None] {
        for card in ["OP09-056", "OP09-057", "OP17-050"] {
            let mut c = ordering_case(card);
            c.rec.human_seat = human;
            assert_eq!(c.who(Site::OrderingPicksDropped), Some("D003"), "{card} {human:?}");
        }
    }
}

#[test]
fn d003_refuses_another_card_or_a_prompt_that_lists_picks() {
    let c = ordering_case("OP06-058");
    assert_eq!(c.who(Site::OrderingPicksDropped), None, "Gravity Blade's ordering is D013's");
    let c = ordering_case("OP17-040");
    assert_eq!(c.who(Site::OrderingPicksDropped), None, "a card that orders nothing");
    let mut c = ordering_case("OP09-056");
    c.rec.moves[7].actions.push(json!({"kind": "click", "card": 40}));
    assert_eq!(c.who(Site::OrderingPicksDropped), None, "the recording lists picks here");
    let mut c = ordering_case("OP09-056");
    c.rec.moves[7].actions = vec![json!({"kind": "end_turn"})];
    assert_eq!(c.who(Site::OrderingPicksDropped), None, "not the Finalize prompt");
    let mut c = ordering_case("OP09-056");
    c.effect = None;
    assert_eq!(c.who(Site::OrderingPicksDropped), None, "no ordering effect running");
}

/// The bottom `k` cards of seat 0's deck, which the table lists first.
fn reorder_bottom(c: &mut Case, k: usize) {
    let deck = c.recorded["players"][0]["deck"].as_array_mut().expect("deck");
    deck[..k].reverse();
}

fn placed(c: &Case, k: usize) -> Ordering {
    let deck = c.engine["players"][0]["deck"].as_array().expect("deck");
    Ordering {
        source_id: "OP09-056".to_owned(),
        placed: deck[..k].iter().map(|x| (x["uid"].as_i64().unwrap() as i32, Seat::P0)).collect(),
    }
}

#[test]
fn d003_reads_only_the_order_of_the_cards_just_placed() {
    let mut c = Case::new(1000006, 7);
    reorder_bottom(&mut c, 3);
    c.ordering = Some(placed(&c, 3));
    assert_eq!(c.who(Site::Table), Some("D003"));
    let mut two = Case::new(1000006, 7);
    reorder_bottom(&mut two, 2);
    two.ordering = Some(placed(&two, 3));
    assert_eq!(two.who(Site::Table), Some("D003"), "a block inside the placed cards");
}

#[test]
fn d003_refuses_everything_else_in_the_deck() {
    // A card past the placed block moved.
    let mut c = Case::new(1000006, 7);
    reorder_bottom(&mut c, 4);
    c.ordering = Some(placed(&c, 3));
    assert_eq!(c.who(Site::Table), None, "a fourth card moved");
    // A different card, not the same ones in another order.
    let mut c = Case::new(1000006, 7);
    c.ordering = Some(placed(&c, 3));
    c.recorded["players"][0]["deck"][0]["id"] = json!("OP17-045");
    c.recorded["players"][0]["deck"][1] = c.recorded["players"][0]["deck"][2].clone();
    assert_eq!(c.who(Site::Table), None);
    // Another field differs along with the order.
    let mut c = Case::new(1000006, 7);
    reorder_bottom(&mut c, 3);
    c.ordering = Some(placed(&c, 3));
    c.recorded["players"][0]["don_active"] = json!(0);
    assert_eq!(c.who(Site::Table), None, "only the order is read");
    // No ordering step just happened, or another card's.
    let mut c = Case::new(1000006, 7);
    reorder_bottom(&mut c, 3);
    assert_eq!(c.who(Site::Table), None);
    c.ordering = Some(Ordering { source_id: "OP06-058".to_owned(), ..placed(&c, 3) });
    assert_eq!(c.who(Site::Table), None, "Gravity Blade is D013's");
    // The same order excuses nothing.
    let mut same = Case::new(1000006, 7);
    same.ordering = Some(placed(&same, 3));
    assert_eq!(same.who(Site::Table), None, "no change, no excuse");
}

/// The top `k` cards of seat 0's deck, which the table lists last.
fn reorder_top(c: &mut Case, k: usize) {
    let deck = c.recorded["players"][0]["deck"].as_array_mut().expect("deck");
    let n = deck.len();
    deck[n - k..].reverse();
}

fn placed_on_top(c: &Case, k: usize, source: &str) -> Ordering {
    let deck = c.engine["players"][0]["deck"].as_array().expect("deck");
    Ordering {
        source_id: source.to_owned(),
        placed: deck[deck.len() - k..].iter().map(|x| (x["uid"].as_i64().unwrap() as i32, Seat::P0)).collect(),
    }
}

#[test]
fn d003_reads_the_order_streusen_puts_back_on_top_or_at_the_bottom() {
    let mut c = Case::new(1000006, 7);
    reorder_top(&mut c, 2);
    c.ordering = Some(placed_on_top(&c, 2, "OP17-050"));
    assert_eq!(c.who(Site::Table), Some("D003"), "on top");
    let mut c = Case::new(1000006, 7);
    reorder_bottom(&mut c, 2);
    c.ordering = Some(Ordering { source_id: "OP17-050".to_owned(), ..placed(&c, 2) });
    assert_eq!(c.who(Site::Table), Some("D003"), "at the bottom");
}

#[test]
fn d003_refuses_top_placement_by_the_bottom_only_cards_or_cards_that_changed_ends() {
    let mut c = Case::new(1000006, 7);
    reorder_top(&mut c, 2);
    c.ordering = Some(placed_on_top(&c, 2, "OP09-056"));
    assert_eq!(c.who(Site::Table), None, "Mr.3 places at the bottom only");
    // The engine put them on top, and the recording has the same cards at the bottom.
    let mut c = Case::new(1000006, 7);
    c.ordering = Some(placed_on_top(&c, 2, "OP17-050"));
    let deck = c.recorded["players"][0]["deck"].as_array_mut().expect("deck");
    let top: Vec<Value> = deck.drain(deck.len() - 2..).collect();
    for (i, card) in top.into_iter().enumerate() {
        deck.insert(i, card);
    }
    assert_eq!(c.who(Site::Table), None, "where they went must match");
    // The cards past the placed block moved.
    let mut c = Case::new(1000006, 7);
    reorder_top(&mut c, 3);
    c.ordering = Some(placed_on_top(&c, 2, "OP17-050"));
    assert_eq!(c.who(Site::Table), None, "a third card moved");
}

// D013 ---------------------------------------------------------------------------------------

fn finalize_action() -> Action {
    Action::Button { kind: optcg_core::ButtonKind::FinalizeTopDeck, choice: -1 }
}

/// The engine asks the owner of two Characters Gravity Blade sent to the deck bottom to order them.
fn owner_orders() -> Case {
    let mut c = Case::new(1000006, 7);
    c.effect = Some(EngineEffect { card: -90, card_id: "OP06-058".to_owned() });
    c.options = vec![finalize_action(), Action::Pick(30), Action::Pick(40)];
    c
}

#[test]
fn d013_answers_the_owners_ordering_of_gravity_blades_characters() {
    assert_eq!(owner_orders().who(Site::EngineOnlyDecision), Some("D013"));
}

/// The owner's order is read from the next recorded table: the card highest in the recorded deck
/// is placed first, as each card placed goes below the ones before it. Recording 322 move 136: the
/// sim put Don Marlon at the very bottom, under Boa Hancock, the reverse of the pick order.
#[test]
fn d013_answers_with_the_order_the_next_recorded_table_shows() {
    let c = owner_orders();
    let options = [finalize_action(), Action::Pick(30), Action::Pick(40)];
    let with_deck = |bottom_first: [i64; 2]| {
        let mut t = c.recorded.clone();
        let cards: Vec<Value> = bottom_first.iter().map(|&u| card_json(u, "OP17-052", false)).collect();
        let mut deck = cards;
        deck.extend(t["players"][0]["deck"].as_array().unwrap().iter().cloned());
        t["players"][0]["deck"] = json!(deck);
        t
    };
    assert_eq!(d013_answer(&options, &with_deck([30, 40])), Action::Pick(40), "30 ends at the bottom");
    assert_eq!(d013_answer(&options, &with_deck([40, 30])), Action::Pick(30));
    assert_eq!(d013_answer(&[finalize_action(), Action::Pick(30)], &with_deck([30, 40])), finalize_action(), "one card left");
    assert_eq!(d013_answer(&options, &c.recorded), finalize_action(), "the cards aren't in the recorded deck");
}

#[test]
fn d013_refuses_other_cards_and_other_decisions() {
    let mut c = owner_orders();
    c.effect = Some(EngineEffect { card: 30, card_id: "OP09-056".to_owned() });
    assert_eq!(c.who(Site::EngineOnlyDecision), None, "Mr.3's ordering is in the recordings as Finalize");
    let mut c = owner_orders();
    c.effect = None;
    assert_eq!(c.who(Site::EngineOnlyDecision), None, "no effect running");
    let mut c = owner_orders();
    c.options = vec![Action::Pick(30), Action::Pick(40)];
    assert_eq!(c.who(Site::EngineOnlyDecision), None, "no Finalize: not an ordering question");
    let mut c = owner_orders();
    c.options = vec![finalize_action(), Action::EndTurn];
    assert_eq!(c.who(Site::EngineOnlyDecision), None, "something else is offered");
    let c = owner_orders();
    assert_eq!(c.who(Site::Table), None, "it excuses no table");
}

// D015 ---------------------------------------------------------------------------------------

fn card_json(uid: i64, id: &str, sick: bool) -> Value {
    json!({"uid": uid, "id": id, "power": 2000, "cost": 1, "rested": false, "face_up": true,
           "don": 0, "sick": sick, "silenced": false})
}

/// A Character that left the field: the sim still marks it sick, the engine doesn't (CR 3-1-6).
fn sick_in_trash() -> Case {
    let mut c = Case::new(1000006, 7);
    c.recorded["players"][1]["trash"] = json!([card_json(-30, "OP17-040", true)]);
    c.engine["players"][1]["trash"] = json!([card_json(-30, "OP17-040", false)]);
    c
}

#[test]
fn d015_leaves_the_sick_mark_of_cards_off_the_field_out() {
    let c = sick_in_trash();
    assert_eq!(c.who(Site::LeftOut(LeftOut::OffFieldSick)), Some("D015"));
    assert_eq!(c.adjusted(LeftOut::OffFieldSick), c.recorded, "the mark is all that differed");
    let mut deck = Case::new(1000006, 7);
    deck.recorded["players"][0]["deck"][0]["sick"] = json!(true);
    deck.engine["players"][0]["deck"][0]["sick"] = json!(false);
    assert_eq!(deck.who(Site::LeftOut(LeftOut::OffFieldSick)), Some("D015"), "in the deck too");
}

#[test]
fn d015_refuses_field_cards_and_every_other_field() {
    let mut c = Case::new(1000006, 7);
    let mut sick = c.recorded["players"][0]["characters"][0].clone();
    assert!(sick.is_object(), "a Character on the field");
    sick["sick"] = json!(!sick["sick"].as_bool().unwrap());
    c.recorded["players"][0]["characters"][0] = sick;
    assert_eq!(c.who(Site::LeftOut(LeftOut::OffFieldSick)), None, "a Character's mark is compared");
    let mut c = Case::new(1000006, 7);
    c.recorded["players"][1]["trash"] = json!([card_json(-30, "OP17-040", false)]);
    c.engine["players"][1]["trash"] = json!([card_json(-30, "OP17-040", false)]);
    c.recorded["players"][1]["trash"][0]["rested"] = json!(true);
    assert_eq!(c.who(Site::LeftOut(LeftOut::OffFieldSick)), None, "only the sick mark");
    let mut c = sick_in_trash();
    c.recorded["players"][1]["trash"][0]["power"] = json!(5000);
    assert_ne!(c.adjusted(LeftOut::OffFieldSick), c.recorded, "the power still differs");
    let mut c = sick_in_trash();
    c.engine["players"][1]["trash"][0]["uid"] = json!(-40);
    assert_eq!(c.who(Site::LeftOut(LeftOut::OffFieldSick)), None, "another card");
}

/// The cards an effect is looking at are in the deck, so their mark isn't compared either. Game 164
/// move 297: Cross Guild looks at a Buggy that left the field earlier and is still marked sick.
#[test]
fn d015_leaves_out_the_mark_of_cards_being_looked_at() {
    let looked_at = |rec_sick: bool, eng_sick: bool| {
        let mut c = Case::new(1000006, 7);
        let mut card = c.recorded["players"][0]["deck"][0].clone();
        card["sick"] = json!(rec_sick);
        c.recorded["shown"] = json!([card.clone()]);
        card["sick"] = json!(eng_sick);
        c.engine["shown"] = json!([card]);
        c
    };
    let c = looked_at(true, false);
    assert_eq!(c.who(Site::LeftOut(LeftOut::OffFieldSick)), Some("D015"));
    assert_eq!(c.adjusted(LeftOut::OffFieldSick), c.recorded);
    let mut c = looked_at(true, false);
    c.recorded["shown"][0]["power"] = json!(9000);
    assert_ne!(c.adjusted(LeftOut::OffFieldSick), c.recorded, "the power still differs");
    let mut c = Case::new(1000006, 7);
    let mut on_field = c.recorded["players"][0]["characters"][0].clone();
    on_field["sick"] = json!(true);
    c.recorded["shown"] = json!([on_field.clone()]);
    on_field["sick"] = json!(false);
    c.engine["shown"] = json!([on_field]);
    assert_eq!(c.who(Site::LeftOut(LeftOut::OffFieldSick)), None, "a Character on the field is compared");
}

// D019 ---------------------------------------------------------------------------------------

/// Game 1000002 move 43: Buggy took damage from Rocks, which Newgate gave +3000 for the battle, and
/// Zach is asked about the [Trigger]. The sim has already ended the battle's boosts; the engine,
/// still in the Damage Step, has not.
fn trigger_in_battle() -> Case {
    let mut c = Case::new(1000002, 43);
    assert_eq!(c.recorded["phase"], "Life_ActivateTrigger");
    assert_eq!(c.recorded["players"][1]["leader"]["power"], 5000);
    c.engine["players"][1]["leader"]["power"] = json!(8000);
    c.boosts = vec![(-1, 3000)];
    c
}

#[test]
fn d019_takes_the_battles_boosts_off_during_the_trigger() {
    let c = trigger_in_battle();
    assert_eq!(c.who(Site::LeftOut(LeftOut::BattleBoosts)), Some("D019"));
    assert_eq!(c.adjusted(LeftOut::BattleBoosts), c.recorded);
}

#[test]
fn d019_refuses_other_phases_other_amounts_and_cards_without_a_boost() {
    let mut c = trigger_in_battle();
    c.recorded["phase"] = json!("Attack_WaitOnCounters");
    assert_eq!(c.who(Site::LeftOut(LeftOut::BattleBoosts)), None, "the battle hasn't reached the damage");
    let mut c = trigger_in_battle();
    c.boosts = vec![(-1, 2000)];
    assert_eq!(c.who(Site::LeftOut(LeftOut::BattleBoosts)), None, "the recording lacks another amount");
    let mut c = trigger_in_battle();
    c.boosts.clear();
    assert_eq!(c.who(Site::LeftOut(LeftOut::BattleBoosts)), None, "no boost in the engine");
    let mut c = trigger_in_battle();
    c.recorded["players"][1]["leader"]["power"] = json!(8000);
    assert_eq!(c.who(Site::LeftOut(LeftOut::BattleBoosts)), None, "the recording keeps the boost");
    let mut c = trigger_in_battle();
    c.engine["players"][0]["leader"]["power"] = json!(9000);
    assert_ne!(c.adjusted(LeftOut::BattleBoosts), c.recorded, "a card without a boost still differs");
}

// D016 and D018 ------------------------------------------------------------------------------

/// `waiting`: the Characters the sim's save queue holds, which the bridge lists in the effect's
/// targets.
fn kyo_prompt(table: &mut Value, saver: i64, hand: usize, waiting: &[i64]) {
    table["actor"] = json!(1);
    table["effect"] = json!({"card": saver, "step": 0, "targets": waiting});
    table["players"][1]["hand"].as_array_mut().unwrap().truncate(hand);
}

fn hand_click(table: &Value) -> Value {
    json!({"kind": "click", "card": table["players"][1]["hand"][0]["uid"]})
}

/// Game 1000006 move 8, doctored: Zach's Mr.3 (30) removes Kyo (-80), and the sim asks about Kyo's
/// replacement with 1 card in Rocks' hand. `answers` are the recorded picks at the Kyo prompt.
fn kyo_cant_pay(answers: &[&str]) -> Case {
    kyo_cant_pay_for(answers, &[-80])
}

fn kyo_cant_pay_for(answers: &[&str], waiting: &[i64]) -> Case {
    let mut c = Case::new(1000006, 8);
    c.rec.moves[7].state["effect"] = json!({"card": 30, "step": 0, "targets": []});
    for (k, answer) in answers.iter().enumerate() {
        let m = &mut c.rec.moves[8 + k];
        m.state = c.recorded.clone();
        kyo_prompt(&mut m.state, -80, 1, waiting);
        let click = hand_click(&m.state);
        m.actions = vec![cancel(), click.clone()];
        m.chosen = if *answer == "cancel" { 0 } else { 1 };
    }
    c.recorded = optcg_simfmt::normalize(&c.rec.moves[8].state, c.rec.version);
    c
}

#[test]
fn d016_skips_kyos_prompt_when_its_owner_cant_pay() {
    let c = kyo_cant_pay(&["cancel"]);
    assert_eq!(c.who(Site::RecordedOnly), Some("D016"));
    assert_eq!(shared().skip_recorded(&c.ctx(Site::RecordedOnly)), Some(("D016", 1)));
    let c = kyo_cant_pay(&["pick", "cancel"]);
    assert_eq!(shared().skip_recorded(&c.ctx(Site::RecordedOnly)), Some(("D016", 2)), "the pick, then Cancel");
}

/// Recording 383 moves 251-253: two Kyos, 1 card in hand. The first prompt is declined, and the
/// second still comes from Buggy's removal, not from the first Kyo.
#[test]
fn d016_skips_a_second_kyo_prompt_after_a_declined_one() {
    let mut c = kyo_cant_pay(&["cancel"]);
    let mut second = c.rec.moves[8].clone();
    second.state["effect"]["card"] = json!(-100);
    let mut kyo2 = second.state["players"][1]["characters"][0].clone();
    kyo2["uid"] = json!(-100);
    second.state["players"][1]["characters"].as_array_mut().unwrap().push(kyo2.clone());
    c.rec.moves[8].state["players"][1]["characters"].as_array_mut().unwrap().push(kyo2);
    c.rec.moves.insert(9, second);
    c.index = 9;
    c.recorded = optcg_simfmt::normalize(&c.rec.moves[9].state, c.rec.version);
    assert_eq!(c.who(Site::RecordedOnly), Some("D016"));
}

#[test]
fn d016_refuses_two_cards_in_hand_its_owners_own_effect_no_cancel_and_another_card() {
    let mut c = kyo_cant_pay(&["cancel"]);
    let two = c.rec.moves[6].state["players"][1]["hand"].as_array().unwrap()[..2].to_vec();
    c.recorded["players"][1]["hand"] = json!(two);
    assert_eq!(c.who(Site::RecordedOnly), None, "2 cards pay for it");
    let mut c = kyo_cant_pay(&["cancel"]);
    c.rec.moves[7].state["effect"]["card"] = json!(-80);
    assert_eq!(c.who(Site::RecordedOnly), None, "Rocks' own effect: Kyo doesn't apply");
    let c = kyo_cant_pay(&["pick"]);
    assert_eq!(c.who(Site::RecordedOnly), None, "nothing ends it with Cancel");
    let mut c = kyo_cant_pay(&["cancel"]);
    c.recorded["players"][1]["characters"][0]["id"] = json!("OP17-040");
    assert_eq!(c.who(Site::RecordedOnly), None, "not Kyo");
    let mut c = kyo_cant_pay(&["cancel"]);
    c.effect = Some(EngineEffect { card: -80, card_id: "OP17-045".to_owned() });
    assert_eq!(c.who(Site::RecordedOnly), None, "the engine offers it too");
    let c = kyo_cant_pay_for(&["cancel"], &[30]);
    assert_eq!(c.who(Site::RecordedOnly), None, "Zach's Mr.3 waits: Kyo covers only Rocks' Characters");
    let c = kyo_cant_pay_for(&["cancel"], &[]);
    assert_eq!(c.who(Site::RecordedOnly), None, "no removal waits for Kyo");
}

/// Game 1000006 move 8, doctored: Rocks has Kyo (-80) and a second Kyo (-90); the first saved the
/// Character at move 7, and the sim still asks about the second at move 8, where Rocks answers
/// `second_answer`.
fn second_replacement(first_answer: &str, second_answer: &str) -> Case {
    second_replacement_waiting(first_answer, second_answer, &[])
}

/// `waiting`: the Characters still waiting for a replacement at the second prompt.
fn second_replacement_waiting(first_answer: &str, second_answer: &str, waiting: &[i64]) -> Case {
    let mut c = Case::new(1000006, 8);
    let mut kyo2 = c.recorded["players"][1]["characters"][0].clone();
    kyo2["uid"] = json!(-90);
    let mut base = c.recorded.clone();
    base["players"][1]["characters"].as_array_mut().unwrap().push(kyo2);
    for (k, saver) in [(7usize, -90i64), (8, -80)] {
        let m = &mut c.rec.moves[k];
        m.state = base.clone();
        kyo_prompt(&mut m.state, saver, 3, if k == 7 { &[-80] } else { waiting });
        let click = hand_click(&m.state);
        m.actions = vec![cancel(), click];
        let answer = if k == 7 { first_answer } else { second_answer };
        m.chosen = if answer == "cancel" { 0 } else { 1 };
    }
    c.recorded = optcg_simfmt::normalize(&c.rec.moves[8].state, c.rec.version);
    c.engine = c.recorded.clone();
    c
}

#[test]
fn d018_skips_a_second_replacement_for_a_removal_already_replaced() {
    let c = second_replacement("pick", "cancel");
    assert_eq!(c.who(Site::RecordedOnly), Some("D018"));
    assert_eq!(shared().skip_recorded(&c.ctx(Site::RecordedOnly)), Some(("D018", 1)));
}

/// The second Kyo is used, not declined: Rocks trashes 2 more cards, which changes the game, so the
/// replay of it stops there.
#[test]
fn d020_stops_the_game_where_a_second_replacement_is_used() {
    let c = second_replacement("pick", "pick");
    assert_eq!(c.who(Site::RecordedOnly), Some("D020"));
    assert!(shared().stops_game("D020"));
    assert_eq!(second_replacement("pick", "cancel").who(Site::RecordedOnly), Some("D018"), "declined: D018 skips it");
    let c = after_order_click(second_replacement("pick", "pick"), "OP17-045");
    assert_eq!(shared().skip_recorded(&c.ctx(Site::RecordedOnly)), Some(("D020", 2)));
}

/// Recording 143 moves 80-86: three Kyos. The first saves Buckin, the second is declined, and the
/// third is used. The third is still a second replacement for a removal already replaced.
#[test]
fn a_replacement_after_a_declined_one_still_counts_the_one_that_ran() {
    let mut c = second_replacement("pick", "cancel");
    let mut third = c.rec.moves[8].clone();
    third.state["effect"]["card"] = json!(-100);
    let mut kyo3 = third.state["players"][1]["characters"][0].clone();
    kyo3["uid"] = json!(-100);
    third.state["players"][1]["characters"].as_array_mut().unwrap().push(kyo3);
    third.chosen = 1;
    c.rec.moves.insert(9, third);
    c.index = 9;
    c.recorded = optcg_simfmt::normalize(&c.rec.moves[9].state, c.rec.version);
    c.engine = c.recorded.clone();
    assert_eq!(c.who(Site::RecordedOnly), Some("D020"));
    c.rec.moves[7].chosen = 0;
    assert_eq!(c.who(Site::RecordedOnly), None, "every earlier one was declined");
}

#[test]
fn d020_refuses_when_the_first_was_declined_or_the_engine_asks_it() {
    assert_eq!(second_replacement("cancel", "pick").who(Site::RecordedOnly), None, "nothing was replaced yet");
    let mut c = second_replacement("pick", "pick");
    c.effect = Some(EngineEffect { card: -80, card_id: "OP17-045".to_owned() });
    assert_eq!(c.who(Site::RecordedOnly), None, "the engine asks it too");
    let c = second_replacement_waiting("pick", "pick", &[-80]);
    assert_eq!(c.who(Site::RecordedOnly), None, "a removal still waits: not the one already replaced");
}

#[test]
fn d018_refuses_when_the_first_was_declined_not_a_replacement_or_the_engine_asks_it() {
    let c = second_replacement("cancel", "cancel");
    assert_eq!(c.who(Site::RecordedOnly), None, "the first was declined: nothing was replaced");
    let mut c = second_replacement("pick", "cancel");
    c.recorded["players"][1]["characters"][1]["id"] = json!("OP17-040");
    c.rec.moves[7].state["players"][1]["characters"][1]["id"] = json!("OP17-040");
    assert_eq!(c.who(Site::RecordedOnly), None, "the first prompt isn't a replacement");
    let mut c = second_replacement("pick", "cancel");
    c.effect = Some(EngineEffect { card: -80, card_id: "OP17-045".to_owned() });
    assert_eq!(c.who(Site::RecordedOnly), None, "the engine asks it too");
}

/// `c` with the sim's lone order click inserted before its prompt: the player who isn't taking the
/// turn clicks even their only waiting effect (sim `CreateActionChoices` 32507). The case is then
/// at the click.
fn after_order_click(mut c: Case, clicked_id: &str) -> Case {
    let prompt = c.rec.moves[c.index].clone();
    let mut click = prompt.clone();
    click.state["effect"] = Value::Null;
    let mut choice = c.recorded["players"][1]["characters"][0].clone();
    choice["id"] = json!(clicked_id);
    choice["uid"] = json!(ORDER_BASE);
    click.state["action_choices"] = json!([choice]);
    click.actions = vec![json!({"kind": "click", "card": ORDER_BASE})];
    click.chosen = 0;
    click.forced = true;
    c.rec.moves.insert(c.index, click);
    c.recorded = optcg_simfmt::normalize(&c.rec.moves[c.index].state, c.rec.version);
    c.engine = c.recorded.clone();
    c
}

#[test]
fn d016_and_d018_skip_the_order_click_that_starts_their_prompt() {
    let c = after_order_click(kyo_cant_pay(&["pick", "cancel"]), "OP17-045");
    assert_eq!(shared().skip_recorded(&c.ctx(Site::RecordedOnly)), Some(("D016", 3)), "the click, the pick, then Cancel");
    let c = after_order_click(second_replacement("pick", "cancel"), "OP17-045");
    assert_eq!(shared().skip_recorded(&c.ctx(Site::RecordedOnly)), Some(("D018", 2)));
}

#[test]
fn an_order_click_is_skipped_only_with_the_prompt_it_starts() {
    let c = after_order_click(kyo_cant_pay(&["pick", "cancel"]), "OP17-040");
    assert_eq!(shared().skip_recorded(&c.ctx(Site::RecordedOnly)), None, "it starts another card's effect");
    let mut c = after_order_click(second_replacement("pick", "cancel"), "OP17-045");
    let i = c.index;
    c.rec.moves[i].actions.push(json!({"kind": "click", "card": ORDER_BASE + 1}));
    let mut newgate = c.rec.moves[i].state["action_choices"][0].clone();
    newgate["id"] = json!("OP17-040");
    newgate["uid"] = json!(ORDER_BASE + 1);
    c.rec.moves[i].state["action_choices"].as_array_mut().unwrap().push(newgate);
    assert_eq!(shared().skip_recorded(&c.ctx(Site::RecordedOnly)), None, "it also lists an effect that isn't a replacement");
    c.rec.moves[i].state["action_choices"][1]["id"] = json!("OP17-045");
    assert_eq!(shared().skip_recorded(&c.ctx(Site::RecordedOnly)), Some(("D018", 2)), "two replacements to order");
    let c = after_order_click(second_replacement("cancel", "cancel"), "OP17-045");
    assert_eq!(shared().skip_recorded(&c.ctx(Site::RecordedOnly)), None, "the prompt itself isn't excused");
}

// D021 ---------------------------------------------------------------------------------------

/// Game 1000006's last decision, doctored: seat 1's deck is empty there, and the engine's game is
/// already over, seat 0 winning by deck out, as the recording says.
fn decision_after_deck_out() -> Case {
    let last = saved(1000006).moves.len() - 1;
    let mut c = Case::new(1000006, last);
    assert_eq!(c.rec.winner, Some(Seat::P0));
    c.recorded["players"][1]["deck"] = json!([]);
    c.engine["players"][1]["deck"] = json!([]);
    c.outcome = Some(Outcome { winner: Some(Seat::P0), reason: EndReason::DeckOut });
    c
}

#[test]
fn d021_skips_the_decision_the_sim_asks_after_a_deck_has_run_out() {
    let c = decision_after_deck_out();
    assert_eq!(c.who(Site::RecordedOnly), Some("D021"));
    assert_eq!(shared().skip_recorded(&c.ctx(Site::RecordedOnly)), Some(("D021", 1)));
}

#[test]
fn d021_refuses_another_result_a_deck_left_or_a_decision_before_the_last() {
    let mut c = decision_after_deck_out();
    c.outcome = Some(Outcome { winner: Some(Seat::P1), reason: EndReason::DeckOut });
    assert_eq!(c.who(Site::RecordedOnly), None, "the recording's winner differs");
    let mut c = decision_after_deck_out();
    c.outcome = None;
    assert_eq!(c.who(Site::RecordedOnly), None, "the engine's game goes on");
    let mut c = decision_after_deck_out();
    c.outcome = Some(Outcome { winner: Some(Seat::P0), reason: EndReason::LifeOut });
    assert_eq!(c.who(Site::RecordedOnly), None, "not a deck out");
    let mut c = decision_after_deck_out();
    c.recorded["players"][1]["deck"] = c.rec.moves[c.index].state["players"][1]["deck"].clone();
    assert_eq!(c.who(Site::RecordedOnly), None, "the loser still has cards in the recording");
    let mut c = decision_after_deck_out();
    c.index -= 1;
    assert_eq!(c.who(Site::RecordedOnly), None, "not the last decision");
}

// D004 ---------------------------------------------------------------------------------------

/// The recording at the second player's mulligan: the first player's Life is placed. The engine,
/// which places Life after both mulligans, still has those cards on top of the deck.
fn second_mulligan() -> Case {
    let mut c = Case::new(1000006, 1);
    assert_eq!(c.recorded["phase"], "Start_WaitOnMulliganChoice");
    let first = c.rec.first.index();
    let life = c.recorded["players"][first]["life"].as_array().expect("life").clone();
    assert_eq!(life.len(), 5);
    let deck = c.engine["players"][first]["deck"].as_array_mut().expect("deck");
    deck.extend(life.iter().rev().cloned());
    c.engine["players"][first]["life"] = json!([]);
    c
}

#[test]
fn d004_excuses_the_first_players_life_placed_early() {
    assert_eq!(second_mulligan().who(Site::Table), Some("D004"));
}

#[test]
fn d004_refuses_other_cards_other_players_and_other_decisions() {
    let first = Case::new(1000006, 1).rec.first.index();
    // Not the top cards of the deck.
    let mut c = second_mulligan();
    c.engine["players"][first]["deck"].as_array_mut().unwrap().swap(40, 42);
    assert_eq!(c.who(Site::Table), None);
    // Something else differs.
    let mut c = second_mulligan();
    c.engine["players"][first]["don_deck"] = json!(3);
    assert_eq!(c.who(Site::Table), None);
    // The second player's Life is already placed too.
    let mut c = second_mulligan();
    let second = 1 - first;
    c.recorded["players"][second]["life"] = json!([c.recorded["players"][second]["deck"][0].clone()]);
    assert_eq!(c.who(Site::Table), None);
    // Not the second player's mulligan.
    let mut c = second_mulligan();
    c.recorded["phase"] = json!("PlayerTurn_Action");
    assert_eq!(c.who(Site::Table), None);
    let mut c = second_mulligan();
    c.recorded["actor"] = json!(first);
    assert_eq!(c.who(Site::Table), None, "the first player's own decision");
}

// D006 ---------------------------------------------------------------------------------------

fn both_decks_empty() -> Case {
    let mut c = Case::new(1000006, 7);
    for p in 0..2 {
        c.engine["players"][p]["deck"] = json!([]);
    }
    c.outcome = Some(Outcome { winner: None, reason: EndReason::DeckOut });
    c
}

#[test]
fn d006_excuses_seat_0_losing_when_both_decks_are_empty() {
    let c = both_decks_empty();
    assert_eq!(c.who(Site::Outcome { recorded_winner: Some(Seat::P1) }), Some("D006"));
}

#[test]
fn d006_refuses_other_outcomes() {
    let c = both_decks_empty();
    assert_eq!(c.who(Site::Outcome { recorded_winner: Some(Seat::P0) }), None, "seat 1 lost in the sim");
    assert_eq!(c.who(Site::Outcome { recorded_winner: None }), None);
    let mut one = both_decks_empty();
    one.engine["players"][1]["deck"] = json!([one.recorded["players"][1]["deck"][0].clone()]);
    assert_eq!(one.who(Site::Outcome { recorded_winner: Some(Seat::P1) }), None, "only one deck is empty");
    let mut life = both_decks_empty();
    life.outcome = Some(Outcome { winner: Some(Seat::P0), reason: EndReason::LifeOut });
    assert_eq!(life.who(Site::Outcome { recorded_winner: Some(Seat::P1) }), None);
}

// D007 ---------------------------------------------------------------------------------------

fn cancel() -> Value {
    json!({"kind": "button", "button": "Cancel", "choice": -1})
}

fn target_select() -> Case {
    let mut c = Case::new(1000006, 7);
    c.recorded["phase"] = json!("Attack_SelectingTarget");
    c
}

#[test]
fn d007_excuses_cancel_at_target_selection() {
    let c = target_select();
    assert_eq!(c.who(Site::RecordedExtra { action: &cancel() }), Some("D007"));
    assert_eq!(c.who(Site::Forbidden { action: &cancel() }), Some("D007"));
}

#[test]
fn d007_refuses_cancel_elsewhere_and_other_buttons() {
    let mut c = target_select();
    c.recorded["phase"] = json!("Attack_WaitOnCounters");
    assert_eq!(c.who(Site::RecordedExtra { action: &cancel() }), None);
    let other = json!({"kind": "button", "button": "NoBlocker", "choice": -1});
    assert_eq!(target_select().who(Site::RecordedExtra { action: &other }), None);
}

/// Moves 7, 8, 9 of game 1000006 become: Attack picked, Cancel picked at the target, and the
/// board as it was before.
fn attack_then_cancel() -> Case {
    let mut c = Case::new(1000006, 7);
    let before = c.recorded.clone();
    let mut selecting = before.clone();
    selecting["phase"] = json!("Attack_SelectingTarget");
    c.rec.moves[7].actions = vec![json!({"kind": "attack", "card": 1})];
    c.rec.moves[7].chosen = 0;
    c.rec.moves[8].state = selecting;
    c.rec.moves[8].actions = vec![cancel()];
    c.rec.moves[8].chosen = 0;
    c.rec.moves[9].state = before;
    c
}

#[test]
fn d007_skips_the_attack_and_its_cancel_when_the_table_is_back() {
    let c = attack_then_cancel();
    assert_eq!(c.who(Site::NoEffectPick), Some("D007"));
}

#[test]
fn d007_does_not_skip_when_the_attacker_stays_rested_or_the_second_pick_isnt_cancel() {
    let mut c = attack_then_cancel();
    c.rec.moves[9].state["players"][0]["leader"]["rested"] = json!(true);
    assert_eq!(c.who(Site::NoEffectPick), None, "the attacker is still rested");
    let mut c = attack_then_cancel();
    c.rec.moves[8].actions = vec![json!({"kind": "click", "card": -1}), cancel()];
    c.rec.moves[8].chosen = 0;
    assert_eq!(c.who(Site::NoEffectPick), None, "a target was chosen");
    let mut c = attack_then_cancel();
    c.rec.moves[8].state["phase"] = json!("Attack_WaitOnBlocker");
    assert_eq!(c.who(Site::NoEffectPick), None, "not at the target");
}

// D008 ---------------------------------------------------------------------------------------

/// A [Trigger] prompt (game 1000007, decision 34, with no effect running): the recording shows the
/// hit card last in hand, the engine has it on top of Life.
fn trigger_prompt() -> Case {
    let mut c = Case::new(1000007, 34);
    assert_eq!(c.recorded["phase"], "Life_ActivateTrigger");
    assert!(c.recorded["effect"].is_null());
    let who = c.recorded["actor"].as_u64().expect("actor") as usize;
    let hit = c.engine["players"][who]["hand"].as_array_mut().expect("hand").pop().expect("a card");
    c.engine["players"][who]["life"].as_array_mut().expect("life").push(hit);
    c
}

#[test]
fn d008_excuses_the_hit_card_in_hand_during_the_trigger_question() {
    let c = trigger_prompt();
    assert_eq!(c.who(Site::Table), Some("D008"));
}

#[test]
fn d008_refuses_other_cards_other_phases_and_other_differences() {
    let who = |c: &Case| c.recorded["actor"].as_u64().unwrap() as usize;
    let mut c = trigger_prompt();
    let w = who(&c);
    c.engine["players"][w]["life"].as_array_mut().unwrap().swap(0, 1);
    assert_eq!(c.who(Site::Table), None, "another card is on top of Life");
    let mut c = trigger_prompt();
    c.recorded["phase"] = json!("PlayerTurn_Action");
    assert_eq!(c.who(Site::Table), None);
    let mut c = trigger_prompt();
    let other = 1 - who(&c);
    c.engine["players"][other]["don_active"] = json!(99);
    assert_eq!(c.who(Site::Table), None, "something else differs");
    let mut c = trigger_prompt();
    let w = who(&c);
    // The card has no [Trigger]: give both sides the same other card.
    let uid = c.engine["players"][w]["life"].as_array().unwrap().last().unwrap()["uid"].clone();
    for t in [&mut c.engine, &mut c.recorded] {
        for z in ["life", "hand"] {
            for card in t["players"][w][z].as_array_mut().unwrap() {
                if card["uid"] == uid {
                    card["id"] = json!("OP17-045");
                }
            }
        }
    }
    assert_eq!(c.who(Site::Table), None, "OP17-045 has no [Trigger]");
    let mut c = trigger_prompt();
    c.recorded["effect"] = json!({"card": 470, "step": 0, "targets": []});
    assert_eq!(c.who(Site::Table), None, "an effect is running");
}

// D010 ---------------------------------------------------------------------------------------

/// Game 1000005 move 11: a [Trigger] effect is deciding; the recording has the card in the trash.
fn trigger_effect() -> Case {
    let mut c = Case::new(1000005, 11);
    let eff = c.recorded["effect"]["card"].as_i64().expect("an effect") as i32;
    assert_eq!(c.recorded["phase"], "Life_ActivateTrigger");
    let owner = if eff > 0 { 0 } else { 1 };
    let last = c.engine["players"][owner]["trash"].as_array_mut().unwrap().pop().expect("trash");
    assert_eq!(last["uid"], eff);
    c.effect = Some(EngineEffect {
        card: eff,
        card_id: last["id"].as_str().unwrap().to_owned(),
    });
    c
}

#[test]
fn d010_excuses_the_trigger_card_in_the_trash_during_its_effect() {
    assert_eq!(trigger_effect().who(Site::Table), Some("D010"));
}

#[test]
fn d010_refuses_other_cards_phases_and_differences() {
    let mut c = trigger_effect();
    c.effect.as_mut().unwrap().card = 12345;
    assert_eq!(c.who(Site::Table), None, "another card is resolving");
    let mut c = trigger_effect();
    c.recorded["phase"] = json!("PlayerTurn_Action");
    assert_eq!(c.who(Site::Table), None, "a [Main] Event in the trash is a different matter");
    let mut c = trigger_effect();
    c.engine["players"][0]["don_active"] = json!(11);
    assert_eq!(c.who(Site::Table), None);
    let mut c = trigger_effect();
    c.effect = None;
    assert_eq!(c.who(Site::Table), None, "the engine has no effect running");
    let mut c = trigger_effect();
    c.effect.as_mut().unwrap().card_id = "OP17-045".to_owned();
    assert_eq!(c.who(Site::Table), None, "a card with no [Trigger]");
}

/// Game 66 move 137: Gravity Blade's [Trigger] puts Linlin at the bottom of the deck, and Kyo's
/// replacement asks first. The [Trigger] is still being used, so its card is still in no area.
#[test]
fn d010_excuses_the_trigger_card_while_a_replacement_interrupts_its_effect() {
    let mut c = trigger_effect();
    c.trigger = c.effect.take();
    c.effect = Some(EngineEffect { card: 60, card_id: "OP17-045".to_owned() });
    c.recorded["effect"]["card"] = json!(60);
    c.engine["effect"]["card"] = json!(60);
    assert_eq!(c.who(Site::Table), Some("D010"));
    let mut other = c.clone();
    other.trigger = None;
    assert_eq!(other.who(Site::Table), None, "no [Trigger] is being used");
    let mut other = c.clone();
    other.trigger.as_mut().unwrap().card = 12345;
    assert_eq!(other.who(Site::Table), None, "another card is the [Trigger]");
    let mut other = c;
    other.recorded["phase"] = json!("PlayerTurn_Action");
    assert_eq!(other.who(Site::Table), None);
}

/// Game 122 move 159: the same, at the order question between two Kyos, where no effect is running.
#[test]
fn d010_excuses_the_trigger_card_at_an_order_question_during_its_effect() {
    let mut c = trigger_effect();
    c.trigger = c.effect.take();
    c.recorded["effect"] = Value::Null;
    c.engine["effect"] = Value::Null;
    assert_eq!(c.who(Site::Table), Some("D010"));
    c.trigger = None;
    assert_eq!(c.who(Site::Table), None, "no [Trigger] is being used");
}

// D022 ---------------------------------------------------------------------------------------

/// Game 1000005 move 11, doctored like recording 543 move 129: the [Trigger] (470) removes a
/// Character, the first Kyo was declined, and the sim asks about a second Kyo (60) after it has
/// ended the battle. The engine, still using the [Trigger], has the battle going on: the attack,
/// the Damage Step's phase, the card in no area and the battle's +3000 on the Leader.
fn replacement_after_the_battle() -> Case {
    let mut c = trigger_effect();
    c.trigger = c.effect.take();
    c.effect = Some(EngineEffect { card: 60, card_id: "OP17-045".to_owned() });
    let mut kyo = card_json(60, "OP17-045", false);
    kyo["power"] = json!(4000);
    for t in [&mut c.recorded, &mut c.engine] {
        t["players"][0]["characters"] = json!([kyo.clone()]);
        t["effect"] = json!({"card": 60, "step": 0, "targets": [60]});
    }
    c.recorded["phase"] = json!("PlayerTurn_Action");
    c.recorded["attacker"] = Value::Null;
    c.recorded["defender"] = Value::Null;
    let power = c.engine["players"][1]["leader"]["power"].as_i64().unwrap();
    c.engine["players"][1]["leader"]["power"] = json!(power + 3000);
    c.boosts = vec![(-1, 3000)];
    c
}

#[test]
fn d022_excuses_the_battle_the_sim_ended_before_a_waiting_replacement() {
    assert_eq!(replacement_after_the_battle().who(Site::Table), Some("D022"));
}

#[test]
fn d022_refuses_without_a_trigger_another_prompt_or_another_difference() {
    let mut c = replacement_after_the_battle();
    c.trigger = None;
    assert_eq!(c.who(Site::Table), None, "no [Trigger] is being used");
    let mut c = replacement_after_the_battle();
    c.engine["effect"]["card"] = json!(470);
    assert_eq!(c.who(Site::Table), None, "the engine is at another prompt");
    let mut c = replacement_after_the_battle();
    c.recorded["attacker"] = json!(-1);
    assert_eq!(c.who(Site::Table), None, "the sim's battle goes on too");
    let mut c = replacement_after_the_battle();
    c.engine["players"][1]["leader"]["power"] = json!(99000);
    assert_eq!(c.who(Site::Table), None, "power beyond the battle's boost");
    let mut c = replacement_after_the_battle();
    c.engine["players"][0]["don_active"] = json!(11);
    assert_eq!(c.who(Site::Table), None);
    let mut c = replacement_after_the_battle();
    c.recorded["players"][0]["characters"][0]["id"] = json!("OP17-040");
    c.engine["players"][0]["characters"][0]["id"] = json!("OP17-040");
    assert_eq!(c.who(Site::Table), None, "not a replacement");
}

// D011 ---------------------------------------------------------------------------------------

/// Game 1000000 move 34: two effects wait; the recording lists both, the engine offers the first.
fn order_prompt() -> Case {
    let mut c = Case::new(1000000, 34);
    assert_eq!(c.recorded["action_choices"].as_array().unwrap().len(), 2);
    c.options = vec![Action::Pick(ORDER_BASE)];
    c
}

#[test]
fn d011_excuses_a_pick_the_sim_would_refuse() {
    let c = order_prompt();
    let extra = json!({"kind": "click", "card": ORDER_BASE + 1});
    assert_eq!(c.who(Site::RecordedExtra { action: &extra }), Some("D011"));
}

#[test]
fn d011_refuses_other_picks_and_other_waiting_effects() {
    let c = order_prompt();
    let beyond = json!({"kind": "click", "card": ORDER_BASE + 2});
    assert_eq!(c.who(Site::RecordedExtra { action: &beyond }), None, "no such waiting effect");
    let board_card = json!({"kind": "click", "card": 30});
    assert_eq!(c.who(Site::RecordedExtra { action: &board_card }), None);
    let mut c = order_prompt();
    c.engine["action_choices"] = json!([]);
    let extra = json!({"kind": "click", "card": ORDER_BASE + 1});
    assert_eq!(c.who(Site::RecordedExtra { action: &extra }), None, "the engine waits on other effects");
    let mut c = order_prompt();
    c.options = vec![Action::Pick(ORDER_BASE), Action::Pick(ORDER_BASE + 1)];
    assert_eq!(c.who(Site::RecordedExtra { action: &extra }), None, "the engine offers it too");
    let mut c = order_prompt();
    c.options = vec![Action::EndTurn];
    assert_eq!(c.who(Site::RecordedExtra { action: &extra }), None, "not an order question");
}

// D012 ---------------------------------------------------------------------------------------

/// A [When Attacking] effect of OP17-039 (Rocks, `proc.on_attack`) waits while its card is in the
/// trash, not on the field.
fn attacker_gone() -> Case {
    let mut c = Case::new(1000006, 7);
    let card = json!({"uid": 777, "id": "OP17-048", "power": 7000, "cost": 5, "rested": false,
                      "face_up": true, "don": 0, "sick": false, "silenced": false});
    c.recorded["players"][1]["trash"].as_array_mut().unwrap().push(card);
    c.recorded["effect"] = json!({"card": 777, "step": 0, "targets": []});
    c
}

#[test]
fn d012_stops_a_game_at_an_attack_effect_whose_attacker_left() {
    assert_eq!(attacker_gone().who(Site::WholeDecision), Some("D012"));
}

#[test]
fn d012_refuses_cards_on_the_field_other_effects_and_no_effect() {
    let mut c = attacker_gone();
    let trash = c.recorded["players"][1]["trash"].as_array_mut().unwrap().pop().unwrap();
    c.recorded["players"][1]["characters"].as_array_mut().unwrap().push(trash);
    assert_eq!(c.who(Site::WholeDecision), None, "the attacker is still on the field");
    let mut c = attacker_gone();
    c.recorded["players"][1]["trash"].as_array_mut().unwrap().last_mut().unwrap()["id"] = json!("OP17-045");
    assert_eq!(c.who(Site::WholeDecision), None, "an [On Play] card, not [When Attacking]");
    let mut c = attacker_gone();
    c.recorded["effect"] = Value::Null;
    assert_eq!(c.who(Site::WholeDecision), None);
    let mut c = attacker_gone();
    c.recorded["effect"]["card"] = json!(778);
    assert_eq!(c.who(Site::WholeDecision), None, "no such card anywhere");
}

#[test]
fn only_d012_and_the_left_rules_entries_stop_a_game() {
    let stopping: Vec<&str> = shared()
        .entries()
        .iter()
        .filter(|e| shared().stops_game(&e.id))
        .map(|e| e.id.as_str())
        .collect();
    let mut expected = vec!["D012"];
    expected.extend(shared().entries().iter().filter(|e| e.kind == "left_rules").map(|e| e.id.as_str()));
    assert_eq!(stopping, expected);
}
