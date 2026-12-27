//! The load check, and for every matcher one test that shows it excuses its case and one that shows
//! it refuses a near miss.

mod common;

use std::collections::BTreeSet;
use std::fs;
use std::sync::OnceLock;

use common::*;
use optcg_conform::differences::{
    DiffError, Differences, EngineEffect, LeftOut, MATCHERS, MatchCtx, Ordering, Site, TriggerTrash, d013_answer,
    note_trigger_trash,
};
use optcg_conform::load::RecordedGame;
use optcg_core::effects::ORDER_BASE;
use optcg_core::{Action, EndReason, Event, Outcome, Seat, Uid, ZoneKind};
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
    triggers: Vec<TriggerTrash>,
    game: Option<optcg_core::Game>,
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
            triggers: Vec::new(),
            game: None,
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
            trigger_trash: &self.triggers,
            sim_line: false,
            sim_action: None,
            names_line: false,
            game: self.game.as_ref(),
            site,
        }
    }

    fn who(&self, site: Site) -> Option<&'static str> {
        self.who_in(&db(), site)
    }

    /// [`Case::who`] with cards of another set, as a replay of a recording of that sim has.
    fn who_in(&self, db: &optcg_cards::CardDb, site: Site) -> Option<&'static str> {
        let ctx = MatchCtx {
            db,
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
            trigger_trash: &self.triggers,
            sim_line: false,
            sim_action: None,
            names_line: false,
            game: self.game.as_ref(),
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
            trigger_trash: &self.triggers,
            sim_line: false,
            sim_action: None,
            names_line: false,
            game: self.game.as_ref(),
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
fn d050_excuses_carrots_ability_with_no_minks_character_and_no_other() {
    let a = ability(1);
    let mut c = buggy_main();
    c.recorded["players"][0]["leader"]["id"] = json!("OP08-021");
    c.recorded["players"][0]["characters"] = json!([card_json(5, "OP02-060", false)]);
    assert_eq!(c.who(Site::RecordedExtra { action: &a }), Some("D050"));
    assert_eq!(c.who(Site::Forbidden { action: &a }), Some("D050"));
    c.recorded["players"][0]["characters"] = json!([card_json(5, "OP01-009", false)]);
    assert_eq!(c.who(Site::RecordedExtra { action: &a }), None, "Carrot OP01-009 is a {{Minks}} Character: the ability does something");
    c.recorded["players"][0]["characters"] = json!([card_json(5, "OP02-060", false)]);
    c.recorded["players"][0]["leader"]["id"] = json!("OP17-039");
    assert_eq!(c.who(Site::RecordedExtra { action: &a }), None, "another leader");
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

/// Zach's main phase with Finger Pistol (EB01-051) in hand and a deck of `deck` cards.
fn finger_pistol(deck: usize) -> Case {
    let mut c = buggy_main();
    let cards = vec![json!({"uid": 5000, "id": "EB01-051"})];
    let rows: Vec<Value> = (0..deck).map(|i| json!({"uid": 6000 + i, "id": "OP02-060"})).collect();
    for t in [&mut c.recorded, &mut c.engine] {
        t["players"][0]["hand"] = json!(cards);
        t["players"][0]["deck"] = json!(rows);
    }
    c
}

/// An Event may be used when its price can't be paid, and nothing happens (CR 8-5-2): the engine lists it,
/// and D025 excuses nothing about it.
#[test]
fn d025_excuses_no_event_listed_with_a_deck_too_short_for_its_price() {
    let a = ability(5000);
    assert_eq!(finger_pistol(1).who(Site::RecordedExtra { action: &a }), None);
    assert_eq!(finger_pistol(0).who(Site::Forbidden { action: &a }), None);
}

#[test]
fn d025_refuses_a_deck_that_can_pay_another_card_or_another_phase() {
    let a = ability(5000);
    assert_eq!(finger_pistol(2).who(Site::RecordedExtra { action: &a }), None, "2 cards pay for 2");
    assert_eq!(finger_pistol(30).who(Site::RecordedExtra { action: &a }), None);
    let mut c = finger_pistol(1);
    for t in [&mut c.recorded, &mut c.engine] {
        t["players"][0]["hand"][0]["id"] = json!("OP02-060");
    }
    assert_eq!(c.who(Site::RecordedExtra { action: &a }), None, "a card with no such price");
    let mut c = finger_pistol(1);
    c.recorded["phase"] = json!("Attack_WaitOnBlocker");
    assert_eq!(c.who(Site::RecordedExtra { action: &a }), None, "only the main phase");
    assert_eq!(finger_pistol(1).who(Site::RecordedExtra { action: &ability(9999) }), None, "no such card");
    assert_eq!(finger_pistol(1).who(Site::NoEffectPick), None, "a pick is not excused");
}

/// Zach's main phase with `id` on his field and `kinds` as his trash (card ids).
fn with_trash(id: &str, kinds: &[&str]) -> Case {
    let mut c = buggy_main();
    let trash: Vec<Value> = kinds.iter().enumerate().map(|(i, k)| json!({"uid": 7000 + i, "id": k})).collect();
    for t in [&mut c.recorded, &mut c.engine] {
        t["players"][0]["characters"] = json!([card_json(5100, id, false)]);
        t["players"][0]["trash"] = json!(trash);
    }
    c
}

/// The look into the trash that is a price (D025, the widening of the second round of wave 4): OP10-092
/// Perona takes 2 {Thriller Bark Pirates} cards, OP13-081 Koala and ST19-004 Hina 1 card of any kind.
/// The recording lists the ability, the engine doesn't, and this entry counts the cards itself.
#[test]
fn d025_excuses_an_ability_listed_with_a_trash_too_short_for_its_look_and_refuses_what_can_pay() {
    let set = set_146();
    let (a, tb) = (ability(5100), "OP14-082");
    let situation = |id: &str, kinds: &[&str]| with_trash(id, kinds).who_in(&set, Site::RecordedExtra { action: &a });
    assert_eq!(situation("OP10-092", &[]), Some("D025"), "an empty trash");
    assert_eq!(situation("OP10-092", &[tb, "OP02-060", "OP02-060"]), Some("D025"), "1 of the kind, 2 cards");
    assert_eq!(situation("OP10-092", &[tb, tb]), None, "2 of the kind pay");
    assert_eq!(situation("OP13-081", &[]), Some("D025"));
    assert_eq!(situation("OP13-081", &["OP02-060"]), None, "1 card of any kind pays");
    assert_eq!(situation("ST19-004", &[]), Some("D025"));
    assert_eq!(situation("ST19-004", &["OP02-060"]), None);
    assert_eq!(situation("OP07-083", &[]), None, "NoCancel: another shape, nothing is excused");
    assert_eq!(situation("OP02-060", &[]), None, "a card with no such price");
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

/// Check 1.9 and review M1: D002 never excuses a missing attack when the attacker was marked this turn: a card of
/// its owner's that lets a Character "also attack active Characters" had its effect running earlier in this turn
/// (Hibari OP11-010's [When Attacking], an Event's [Main]). A marker that lies in the trash or in the hand from
/// before, or an effect of the other player's, changes nothing.
#[test]
fn d002_never_excuses_a_missing_attack_after_a_marking_effect_of_this_turn() {
    let a = json!({"kind": "attack", "card": 460});
    let with_effect = |id: &str, uid: i64, owner_field: &str| {
        let mut c = rush_table(true, false, "OP17-048");
        let turn = c.rec.moves[c.index].state["turn"].clone();
        let before = &mut c.rec.moves[c.index - 1].state;
        before["turn"] = turn;
        before["effect"] = json!({"card": uid, "step": 0, "targets": []});
        before["players"][if owner_field == "mine" { 0 } else { 1 }]["trash"] = json!([card_json(uid, id, false)]);
        c
    };
    assert_eq!(with_effect("EB04-050", 461, "mine").who(Site::RecordedExtra { action: &a }), None, "my Event marked it this turn");
    assert_eq!(with_effect("OP11-010", -61, "theirs").who(Site::RecordedExtra { action: &a }), Some("D002"), "the other player's effect");
    assert_eq!(with_effect("OP02-060", 461, "mine").who(Site::RecordedExtra { action: &a }), Some("D002"), "an ordinary effect");
    let mut c = rush_table(true, false, "OP17-048");
    c.recorded["players"][0]["trash"] = json!([card_json(461, "EB04-050", false)]);
    assert_eq!(c.who(Site::RecordedExtra { action: &a }), Some("D002"), "a marker thrown away turns ago changes nothing");
    let mut c = with_effect("OP11-119", 461, "mine");
    let turn = c.rec.moves[c.index].state["turn"].as_i64().expect("a turn");
    c.rec.moves[c.index - 1].state["turn"] = json!(turn - 1);
    assert_eq!(c.who(Site::RecordedExtra { action: &a }), Some("D002"), "Koby marked a card last turn: it is gone");
    let mut c = rush_table(true, false, "OP17-048");
    c.recorded["players"][0]["hand"] = json!([card_json(461, "OP11-119", false)]);
    assert_eq!(c.who(Site::RecordedExtra { action: &a }), Some("D002"), "a marker in the hand did nothing yet");
    assert_eq!(rush_table(true, false, "OP17-048").who(Site::RecordedExtra { action: &a }), Some("D002"));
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
        card_id: card.to_owned(), action: 0, step: 0, targets: Vec::new() });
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
    c.effect = Some(EngineEffect { card: -90, card_id: "OP06-058".to_owned(), action: 0, step: 0, targets: Vec::new() });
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
    c.effect = Some(EngineEffect { card: 30, card_id: "OP09-056".to_owned(), action: 0, step: 0, targets: Vec::new() });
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
    c.effect = Some(EngineEffect { card: -80, card_id: "OP17-045".to_owned(), action: 0, step: 0, targets: Vec::new() });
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

/// Check 1.14: the pair of a card's own replacement and an ally's (Vista and Kyo, both blue). The first
/// prompt is Vista's (his own comes first, CR 8-1-3-4-2), the second Kyo's; the matchers read any card that
/// has a replacement, so they know the pair too.
#[test]
fn d018_and_d020_know_vista_and_kyo_as_a_pair() {
    let pair = |first: &str, second: &str| {
        let mut c = second_replacement(first, second);
        for t in [&mut c.recorded, &mut c.engine] {
            let chars = t["players"][1]["characters"].as_array_mut().expect("characters");
            for ch in chars.iter_mut() {
                if ch["uid"] == json!(-90) {
                    ch["id"] = json!("OP13-046");
                }
            }
        }
        for k in [7usize, 8] {
            let chars = c.rec.moves[k].state["players"][1]["characters"].as_array_mut().expect("characters");
            for ch in chars.iter_mut() {
                if ch["uid"] == json!(-90) {
                    ch["id"] = json!("OP13-046");
                }
            }
        }
        c
    };
    assert_eq!(pair("pick", "cancel").who(Site::RecordedOnly), Some("D018"), "Vista used, Kyo declined");
    assert_eq!(pair("pick", "pick").who(Site::RecordedOnly), Some("D020"), "both used");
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
    c.effect = Some(EngineEffect { card: -80, card_id: "OP17-045".to_owned(), action: 0, step: 0, targets: Vec::new() });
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
    c.effect = Some(EngineEffect { card: -80, card_id: "OP17-045".to_owned(), action: 0, step: 0, targets: Vec::new() });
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

/// The [Trigger] prompt with the damaged player's Leader `leader` (power `engine` for the engine and
/// `recorded` in the recording), which counts `engine_life` Life cards for the engine and one fewer in
/// the sim, and its `don` given DON!!.
fn trigger_prompt_with_leader(leader: &str, engine_life: usize, engine: i64, recorded: i64, don: u64) -> Case {
    let mut c = trigger_prompt();
    let w = c.recorded["actor"].as_u64().expect("actor") as usize;
    let more = c.engine["players"][w]["life"].as_array().unwrap().len() - engine_life;
    c.engine["players"][w]["life"].as_array_mut().unwrap().drain(..more);
    c.recorded["players"][w]["life"].as_array_mut().unwrap().drain(..more);
    for (t, power) in [(&mut c.engine, engine), (&mut c.recorded, recorded)] {
        t["players"][w]["leader"]["id"] = json!(leader);
        t["players"][w]["leader"]["power"] = json!(power);
        t["players"][w]["leader"]["don"] = json!(don);
    }
    c
}

/// EB04-001 Jewelry Bonney (Leader): "[Opponent's Turn] If you have 1 or less Life cards, this Leader
/// gains +2000 power." At a [Trigger] question the sim has the hit card in the hand, so 2 Life cards
/// for the engine are 1 for the sim and the +2000 is already there (wave 5, check 1.8). Only that much.
#[test]
fn d008_excuses_a_leader_whose_life_condition_turns_on_with_the_hit_card_in_hand() {
    let c = trigger_prompt_with_leader("EB04-001", 2, 5000, 7000, 0);
    assert_eq!(c.who(Site::Table), Some("D008"));
    for recorded in [6000, 8000] {
        let c = trigger_prompt_with_leader("EB04-001", 2, 5000, recorded, 0);
        assert_eq!(c.who(Site::Table), None, "recorded {recorded}: not exactly the passive");
    }
    let c = trigger_prompt_with_leader("EB04-001", 3, 5000, 7000, 0);
    assert_eq!(c.who(Site::Table), None, "3 Life cards are 2 for the sim: the passive needs 1 or less");
    let c = trigger_prompt_with_leader("EB04-001", 1, 7000, 7000, 0);
    assert_eq!(c.who(Site::Table), Some("D008"), "1 and 0: nothing differs but the hit card");
}

/// ST09-001 Yamato (Leader): "[DON!! x1] [Opponent's Turn] If you have 2 or less Life cards, this
/// Leader gains +1000 power." It needs its DON!!, and the count 3 for the engine and 2 for the sim.
#[test]
fn d008_excuses_a_leader_with_a_don_and_a_life_condition_and_nothing_else() {
    let c = trigger_prompt_with_leader("ST09-001", 3, 5000, 6000, 1);
    assert_eq!(c.who(Site::Table), Some("D008"));
    let c = trigger_prompt_with_leader("ST09-001", 3, 5000, 6000, 0);
    assert_eq!(c.who(Site::Table), None, "no DON!! given: the passive isn't on");
    let c = trigger_prompt_with_leader("ST09-001", 4, 5000, 6000, 1);
    assert_eq!(c.who(Site::Table), None, "4 and 3: not yet");
}

/// OP12-100 Sabo (Character): "If you have 3 or less Life cards, this Character gains [Blocker] and
/// +3 cost." 4 for the engine, 3 for the sim: the cost shows +3 in the recording, and only whole.
#[test]
fn d008_excuses_a_cost_that_turns_on_with_the_hit_card_in_hand() {
    let with_sabo = |recorded_cost: i64| {
        let mut c = trigger_prompt();
        let w = c.recorded["actor"].as_u64().unwrap() as usize;
        let more = c.engine["players"][w]["life"].as_array().unwrap().len() - 4;
        c.engine["players"][w]["life"].as_array_mut().unwrap().drain(..more);
        c.recorded["players"][w]["life"].as_array_mut().unwrap().drain(..more);
        for (t, cost) in [(&mut c.engine, 5), (&mut c.recorded, recorded_cost)] {
            let mut sabo = card_json(77, "OP12-100", false);
            sabo["cost"] = json!(cost);
            t["players"][w]["characters"] = json!([sabo]);
        }
        c
    };
    assert_eq!(with_sabo(8).who(Site::Table), Some("D008"));
    assert_eq!(with_sabo(7).who(Site::Table), None, "not exactly +3");
    assert_eq!(with_sabo(5).who(Site::Table), None, "no gain in the recording: the sim's 3 Life should show it");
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
        card_id: last["id"].as_str().unwrap().to_owned(), action: 0, step: 0, targets: Vec::new() });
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

/// Games 813 move 70 and 880 move 157 (1.46b): OP08-094 Imperial Flame's [Trigger] picks 3 cards of
/// the trash, and the sim lists the card itself among them, as it is in its trash already.
#[test]
fn d010_excuses_the_pick_of_the_trigger_card_itself() {
    let mut c = trigger_effect();
    let eff = c.effect.as_ref().unwrap().card;
    let listed = c.recorded["players"][if eff > 0 { 0 } else { 1 }]["trash"].as_array().unwrap().iter().find(|t| t["uid"] == eff).cloned().unwrap();
    c.recorded["shown"] = json!([listed]);
    let pick = |uid: i32| json!({"kind": "click", "card": uid});
    assert_eq!(c.who(Site::RecordedExtra { action: &pick(eff) }), Some("D010"));
    assert_eq!(c.who(Site::RecordedExtra { action: &pick(eff + 10) }), None, "another card");
    let mut other = c.clone();
    other.recorded["phase"] = json!("PlayerTurn_Action");
    assert_eq!(other.who(Site::RecordedExtra { action: &pick(eff) }), None, "no [Trigger] is being used");
    let mut other = c.clone();
    other.effect = None;
    assert_eq!(other.who(Site::RecordedExtra { action: &pick(eff) }), None, "the engine has no effect running");
    let mut other = c.clone();
    other.recorded["players"][if eff > 0 { 0 } else { 1 }]["trash"] = json!([]);
    assert_eq!(other.who(Site::RecordedExtra { action: &pick(eff) }), None, "the recorded trash doesn't hold it");
    let mut other = c.clone();
    other.recorded["shown"] = json!([]);
    assert_eq!(other.who(Site::RecordedExtra { action: &pick(eff) }), None, "the recorded list doesn't hold it");
    let button = json!({"kind": "button", "button": "Cancel", "choice": -1});
    assert_eq!(c.who(Site::RecordedExtra { action: &button }), None, "only a pick");
}

/// The same decisions: the list of trash cards the effect chooses from has the card too, where the
/// recorded trash has it, and nothing else of the list may differ.
#[test]
fn d010_excuses_the_trigger_card_in_the_list_it_chooses_from() {
    let mut c = trigger_effect();
    let eff = c.effect.as_ref().unwrap().card;
    let owner = if eff > 0 { 0 } else { 1 };
    let card = c.recorded["players"][owner]["trash"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["uid"] == eff)
        .cloned()
        .expect("the card in the recorded trash");
    c.recorded["shown"] = json!([card]);
    c.engine["shown"] = json!([]);
    assert_eq!(c.who(Site::Table), Some("D010"));
    let mut other = c.clone();
    other.engine["shown"] = c.recorded["players"][owner]["trash"].clone();
    assert_eq!(other.who(Site::Table), None, "the engine lists something the recording doesn't");
    let mut other = c;
    other.recorded["shown"][0]["power"] = json!(9000);
    assert_eq!(other.who(Site::Table), None, "the listed card differs");
}

/// Game 925 move 165 (1.46b): OP15-097's [Trigger] ("If you have 10 or more cards in your trash") with
/// 9 cards besides itself. The sim has the card in the trash already and goes on; the engine has it
/// in no area, so the effect ends. `trash` cards are in the recorded trash, the card last.
fn trigger_needing_ten(trash: usize) -> Case {
    let mut c = trigger_effect();
    let eff = c.effect.take().expect("an effect").card;
    let owner = if eff > 0 { 0 } else { 1 };
    c.recorded["effect"]["step"] = json!(1);
    let mut cards = c.recorded["players"][owner]["trash"].as_array().unwrap().clone();
    let mut card = cards.pop().expect("the trigger card is last");
    assert_eq!(card["uid"], eff);
    card["id"] = json!("OP15-097");
    let filler = cards.first().cloned().unwrap_or_else(|| card.clone());
    cards.clear();
    cards.extend(std::iter::repeat_n(filler, trash - 1));
    cards.push(card);
    c.recorded["players"][owner]["trash"] = json!(cards);
    c.engine["players"] = c.recorded["players"].clone();
    c
}

#[test]
fn d010_excuses_a_trigger_that_counts_its_own_card_in_the_trash_and_stops_the_replay() {
    let c = trigger_needing_ten(10);
    assert_eq!(c.who(Site::WholeDecision), Some("D010"));
    assert!(shared().stops_game("D010"));
    assert_eq!(trigger_needing_ten(11).who(Site::WholeDecision), None, "10 without it: the effect runs in both");
    assert_eq!(trigger_needing_ten(9).who(Site::WholeDecision), None, "9 with it: it can't run in the sim either");
    let mut other = trigger_needing_ten(10);
    other.effect = Some(EngineEffect { card: 12345, card_id: "OP17-045".to_owned(), action: 0, step: 0, targets: Vec::new() });
    assert_eq!(other.who(Site::WholeDecision), None, "the engine still runs an effect");
    let mut other = trigger_needing_ten(10);
    other.recorded["effect"]["step"] = json!(0);
    assert_eq!(other.who(Site::WholeDecision), None, "the first step asks no count");
    let mut other = trigger_needing_ten(10);
    other.recorded["phase"] = json!("PlayerTurn_Action");
    assert_eq!(other.who(Site::WholeDecision), None, "not a [Trigger] decision");
}

/// The count is excused only when the engine's table is the recorded one once the card is trashed:
/// a mistake elsewhere in the engine's players is not the sim counting the card.
#[test]
fn d010_refuses_the_count_when_the_players_differ_in_anything_else() {
    let owner = {
        let c = trigger_needing_ten(10);
        usize::from(c.recorded["effect"]["card"].as_i64().unwrap() < 0)
    };
    let mut other = trigger_needing_ten(10);
    other.engine["players"][owner]["trash"] = json!([]);
    assert_eq!(other.who(Site::WholeDecision), None, "the engine's trash is empty");
    let mut other = trigger_needing_ten(10);
    other.engine["players"][owner]["hand"] = json!([]);
    assert_eq!(other.who(Site::WholeDecision), None, "the engine's hand is empty");
    let mut other = trigger_needing_ten(10);
    other.engine["players"][1 - owner]["life"] = json!([]);
    assert_eq!(other.who(Site::WholeDecision), None, "the other player lost all Life in the engine");
    let mut other = trigger_needing_ten(10);
    other.engine["turn"] = json!(99);
    assert_eq!(other.who(Site::WholeDecision), None, "another turn");
}

// D026 ---------------------------------------------------------------------------------------

/// Game 954 move 131 (1.46b): OP13-053 Teach attacked, trashed himself for his own [When Attacking]
/// effect, and the sim's battle goes on with him in the trash, as the table's attacker. The engine
/// has ended the battle.
fn teach_trashed_himself() -> Case {
    let mut c = Case::new(1000005, 11);
    let teach = json!({"uid": 420, "id": "OP13-053", "power": 5000, "cost": 4, "rested": true, "face_up": true, "don": 0, "sick": false, "silenced": false});
    c.recorded["attacker"] = json!(420);
    c.recorded["players"][0]["trash"].as_array_mut().unwrap().push(teach.clone());
    c.recorded["players"][0]["characters"] = json!([]);
    c.engine["players"] = c.recorded["players"].clone();
    c.engine["attacker"] = json!(null);
    c
}

#[test]
fn d026_excuses_a_battle_that_goes_on_with_its_attacker_in_the_trash_and_stops_the_replay() {
    assert_eq!(teach_trashed_himself().who(Site::WholeDecision), Some("D026"));
    assert!(shared().stops_game("D026"));
}

#[test]
fn d026_refuses_every_other_way_an_attacker_is_gone() {
    let mut c = teach_trashed_himself();
    c.engine["attacker"] = json!(420);
    assert_eq!(c.who(Site::WholeDecision), None, "the engine has the battle on too");
    let mut c = teach_trashed_himself();
    c.recorded["players"][0]["trash"].as_array_mut().unwrap().last_mut().unwrap()["id"] = json!("OP17-045");
    assert_eq!(c.who(Site::WholeDecision), None, "a card whose [When Attacking] trashes nothing");
    let mut c = teach_trashed_himself();
    let teach = c.recorded["players"][0]["trash"].as_array_mut().unwrap().pop().unwrap();
    c.recorded["players"][0]["hand"].as_array_mut().unwrap().push(teach);
    assert_eq!(c.who(Site::WholeDecision), None, "bounced to the hand");
    let mut c = teach_trashed_himself();
    c.recorded["attacker"] = json!(null);
    assert_eq!(c.who(Site::WholeDecision), None, "no battle");
    assert_eq!(teach_trashed_himself().who(Site::Table), None, "only a whole decision");
}

/// Tables that are almost the case: each is Teach's case with one thing changed, and the entry says
/// nothing of it.
#[test]
fn d026_refuses_a_table_that_is_almost_the_case() {
    let teach = teach_trashed_himself().recorded["players"][0]["trash"].as_array().unwrap().last().unwrap().clone();
    let mut c = teach_trashed_himself();
    c.engine["players"][0]["trash"].as_array_mut().unwrap().pop();
    c.engine["players"][0]["characters"] = json!([teach.clone()]);
    assert_eq!(c.who(Site::WholeDecision), None, "the engine still has him on the field");
    let mut c = teach_trashed_himself();
    c.engine["players"][0]["trash"].as_array_mut().unwrap().pop();
    c.engine["players"][0]["hand"].as_array_mut().unwrap().push(teach);
    assert_eq!(c.who(Site::WholeDecision), None, "the engine has him in the hand");
    let mut c = teach_trashed_himself();
    c.engine["players"][1]["life"] = json!([]);
    c.engine["players"][1]["hand"] = json!([]);
    assert_eq!(c.who(Site::WholeDecision), None, "the other player lost all Life and the hand in the engine");
    let mut c = teach_trashed_himself();
    c.engine["turn"] = json!(99);
    assert_eq!(c.who(Site::WholeDecision), None, "another turn");
}

/// Of the cards whose [When Attacking] trashes a card, only OP13-053 is the case, whoever the
/// trashed attacker is in the recorded table.
#[test]
fn d026_takes_no_card_but_teach() {
    let mut taken = Vec::new();
    for i in 0..db_ref().len() {
        let d = db_ref().def(optcg_cards::CardIdx(i as u16));
        let mut c = teach_trashed_himself();
        for t in [&mut c.recorded, &mut c.engine] {
            t["players"][0]["trash"].as_array_mut().unwrap().last_mut().unwrap()["id"] = json!(d.id);
        }
        if c.who(Site::WholeDecision) == Some("D026") {
            taken.push(d.id.clone());
        }
    }
    assert_eq!(taken, ["OP13-053"]);
}

/// Game 66 move 137: Gravity Blade's [Trigger] puts Linlin at the bottom of the deck, and Kyo's
/// replacement asks first. The [Trigger] is still being used, so its card is still in no area.
#[test]
fn d010_excuses_the_trigger_card_while_a_replacement_interrupts_its_effect() {
    let mut c = trigger_effect();
    c.trigger = c.effect.take();
    c.effect = Some(EngineEffect { card: 60, card_id: "OP17-045".to_owned(), action: 0, step: 0, targets: Vec::new() });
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

/// Game 1000005 move 11 with a trash the way the sim has it after an OP09-096-like [Trigger] used by
/// seat 0: the card (`T`) is the engine's last, the sim's before the cards its effect trashed.
const T: i64 = 470;

fn trash_of(uids: &[i64]) -> Value {
    Value::Array(uids.iter().map(|&u| card_json(u, "OP02-060", false)).collect())
}

fn trigger_trash_case(engine: &[i64], recorded: &[i64], with: &[i64]) -> Case {
    let mut c = Case::new(1000005, 11);
    c.engine["players"][0]["trash"] = trash_of(engine);
    c.recorded["players"][0]["trash"] = trash_of(recorded);
    c.triggers = vec![TriggerTrash { card: T as i32, with: with.iter().map(|&u| u as i32).collect(), done: true, left: false }];
    c
}

#[test]
fn d010_puts_a_used_trigger_card_before_the_cards_its_effect_trashed() {
    let c = trigger_trash_case(&[1, 2, 3, 4, T, 5], &[1, T, 2, 3, 4, 5], &[2, 3, 4]);
    let site = Site::LeftOut(LeftOut::TriggerTrashOrder);
    assert_eq!(c.who(site), Some("D010"));
    assert_eq!(c.adjusted(LeftOut::TriggerTrashOrder)["players"][0]["trash"], c.recorded["players"][0]["trash"]);
}

#[test]
fn d010_puts_the_card_in_a_list_of_trash_cards_to_choose_from_the_same_way() {
    let mut c = trigger_trash_case(&[1, 2, 3, 4, T, 5], &[1, T, 2, 3, 4, 5], &[2, 3, 4]);
    c.engine["shown"] = trash_of(&[3, 4, T, 5]);
    c.recorded["shown"] = trash_of(&[T, 3, 4, 5]);
    assert_eq!(c.adjusted(LeftOut::TriggerTrashOrder)["shown"], c.recorded["shown"]);
    c.recorded["shown"] = trash_of(&[3, T, 4, 5]);
    assert_ne!(c.adjusted(LeftOut::TriggerTrashOrder)["shown"], c.recorded["shown"], "one place off");
}

#[test]
fn d010_goes_before_the_first_of_those_cards_still_there_and_leaves_the_rest_alone() {
    // One of the effect's cards left the trash since: the card goes before the first one still there.
    let c = trigger_trash_case(&[1, 3, 4, T, 5], &[1, T, 3, 4, 5], &[2, 3, 4]);
    assert_eq!(c.adjusted(LeftOut::TriggerTrashOrder)["players"][0]["trash"], c.recorded["players"][0]["trash"]);
    // All of them left: where it is stays.
    let c = trigger_trash_case(&[1, T, 5], &[1, T, 5], &[2, 3, 4]);
    assert_eq!(c.who(Site::LeftOut(LeftOut::TriggerTrashOrder)), None, "nothing to move");
    // The card goes after what an earlier card of the effect's trashed again later.
    let c = trigger_trash_case(&[1, T, 2], &[1, T, 2], &[2]);
    assert_eq!(c.who(Site::LeftOut(LeftOut::TriggerTrashOrder)), None, "a card trashed after the card");
}

/// Any other order still differs from the recording after the card is placed, so the table check
/// fails: the sim's order is exactly the card before the cards its effect trashed.
#[test]
fn d010_refuses_every_other_order_of_the_trash() {
    let placed = |c: &Case| c.adjusted(LeftOut::TriggerTrashOrder)["players"][0]["trash"].clone();
    let engine = [1, 2, 3, 4, T, 5];
    for recorded in [
        [1, 2, T, 3, 4, 5],    // one place off
        [1, 2, 3, 4, T, 5],    // where the engine has it
        [T, 1, 2, 3, 4, 5],    // first
        [1, T, 3, 2, 4, 5],    // the effect's cards in another order
        [1, T, 2, 3, 5, 4],    // another card moved
    ] {
        let c = trigger_trash_case(&engine, &recorded, &[2, 3, 4]);
        assert_ne!(placed(&c), c.recorded["players"][0]["trash"], "{recorded:?}");
    }
    let c = trigger_trash_case(&engine, &[1, T, 2, 3, 4, 5], &[]);
    assert_eq!(c.who(Site::LeftOut(LeftOut::TriggerTrashOrder)), None, "the effect trashed nothing");
    let mut c = trigger_trash_case(&engine, &[1, T, 2, 3, 4, 5], &[2, 3, 4]);
    c.triggers[0].done = false;
    assert_eq!(c.who(Site::LeftOut(LeftOut::TriggerTrashOrder)), None, "still being used");
}

/// Games 808 move 139 and 992 move 296: the card is in the sim's trash while its effect asks, so a
/// card that counts the trash (OP09-086, +1000 for every 4 cards) is 1000 higher there.
fn burgess_at_a_trigger(trash: usize, engine_power: i64, recorded_power: i64) -> Case {
    let mut c = trigger_effect();
    let owner = 0;
    let burgess = card_json(77, "OP09-086", false);
    for (t, power) in [(&mut c.engine, engine_power), (&mut c.recorded, recorded_power)] {
        let mut b = burgess.clone();
        b["power"] = json!(power);
        t["players"][owner]["characters"] = json!([b]);
        t["players"][owner]["leader"]["id"] = json!("OP09-081");
    }
    let others: Vec<i64> = (1..=trash as i64).collect();
    c.engine["players"][owner]["trash"] = trash_of(&others);
    let mut with_trigger = others;
    with_trigger.push(c.effect.as_ref().unwrap().card.into());
    c.recorded["players"][owner]["trash"] = Value::Array(
        with_trigger.iter().map(|&u| card_json(u, if u == i64::from(c.effect.as_ref().unwrap().card) { &c.effect.as_ref().unwrap().card_id } else { "OP02-060" }, false)).collect(),
    );
    c
}

#[test]
fn d010_counts_the_trigger_card_in_the_trash_for_a_card_that_counts_the_trash() {
    assert_eq!(burgess_at_a_trigger(11, 7000, 8000).who(Site::Table), Some("D010"), "11 cards: 12 is another 4");
}

/// Burgess at a [Trigger] with seat 0's Leader `leader`, and negated or not.
fn burgess_under(leader: &str, negated: bool) -> Case {
    let mut c = burgess_at_a_trigger(11, 7000, 8000);
    for t in [&mut c.engine, &mut c.recorded] {
        t["players"][0]["leader"]["id"] = json!(leader);
        t["players"][0]["characters"][0]["silenced"] = json!(negated);
    }
    c
}

#[test]
fn d010_counts_the_trash_for_a_burgess_whose_ability_is_in_force() {
    assert_eq!(burgess_under("OP09-081", false).who(Site::Table), Some("D010"), "a {{Blackbeard Pirates}} Leader, not negated");
}

#[test]
fn d010_refuses_the_extra_power_of_a_negated_burgess() {
    assert_eq!(burgess_under("OP09-081", true).who(Site::Table), None);
}

#[test]
fn d010_refuses_the_extra_power_of_a_burgess_under_a_leader_without_the_type() {
    assert_eq!(burgess_under("OP09-042", false).who(Site::Table), None, "Buggy has no {{Blackbeard Pirates}} type");
}

#[test]
fn d010_refuses_a_power_that_differs_by_anything_else() {
    assert_eq!(burgess_at_a_trigger(11, 7000, 9000).who(Site::Table), None, "2000 more");
    assert_eq!(burgess_at_a_trigger(10, 7000, 8000).who(Site::Table), None, "10 to 11 cards adds nothing");
    assert_eq!(burgess_at_a_trigger(11, 7000, 6000).who(Site::Table), None, "less");
}

fn set_146() -> std::sync::Arc<optcg_cards::CardDb> {
    optcg_cards::testing::set_db("1.46b")
}

/// OP14-086 Zala ("If you have 7 or more cards in your trash, this Character gains +1000 power, and
/// all of your Characters with a type including "Baroque Works" gain +2 cost") and a second
/// Character `other` of the same owner, at a [Trigger]: the engine has `trash` cards in the trash,
/// the sim one more. The tables hold what each of them counts.
fn zala_at_a_trigger(trash: usize, engine: (i64, i64), recorded: (i64, i64), other: &str) -> Case {
    let mut c = trigger_effect();
    let owner = 0;
    let with = |t: &mut Value, (power, cost): (i64, i64)| {
        let mut zala = card_json(77, "OP14-086", false);
        zala["power"] = json!(power);
        zala["cost"] = json!(cost);
        let mut o = card_json(78, other, false);
        o["cost"] = json!(if other == "OP14-086" { cost } else { 2 + (cost - 5).max(0) });
        t["players"][owner]["characters"] = json!([zala, o]);
    };
    with(&mut c.engine, engine);
    with(&mut c.recorded, recorded);
    let others: Vec<i64> = (1..=trash as i64).collect();
    c.engine["players"][owner]["trash"] = trash_of(&others);
    let card = c.effect.as_ref().unwrap();
    let mut recorded_trash: Vec<Value> = others.iter().map(|&u| card_json(u, "OP02-060", false)).collect();
    recorded_trash.push(card_json(i64::from(card.card), &card.card_id, false));
    c.recorded["players"][owner]["trash"] = Value::Array(recorded_trash);
    c
}

/// A passive that needs N cards in the trash turns on in the sim one card early, while a [Trigger]
/// effect runs: the card is in its trash already. Zala at 6 cards for the engine is 7 for the sim, so
/// she has +1000 power and her Baroque Works Characters +2 cost there (check 1.12).
#[test]
fn d010_counts_the_trigger_card_for_a_passive_that_turns_on_with_it() {
    let c = zala_at_a_trigger(6, (6000, 5), (7000, 7), "ST38-009");
    assert_eq!(c.who_in(&set_146(), Site::Table), Some("D010"));
}

#[test]
fn d010_refuses_a_trash_passive_that_does_not_turn_on_with_the_card() {
    assert_eq!(zala_at_a_trigger(5, (6000, 5), (7000, 7), "ST38-009").who_in(&set_146(), Site::Table), None, "5 and the card are 6: not yet");
    assert_eq!(zala_at_a_trigger(6, (6000, 5), (8000, 7), "ST38-009").who_in(&set_146(), Site::Table), None, "2000 more");
    assert_eq!(zala_at_a_trigger(6, (6000, 5), (7000, 8), "ST38-009").who_in(&set_146(), Site::Table), None, "3 more cost");
    assert_eq!(zala_at_a_trigger(6, (6000, 5), (7000, 6), "ST38-009").who_in(&set_146(), Site::Table), None, "1 more cost");
    assert_eq!(zala_at_a_trigger(6, (6000, 5), (6000, 7), "ST38-009").who_in(&set_146(), Site::Table), None, "the power is missing");
    let mut negated = zala_at_a_trigger(6, (6000, 5), (7000, 7), "ST38-009");
    for t in [&mut negated.engine, &mut negated.recorded] {
        t["players"][0]["characters"][0]["silenced"] = json!(true);
    }
    assert_eq!(negated.who_in(&set_146(), Site::Table), None, "a negated Zala has none of it");
    assert_eq!(
        zala_at_a_trigger(6, (6000, 5), (7000, 7), "OP01-004").who_in(&set_146(), Site::Table),
        None,
        "a Character that isn't Baroque Works gets no cost: the table with 2 more for it is not the recording's"
    );
}

/// A Kouzuki Momonosuke (OP06-107) of the player whose turn it isn't, in the engine's table with
/// `engine_cost` and in the recording's with `recorded_cost`. In the owner's turn before, the game
/// shows `used` (card ids) taking effect for the owner, or for the other player when `by_other`.
fn momonosuke_case(engine_cost: i64, recorded_cost: i64, used: &[&str], by_other: bool) -> Case {
    let mut c = Case::new(1000005, 11);
    let turn_player = c.recorded["turn_player"].as_u64().expect("a turn player") as usize;
    let owner = 1 - turn_player;
    for (t, cost) in [(&mut c.engine, engine_cost), (&mut c.recorded, recorded_cost)] {
        let mut m = card_json(91, "OP06-107", false);
        m["cost"] = json!(cost);
        t["players"][owner]["characters"] = json!([m]);
    }
    let turn = c.recorded["turn"].as_i64().expect("a turn");
    for (k, id) in used.iter().enumerate() {
        let at = c.index - 1 - k;
        let seat = if by_other { turn_player } else { owner };
        let uid: i64 = if seat == 0 { 900 + k as i64 } else { -(900 + k as i64) };
        let state = &mut c.rec.moves[at].state;
        state["turn"] = json!(turn - 1);
        state["turn_player"] = json!(owner);
        state["players"][seat]["trash"] = json!([card_json(uid, id, false)]);
        state["effect"]["card"] = json!(uid);
    }
    c
}

/// OP16-087 Shinobu's "+20 cost during this turn" on a [Kouzuki Momonosuke] that already has a gift
/// until the end of the opponent's next turn (OP08-088 Duval's +1): the sim drops both at the end of
/// the turn, the engine only the first (D045). The Momonosuke of 5 with +1 is 6 for the engine and 5
/// for the sim. Only the gift the owner gave in that turn is what the sim lost.
#[test]
fn d045_excuses_the_gift_the_sim_dropped_with_shinobus_cost() {
    let site = || Site::Table;
    assert_eq!(momonosuke_case(6, 5, &["OP16-087", "OP08-088"], false).who_in(&set_146(), site()), Some("D045"));
    assert_eq!(momonosuke_case(7, 5, &["OP16-087", "OP08-088", "OP10-093"], false).who_in(&set_146(), site()), None, "+1 and +3 are not 2");
    assert_eq!(momonosuke_case(9, 5, &["OP16-087", "OP08-088", "OP10-093"], false).who_in(&set_146(), site()), Some("D045"), "+1 and +3 are 4, 9 is 5 and 4");
}

/// Shinobu's question answered with Cancel: her +20 never came, so the sim had nothing to drop, and
/// a gift whose question was cancelled never came either.
#[test]
fn d045_refuses_an_ability_that_was_asked_for_and_cancelled() {
    for (cancelled, ids) in [(0usize, ["OP16-087", "OP08-088"]), (1, ["OP16-087", "OP08-088"])] {
        let mut c = momonosuke_case(6, 5, &ids, false);
        let at = c.index - 1 - cancelled;
        c.rec.moves[at].actions = vec![json!({"kind": "button", "button": "Cancel", "choice": -1})];
        c.rec.moves[at].chosen = 0;
        assert_eq!(c.who_in(&set_146(), Site::Table), None, "the question of move {at} was cancelled");
    }
}

#[test]
fn d045_refuses_every_other_cost_difference() {
    let site = || Site::Table;
    let both = ["OP16-087", "OP08-088"];
    assert_eq!(momonosuke_case(6, 5, &["OP08-088"], false).who_in(&set_146(), site()), None, "no Shinobu in the game");
    assert_eq!(momonosuke_case(6, 5, &["OP16-087"], false).who_in(&set_146(), site()), None, "no gift given");
    assert_eq!(momonosuke_case(6, 5, &both, true).who_in(&set_146(), site()), None, "the other player's cards");
    assert_eq!(momonosuke_case(5, 6, &both, false).who_in(&set_146(), site()), None, "the engine lower: not a dropped gift");
    // The likeliest engine fault: Shinobu's 20 not ending with the turn, or any cost the gifts don't make.
    assert_eq!(momonosuke_case(25, 5, &both, false).who_in(&set_146(), site()), None, "20 more is not +1");
    assert_eq!(momonosuke_case(99, 1, &both, false).who_in(&set_146(), site()), None, "98 more");
    assert_eq!(momonosuke_case(7, 5, &both, false).who_in(&set_146(), site()), None, "2 more is not +1");
    let mut other = momonosuke_case(6, 5, &both, false);
    for t in [&mut other.engine, &mut other.recorded] {
        t["players"].as_array_mut().expect("players").iter_mut().for_each(|p| {
            if let Some(cs) = p["characters"].as_array_mut() {
                cs.iter_mut().for_each(|c| c["id"] = json!("OP01-004"));
            }
        });
    }
    assert_eq!(other.who_in(&set_146(), site()), None, "a card of another name");
    let mut turn = momonosuke_case(6, 5, &both, false);
    turn.recorded["turn"] = json!(99);
    assert_eq!(turn.who_in(&set_146(), site()), None, "another turn in the tables");
    let mut also = momonosuke_case(6, 5, &both, false);
    also.recorded["players"][0]["don_active"] = json!(11);
    assert_eq!(also.who_in(&set_146(), site()), None, "a second difference");
    let mut long_ago = momonosuke_case(6, 5, &both, false);
    for m in long_ago.rec.moves.iter_mut() {
        m.state["turn"] = json!(1);
    }
    long_ago.recorded["turn"] = json!(9);
    long_ago.engine["turn"] = json!(9);
    assert_eq!(long_ago.who_in(&set_146(), site()), None, "not in the owner's turn before this one");
}

/// D010 follows a used [Trigger] card only until it leaves the trash. Zoro's price (3 cards from the
/// trash to the deck) can take it out, and Kuzan's can bring it back: it is then last for the sim
/// and for the engine, so equal tables stay equal and a wrong order is a failure.
#[test]
fn d010_says_nothing_of_a_trigger_card_that_left_the_trash() {
    let site = || Site::LeftOut(LeftOut::TriggerTrashOrder);
    let mut equal = trigger_trash_case(&[1, 2, 3, 5, T], &[1, 2, 3, 5, T], &[2, 3]);
    equal.triggers[0].left = true;
    assert_eq!(equal.adjusted(LeftOut::TriggerTrashOrder), equal.engine, "two equal tables stay equal");
    assert_eq!(equal.who(site()), None);
    let mut wrong = trigger_trash_case(&[1, 2, 3, 5, T], &[1, T, 2, 3, 5], &[2, 3]);
    assert_eq!(wrong.who(Site::LeftOut(LeftOut::TriggerTrashOrder)), Some("D010"), "before it left");
    wrong.triggers[0].left = true;
    assert_eq!(wrong.who(site()), None, "after it left, a wrong order isn't excused");
    assert_ne!(wrong.adjusted(LeftOut::TriggerTrashOrder), wrong.recorded);
}

fn moved(uid: Uid, from: ZoneKind, to: ZoneKind) -> Event {
    Event::Moved { uid, from, to, visible_to: [true, true] }
}

#[test]
fn d010_notes_when_the_trigger_card_leaves_the_trash_and_only_then() {
    let mut list = Vec::new();
    // The effect trashes cards 2 and 3, then the card itself (470) is trashed.
    note_trigger_trash(&mut list, Some(470), &[moved(2, ZoneKind::Deck, ZoneKind::Trash), moved(3, ZoneKind::Hand, ZoneKind::Trash)]);
    assert_eq!(list.len(), 1);
    assert!(!list[0].done && !list[0].left);
    note_trigger_trash(&mut list, None, &[moved(470, ZoneKind::Life, ZoneKind::Trash)]);
    assert!((list[0].done, list[0].left) == (true, false));
    assert_eq!(list[0].with, [2, 3]);
    // Another card leaving the trash, and the card moving between other areas: nothing.
    note_trigger_trash(&mut list, None, &[moved(2, ZoneKind::Trash, ZoneKind::Deck), moved(470, ZoneKind::Hand, ZoneKind::Deck)]);
    assert!(!list[0].left);
    // The card leaves the trash, and comes back: it stays left.
    note_trigger_trash(&mut list, None, &[moved(470, ZoneKind::Trash, ZoneKind::Deck), moved(470, ZoneKind::Deck, ZoneKind::Trash)]);
    assert!(list[0].left);
    assert_eq!(list[0].with, [2, 3], "what came later isn't added");
}

/// A [Trigger] card that plays itself (OP15-103 Genbo: trash this card, draw, play this card) never
/// goes to the trash for the engine: the entry that waits for it would stay open and take every
/// card trashed later as one of the effect's own (game 10 of the mixed sample, decision 117: Genbo
/// was K.O.'d in battle later and the engine put it before cards it had nothing to do with).
#[test]
fn d010_closes_the_entry_of_a_trigger_card_that_plays_itself() {
    let mut list = Vec::new();
    note_trigger_trash(&mut list, Some(310), &[moved(5, ZoneKind::Deck, ZoneKind::Hand)]);
    note_trigger_trash(&mut list, None, &[Event::Played { uid: 310, from: ZoneKind::Life }]);
    assert!((list[0].done, list[0].left) == (true, true), "it left the trash at once: {:?}", list[0]);
    // What is trashed later is no part of its effect, and the card's own trashing later changes nothing.
    note_trigger_trash(&mut list, None, &[moved(140, ZoneKind::Hand, ZoneKind::Trash), moved(310, ZoneKind::Characters, ZoneKind::Trash)]);
    assert!(list[0].with.is_empty(), "{:?}", list[0]);
    let placed = optcg_conform::differences::with_trigger_cards_placed(&json!({"players": [{"trash": []}, {"trash": []}]}), &list);
    assert_eq!(placed["players"][1]["trash"], json!([]), "nothing to place");
}

/// M4: a [Trigger] card that goes to the hand or the deck (ST09-009's "add this card to your hand")
/// never goes to the trash for the engine either: the record closes when it moves there, and the
/// cards trashed later are not taken for its effect's (trash 5, 140, 310 must stay as it is).
#[test]
fn d010_closes_the_entry_of_a_trigger_card_that_goes_to_the_hand_or_the_deck() {
    for to in [ZoneKind::Hand, ZoneKind::Deck] {
        let mut list = Vec::new();
        note_trigger_trash(&mut list, Some(310), &[moved(5, ZoneKind::Deck, ZoneKind::Trash)]);
        note_trigger_trash(&mut list, None, &[moved(310, ZoneKind::Life, to)]);
        assert!((list[0].done, list[0].left) == (true, true), "{to:?}: {:?}", list[0]);
        note_trigger_trash(&mut list, None, &[moved(140, ZoneKind::Hand, ZoneKind::Trash), moved(310, ZoneKind::Characters, ZoneKind::Trash)]);
        assert_eq!(list[0].with, [5], "{to:?}: what was trashed later is no part of its effect");
        let table = json!({"players": [{"trash": []}, {"trash": [{"uid": -5}, {"uid": -140}, {"uid": -310}]}]});
        assert_eq!(optcg_conform::differences::with_trigger_cards_placed(&table, &list), table, "{to:?}: nothing is moved");
    }
}

#[test]
fn d016_also_skips_crocodile_and_mihawks_prompt_with_no_card_to_trash() {
    let mut c = kyo_cant_pay(&["cancel"]);
    c.recorded["players"][1]["characters"][0]["id"] = json!("ST25-003");
    c.recorded["players"][1]["hand"] = json!([]);
    assert_eq!(c.who(Site::RecordedOnly), Some("D016"));
    let mut one = c.clone();
    one.recorded["players"][1]["hand"] = optcg_simfmt::normalize(&one.rec.moves[6].state, one.rec.version)["players"][1]["hand"]
        .as_array()
        .unwrap()[..1]
        .to_vec()
        .into();
    assert_eq!(one.who(Site::RecordedOnly), None, "1 card pays for it");
}

/// Wave 6, check 1.7: Vista's prompt with an empty hand ends in Cancel only; with a card in the hand (whatever
/// it is) the engine asks it too, so the prompt isn't skipped.
#[test]
fn d016_also_skips_vistas_prompt_with_an_empty_hand_and_no_other() {
    let mut c = kyo_cant_pay(&["cancel"]);
    c.recorded["players"][1]["characters"][0]["id"] = json!("OP13-046");
    c.recorded["players"][1]["hand"] = json!([]);
    assert_eq!(c.who(Site::RecordedOnly), Some("D016"));
    let mut one = c.clone();
    one.recorded["players"][1]["hand"] = optcg_simfmt::normalize(&one.rec.moves[6].state, one.rec.version)["players"][1]["hand"]
        .as_array()
        .unwrap()[..1]
        .to_vec()
        .into();
    assert_eq!(one.who(Site::RecordedOnly), None, "one card, whatever it is, is asked by both");
}

/// Review I2: the sim's save queue holds a card only for an ally's replacement, so the prompt of a card's OWN
/// replacement lists no waiting Character (`effect.targets` is empty, as the bridge writes it). Vista with no card
/// in hand, and every other own replacement with a hand price, are excused all the same.
fn own_prompt(id: &str, hand: usize) -> Case {
    let mut c = kyo_cant_pay_for(&["cancel"], &[]);
    c.recorded["players"][1]["characters"][0]["id"] = json!(id);
    let cards = c.recorded["players"][1]["hand"].as_array().unwrap().clone();
    c.recorded["players"][1]["hand"] = Value::Array(cards.into_iter().cycle().take(hand).collect());
    c
}

#[test]
fn d016_skips_the_prompt_of_an_own_replacement_with_a_hand_price_as_the_bridge_records_it() {
    for id in ["OP13-046", "OP12-053", "EB01-008", "OP15-003", "OP17-043"] {
        let need = if id == "OP17-043" { 1 } else { 0 };
        assert_eq!(own_prompt(id, need).who(Site::RecordedOnly), Some("D016"), "{id} can't pay");
    }
    assert_eq!(own_prompt("OP13-046", 1).who(Site::RecordedOnly), None, "Vista with 1 card is asked by both");
    assert_eq!(own_prompt("OP12-053", 1).who(Site::RecordedOnly), None, "Borsalino with 1 card");
    assert_eq!(own_prompt("OP17-043", 2).who(Site::RecordedOnly), None, "Ganzui trashes 2: he can");
    assert_eq!(own_prompt("EB04-030", 0).who(Site::RecordedOnly), None, "Kaido's price isn't cards");
    assert_eq!(own_prompt("OP02-060", 0).who(Site::RecordedOnly), None, "a card with no replacement");
    let mut c = own_prompt("OP13-046", 0);
    c.rec.moves[8].chosen = 1;
    assert_eq!(c.who(Site::RecordedOnly), None, "the owner picks a card: not a Cancel");
}

/// The line that reads a battle's remover: with no effect running before the prompt the remover is the turn
/// player. Vista is K.O.'d in P0's turn (P1 owns her): excused; in P1's own turn the owner isn't asked by an
/// opponent, so it is not.
#[test]
fn d016_reads_the_remover_of_a_battle_from_the_turn_player() {
    let battle = |turn_player: u64| {
        let mut c = own_prompt("OP13-046", 0);
        c.rec.moves[7].state["effect"] = Value::Null;
        c.rec.moves[7].state["turn_player"] = json!(turn_player);
        c
    };
    assert_eq!(battle(0).who(Site::RecordedOnly), Some("D016"), "the opponent attacks");
    assert_eq!(battle(1).who(Site::RecordedOnly), None, "the owner's own turn");
}

// D024 ---------------------------------------------------------------------------------------

/// A choice list of `n` trash cards of seat 0 whose cards from the eleventh on are face down in the
/// recording: recording 804 move 184.
fn trash_choice(n: usize) -> Case {
    let mut c = Case::new(1000005, 11);
    let cards = |face_up: &dyn Fn(usize) -> bool| -> Value {
        Value::Array((0..n).map(|i| {
            let mut x = card_json(100 + i as i64, "OP02-060", false);
            x["face_up"] = json!(face_up(i));
            x
        }).collect())
    };
    c.engine["players"][0]["trash"] = cards(&|_| true);
    c.engine["shown"] = cards(&|_| true);
    c.recorded["players"][0]["trash"] = cards(&|i| i < 10);
    c.recorded["shown"] = cards(&|i| i < 10);
    c
}

#[test]
fn d024_takes_the_cards_past_the_tenth_of_a_choice_list_as_face_down() {
    let c = trash_choice(13);
    assert_eq!(c.who(Site::LeftOut(LeftOut::TrashOverflow)), Some("D024"));
    assert_eq!(c.adjusted(LeftOut::TrashOverflow)["players"][0]["trash"], c.recorded["players"][0]["trash"]);
    assert_eq!(c.adjusted(LeftOut::TrashOverflow)["shown"], c.recorded["shown"]);
}

#[test]
fn d024_refuses_a_list_of_ten_other_cards_face_down_and_other_faces() {
    assert_eq!(trash_choice(10).who(Site::LeftOut(LeftOut::TrashOverflow)), None, "10 cards fit a page");
    let mut c = trash_choice(13);
    c.recorded["players"][0]["trash"][3]["face_up"] = json!(false);
    assert_ne!(c.adjusted(LeftOut::TrashOverflow)["players"][0]["trash"], c.recorded["players"][0]["trash"], "the fourth card");
    let mut c = trash_choice(13);
    c.recorded["players"][0]["trash"][11]["face_up"] = json!(true);
    assert_eq!(c.who(Site::LeftOut(LeftOut::TrashOverflow)), None, "the twelfth is face up in the recording");
    let mut c = trash_choice(13);
    c.recorded["shown"][12]["face_up"] = json!(true);
    assert_eq!(c.who(Site::LeftOut(LeftOut::TrashOverflow)), None, "the list shows it face up");
    let mut c = trash_choice(13);
    c.recorded["players"][0]["trash"] = trash_of(&(100..113).collect::<Vec<_>>());
    c.recorded["shown"] = c.recorded["players"][0]["trash"].clone();
    assert_eq!(c.who(Site::LeftOut(LeftOut::TrashOverflow)), None, "all face up: nothing to excuse");
}

// D022 ---------------------------------------------------------------------------------------

/// Game 1000005 move 11, doctored like recording 543 move 129: the [Trigger] (470) removes a
/// Character, the first Kyo was declined, and the sim asks about a second Kyo (60) after it has
/// ended the battle. The engine, still using the [Trigger], has the battle going on: the attack,
/// the Damage Step's phase, the card in no area and the battle's +3000 on the Leader.
fn replacement_after_the_battle() -> Case {
    let mut c = trigger_effect();
    c.trigger = c.effect.take();
    c.effect = Some(EngineEffect { card: 60, card_id: "OP17-045".to_owned(), action: 0, step: 0, targets: Vec::new() });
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
    c.engine["players"] = c.recorded["players"].clone();
    c.engine["effect"] = json!(null);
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

/// The engine's table has what the recording's has for the card that left, and the effect gone.
#[test]
fn d012_refuses_a_table_that_is_almost_the_case() {
    let mut c = attacker_gone();
    c.engine["effect"] = c.recorded["effect"].clone();
    assert_eq!(c.who(Site::WholeDecision), None, "the engine runs the effect too");
    let mut c = attacker_gone();
    let card = c.engine["players"][1]["trash"].as_array_mut().unwrap().pop().unwrap();
    c.engine["players"][1]["characters"].as_array_mut().unwrap().push(card);
    assert_eq!(c.who(Site::WholeDecision), None, "the engine has it on the field");
    let mut c = attacker_gone();
    c.engine["players"][1]["trash"].as_array_mut().unwrap().pop();
    assert_eq!(c.who(Site::WholeDecision), None, "the engine has it nowhere");
    let mut c = attacker_gone();
    c.engine["players"][0]["hand"] = json!([]);
    assert_eq!(c.who(Site::WholeDecision), None, "the players differ");
}

#[test]
fn only_d010_d012_d053_d074_and_the_left_rules_entries_stop_a_game() {
    let stopping: Vec<&str> = shared()
        .entries()
        .iter()
        .filter(|e| shared().stops_game(&e.id))
        .map(|e| e.id.as_str())
        .collect();
    let expected: Vec<&str> = shared()
        .entries()
        .iter()
        .filter(|e| ["D010", "D012", "D053", "D074"].contains(&e.id.as_str()) || e.kind == "left_rules")
        .map(|e| e.id.as_str())
        .collect();
    assert_eq!(stopping, expected);
}

// D027 ---------------------------------------------------------------------------------------

/// Game 961 move 100 (1.46b): OP12-046 Zephyr's "Trash 2 cards from your hand" with one other card
/// in the hand. The sim goes on with the card in the hand. The engine has trashed it.
fn zephyr_with_one_card() -> Case {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../recordings-1.46b/961.json.gz");
    let loaded = optcg_conform::load::load_games(&[path]);
    assert!(loaded.unreadable.is_empty(), "{:?}", loaded.unreadable);
    let rec = loaded.games.into_iter().next().expect("game 961");
    let index = 101;
    let table = optcg_simfmt::normalize(&rec.moves[index].state, rec.version);
    let mut engine = table.clone();
    let card = engine["players"][0]["hand"].as_array_mut().unwrap().pop().expect("the card left in the hand");
    assert_eq!(card["uid"], 340);
    engine["players"][0]["trash"].as_array_mut().unwrap().push(card);
    Case {
        rec,
        index,
        recorded: table,
        engine,
        options: Vec::new(),
        effect: None,
        trigger: None,
        outcome: None,
        ordering: None,
        boosts: Vec::new(),
        triggers: Vec::new(),
        game: None,
    }
}

#[test]
fn d027_excuses_a_step_that_trashed_the_one_card_there_was_and_stops_the_replay() {
    let c = zephyr_with_one_card();
    assert_eq!(c.who(Site::WholeDecision), Some("D027"));
    assert!(shared().stops_game("D027"));
}

#[test]
fn d027_refuses_a_table_that_is_almost_the_case() {
    let mut c = zephyr_with_one_card();
    c.engine = c.recorded.clone();
    assert_eq!(c.who(Site::WholeDecision), None, "the engine left the card in the hand too");
    let mut c = zephyr_with_one_card();
    c.engine["turn"] = json!(99);
    assert_eq!(c.who(Site::WholeDecision), None, "another turn");
    let mut c = zephyr_with_one_card();
    c.engine["players"][1]["hand"] = json!([]);
    assert_eq!(c.who(Site::WholeDecision), None, "the other player's hand differs");
    let mut c = zephyr_with_one_card();
    let card = c.engine["players"][0]["trash"].as_array_mut().unwrap().pop().unwrap();
    c.engine["players"][0]["deck"].as_array_mut().unwrap().insert(0, card);
    assert_eq!(c.who(Site::WholeDecision), Some("D027"), "a card placed at the bottom of the deck is the same case");
    let mut c = zephyr_with_one_card();
    c.engine["players"][0]["trash"].as_array_mut().unwrap().pop();
    assert_eq!(c.who(Site::WholeDecision), None, "the engine lost the card: it is in neither its trash nor its deck");
}

#[test]
fn d027_refuses_a_move_or_a_step_that_isnt_the_case() {
    let mut c = zephyr_with_one_card();
    c.rec.moves[100].actions[0] = json!({"kind": "click", "card": 340});
    assert_eq!(c.who(Site::WholeDecision), None, "the move before was a pick");
    let mut c = zephyr_with_one_card();
    c.rec.moves[100].state["effect"]["targets"] = json!([]);
    assert_eq!(c.who(Site::WholeDecision), None, "the card was not chosen");
    let mut c = zephyr_with_one_card();
    for player in c.rec.moves[100].state["players"].as_array_mut().unwrap() {
        for zone in ["characters", "hand", "trash"] {
            for card in player[zone].as_array_mut().unwrap() {
                if card["uid"] == 50 {
                    card["id"] = json!("OP17-045");
                }
            }
        }
    }
    assert_eq!(c.who(Site::WholeDecision), None, "a card whose step takes one card");
    let mut c = zephyr_with_one_card();
    c.index = 0;
    assert_eq!(c.who(Site::WholeDecision), None, "no move before");
    assert_eq!(zephyr_with_one_card().who(Site::Table), None, "only a whole decision");
}

/// A step after the action's "use this?" is a price, which stays all or nothing (OP17-078:
/// "You may rest 2 of your DON!! cards and trash 2 cards from your hand: ...").
#[test]
fn d027_refuses_a_price() {
    let mut c = zephyr_with_one_card();
    for player in c.rec.moves[100].state["players"].as_array_mut().unwrap() {
        for zone in ["characters", "hand", "trash", "leader", "stage"] {
            match &mut player[zone] {
                Value::Array(cards) => cards.iter_mut().filter(|c| c["uid"] == 50).for_each(|c| c["id"] = json!("OP17-078")),
                one if one["uid"] == 50 => one["id"] = json!("OP17-078"),
                _ => {}
            }
        }
    }
    c.rec.moves[100].state["effect"]["step"] = json!(2);
    assert_eq!(c.who(Site::WholeDecision), None);
    c.rec.moves[100].state["effect"]["step"] = json!(0);
    assert_eq!(c.who(Site::WholeDecision), None, "the step before it asks nothing of 2 cards");
}

// D025 widened to DON!! prices, D028 and D029 --------------------------------------------------

/// Zach's main phase with Sengoku (OP16-060: "return 8 of your active DON!!") as his Leader and
/// the given DON!! in the cost area.
fn sengoku(active: u64, rested: u64) -> Case {
    let mut c = buggy_main();
    for t in [&mut c.recorded, &mut c.engine] {
        t["players"][0]["leader"]["id"] = json!("OP16-060");
        t["players"][0]["don_active"] = json!(active);
        t["players"][0]["don_rested"] = json!(rested);
    }
    c
}

#[test]
fn d025_excuses_a_don_price_with_too_few_active_don_and_refuses_what_can_pay() {
    let a = ability(1);
    assert_eq!(sengoku(7, 3).who(Site::RecordedExtra { action: &a }), Some("D025"), "3 rested don't pay for 8 active");
    assert_eq!(sengoku(0, 10).who(Site::Forbidden { action: &a }), Some("D025"));
    assert_eq!(sengoku(8, 2).who(Site::RecordedExtra { action: &a }), None, "8 active pay");
    let mut c = sengoku(7, 3);
    c.recorded["phase"] = json!("Attack_WaitOnBlocker");
    assert_eq!(c.who(Site::RecordedExtra { action: &a }), None, "only the main phase");
}

/// OP08-057 King, Leader of seat 0, in the middle of its "DON!! -2" step (step 0).
fn king_paying() -> Case {
    let mut c = buggy_main();
    for t in [&mut c.recorded, &mut c.engine] {
        t["players"][0]["leader"]["id"] = json!("OP08-057");
        t["effect"] = json!({"card": 1, "step": 0, "targets": []});
    }
    let i = c.index;
    c.rec.moves[i].state["effect"] = json!({"card": 1, "step": 0, "targets": []});
    c
}

/// King after one of his two DON!! was returned (the pick is in the recorded state, which keeps
/// the DON!! numbers the table leaves out), with `active` DON!! left in the cost area.
fn king_paid(active: u64) -> Case {
    let mut c = king_paying();
    let i = c.index;
    c.rec.moves[i].state["effect"]["targets"] = json!([10000]);
    set_active_don(&mut c, active);
    c.recorded["players"][0]["don_rested"] = json!(0);
    c.engine["players"][0]["don_rested"] = json!(0);
    c
}

fn select_button() -> Value {
    json!({"kind": "button", "button": "SelectAttachedDon", "choice": 0})
}

#[test]
fn d028_excuses_the_select_button_of_a_don_price_and_stops_the_game() {
    let c = king_paid(0);
    assert_eq!(c.who(Site::RecordedExtra { action: &select_button() }), Some("D028"));
    assert!(shared().stops_game("D028"));
    assert_eq!(king_paid(2).who(Site::RecordedExtra { action: &select_button() }), None, "2 active DON!! are still there to pick");
}

#[test]
fn d028_refuses_a_table_or_a_step_that_isnt_the_case() {
    let mut c = king_paid(0);
    c.engine["effect"]["step"] = json!(1);
    assert_eq!(c.who(Site::RecordedExtra { action: &select_button() }), None, "the engine is at another step");
    let mut c = king_paid(0);
    for t in [&mut c.recorded, &mut c.engine] {
        t["effect"]["step"] = json!(1);
    }
    assert_eq!(c.who(Site::RecordedExtra { action: &select_button() }), None, "step 1 is a choice, not a price");
    let other = json!({"kind": "button", "button": "Cancel", "choice": -1});
    assert_eq!(king_paid(0).who(Site::RecordedExtra { action: &other }), None, "another button");
}

/// Viola (OP10-062, "DON!! -1" with no side named) of seat 0, paying, and a DON!! of seat 1's.
fn viola_paying() -> Case {
    let mut c = buggy_main();
    let viola = json!({"uid": 5000, "id": "OP10-062"});
    for t in [&mut c.recorded, &mut c.engine] {
        t["players"][0]["characters"] = json!([viola]);
        t["effect"] = json!({"card": 5000, "step": 1, "targets": []});
    }
    c.rec.moves[c.index].state["don_cards"] = json!([
        [{"uid": 10001, "rested": false, "held": false, "on": null}],
        [{"uid": -10001, "rested": false, "held": false, "on": null}]
    ]);
    c
}

#[test]
fn d029_excuses_a_click_on_the_opponents_don_in_a_price_and_stops_the_game() {
    let c = viola_paying();
    let theirs = json!({"kind": "click", "card": -10001});
    assert_eq!(c.who(Site::RecordedExtra { action: &theirs }), Some("D029"));
    assert!(shared().stops_game("D029"));
}

#[test]
fn d029_refuses_ones_own_don_and_a_card_that_says_whose() {
    let c = viola_paying();
    let mine = json!({"kind": "click", "card": 10001});
    assert_eq!(c.who(Site::RecordedExtra { action: &mine }), None, "the player's own DON!!");
    let mut c = viola_paying();
    for t in [&mut c.recorded, &mut c.engine] {
        t["players"][0]["characters"][0]["id"] = json!("OP06-075");
    }
    let theirs = json!({"kind": "click", "card": -10001});
    assert_eq!(c.who(Site::RecordedExtra { action: &theirs }), None, "OP06-075 says \"your\": its target names the side");
}

// M1: the entries are as narrow as their texts (the review's five almost-the-case tables)
#[test]
fn m1_d028_refuses_the_button_before_any_don_was_returned() {
    // The worker's own case has no target picked yet: the sim shows Cancel there, never Select.
    let c = king_paying();
    assert_eq!(c.recorded["effect"]["targets"], json!([]));
    assert_eq!(c.who(Site::RecordedExtra { action: &select_button() }), None);
}
#[test]
fn m1_d028_refuses_the_button_while_the_cost_area_still_has_don() {
    // King needs full targets: 33152 shows the button only when nothing it scans is left.
    let mut c = king_paying();
    for t in [&mut c.recorded, &mut c.engine] {
        t["effect"]["targets"] = json!([10003]);
        t["players"][0]["don_active"] = json!(5);
    }
    assert_eq!(c.who(Site::RecordedExtra { action: &select_button() }), None);
}
#[test]
fn m1_d029_refuses_a_click_while_the_engine_is_at_another_step() {
    let mut c = viola_paying();
    c.engine["effect"]["step"] = json!(2);
    let theirs = json!({"kind": "click", "card": -10001});
    assert_eq!(c.who(Site::RecordedExtra { action: &theirs }), None);
}
#[test]
fn m1_d025_refuses_a_short_table_that_the_engine_doesnt_share() {
    let mut c = sengoku(7, 3);
    c.engine["players"][0]["don_active"] = json!(8);
    let a = ability(1);
    assert_eq!(c.who(Site::RecordedExtra { action: &a }), None, "the engine counts 8 active and still doesn't offer it: ours to explain");
}
#[test]
fn m1_d029_refuses_a_rested_don_for_a_step_that_sets_active() {
    // OP13-037 takes rested DON!! only: an active one of the other player's isn't what the sim lists.
    let mut c = viola_paying();
    for t in [&mut c.recorded, &mut c.engine] { t["players"][0]["characters"][0]["id"] = json!("OP13-037"); t["effect"]["step"] = json!(0); }
    let theirs = json!({"kind": "click", "card": -10001});
    assert_eq!(c.who(Site::RecordedExtra { action: &theirs }), None);
}

// D032 and D025's new cases ---------------------------------------------------------------------

/// Game 1000006 moves 7 to 9 as a run of the left-over button: the decision before (6) lists it
/// too, 7 is the dead decision, and 8 says the press changed nothing.
fn dead_run() -> Case {
    let mut c = Case::new(1000006, 7);
    let button = json!({"kind": "button", "button": "SelectFriendlyTargets", "choice": 0});
    c.rec.moves[6].actions = vec![button.clone(), json!({"kind": "click", "card": -10009})];
    for (n, phase) in [(7, "PlayerTurn_Start"), (8, "PlayerTurn_StartWait")] {
        let m = &mut c.rec.moves[n];
        m.state["effect"] = Value::Null;
        m.state["action_choices"] = json!([]);
        m.state["phase"] = json!(phase);
        m.actions = vec![button.clone()];
        m.chosen = 0;
        m.forced = true;
    }
    c.rec.moves[8].last_noop = Some(true);
    c.recorded = optcg_simfmt::normalize(&c.rec.moves[7].state, c.rec.version);
    c
}

#[test]
fn d032_skips_the_left_over_button_and_says_how_many_decisions() {
    let c = dead_run();
    assert_eq!(c.who(Site::RecordedOnly), Some("D032"));
    let ctx = c.ctx(Site::RecordedOnly);
    assert_eq!(shared().skip_recorded(&ctx), Some(("D032", 1)));
    assert_eq!(shared().skip_recorded_needs(&ctx), Some(9), "the next decision must be known: it says whether the press did anything");
}

#[test]
fn d032_skips_the_choice_and_the_use_this_buttons_too() {
    for names in [&["V3Choice", "V3Choice"][..], &["Cancel", "UseV3OnPlay"][..], &["Cancel"][..]] {
        let mut c = dead_run();
        let buttons: Vec<Value> = names.iter().map(|b| json!({"kind": "button", "button": b, "choice": -1})).collect();
        c.rec.moves[6].actions = buttons.clone();
        c.rec.moves[7].actions = buttons;
        c.rec.moves[7].forced = false;
        c.rec.moves[7].chosen = names.len() - 1;
        assert_eq!(c.who(Site::RecordedOnly), Some("D032"), "{names:?}");
    }
}

#[test]
fn d032_refuses_a_decision_that_is_almost_the_case() {
    let none = |c: &Case| c.who(Site::RecordedOnly);
    let mut c = dead_run();
    c.rec.moves[8].last_noop = Some(false);
    assert_eq!(none(&c), None, "the press changed something");
    let mut c = dead_run();
    c.rec.moves[8].last_noop = None;
    assert_eq!(none(&c), None, "the recording doesn't say it changed nothing");
    let mut c = dead_run();
    c.rec.moves[6].actions = vec![json!({"kind": "click", "card": -10009})];
    assert_eq!(none(&c), None, "the decision before didn't list the button");
    let mut c = dead_run();
    c.rec.moves[7].state["phase"] = json!("PlayerTurn_Action");
    assert_eq!(none(&c), None, "a Main Phase decision is a real one");
    let mut c = dead_run();
    c.rec.moves[7].state["effect"] = json!({"card": 1, "step": 1, "targets": []});
    assert_eq!(none(&c), None, "an effect is asking");
    let mut c = dead_run();
    c.rec.moves[7].actions.push(json!({"kind": "end_turn"}));
    assert_eq!(none(&c), None, "another option is listed");
    let mut c = dead_run();
    c.rec.moves[7].actions = vec![json!({"kind": "button", "button": "Cancel", "choice": -1})];
    assert_eq!(none(&c), None, "a button the decision before didn't list");
    let mut c = dead_run();
    c.rec.moves[7].actions = vec![json!({"kind": "button", "button": "NoBlocker", "choice": -1})];
    let extra = c.rec.moves[7].actions[0].clone();
    c.rec.moves[6].actions.push(extra);
    assert_eq!(none(&c), None, "a button that is no question of an effect");
    let mut c = dead_run();
    c.effect = Some(EngineEffect { card: 1, card_id: "OP09-042".to_owned(), action: 0, step: 0, targets: Vec::new() });
    assert_eq!(none(&c), None, "the engine is resolving an effect");
    let mut c = dead_run();
    c.rec.moves.truncate(8);
    assert_eq!(none(&c), None, "no decision after it to say the press changed nothing");
}

/// Sengoku (OP16-060) is Zach's Leader, `active` DON!! are active and `rested` rested, and the
/// recording shows the ability picked (move 7), the effect opened with only Cancel (8), Cancel
/// pressed, and the table as it was (9).
fn sengoku_opened_and_cancelled(active: u64, rested: u64) -> Case {
    let mut c = sengoku(active, rested);
    let before = c.recorded.clone();
    let mut opened = before.clone();
    opened["effect"] = json!({"card": 1, "step": 0, "targets": []});
    c.rec.moves[7].state = before.clone();
    c.rec.moves[7].actions = vec![ability(1)];
    c.rec.moves[7].chosen = 0;
    c.rec.moves[8].state = opened;
    c.rec.moves[8].actions = vec![cancel()];
    c.rec.moves[8].chosen = 0;
    c.rec.moves[9].state = before;
    c
}

#[test]
fn d025_skips_an_ability_the_sim_opens_and_the_player_cancels() {
    let c = sengoku_opened_and_cancelled(7, 3);
    assert_eq!(c.who(Site::NoEffectPick), Some("D025"));
    let ctx = c.ctx(Site::NoEffectPick);
    assert_eq!(shared().skip_pick(&ctx), Some(("D025", 2)), "the pick and its Cancel");
}

#[test]
fn d025_does_not_skip_what_isnt_a_cancelled_opening() {
    let mut c = sengoku_opened_and_cancelled(7, 3);
    c.rec.moves[8].actions = vec![cancel(), json!({"kind": "click", "card": 10000})];
    assert_eq!(c.who(Site::NoEffectPick), None, "a DON!! can be picked, so it isn't only Cancel");
    let mut c = sengoku_opened_and_cancelled(7, 3);
    c.rec.moves[8].actions = vec![json!({"kind": "click", "card": 10000})];
    assert_eq!(c.who(Site::NoEffectPick), None, "something was picked");
    let mut c = sengoku_opened_and_cancelled(7, 3);
    c.rec.moves[9].state["players"][0]["don_active"] = json!(6);
    assert_eq!(c.who(Site::NoEffectPick), None, "a DON!! went back");
    assert_eq!(sengoku_opened_and_cancelled(8, 2).who(Site::NoEffectPick), None, "8 active pay: it's a real pick");
    let mut c = sengoku_opened_and_cancelled(7, 3);
    c.engine["players"][0]["don_active"] = json!(8);
    assert_eq!(c.who(Site::NoEffectPick), None, "the engine counts 8 active");
    let mut c = sengoku_opened_and_cancelled(7, 3);
    c.rec.moves[9].state["players"][0]["trash"] = json!([{"uid": 1234, "id": "OP09-079"}]);
    assert_eq!(c.who(Site::NoEffectPick), None, "a card was spent");
}

/// OP09-078 Gum Gum Giant in Zach's hand in the Counter Step, with `don` DON!! in all (the Event
/// asks for "DON!! -2").
fn counter_event(active: u64, rested: u64) -> Case {
    let mut c = buggy_main();
    let giant = json!({"uid": 260, "id": "OP09-078", "power": 0, "cost": 1, "rested": false, "face_up": true, "don": 0, "sick": false, "silenced": false, "counter": 0});
    for t in [&mut c.recorded, &mut c.engine] {
        t["phase"] = json!("Attack_WaitOnCounters");
        t["players"][0]["hand"] = json!([giant, card_json(261, "OP17-071", false)]);
        t["players"][0]["don_active"] = json!(active);
        t["players"][0]["don_rested"] = json!(rested);
    }
    c
}

#[test]
fn d025_excuses_no_counter_event_of_the_hand_whose_don_price_cant_be_paid() {
    let click = json!({"kind": "click", "card": 260});
    assert_eq!(counter_event(1, 0).who(Site::RecordedExtra { action: &click }), None, "an Event is used for nothing (CR 8-5-2)");
    assert_eq!(counter_event(0, 1).who(Site::RecordedExtra { action: &click }), None);
    assert_eq!(counter_event(1, 1).who(Site::RecordedExtra { action: &click }), None, "2 DON!! pay for DON!! -2");
    assert_eq!(counter_event(2, 0).who(Site::RecordedExtra { action: &click }), None);
    let mut alone = counter_event(2, 0);
    for t in [&mut alone.recorded, &mut alone.engine] {
        t["players"][0]["hand"] = json!([t["players"][0]["hand"][0].clone()]);
    }
    assert_eq!(alone.who(Site::RecordedExtra { action: &click }), None, "the Event is the only card of the hand: used for nothing (games 13 and 15)");
    let mut c = counter_event(1, 0);
    c.recorded["players"][0]["hand"][0]["id"] = json!("OP17-071");
    assert_eq!(c.who(Site::RecordedExtra { action: &click }), None, "a card with no DON!! price");
    let mut c = counter_event(1, 0);
    c.recorded["phase"] = json!("Attack_WaitOnBlocker");
    assert_eq!(c.who(Site::RecordedExtra { action: &click }), None, "not the Counter Step");
    let mut c = counter_event(1, 0);
    for t in [&mut c.recorded, &mut c.engine] {
        t["effect"] = json!({"card": 5000, "step": 2, "targets": []});
    }
    assert_eq!(c.who(Site::RecordedExtra { action: &click }), None, "an effect is asking for a card of the hand: the click is its pick (game 4 decision 34)");
}

#[test]
fn d025_waits_for_the_decision_after_next_before_it_skips_or_stops() {
    let mut c = sengoku_opened_and_cancelled(7, 3);
    assert!(!shared().skip_pick_waits(&c.ctx(Site::NoEffectPick)), "the recording holds the decision after next");
    c.rec.moves.truncate(9);
    assert!(shared().skip_pick_waits(&c.ctx(Site::NoEffectPick)), "the table after the Cancel isn't known yet");
    let mut paying = sengoku_opened_and_cancelled(7, 3);
    paying.rec.moves[8].actions = vec![cancel(), json!({"kind": "click", "card": 10000})];
    paying.rec.moves.truncate(9);
    assert!(!shared().skip_pick_waits(&paying.ctx(Site::NoEffectPick)), "a pick that pays needs no wait: it ends the replay");
    let mut d007 = attack_then_cancel();
    d007.rec.moves.truncate(9);
    assert!(!shared().skip_pick_waits(&d007.ctx(Site::NoEffectPick)), "D007 has its own undo");
}

// ---- Round 2 of the repair ----------------------------------------------------------------------

fn rv_card(uid: i64, id: &str) -> Value {
    json!({"uid": uid, "id": id, "power": 0, "cost": 1, "rested": false, "face_up": true, "don": 0, "sick": false, "silenced": false, "counter": 0})
}

/// M3: King's price is DON!! -2. With both returned the price is paid, and the engine is right not
/// to ask for more.
#[test]
fn d028_refuses_a_price_that_is_fully_paid() {
    let mut c = king_paid(0);
    let i = c.index;
    c.rec.moves[i].state["effect"]["targets"] = json!([10000, 10002]);
    assert_eq!(c.who(Site::RecordedExtra { action: &select_button() }), None, "2 of 2 are back");
    assert_eq!(king_paid(0).who(Site::RecordedExtra { action: &select_button() }), Some("D028"), "1 of 2 is the case");
}

/// M2: Hotori's "[Activate: Main] DON!! -2" is an ability of the field. Playing him from the hand
/// for his cost of 1 has no price in DON!! to return.
#[test]
fn d025_says_nothing_about_playing_a_character() {
    let mut c = buggy_main();
    for t in [&mut c.recorded, &mut c.engine] {
        t["players"][0]["hand"] = json!([rv_card(260, "OP15-064")]);
        t["players"][0]["characters"] = json!([]);
        t["players"][0]["don_active"] = json!(1);
        t["players"][0]["don_rested"] = json!(0);
    }
    let deploy = json!({"kind": "deploy", "card": 260});
    assert_eq!(c.who(Site::RecordedExtra { action: &deploy }), None);
    assert_eq!(c.who(Site::Forbidden { action: &deploy }), None);
}

/// M4: a DON!! of the other player's that is given to a card, at a step that takes the cost
/// area's.
#[test]
fn d029_refuses_a_given_don_where_the_step_takes_the_cost_areas_only() {
    let mut c = viola_paying();
    for t in [&mut c.recorded, &mut c.engine] {
        t["players"][0]["characters"][0]["id"] = json!("OP13-037");
        t["effect"]["step"] = json!(0);
    }
    let i = c.index;
    c.rec.moves[i].state["don_cards"][1][0] = json!({"uid": -10001, "rested": true, "held": false, "on": -1});
    let theirs = json!({"kind": "click", "card": -10001});
    assert_eq!(c.who(Site::RecordedExtra { action: &theirs }), None);
}

/// I1: D025 excuses no Event, whatever its price (CR 8-5-2): a [Counter] with a hand price and DON!!, and
/// a [Main] with a DON!! price, each with the cards it needs and with one card less.
#[test]
fn d025_excuses_no_event_whatever_its_price() {
    let click = json!({"kind": "click", "card": 260});
    for (others, want) in [(0, None), (1, None), (2, None)] {
        let mut c = counter_event(2, 0);
        let hand: Vec<Value> = std::iter::once(rv_card(260, "OP09-078"))
            .chain((0..others).map(|k| rv_card(300 + k, "OP17-071")))
            .collect();
        for t in [&mut c.recorded, &mut c.engine] {
            t["players"][0]["hand"] = json!(hand);
        }
        assert_eq!(c.who(Site::RecordedExtra { action: &click }), want, "{others} other cards in hand for a price of 1");
        assert_eq!(c.who(Site::Forbidden { action: &click }), want);
    }
    // [Main]: OP09-079 returns 2 DON!! (and trashes itself).
    let jump = ability(260);
    for (active, rested, want) in [(1, 0, None), (1, 1, None), (0, 2, None), (2, 0, None)] {
        let mut c = buggy_main();
        for t in [&mut c.recorded, &mut c.engine] {
            t["players"][0]["hand"] = json!([rv_card(260, "OP09-079")]);
            t["players"][0]["don_active"] = json!(active);
            t["players"][0]["don_rested"] = json!(rested);
        }
        assert_eq!(c.who(Site::RecordedExtra { action: &jump }), want, "{active} active and {rested} rested for DON!! -2");
    }
}

/// B3: OP07-058 Isle of Women rests itself as a price and its data asks no active card: the sim
/// lists it again when it is rested.
fn isle(rested: bool) -> Case {
    let mut c = buggy_main();
    let mut stage = rv_card(5000, "OP07-058");
    stage["rested"] = json!(rested);
    for t in [&mut c.recorded, &mut c.engine] {
        t["players"][0]["stage"] = json!([stage.clone()]);
        t["players"][0]["hand"] = json!([rv_card(300, "OP17-071")]);
    }
    c
}

#[test]
fn d025_excuses_the_ability_of_a_rested_card_that_rests_itself_as_its_price() {
    let a = ability(5000);
    assert_eq!(isle(true).who(Site::RecordedExtra { action: &a }), Some("D025"));
    assert_eq!(isle(true).who(Site::Forbidden { action: &a }), Some("D025"));
    assert_eq!(isle(false).who(Site::RecordedExtra { action: &a }), None, "an active Stage can pay");
    let mut c = isle(true);
    c.engine["players"][0]["stage"][0]["rested"] = json!(false);
    assert_eq!(c.who(Site::RecordedExtra { action: &a }), None, "the engine's table has it active: ours to explain");
    let mut c = isle(true);
    c.recorded["phase"] = json!("Attack_WaitOnBlocker");
    assert_eq!(c.who(Site::RecordedExtra { action: &a }), None, "only the main phase");
}

/// I2: D033's own table, made from a recorded Main Phase: both sides ask Kid & Killer's question.
fn kid() -> Case {
    let mut c = buggy_main();
    for t in [&mut c.recorded, &mut c.engine] {
        t["players"][0]["characters"] = json!([rv_card(5000, "ST24-002")]);
        t["effect"] = json!({"card": 5000, "step": 0, "targets": []});
        t["attacker"] = Value::Null;
        t["defender"] = Value::Null;
    }
    c.engine["phase"] = json!("Attack_BeforeBlocker");
    c.engine["attacker"] = json!(-1);
    c.engine["defender"] = json!(4999);
    c
}

#[test]
fn d033_takes_its_case_and_refuses_the_near_ones() {
    assert_eq!(kid().who(Site::Table), Some("D033"), "the case");
    type Change = fn(&mut Case);
    let near: [(&str, Change); 10] = [
        ("both cards of the attack on the field", |c| c.engine["defender"] = json!(1)),
        ("another step", |c| c.engine["effect"]["step"] = json!(1)),
        ("one DON!! more", |c| c.engine["players"][0]["don_active"] = json!(4)),
        ("a card's power apart", |c| c.engine["players"][1]["leader"]["power"] = json!(6000)),
        ("the recording still names the attacker", |c| c.recorded["attacker"] = json!(-1)),
        ("the engine is in the Counter Step", |c| c.engine["phase"] = json!("Attack_WaitOnCounters")),
        ("another question", |c| {
            for t in [&mut c.recorded, &mut c.engine] {
                t["players"][0]["characters"][0]["id"] = json!("OP08-069");
            }
        }),
        ("nobody asks", |c| {
            for t in [&mut c.recorded, &mut c.engine] {
                t["effect"] = Value::Null;
            }
        }),
        ("counter power apart", |c| c.engine["counter_amount"] = json!(1000)),
        ("turn player apart", |c| c.engine["turn_player"] = json!(1 - c.engine["turn_player"].as_i64().unwrap_or(0))),
    ];
    for (what, f) in near {
        let mut c = kid();
        f(&mut c);
        assert_eq!(c.who(Site::Table), None, "{what}");
    }
}

/// M1: the sim ignores the press of a waiting effect that can't go first ("wrong stack order", 22314).
fn order_press(noop: Option<bool>) -> Case {
    let mut c = order_prompt();
    let i = c.index;
    let handle = json!(ORDER_BASE + 1);
    c.rec.moves[i].chosen = c.rec.moves[i].actions.iter().position(|a| a["card"] == handle).expect("the click is listed");
    let table = c.rec.moves[i].state.clone();
    c.rec.moves[i + 1].state = table;
    c.rec.moves[i + 1].last_noop = noop;
    c
}

#[test]
fn d011_skips_the_press_of_a_pick_the_sim_ignores_and_nothing_else() {
    assert_eq!(order_press(Some(true)).who(Site::NoEffectPick), Some("D011"));
    assert_eq!(order_press(Some(false)).who(Site::NoEffectPick), None, "the sim says it changed something");
    assert_eq!(order_press(None).who(Site::NoEffectPick), None, "the recording doesn't say");
    let mut c = order_press(Some(true));
    let i = c.index;
    c.rec.moves[i + 1].state["turn"] = json!(99);
    assert_eq!(c.who(Site::NoEffectPick), None, "the table after it is another");
    let mut c = order_press(Some(true));
    c.options = vec![Action::Pick(ORDER_BASE), Action::Pick(ORDER_BASE + 1)];
    assert_eq!(c.who(Site::NoEffectPick), None, "the engine lists the pick too");
    let mut c = order_press(Some(true));
    let i = c.index;
    let first = c.rec.moves[i].actions.iter().position(|a| a["card"] == json!(ORDER_BASE)).expect("listed");
    c.rec.moves[i].chosen = first;
    assert_eq!(c.who(Site::NoEffectPick), None, "the engine lists this pick");
}

/// D032 asks that the engine is between the End Phase and the next Main Phase, not in a battle.
#[test]
fn d032_needs_the_engine_past_the_end_phase_and_in_no_battle() {
    let mut c = dead_run();
    c.engine["phase"] = json!("Attack_WaitOnBlocker");
    c.engine["action_choices"] = json!([{"uid": 1000000}, {"uid": 1000001}]);
    assert_eq!(c.who(Site::RecordedOnly), None, "a Block Step with effects to order");
    let mut c = dead_run();
    c.engine["attacker"] = json!(-1);
    assert_eq!(c.who(Site::RecordedOnly), None, "a battle");
    let mut c = dead_run();
    c.engine["turn"] = json!(c.engine["turn"].as_i64().unwrap_or(0) + 1);
    assert_eq!(c.who(Site::RecordedOnly), None, "a turn on while the recording is at the start of this one");
    assert_eq!(dead_run().who(Site::RecordedOnly), Some("D032"));
    let mut c = dead_run();
    c.rec.moves[7].state["phase"] = json!("EndingTurn");
    assert_eq!(c.who(Site::RecordedOnly), None, "the engine is still with the player whose turn ends");
    c.engine["turn_player"] = json!(1 - c.engine["turn_player"].as_i64().unwrap_or(0));
    assert_eq!(c.who(Site::RecordedOnly), Some("D032"), "the other player's Main Phase in the same round");
    c.engine["turn"] = json!(c.engine["turn"].as_i64().unwrap_or(0) + 1);
    assert_eq!(c.who(Site::RecordedOnly), Some("D032"), "or in the next round");
    c.engine["turn"] = json!(c.engine["turn"].as_i64().unwrap_or(0) + 1);
    assert_eq!(c.who(Site::RecordedOnly), None, "two rounds on");
}

// D034, D035 and D015's place, from the 300 games of 2026-12-20 ------------------------------------

/// Game 235 decision 202: Rosinante (OP09-032, [Blocker]) is attacked and has set himself active.
/// The sim lists him as a Blocker against his own attack; he was pressed, and nothing changed.
fn own_block() -> Case {
    let mut c = Case::new(1000006, 7);
    for n in [7, 8] {
        let m = &mut c.rec.moves[n];
        let mut card = m.state["players"][0]["characters"][0].clone();
        card["uid"] = json!(460);
        card["id"] = json!("OP09-032");
        card["rested"] = json!(false);
        m.state["players"][0]["characters"] = json!([card]);
        m.state["effect"] = Value::Null;
        m.state["action_choices"] = json!([]);
        m.state["phase"] = json!("Attack_WaitOnBlocker");
        m.state["attacker"] = json!(-1);
        m.state["defender"] = json!(460);
        m.actor = Seat::P0;
        m.actions = vec![json!({"kind": "button", "button": "NoBlocker", "choice": -1}), json!({"kind": "click", "card": 460})];
        m.chosen = 1;
    }
    let state = c.rec.moves[7].state.clone();
    c.rec.moves[8].state = state;
    c.rec.moves[8].last_noop = Some(true);
    c.recorded = optcg_simfmt::normalize(&c.rec.moves[7].state, c.rec.version);
    c.engine = c.recorded.clone();
    c.options = vec![Action::Button { kind: optcg_core::ButtonKind::NoBlocker, choice: -1 }];
    c
}

#[test]
fn d034_excuses_the_attacked_card_listed_as_its_own_blocker_and_its_press() {
    let click = json!({"kind": "click", "card": 460});
    let c = own_block();
    assert_eq!(c.who(Site::RecordedExtra { action: &click }), Some("D034"));
    assert_eq!(c.who(Site::NoEffectPick), Some("D034"), "the press changed nothing");
}

#[test]
fn d034_refuses_a_table_that_is_almost_the_case() {
    let click = json!({"kind": "click", "card": 460});
    let listed = |c: &Case| c.who(Site::RecordedExtra { action: &click });
    type Change = fn(&mut Case);
    let near: [(&str, Change); 9] = [
        ("its effects are negated", |c| { for t in [&mut c.recorded, &mut c.engine] { t["players"][0]["characters"][0]["silenced"] = json!(true); } }),
        ("the engine has it rested", |c| c.engine["players"][0]["characters"][0]["rested"] = json!(true)),
        ("the engine doesn't have it", |c| c.engine["players"][0]["characters"] = json!([])),
        ("another card is attacked", |c| { for t in [&mut c.recorded, &mut c.engine] { t["defender"] = json!(1); } }),
        ("the engine has another target", |c| c.engine["defender"] = json!(1)),
        ("it is rested", |c| { for t in [&mut c.recorded, &mut c.engine] { t["players"][0]["characters"][0]["rested"] = json!(true); } }),
        ("it has no [Blocker]", |c| { for t in [&mut c.recorded, &mut c.engine] { t["players"][0]["characters"][0]["id"] = json!("OP17-040"); } }),
        ("the Counter Step", |c| { for t in [&mut c.recorded, &mut c.engine] { t["phase"] = json!("Attack_WaitOnCounters"); } }),
        ("the engine is past the Block Step", |c| c.engine["phase"] = json!("Attack_WaitOnCounters")),
    ];
    for (what, f) in near {
        let mut c = own_block();
        f(&mut c);
        assert_eq!(listed(&c), None, "{what}");
    }
    let other = json!({"kind": "click", "card": 470});
    assert_eq!(own_block().who(Site::RecordedExtra { action: &other }), None, "another Blocker");
    for noop in [Some(false), None] {
        let mut c = own_block();
        c.rec.moves[8].last_noop = noop;
        assert_eq!(c.who(Site::NoEffectPick), None, "{noop:?}: the sim doesn't say that nothing changed");
    }
    let mut c = own_block();
    c.rec.moves[8].state["defender"] = json!(1);
    assert_eq!(c.who(Site::NoEffectPick), None, "the table after it is another");
    let mut c = own_block();
    c.rec.moves[7].chosen = 0;
    assert_eq!(c.who(Site::NoEffectPick), None, "\"no block\" is a move");
}

/// Game 152 decision 149: the defender's [Counter] Event would K.O. Newgate, and Dragon (OP13-017)
/// may replace that. Before the sim asks it, it shows the attacker the defender's counter window.
fn attackers_counter_window() -> Case {
    let mut c = Case::new(1000006, 7);
    for n in [7, 8] {
        let m = &mut c.rec.moves[n];
        let mut card = m.state["players"][0]["characters"][0].clone();
        card["uid"] = json!(230);
        card["id"] = json!("OP13-017");
        m.state["players"][0]["characters"] = json!([card]);
        m.state["effect"] = Value::Null;
        m.state["action_choices"] = json!([]);
        m.state["phase"] = json!("Attack_WaitOnCounters");
        m.state["attacker"] = json!(230);
        m.state["defender"] = json!(-1);
        m.actor = Seat::P0;
        m.actions = vec![json!({"kind": "button", "button": "ResolveAttack", "choice": -1}), json!({"kind": "click", "card": 380})];
        m.chosen = 1;
    }
    // The next decision is the same moment of the game, with the question asked.
    let state = c.rec.moves[7].state.clone();
    c.rec.moves[8].state = state;
    c.rec.moves[8].state["effect"] = json!({"card": 230, "step": 0, "targets": [230]});
    c.recorded = optcg_simfmt::normalize(&c.rec.moves[7].state, c.rec.version);
    c.engine = optcg_simfmt::normalize(&c.rec.moves[8].state, c.rec.version);
    c.effect = Some(EngineEffect { card: 230, card_id: "OP13-017".to_owned(), action: 0, step: 0, targets: Vec::new() });
    c.options = [optcg_core::ButtonKind::Cancel, optcg_core::ButtonKind::UseV3OnPlay].map(|kind| Action::Button { kind, choice: -1 }).to_vec();
    c
}

#[test]
fn d035_stops_at_the_defenders_counter_window_shown_to_the_attacker() {
    let c = attackers_counter_window();
    assert_eq!(c.who(Site::RecordedOnly), Some("D035"));
    assert!(shared().stops_game("D035"), "a counter played there is a move the rules don't have");
    let ctx = c.ctx(Site::RecordedOnly);
    assert_eq!(shared().skip_recorded_needs(&ctx), Some(9), "the next decision says what the sim asks after it");
    assert_eq!(shared().skip_recorded(&ctx), Some(("D035", 1)));
}

#[test]
fn d035_refuses_the_defenders_own_window_and_any_other_question() {
    type Change = fn(&mut Case);
    let near: [(&str, Change); 8] = [
        ("the engine asks a card that replaces nothing", |c| c.effect = Some(EngineEffect { card: 230, card_id: "OP02-060".to_owned(), action: 0, step: 0, targets: Vec::new() })),
        ("the engine has no battle", |c| c.engine["attacker"] = Value::Null),
        ("the players differ", |c| c.engine["players"][0]["don_active"] = json!(9)),
        ("the defender's own window", |c| c.rec.moves[7].actor = Seat::P1),
        ("the engine asks nothing", |c| c.effect = None),
        ("the engine asks the defender", |c| c.effect = Some(EngineEffect { card: -230, card_id: "OP13-017".to_owned(), action: 0, step: 0, targets: Vec::new() })),
        ("the sim asks something else next", |c| c.rec.moves[8].state["effect"]["card"] = json!(1)),
        ("the engine asks for a card", |c| c.options = vec![Action::Pick(380)]),
    ];
    for (what, f) in near {
        let mut c = attackers_counter_window();
        f(&mut c);
        assert_eq!(c.who(Site::RecordedOnly), None, "{what}");
    }
}

/// Game 228 decision 146: the card trashed by a [Trigger] effect carries the old mark, and the used
/// [Trigger] card lies before it in the sim's trash and after it in the engine's (D010). The mark
/// isn't compared off the field, wherever in its area the card lies.
#[test]
fn d015_leaves_the_mark_out_wherever_the_card_lies_in_its_area() {
    let mut c = Case::new(1000006, 7);
    c.recorded["players"][1]["trash"] = json!([card_json(-400, "OP12-057", false), card_json(-360, "OP16-045", true)]);
    c.engine["players"][1]["trash"] = json!([card_json(-360, "OP16-045", false), card_json(-400, "OP12-057", false)]);
    assert_eq!(c.who(Site::LeftOut(LeftOut::OffFieldSick)), Some("D015"));
    let left = c.adjusted(LeftOut::OffFieldSick);
    assert_eq!(left["players"][1]["trash"], json!([card_json(-360, "OP16-045", true), card_json(-400, "OP12-057", false)]), "only the mark, not the place");
}

// D032's left-over Select button of an enemy pick, and D038 ---------------------------------------

/// Game 182 of the 1,200 of 2026-12-20: OP16-073's [End of Your Turn] leaves `SelectEnemyCharacters`
/// up through the next turn's Start phases.
#[test]
fn d032_skips_the_left_over_select_enemy_characters_button() {
    let mut c = dead_run();
    let button = json!({"kind": "button", "button": "SelectEnemyCharacters", "choice": 0});
    c.rec.moves[6].actions = vec![button.clone(), json!({"kind": "click", "card": -10009})];
    c.rec.moves[7].actions = vec![button.clone()];
    c.rec.moves[8].actions = vec![button];
    assert_eq!(c.who(Site::RecordedOnly), Some("D032"));
    c.rec.moves[6].actions = vec![json!({"kind": "click", "card": -10009})];
    assert_eq!(c.who(Site::RecordedOnly), None, "the decision before didn't list the button");
}

/// rec11 run 1 game 9 (decisions 127 to 129) and run 5 game 45 (124 to 127): the queued "trash 1 of your {FILM} type
/// Characters at the end of this turn" of OP06-006 Saga leaves `SelectTrashTargets` up through the next turn's Start
/// phases.
#[test]
fn d032_skips_the_left_over_select_trash_targets_button() {
    let mut c = dead_run();
    let button = json!({"kind": "button", "button": "SelectTrashTargets", "choice": 0});
    c.rec.moves[6].actions = vec![button.clone()];
    c.rec.moves[7].actions = vec![button.clone()];
    c.rec.moves[8].actions = vec![button];
    assert_eq!(c.who(Site::RecordedOnly), Some("D032"));
    c.rec.moves[6].actions = vec![json!({"kind": "click", "card": -10009})];
    assert_eq!(c.who(Site::RecordedOnly), None, "the decision before didn't list the button");
}

/// Vinsmoke Judge as Leader of seat 0, at the step that trashes 2 cards from the hand, right after
/// "DON!! -1".
fn judge_trashing() -> Case {
    let mut c = buggy_main();
    for t in [&mut c.recorded, &mut c.engine] {
        t["players"][0]["leader"]["id"] = json!("OP06-062");
        t["effect"] = json!({"card": 1, "step": 1, "targets": [10003]});
        t["players"][0]["hand"] = json!([card_json(410, "OP02-060", false), card_json(250, "OP02-060", false)]);
    }
    let i = c.index;
    c.rec.moves[i].actions = vec![cancel_button(), json!({"kind": "click", "card": 410}), json!({"kind": "click", "card": 250})];
    c.options = vec![Action::Pick(410), Action::Pick(250)];
    c
}

fn cancel_button() -> Value {
    json!({"kind": "button", "button": "Cancel", "choice": -1})
}

#[test]
fn d038_excuses_the_cancel_of_judges_hand_step_and_stops_a_game_that_presses_it() {
    let c = judge_trashing();
    assert_eq!(c.who(Site::RecordedExtra { action: &cancel_button() }), Some("D038"));
    assert_eq!(c.who(Site::Forbidden { action: &cancel_button() }), Some("D038"), "the engine must not offer it");
    assert!(shared().stops_game("D038"));
}

#[test]
fn d038_refuses_what_is_almost_the_case() {
    let cancel = cancel_button();
    let mut c = judge_trashing();
    for t in [&mut c.recorded, &mut c.engine] {
        t["effect"]["step"] = json!(0);
    }
    assert_eq!(c.who(Site::RecordedExtra { action: &cancel }), None, "the DON!! step has its own Cancel");
    let mut c = judge_trashing();
    c.engine["effect"]["step"] = json!(0);
    assert_eq!(c.who(Site::RecordedExtra { action: &cancel }), None, "the engine is at another step");
    let mut c = judge_trashing();
    for t in [&mut c.recorded, &mut c.engine] {
        t["players"][0]["leader"]["id"] = json!("OP09-072");
        t["effect"]["step"] = json!(2);
    }
    assert_eq!(c.who(Site::RecordedExtra { action: &cancel }), None, "OP09-072's data says NoCancel");
    let c = judge_trashing();
    let pick = json!({"kind": "click", "card": 410});
    assert_eq!(c.who(Site::RecordedExtra { action: &pick }), None, "only Cancel");
    // Judge's [Activate: Main] has a step 1 too ("rest up to 1 of the opponent's DON!!"): the table
    // holds the card and the step, so what is listed says which ability it is.
    let mut c = judge_trashing();
    let i = c.index;
    c.rec.moves[i].actions = vec![cancel.clone(), json!({"kind": "click", "card": 10005})];
    for t in [&mut c.recorded, &mut c.engine] {
        t["players"][0]["hand"] = json!([]);
    }
    c.options = vec![];
    assert_eq!(c.who(Site::RecordedExtra { action: &cancel }), None, "no hand card is listed: not the hand step");
    assert_eq!(c.who(Site::Forbidden { action: &cancel }), None, "the engine lists no hand card either");
}

/// Seat `actor`'s order question of two Nico Robins (P-111: "rest 1 of your DON!! instead") with no
/// active DON!!, whose click starts nothing (game 137 at 138).
fn order_of_nicos() -> Case {
    let mut c = Case::new(1000006, 7);
    let i = c.index;
    let m = &mut c.rec.moves[i];
    m.state["effect"] = Value::Null;
    m.state["action_choices"] = json!([{"id": "P-111"}, {"id": "P-111"}]);
    m.actions = vec![json!({"kind": "click", "card": 1000000}), json!({"kind": "click", "card": 1000001})];
    m.chosen = 0;
    c.rec.moves[i + 1].state["effect"] = Value::Null;
    let actor = c.recorded["actor"].as_u64().expect("an actor") as usize;
    c.recorded["players"][actor]["don_active"] = json!(0);
    c
}

#[test]
fn d039_skips_an_order_question_of_replacements_that_can_not_pay_and_says_how_many_decisions() {
    let c = order_of_nicos();
    assert_eq!(c.who(Site::RecordedOnly), Some("D039"));
    let ctx = c.ctx(Site::RecordedOnly);
    assert_eq!(shared().skip_recorded(&ctx), Some(("D039", 1)));
}

#[test]
fn d039_refuses_what_is_almost_the_case() {
    let none = |c: &Case| c.who(Site::RecordedOnly);
    let mut c = order_of_nicos();
    let actor = c.recorded["actor"].as_u64().expect("an actor") as usize;
    c.recorded["players"][actor]["don_active"] = json!(1);
    assert_eq!(none(&c), None, "1 active DON!! pays");
    let mut c = order_of_nicos();
    let i = c.index;
    c.rec.moves[i].state["action_choices"] = json!([{"id": "P-111"}, {"id": "OP17-045"}]);
    assert_eq!(none(&c), None, "Kyo's price is cards");
    let mut c = order_of_nicos();
    let i = c.index;
    c.rec.moves[i + 1].state["players"][0]["leader"]["id"] = json!("P-111");
    c.rec.moves[i + 1].state["effect"] = json!({"card": 1, "step": 0, "targets": []});
    assert_eq!(none(&c), None, "the click started the Nico Robin's own effect");
    assert_eq!(order_of_nicos().who(Site::WholeDecision), None, "only a question the engine never asks");
}

/// The same order question for replacements whose price is in the open (wave 6): Kaido with no DON!! on
/// the field at all, Mr.3 with 2 cards in the trash, Cracker with no Life, Fukaboshi with his Leader rested.
#[test]
fn d039_also_skips_the_order_question_of_replacements_whose_open_price_cannot_be_paid() {
    let with = |ids: [&str; 2], f: &dyn Fn(&mut Value, usize)| {
        let mut c = order_of_nicos();
        let i = c.index;
        c.rec.moves[i].state["action_choices"] = json!([{"id": ids[0]}, {"id": ids[1]}]);
        let actor = c.recorded["actor"].as_u64().expect("an actor") as usize;
        f(&mut c.recorded, actor);
        c
    };
    let no_don = |t: &mut Value, a: usize| {
        t["players"][a]["don_active"] = json!(0);
        t["players"][a]["don_rested"] = json!(0);
        for z in ["leader", "characters"] {
            if let Some(cards) = t["players"][a][z].as_array_mut() {
                cards.iter_mut().for_each(|c| c["don"] = json!(0));
            } else if !t["players"][a][z].is_null() {
                t["players"][a][z]["don"] = json!(0);
            }
        }
    };
    let c = with(["EB04-030", "EB04-031"], &no_don);
    assert_eq!(c.who(Site::RecordedOnly), Some("D039"), "Kaido and King with no DON!! to return");
    let c = with(["EB04-030", "EB04-031"], &|t, a| {
        no_don(t, a);
        t["players"][a]["don_rested"] = json!(1);
    });
    assert_eq!(c.who(Site::RecordedOnly), None, "a rested DON!! can be returned");
    let c = with(["OP14-092", "OP14-092"], &|t, a| t["players"][a]["trash"] = json!([card_json(5, "OP02-060", false), card_json(6, "OP02-060", false)]));
    assert_eq!(c.who(Site::RecordedOnly), Some("D039"), "Mr.3 with 2 cards in the trash");
    let c = with(["ST20-002", "ST20-002"], &|t, a| t["players"][a]["life"] = json!([]));
    assert_eq!(c.who(Site::RecordedOnly), Some("D039"), "Cracker with no Life");
    let c = with(["ST20-002", "ST20-002"], &|t, a| t["players"][a]["life"] = json!([card_json(7, "OP02-061", false)]));
    assert_eq!(c.who(Site::RecordedOnly), None, "Cracker with a Life card");
}

// D040 -------------------------------------------------------------------------------------------

/// The Counter Step with no effect in the recording, and the engine asking the [On K.O.] of `id`,
/// a card that is in seat 1's trash in the recorded table.
fn counter_ko(id: &str) -> Case {
    let mut c = buggy_main();
    c.recorded["phase"] = json!("Attack_WaitOnCounters");
    c.engine["phase"] = json!("Attack_WaitOnCounters");
    c.recorded["effect"] = Value::Null;
    c.recorded["players"][1]["trash"] = json!([card_json(-350, id, false)]);
    c.effect = Some(EngineEffect { card: -350, card_id: id.to_owned(), action: 0, step: 0, targets: Vec::new() });
    let i = c.index;
    c.rec.moves[i + 1].state["effect"] = json!({"card": -350, "step": 0, "targets": []});
    c.rec.moves[i - 1].state["players"][1]["characters"] = json!([card_json(-350, id, false)]);
    // The decision before: seat 0's [Counter] Event ST10-015 (uid 350, step 1) is running. This one:
    // the attacker (seat 1) is shown the Counter Step with ResolveAttack, as in the four games.
    let before = &mut c.rec.moves[i - 1].state;
    before["phase"] = json!("Attack_WaitOnCounters");
    before["effect"] = json!({"card": 350, "step": 1, "targets": []});
    before["players"][0]["trash"] = json!([card_json(350, "ST10-015", false)]);
    let now = &mut c.rec.moves[i];
    now.state["phase"] = json!("Attack_WaitOnCounters");
    now.state["effect"] = Value::Null;
    now.state["action_choices"] = json!([]);
    now.state["attacker"] = json!(-250);
    now.actions = vec![json!({"kind": "button", "button": "ResolveAttack", "choice": -1})];
    now.actor = Seat::P1;
    c
}

#[test]
fn d040_stops_a_game_where_the_sim_starts_an_on_ko_effect_one_frame_late() {
    let c = counter_ko("P-146");
    assert_eq!(c.who(Site::WholeDecision), Some("D040"));
    assert!(shared().stops_game("D040"));
}

#[test]
fn d040_refuses_what_is_almost_the_case() {
    let none = |c: &Case| c.who(Site::WholeDecision);
    assert_eq!(none(&counter_ko("OP02-060")), None, "a card with no [On K.O.]");
    let mut c = counter_ko("P-146");
    c.recorded["phase"] = json!("Attack_WaitOnBlocker");
    c.engine["phase"] = json!("Attack_WaitOnBlocker");
    assert_eq!(none(&c), None, "another step of the battle");
    let mut c = counter_ko("P-146");
    c.recorded["effect"] = json!({"card": -350, "step": 0, "targets": []});
    assert_eq!(none(&c), None, "the recording asks it too");
    let mut c = counter_ko("P-146");
    c.recorded["players"][1]["trash"] = json!([]);
    assert_eq!(none(&c), None, "the card is not in a trash");
    let mut c = counter_ko("P-146");
    c.effect = None;
    assert_eq!(none(&c), None, "the engine asks no effect");
    let mut c = counter_ko("P-146");
    let i = c.index;
    c.rec.moves[i - 1].state["players"][1]["characters"] = json!([]);
    c.rec.moves[i - 1].state["players"][1]["trash"] = json!([card_json(-350, "P-146", false)]);
    assert_eq!(none(&c), None, "the card was in the trash at the decision before: not K.O.'d just now");
    let mut c = counter_ko("P-146");
    let i = c.index;
    c.rec.moves[i + 1].state["effect"] = Value::Null;
    assert_eq!(none(&c), None, "the recording never asks the effect of that card later");
    let mut c = counter_ko("P-146");
    let i = c.index;
    c.rec.moves[i + 1].state["effect"] = json!({"card": -360, "step": 0, "targets": []});
    assert_eq!(none(&c), None, "another card's effect is asked later");
    let mut c = counter_ko("P-146");
    let i = c.index;
    c.rec.moves[i - 1].state["effect"] = Value::Null;
    assert_eq!(none(&c), None, "no Event was resolving at the decision before");
    let mut c = counter_ko("P-146");
    let i = c.index;
    c.rec.moves[i - 1].state["players"][0]["trash"] = json!([card_json(350, "OP06-062", false)]);
    assert_eq!(none(&c), None, "a Character's effect was resolving, not a [Counter] Event's");
    let mut c = counter_ko("P-146");
    let i = c.index;
    c.rec.moves[i - 1].state["players"][0]["trash"] = json!([card_json(-360, "ST10-015", false)]);
    c.rec.moves[i - 1].state["effect"]["card"] = json!(-360);
    assert_eq!(none(&c), None, "the Event is the K.O.'d card's owner's own");
    let mut c = counter_ko("P-146");
    let i = c.index;
    c.rec.moves[i + 1].state["effect"] = Value::Null;
    let n = c.rec.moves.len();
    c.rec.moves[n - 1].state["effect"] = json!({"card": -350, "step": 0, "targets": []});
    assert!(n > i + 2);
    assert_eq!(none(&c), None, "the effect comes up only many decisions later");
    let mut c = counter_ko("P-146");
    let i = c.index;
    c.rec.moves[i].actor = Seat::P0;
    assert_eq!(none(&c), None, "not the attacker's window");
}

// D041 ----------------------------------------------------------------------------------------

/// Vinsmoke Judge's [On Play] at its "DON!! -1" step (step 0) with nothing chosen, its owner
/// holding `hand` cards and the engine running no effect (game 94 at 55).
fn judge_opened(hand: usize) -> Case {
    let mut c = Case::new(1000006, 7);
    let i = c.index;
    c.recorded["players"][0]["leader"]["id"] = json!("OP06-062");
    c.recorded["actor"] = json!(0);
    c.recorded["effect"] = json!({"card": 1, "step": 0, "targets": []});
    c.recorded["players"][0]["hand"] = json!((0..hand).map(|k| card_json(100 + k as i64, "OP02-060", false)).collect::<Vec<_>>());
    c.rec.moves[i].state["effect"] = c.recorded["effect"].clone();
    c.effect = None;
    c
}

#[test]
fn d041_stops_a_game_where_the_sim_opens_an_on_play_the_hand_cant_pay() {
    let c = judge_opened(1);
    assert_eq!(c.who(Site::RecordedOnly), Some("D041"));
    assert!(shared().stops_game("D041"));
    let ctx = c.ctx(Site::RecordedOnly);
    assert_eq!(shared().skip_recorded(&ctx), Some(("D041", 1)));
    assert_eq!(shared().skip_recorded_needs(&ctx), Some(8));
}

#[test]
fn d041_refuses_what_is_almost_the_case() {
    assert_eq!(judge_opened(2).who(Site::RecordedOnly), None, "2 cards pay");
    let mut c = judge_opened(1);
    c.recorded["effect"]["targets"] = json!([10005]);
    assert_eq!(c.who(Site::RecordedOnly), None, "a DON!! is chosen already: the engine's own question");
    let mut c = judge_opened(1);
    c.effect = Some(EngineEffect { card: 1, card_id: "OP06-062".to_owned(), action: 0, step: 0, targets: Vec::new() });
    assert_eq!(c.who(Site::RecordedOnly), None, "the engine runs it too");
    let mut c = judge_opened(1);
    c.recorded["effect"]["step"] = json!(1);
    assert_eq!(c.who(Site::RecordedOnly), None, "the hand step is not the opening");
    let mut c = judge_opened(1);
    c.recorded["players"][0]["leader"]["id"] = json!("OP09-072");
    assert_eq!(c.who(Site::RecordedOnly), None, "OP09-072 is stopped by the sim itself (HandXOrMore)");
    assert_eq!(judge_opened(1).who(Site::WholeDecision), None, "only a decision the engine never asks");
}

// D042: the Select button of a redirect with nothing chosen ---------------------------------------

/// OP14-060 Doflamingo as Leader of seat 0, at the redirect's choice (step 1) after the DON!! was
/// returned (games 1, 5, 8 and 314 more of the 900 of 2026-12-21).
fn redirect_choice(id: &str, step: u64) -> Case {
    let mut c = buggy_main();
    for t in [&mut c.recorded, &mut c.engine] {
        t["players"][0]["leader"]["id"] = json!(id);
        t["effect"] = json!({"card": 1, "step": step, "targets": [10003]});
    }
    c.options = vec![Action::Pick(1)];
    c
}

fn select_friendly() -> Value {
    json!({"kind": "button", "button": "SelectFriendlyTargets", "choice": 0})
}

#[test]
fn d042_excuses_the_select_button_of_a_redirect_with_nothing_chosen_and_stops_a_game_that_presses_it() {
    for (id, step) in [("OP14-060", 1), ("OP16-080", 1), ("EB01-038", 3)] {
        let c = redirect_choice(id, step);
        assert_eq!(c.who(Site::RecordedExtra { action: &select_friendly() }), Some("D042"), "{id}");
        assert_eq!(c.who(Site::Forbidden { action: &select_friendly() }), Some("D042"), "{id}: the engine must not list it with a card to pick");
    }
    assert!(!shared().stops_game("D042"), "the listing is excused, only a press of it ends a game (follow.rs)");
}

#[test]
fn d042_refuses_what_is_almost_the_case() {
    let sel = select_friendly();
    let c = redirect_choice("OP14-060", 1);
    assert_eq!(c.who(Site::RecordedExtra { action: &json!({"kind": "button", "button": "Cancel", "choice": -1}) }), None, "another button");
    assert_eq!(c.who(Site::RecordedExtra { action: &json!({"kind": "button", "button": "SelectEnemyCharacters", "choice": 0}) }), None, "another Select");
    assert_eq!(redirect_choice("OP14-060", 0).who(Site::RecordedExtra { action: &sel }), None, "the DON!! step has no redirect");
    assert_eq!(redirect_choice("ST37-012", 1).who(Site::RecordedExtra { action: &sel }), None, "Chaka & Pell picks itself and has a way out");
    assert_eq!(redirect_choice("OP02-060", 1).who(Site::RecordedExtra { action: &sel }), None, "no redirect at all");
    let mut c = redirect_choice("OP14-060", 1);
    c.engine["effect"]["step"] = json!(0);
    assert_eq!(c.who(Site::RecordedExtra { action: &sel }), None, "the engine is at another step");
    let mut c = redirect_choice("OP14-060", 1);
    c.options = vec![select_button_action()];
    assert_eq!(c.who(Site::Forbidden { action: &sel }), None, "Select alone is what the engine shows when no card can be chosen");
}

fn select_button_action() -> Action {
    Action::Button { kind: optcg_core::actions::ButtonKind::SelectFriendlyTargets, choice: 0 }
}

// D004 and D008 widened for passives that count Life ----------------------------------------------

/// `second_mulligan()` with the first player's Leader `id`, whose passive counts Life: the engine
/// has no Life yet (power `engine_power`), the recording has the 5 placed (power `power`).
fn mulligan_with_leader(id: &str, engine_power: i64, power: i64) -> Case {
    let mut c = second_mulligan();
    let first = c.rec.first.index();
    for (t, p) in [(&mut c.recorded, power), (&mut c.engine, engine_power)] {
        t["players"][first]["leader"]["id"] = json!(id);
        t["players"][first]["leader"]["power"] = json!(p);
        t["turn_player"] = json!(first);
    }
    c
}

#[test]
fn d004_counts_the_life_a_leaders_passive_reads() {
    // ST10-003 Kid, OP13-004 Sabo: "if you have 4 or more Life, this Leader gets -1000" (5 are placed).
    for id in ["ST10-003", "OP13-004"] {
        assert_eq!(mulligan_with_leader(id, 5000, 4000).who(Site::Table), Some("D004"), "{id}");
    }
    // Their power is only the count's: a Leader with no passive on Life still has to be equal.
    assert_eq!(mulligan_with_leader("OP09-042", 5000, 5000).who(Site::Table), Some("D004"));
}

#[test]
fn d004_refuses_a_power_the_count_does_not_give() {
    assert_eq!(mulligan_with_leader("ST10-003", 5000, 3000).who(Site::Table), None, "-2000 is not what 5 Life give");
    assert_eq!(mulligan_with_leader("ST10-003", 5000, 5000).who(Site::Table), None, "the 5 Life give -1000");
    assert_eq!(mulligan_with_leader("OP09-042", 5000, 4000).who(Site::Table), None, "no passive on Life: the power must be equal");
    assert_eq!(mulligan_with_leader("OP02-024", 5000, 4000).who(Site::Table), None, "a passive on Life the engine doesn't read: the power must be equal");
    // "Your turn" is the first player's at turn 0: with the other seat's turn the passive is off on both sides.
    let mut c = mulligan_with_leader("ST10-003", 5000, 5000);
    let first = c.rec.first.index();
    c.recorded["turn_player"] = json!(1 - first);
    c.engine["turn_player"] = json!(1 - first);
    assert_eq!(c.who(Site::Table), Some("D004"), "ST10-003's passive is [Your Turn]");
    let mut c = mulligan_with_leader("ST10-003", 5000, 4000);
    c.recorded["turn_player"] = json!(1 - first);
    c.engine["turn_player"] = json!(1 - first);
    assert_eq!(c.who(Site::Table), None, "not the owner's turn, so no -1000");
}

#[test]
fn d004_counts_the_power_of_a_character_that_reads_life_too() {
    // OP13-004 as a Character of the first player's (synthetic): -1000 with the 5 placed Life.
    let mut c = second_mulligan();
    let first = c.rec.first.index();
    for (t, power) in [(&mut c.recorded, 4000), (&mut c.engine, 5000)] {
        t["players"][first]["characters"] = json!([card_json(110, "OP13-004", false)]);
        t["players"][first]["characters"][0]["power"] = json!(power);
    }
    assert_eq!(c.who(Site::Table), Some("D004"));
    c.engine["players"][first]["characters"][0]["power"] = json!(6000);
    assert_eq!(c.who(Site::Table), None, "+2000 is not the count's");
}

/// OP12-100 Sabo as a Character of the first player's (synthetic): "If you have 3 or less Life cards,
/// this Character gains [Blocker] and +3 cost". The engine has no Life yet (cost 8), the recording the
/// 5 placed (cost 5): only that whole change is the count's (wave 5, `LifeXOrLess`).
#[test]
fn d004_counts_a_passive_that_turns_off_with_the_life_placed() {
    let sabo = |engine: i64, recorded: i64| {
        let mut c = second_mulligan();
        let first = c.rec.first.index();
        for (t, cost) in [(&mut c.recorded, recorded), (&mut c.engine, engine)] {
            t["players"][first]["characters"] = json!([card_json(110, "OP12-100", false)]);
            t["players"][first]["characters"][0]["cost"] = json!(cost);
        }
        c
    };
    assert_eq!(sabo(8, 5).who(Site::Table), Some("D004"));
    assert_eq!(sabo(8, 6).who(Site::Table), None, "-2 is not the count's");
    assert_eq!(sabo(8, 8).who(Site::Table), None, "the 5 placed Life take the +3 away");
}

/// `trigger_prompt()` with `id` as the hit player's only Character, the hit player having `engine_life`
/// Life cards for the engine and one fewer for the recording; the Character's cost is `engine` for the
/// engine and `recorded` in the recording, and it is negated when `silenced`.
fn trigger_with_character(id: &str, engine_life: usize, engine: i64, recorded: i64, silenced: bool) -> Case {
    let mut c = trigger_prompt();
    let w = c.recorded["actor"].as_u64().unwrap() as usize;
    let more = c.engine["players"][w]["life"].as_array().unwrap().len() - engine_life;
    c.engine["players"][w]["life"].as_array_mut().unwrap().drain(..more);
    c.recorded["players"][w]["life"].as_array_mut().unwrap().drain(..more);
    for (t, cost) in [(&mut c.engine, engine), (&mut c.recorded, recorded)] {
        let mut card = card_json(77, id, false);
        card["cost"] = json!(cost);
        card["silenced"] = json!(silenced);
        t["players"][w]["characters"] = json!([card]);
    }
    c
}

/// EB04-061 Monkey.D.Luffy: "If you have 1 or less Life cards, give this card in your hand -1 cost."
/// It shows in a hand, which a table lists at the printed cost, so it is invisible there like [Blocker]
/// (review I3): the first recording with him on the hit player's field must not stop. Another cost
/// on the field is still refused.
#[test]
fn d008_does_not_stop_for_a_passive_that_only_changes_a_cost_in_the_hand() {
    assert_eq!(trigger_with_character("EB04-061", 2, 10, 10, false).who(Site::Table), Some("D008"));
    assert_eq!(trigger_with_character("EB04-061", 4, 10, 10, false).who(Site::Table), Some("D008"), "at any count");
    assert_eq!(trigger_with_character("EB04-061", 2, 10, 9, false).who(Site::Table), None, "a field cost that moved is not the hand's");
    assert_eq!(trigger_with_character("EB04-061", 2, 10, 8, false).who(Site::Table), None);
}

/// A negated card has none of its passives, so the Life count gives it nothing (review M7): OP12-100's
/// +3 cost is not there negated, in the recording or after a hit.
#[test]
fn d008_and_d004_respect_a_negated_card() {
    assert_eq!(trigger_with_character("OP12-100", 4, 5, 5, true).who(Site::Table), Some("D008"), "negated: no +3 at 3 Life");
    assert_eq!(trigger_with_character("OP12-100", 4, 5, 8, true).who(Site::Table), None, "a +3 on a negated card is something else");
    assert_eq!(trigger_with_character("OP12-100", 4, 5, 8, false).who(Site::Table), Some("D008"), "not negated: +3");
    let mulligan = |engine: i64, recorded: i64| {
        let mut c = second_mulligan();
        let first = c.rec.first.index();
        for (t, cost) in [(&mut c.recorded, recorded), (&mut c.engine, engine)] {
            let mut card = card_json(110, "OP12-100", false);
            card["cost"] = json!(cost);
            card["silenced"] = json!(true);
            t["players"][first]["characters"] = json!([card]);
        }
        c
    };
    assert_eq!(mulligan(5, 5).who(Site::Table), Some("D004"), "negated: the same at 0 and 5 Life");
    assert_eq!(mulligan(8, 5).who(Site::Table), None, "the engine's +3 on a negated card is not the count's");
}

/// `trigger_prompt()` with the hit player's Leader `id` and 4 Life on the engine's side, 3 on the
/// recording's (the hit card is in the hand there).
fn trigger_with_leader(id: &str, engine_power: i64, power: i64) -> Case {
    let mut c = trigger_prompt();
    let who = c.recorded["actor"].as_u64().expect("actor") as usize;
    let mut life = c.engine["players"][who]["life"].as_array().expect("life").clone();
    life.drain(..life.len() - 4);
    c.recorded["players"][who]["life"] = json!(life[..3]);
    c.engine["players"][who]["life"] = json!(life);
    for (t, p) in [(&mut c.recorded, power), (&mut c.engine, engine_power)] {
        t["players"][who]["leader"]["id"] = json!(id);
        t["players"][who]["leader"]["power"] = json!(p);
    }
    c
}

#[test]
fn d008_counts_the_life_a_leaders_passive_reads() {
    // OP13-004 Sabo: with 4 or more Life -1000. The hit card is in the hand for the recording: 3 Life.
    assert_eq!(trigger_with_leader("OP13-004", 4000, 5000).who(Site::Table), Some("D008"));
    assert_eq!(trigger_with_leader("ST10-003", 4000, 5000).who(Site::Table), None, "ST10-003's passive is [Your Turn] and the hit seat isn't on turn");
    assert_eq!(trigger_with_leader("OP13-004", 4000, 4000).who(Site::Table), None, "the 3 Life don't give the -1000 any more");
    assert_eq!(trigger_with_leader("OP13-004", 4000, 6000).who(Site::Table), None, "+2000 is not the count's");
    assert_eq!(trigger_with_leader("OP09-042", 4000, 5000).who(Site::Table), None, "no passive on Life");
    assert_eq!(trigger_with_leader("OP09-042", 4000, 4000).who(Site::Table), Some("D008"), "equal tables, as before");
}

// D047: Select pressed with nothing chosen at a required step ends the sim's effect ---------------

/// Gum Gum Giant (OP09-078, here as seat 0's Leader card) at its step 3, "up to 1 of your Leader or
/// Character cards gains +4000", where the player pressed Select with nothing chosen (games 93, 133,
/// 186 and 213 of the 900 of 2026-12-21): the sim ends the effect, the engine goes on to "draw 2
/// cards", which the recording's deck still holds.
fn select_with_nothing_chosen() -> Case {
    let mut c = buggy_main();
    let i = c.index;
    let select = json!({"kind": "button", "button": "SelectFriendlyTargets", "choice": 0});
    let before = &mut c.rec.moves[i - 1];
    before.state["effect"] = json!({"card": 1, "step": 3, "targets": [60]});
    before.state["players"][0]["leader"]["id"] = json!("OP09-078");
    before.state["actor"] = json!(0);
    before.actions = vec![select, json!({"kind": "click", "card": 1})];
    before.chosen = 0;
    let drawn = [card_json(900, "OP02-060", false), card_json(901, "OP02-060", false)];
    for t in [&mut c.recorded, &mut c.engine] {
        t["players"][0]["leader"]["id"] = json!("OP09-078");
    }
    // The deck is listed bottom first, so the first card drawn (900) is the last in it.
    for d in drawn.iter().rev() {
        c.recorded["players"][0]["deck"].as_array_mut().unwrap().push(d.clone());
    }
    for d in &drawn {
        c.engine["players"][0]["hand"].as_array_mut().unwrap().push(d.clone());
    }
    c
}

#[test]
fn d047_stops_a_game_where_the_sim_ended_the_effect_at_a_select_with_nothing_chosen() {
    let c = select_with_nothing_chosen();
    assert_eq!(c.who(Site::WholeDecision), Some("D047"));
    assert!(shared().stops_game("D047"));
}

#[test]
fn d047_refuses_what_is_almost_the_case() {
    let none = |c: &Case| c.who(Site::WholeDecision);
    let mut c = select_with_nothing_chosen();
    c.engine["players"][0]["hand"].as_array_mut().unwrap().push(card_json(902, "OP02-060", false));
    assert_eq!(none(&c), None, "the engine drew a third card the card never asks");
    let mut c = select_with_nothing_chosen();
    c.recorded["players"][0]["deck"].as_array_mut().unwrap().pop();
    assert_eq!(none(&c), None, "a drawn card the recording's deck doesn't hold");
    let mut c = select_with_nothing_chosen();
    c.engine["players"][1]["don_active"] = json!(99);
    assert_eq!(none(&c), None, "something else differs");
    let mut c = select_with_nothing_chosen();
    let i = c.index;
    c.rec.moves[i - 1].actions[0] = json!({"kind": "click", "card": 1});
    assert_eq!(none(&c), None, "the move before was not a button");
    let mut c = select_with_nothing_chosen();
    let i = c.index;
    c.rec.moves[i - 1].state["effect"]["step"] = json!(2);
    assert_eq!(none(&c), None, "step 2 is no required step of targets");
    let mut c = select_with_nothing_chosen();
    for t in [&mut c.recorded, &mut c.engine] {
        t["effect"] = json!({"card": 1, "step": 4, "targets": []});
    }
    assert_eq!(none(&c), None, "the recording still runs the effect");
    let mut c = select_with_nothing_chosen();
    let i = c.index;
    c.rec.moves[i - 1].state["players"][0]["leader"]["id"] = json!("OP02-060");
    assert_eq!(none(&c), None, "a card with no such steps");
}

// D048: an [On K.O.] of the attacker's card, started in the Block Step's window -------------------

/// The recording at game 251 decision 51 of the 900 of 2026-12-21: the defender's Mr. 9
/// (EB01-037, [On Your Opponent's Attack]) has K.O.'d the attacker's OP17-012 (uid 160, seat 0), the
/// recording shows the attacker the leftover `SelectEnemyCharacters` button in `Attack_BeforeBlocker`,
/// and asks the [On K.O.] at the next decision. The engine asks it at once, in `Attack_WaitOnBlocker`.
fn block_step_window() -> Case {
    let mut c = counter_ko("OP06-027");
    let i = c.index;
    let select = json!({"kind": "button", "button": "SelectEnemyCharacters", "choice": 0});
    // The card is seat 0's now (K.O.'d by seat 1's effect), and the card that K.O.'d it is Mr. 9 (-500).
    c.rec.moves[i - 1].state["players"][1]["characters"] = json!([]);
    c.rec.moves[i - 1].state["players"][0]["characters"] = json!([card_json(160, "OP06-027", false)]);
    c.rec.moves[i - 1].state["players"][1]["trash"] = json!([card_json(-500, "EB01-037", false)]);
    c.rec.moves[i - 1].state["phase"] = json!("Attack_WaitOnBlocker");
    c.rec.moves[i - 1].state["effect"] = json!({"card": -500, "step": 1, "targets": []});
    c.rec.moves[i - 1].actions = vec![select.clone(), json!({"kind": "click", "card": 160})];
    c.rec.moves[i - 1].chosen = 1;
    let now = &mut c.rec.moves[i];
    now.state["phase"] = json!("Attack_BeforeBlocker");
    now.state["effect"] = Value::Null;
    now.state["action_choices"] = json!([]);
    now.actions = vec![select];
    now.chosen = 0;
    now.actor = Seat::P0;
    c.rec.moves[i + 1].state["effect"] = json!({"card": 160, "step": 0, "targets": []});
    c.recorded["phase"] = json!("Attack_BeforeBlocker");
    c.recorded["effect"] = Value::Null;
    for t in [&mut c.recorded, &mut c.engine] {
        t["players"][0]["trash"] = json!([card_json(160, "OP06-027", false)]);
    }
    c.engine["phase"] = json!("Attack_WaitOnBlocker");
    c.engine["players"] = c.recorded["players"].clone();
    c.effect = Some(EngineEffect { card: 160, card_id: "OP06-027".to_owned(), action: 0, step: 0, targets: Vec::new() });
    c
}

#[test]
fn d048_stops_a_game_where_the_sim_starts_an_on_ko_effect_in_the_block_steps_window() {
    let c = block_step_window();
    assert_eq!(c.who(Site::WholeDecision), Some("D048"));
    assert!(shared().stops_game("D048"));
}

#[test]
fn d048_refuses_what_is_almost_the_case() {
    let none = |c: &Case| c.who(Site::WholeDecision);
    let mut c = block_step_window();
    let i = c.index;
    c.rec.moves[i - 1].state["effect"] = Value::Null;
    assert_eq!(none(&c), None, "no [On Your Opponent's Attack] effect ran at the decision before");
    let mut c = block_step_window();
    let i = c.index;
    c.rec.moves[i - 1].state["players"][1]["trash"] = json!([card_json(-500, "OP02-060", false)]);
    assert_eq!(none(&c), None, "the effect that ran has no [On Your Opponent's Attack]");
    let mut c = block_step_window();
    let i = c.index;
    c.rec.moves[i + 1].state["effect"] = Value::Null;
    assert_eq!(none(&c), None, "the recording never asks the effect next");
    let mut c = block_step_window();
    let i = c.index;
    c.rec.moves[i].actions = vec![json!({"kind": "click", "card": 1})];
    assert_eq!(none(&c), None, "the recorded decision isn't a leftover button");
    let mut c = block_step_window();
    c.recorded["phase"] = json!("Attack_WaitOnBlocker");
    assert_eq!(none(&c), None, "the recording is in the same step as the engine");
    let mut c = block_step_window();
    c.engine["phase"] = json!("Attack_WaitOnCounters");
    assert_eq!(none(&c), None, "the engine is not in the Block Step");
    let mut c = block_step_window();
    let i = c.index;
    for p in 0..2 {
        for z in ["characters", "hand", "trash", "deck", "life", "stage"] {
            if let Some(list) = c.rec.moves[i - 1].state["players"][p][z].as_array_mut() {
                list.retain(|card| card["uid"] != json!(160));
            }
        }
    }
    assert_eq!(none(&c), None, "the card isn't anywhere in the table before");
    let mut c = block_step_window();
    let i = c.index;
    c.rec.moves[i - 1].state["players"][1]["characters"] = json!([card_json(-160, "OP06-027", false)]);
    c.rec.moves[i - 1].state["players"][0]["characters"] = json!([]);
    c.rec.moves[i - 1].state["effect"] = json!({"card": -500, "step": 1, "targets": []});
    c.effect = Some(EngineEffect { card: -160, card_id: "OP06-027".to_owned(), action: 0, step: 0, targets: Vec::new() });
    c.rec.moves[i + 1].state["effect"] = json!({"card": -160, "step": 0, "targets": []});
    assert_eq!(none(&c), None, "the waiting effect is the resolving effect owner's own, not the other seat's");
}

#[test]
fn d048_is_any_effect_of_the_attackers_that_was_waiting() {
    // Game 169: EB04-035's effect, set off by the attacker's own DON!! return, is asked a frame late.
    let mut c = block_step_window();
    let i = c.index;
    c.effect = Some(EngineEffect { card: 160, card_id: "OP02-060".to_owned(), action: 0, step: 0, targets: Vec::new() });
    assert_eq!(c.who(Site::WholeDecision), Some("D048"), "{i}");
}

#[test]
fn d048_asks_for_equal_tables_of_both_players() {
    let mut c = block_step_window();
    assert_eq!(c.who(Site::WholeDecision), Some("D048"));
    c.engine["players"][1]["don_active"] = json!(99);
    assert_eq!(c.who(Site::WholeDecision), None, "the DON!! differ: the engine carried the defender's effect out wrongly");
    let mut c = block_step_window();
    c.recorded["players"][0]["characters"] = json!([card_json(170, "OP02-060", false)]);
    c.engine["players"][0]["characters"] = json!([]);
    assert_eq!(c.who(Site::WholeDecision), None, "the engine K.O.'d another Character too");
}

#[test]
fn d047_takes_only_the_top_cards_and_no_price_step() {
    let mut c = select_with_nothing_chosen();
    let deck = c.recorded["players"][0]["deck"].as_array_mut().unwrap();
    let last = deck.pop().unwrap();
    deck.insert(0, last);
    assert_eq!(c.who(Site::WholeDecision), None, "one drawn card is from the bottom of the deck");
    // OP09-072's [On Play] step 2 trashes a hand card, the second part of a price, and a Select
    // there is offered only with no card left to pick: an engine that draws without the trash is wrong.
    let mut c = select_with_nothing_chosen();
    let i = c.index;
    c.rec.moves[i - 1].state["players"][0]["leader"]["id"] = json!("OP09-072");
    c.rec.moves[i - 1].state["effect"]["step"] = json!(2);
    c.rec.moves[i - 1].actions[0]["button"] = json!("SelectTrashTargets");
    for t in [&mut c.recorded, &mut c.engine] {
        t["players"][0]["leader"]["id"] = json!("OP09-072");
    }
    assert_eq!(c.who(Site::WholeDecision), None, "a price step");
}

// ---------------------------------------------------------------------------------------------
// rec-fix 6 (the 1,200 games of 2026-12-21)

/// OP07-106 Fuza: "[DON!! x1] [When Attacking] If you have 1 or less Life cards, K.O. ...". The Life count
/// in the condition of an ability that is no passive changes nothing a table shows, so it must not stop
/// D008 from reading the passives that do (48 of the 1,200 games stopped here).
#[test]
fn d008_ignores_a_life_condition_of_an_ability_that_is_no_passive() {
    let with_fuza = || {
        let mut c = trigger_prompt();
        let w = c.recorded["actor"].as_u64().unwrap() as usize;
        for t in [&mut c.engine, &mut c.recorded] {
            t["players"][w]["characters"] = json!([card_json(77, "OP07-106", false)]);
        }
        (c, w)
    };
    let (c, _) = with_fuza();
    assert_eq!(c.who(Site::Table), Some("D008"));
    let (mut c, w) = with_fuza();
    c.engine["players"][w]["don_active"] = json!(99);
    assert_eq!(c.who(Site::Table), None, "another difference beside the hit card");
}

/// OP11-110 Fukaboshi: "If this Character would be K.O.'d, you may rest 1 of your [Fish-Man Island] or your
/// [Shirahoshi] Leader instead." The sim asks the replacement whatever the owner's Leader and Stage are; the
/// engine asks it only with an active card of one of the two names to rest (D016).
#[test]
fn d016_skips_fukaboshis_prompt_with_no_leader_or_stage_to_rest() {
    assert_eq!(own_prompt("OP11-110", 5).who(Site::RecordedOnly), Some("D016"), "Rocks' Leader is neither");
    let mut c = own_prompt("OP11-110", 5);
    c.recorded["players"][1]["leader"]["id"] = json!("OP11-022");
    assert_eq!(c.who(Site::RecordedOnly), None, "an active [Shirahoshi] Leader to rest: both ask");
    c.recorded["players"][1]["leader"]["rested"] = json!(true);
    assert_eq!(c.who(Site::RecordedOnly), Some("D016"), "a rested Leader can't be rested again");
    let mut c = own_prompt("OP11-110", 5);
    c.recorded["players"][1]["stage"] = json!([card_json(60, "OP11-117", false)]);
    assert_eq!(c.who(Site::RecordedOnly), None, "an active [Fish-Man Island] Stage to rest");
    c.recorded["players"][1]["stage"][0]["rested"] = json!(true);
    assert_eq!(c.who(Site::RecordedOnly), Some("D016"), "a rested Stage can't be rested again");
    let mut c = own_prompt("OP11-110", 5);
    c.rec.moves[8].chosen = 1;
    assert_eq!(c.who(Site::RecordedOnly), None, "the owner picks a card: not a Cancel");
}

/// OP16-033 Morley and OP15-035 Laboon: "you may rest 2 of your cards instead". The sim asks it whatever the owner
/// has active, the Select button picks what there is and Cancel ends it (run 2 game 29 at 190, run 3 game 69 at 122,
/// run 8 game 78 at 155); the engine asks it only with 2 cards (Leader, Stage, Characters, DON!!) to rest.
fn rest_two_prompt(id: &str, standing: usize, don_active: u64) -> Case {
    let mut c = own_prompt(id, 5);
    let p = &mut c.recorded["players"][1];
    p["leader"]["rested"] = json!(true);
    p["stage"] = json!([]);
    p["don_active"] = json!(don_active);
    let first = p["characters"][0].clone();
    let characters = p["characters"].as_array_mut().unwrap();
    while characters.len() < 3 {
        let mut more = first.clone();
        more["uid"] = json!(-500 - characters.len() as i64);
        characters.push(more);
    }
    for (k, ch) in characters.iter_mut().enumerate() {
        ch["rested"] = json!(k >= standing);
    }
    c
}

#[test]
fn d016_skips_the_prompt_of_a_card_that_rests_two_when_the_owner_has_fewer_to_rest() {
    for id in ["OP16-033", "OP15-035"] {
        assert_eq!(rest_two_prompt(id, 0, 0).who(Site::RecordedOnly), Some("D016"), "{id}: nothing active");
        assert_eq!(rest_two_prompt(id, 1, 0).who(Site::RecordedOnly), Some("D016"), "{id}: one Character");
        assert_eq!(rest_two_prompt(id, 0, 1).who(Site::RecordedOnly), Some("D016"), "{id}: one DON!!");
        assert_eq!(rest_two_prompt(id, 1, 1).who(Site::RecordedOnly), None, "{id}: a Character and a DON!! make two");
        assert_eq!(rest_two_prompt(id, 0, 2).who(Site::RecordedOnly), None, "{id}: two DON!!");
        assert_eq!(rest_two_prompt(id, 2, 0).who(Site::RecordedOnly), None, "{id}: two Characters");
    }
    let mut c = rest_two_prompt("OP16-033", 0, 1);
    c.recorded["players"][1]["leader"]["rested"] = json!(false);
    assert_eq!(c.who(Site::RecordedOnly), None, "an active Leader and a DON!! make two");
    let mut c = rest_two_prompt("OP16-033", 0, 1);
    c.recorded["players"][1]["stage"] = json!([card_json(60, "OP11-117", false)]);
    assert_eq!(c.who(Site::RecordedOnly), None, "an active Stage and a DON!! make two");
    let mut c = rest_two_prompt("OP16-033", 0, 1);
    c.rec.moves[8].chosen = 1;
    assert_eq!(c.who(Site::RecordedOnly), None, "the owner picks a card: not a Cancel");
    let mut c = rest_two_prompt("OP16-033", 0, 0);
    c.effect = Some(EngineEffect { card: -80, card_id: "OP16-033".to_owned(), action: 1, step: 0, targets: Vec::new() });
    assert_eq!(c.who(Site::RecordedOnly), None, "the engine asks it too");
    assert_eq!(rest_two_prompt("OP02-060", 0, 0).who(Site::RecordedOnly), None, "a card with no such replacement");
}

/// OP05-082 Shirahoshi of seat 0 at the main phase, marked "can't be rested" by the engine itself: seat 1's OP16-032
/// Boa Hancock was played on a real game and chose it (D044). Returns the case and the Shirahoshi's uid in the game.
fn shirahoshi_marked() -> (Case, i64, i64) {
    use optcg_core::actions::ButtonKind;
    use optcg_core::testing::{Scenario, uid};
    let deck = ["OP02-060"; 12];
    let mut g = Scenario::new(optcg_cards::testing::set_db("1.46b"), ["OP17-039", "OP09-042"])
        .turn(3, Seat::P1)
        .deck(Seat::P0, &deck)
        .deck(Seat::P1, &deck)
        .life(Seat::P0, &["OP02-060"])
        .life(Seat::P1, &["OP02-060"])
        .don(Seat::P0, 10, 0, 0)
        .don(Seat::P1, 10, 0, 0)
        .hand(Seat::P1, &["OP16-032"])
        .field(Seat::P0, &["OP05-082", "OP05-082"])
        .build();
    let boa = uid(&g, Seat::P1, ZoneKind::Hand, "OP16-032");
    let both: Vec<Uid> = g.zone(Seat::P0, ZoneKind::Characters).into_iter().map(|(u, _)| u).collect();
    g.apply(&Action::Deploy(boa)).expect("deploys");
    for _ in 0..6 {
        if g.effect().is_none() {
            break;
        }
        let o = g.decision().options.clone();
        let a = if o.contains(&Action::Pick(both[0])) { Action::Pick(both[0]) } else { o.iter().copied().find(|a| !matches!(a, Action::Button { kind: ButtonKind::Cancel, .. })).unwrap_or(o[0]) };
        g.apply(&a).expect("answers");
    }
    assert!(g.cant_rest(both[0]) && !g.cant_rest(both[1]), "the engine marks the first copy only");
    let mut c = Case::new(1000006, 7);
    c.recorded["players"][0]["characters"] = json!([card_json(i64::from(both[0]), "OP05-082", false), card_json(i64::from(both[1]), "OP05-082", false)]);
    // The recording's own line of the mark, two decisions back (OP16-032's [On Play]).
    c.rec.moves[5].log.push("[Opponent] Boa Hancock [<mark><link=\"OP16-032\">OP16-032</link></mark>]: Shirahoshi [<mark><link=\"OP05-082\">OP05-082</link></mark>] can't be rested until next turn ends".to_owned());
    c.game = Some(g);
    (c, i64::from(both[0]), i64::from(both[1]))
}

#[test]
fn d044_excuses_the_listed_ability_of_a_card_the_engine_marks_and_no_other_case() {
    let db = optcg_cards::testing::set_db("1.46b");
    let (c, marked, unmarked) = shirahoshi_marked();
    assert_eq!(c.who_in(&db, Site::RecordedExtra { action: &ability(marked) }), Some("D044"));
    assert_eq!(c.who_in(&db, Site::Forbidden { action: &ability(marked) }), Some("D044"), "the engine listing it fails the same way");
    assert_eq!(c.who_in(&db, Site::RecordedExtra { action: &ability(unmarked) }), None, "the second copy was never marked: it can be rested");
    let mut c2 = c.clone();
    c2.game = None;
    assert_eq!(c2.who_in(&db, Site::RecordedExtra { action: &ability(marked) }), None, "no mark of the engine's");
    let mut c2 = c.clone();
    c2.rec.moves[5].log.clear();
    assert_eq!(c2.who_in(&db, Site::RecordedExtra { action: &ability(marked) }), None, "the engine's mark with no line in the recording");
    let mut c2 = c.clone();
    c2.rec.moves[5].log = vec!["[Opponent] Boa Hancock: Atlas [<mark><link=\"EB05-050\">EB05-050</link></mark>] can't be rested until next turn ends".to_owned()];
    assert_eq!(c2.who_in(&db, Site::RecordedExtra { action: &ability(marked) }), None, "the line names another card");
    let mut c2 = c.clone();
    let late = c2.recorded["turn"].as_i64().unwrap() - 2;
    c2.rec.moves[5].state["turn"] = json!(late);
    assert_eq!(c2.who_in(&db, Site::RecordedExtra { action: &ability(marked) }), None, "a line older than the turn before");
    assert!(!c.game.as_ref().unwrap().cant_rest(99_999), "a uid the engine lacks is no panic: false");
    let mut c2 = c.clone();
    c2.recorded["players"][0]["characters"][0]["rested"] = json!(true);
    assert_eq!(c2.who_in(&db, Site::RecordedExtra { action: &ability(marked) }), None, "a rested card is no case of this");
    let mut c2 = c.clone();
    c2.recorded["players"][0]["characters"][0]["id"] = json!("OP02-060");
    assert_eq!(c2.who_in(&db, Site::RecordedExtra { action: &ability(marked) }), None, "an ability that doesn't rest its card");
    let mut c2 = c.clone();
    c2.recorded["effect"] = json!({"card": marked, "step": 0, "targets": []});
    assert_eq!(c2.who_in(&db, Site::RecordedExtra { action: &ability(marked) }), None, "an effect is running");
}

/// The reviewer's two near misses of D044 (`rv7_d044_*`, rec-fix 7 review), kept as tests. A second, never marked copy can be
/// rested, so the sim and a right engine list its ability; and the mark ends with its owner's next turn.
#[test]
fn rv7_d044_refuses_a_second_copy_the_mark_never_named() {
    let db = optcg_cards::testing::set_db("1.46b");
    let (c, _, unmarked) = shirahoshi_marked();
    assert_eq!(c.who_in(&db, Site::RecordedExtra { action: &ability(unmarked) }), None, "the unmarked copy can be rested");
}

#[test]
fn rv7_d044_refuses_a_mark_that_ended_with_its_owners_last_turn() {
    let db = optcg_cards::testing::set_db("1.46b");
    let (mut c, marked, _) = shirahoshi_marked();
    let g = c.game.as_mut().expect("a game");
    for _ in 0..2 {
        g.apply(&Action::EndTurn).expect("the turn ends");
    }
    assert!(!g.cant_rest(Uid::try_from(marked).unwrap()), "the engine's own mark ended with its owner's turn");
    assert_eq!(c.who_in(&db, Site::RecordedExtra { action: &ability(marked) }), None, "the mark ended");
}

/// The reviewer's near miss of D071 (`rv7_d071_*`): the table marks sick every Character played since its owner's last
/// turn, and OP10-071's [On Your Opponent's Attack] question ("you may rest 1 DON!!") is never its [On Play].
#[test]
fn rv7_d071_never_takes_op10_071s_opponent_attack_question_for_its_on_play() {
    let mut c = foxy_prompt(0);
    c.recorded["players"][1]["leader"] = json!({});
    c.recorded["players"][1]["characters"] = json!([card_json(-90, "OP10-071", true)]);
    c.recorded["effect"] = json!({"card": -90, "step": 0, "targets": []});
    assert_eq!(c.who(Site::RecordedOnly), None, "the question is OP10-071's [On Your Opponent's Attack]");
}

/// The reviewer's near miss of D020 (`rv7_d020_*`): an [On K.O.] prompt of a card now in the trash, right after a Kyo
/// replacement that was used, is not a second replacement; D020 looks past the field only for a card a replacement
/// that ran at the decision before took off it.
#[test]
fn rv7_d020_never_takes_an_on_ko_prompt_from_the_trash_for_a_second_replacement() {
    let mut c = second_replacement("pick", "pick");
    let st = &mut c.rec.moves[8].state;
    let chars = st["players"][1]["characters"].as_array_mut().unwrap();
    let pos = chars.iter().position(|ch| ch["uid"] == json!(-80)).unwrap();
    let mut marco = chars.remove(pos);
    marco["id"] = json!("OP16-014");
    st["players"][1]["trash"].as_array_mut().unwrap().push(marco);
    c.recorded = optcg_simfmt::normalize(&c.rec.moves[8].state, c.rec.version);
    c.engine = c.recorded.clone();
    assert_eq!(c.who(Site::RecordedOnly), None, "an [On K.O.] prompt of a card in the trash");
    assert_eq!(shared().skip_recorded(&c.ctx(Site::RecordedOnly)), None, "nothing skips it");
}

/// D032: a real "return 1 or more DON!!" prompt (an effect running) is never a left-over button, and a press the
/// next decision says changed something is no left-over either.
#[test]
fn rv7_d032_refuses_a_real_don_return_and_a_press_that_did_something() {
    let mut c = Case::new(1000006, 8);
    for k in [7usize, 8] {
        let m = &mut c.rec.moves[k];
        m.state["phase"] = json!("EndingTurn");
        m.state["effect"] = Value::Null;
        m.state["action_choices"] = json!([]);
        m.actions = vec![json!({"kind": "button", "button": "SelectOptionalReturnDon", "choice": -1})];
        m.chosen = 0;
    }
    c.rec.moves[9].last_noop = Some(true);
    c.recorded = optcg_simfmt::normalize(&c.rec.moves[8].state, c.rec.version);
    c.engine = c.recorded.clone();
    c.engine["phase"] = json!("PlayerTurn_Action");
    let other = 1 - c.recorded["turn_player"].as_u64().unwrap();
    c.engine["turn_player"] = json!(other);
    let base = c.who(Site::RecordedOnly);
    let mut real = c.clone();
    real.rec.moves[8].state["effect"] = json!({"card": 30, "step": 1, "targets": []});
    real.recorded = optcg_simfmt::normalize(&real.rec.moves[8].state, real.rec.version);
    assert_ne!(real.who(Site::RecordedOnly), Some("D032"), "an effect runs: a real Select");
    let mut pressed = c.clone();
    pressed.rec.moves[9].last_noop = Some(false);
    assert_ne!(pressed.who(Site::RecordedOnly), Some("D032"), "the press changed something");
    eprintln!("rv7: the left-over itself is {base:?}");
}

/// ST11-001 Uta's [When Attacking] at step 1 ("add up to 1 {FILM} card"): the engine's only option is Done, and the
/// recorded decision is the same effect's step 2 (D074).
fn uta_with_nothing_to_take() -> Case {
    let mut c = Case::new(1000006, 8);
    let i = c.index;
    c.rec.moves[i].state["effect"] = json!({"card": -1, "step": 2, "targets": []});
    c.effect = Some(EngineEffect { card: -1, card_id: "ST11-001".to_owned(), action: 0, step: 1, targets: Vec::new() });
    c.options = vec![Action::Button { kind: optcg_core::ButtonKind::SelectFriendlyTargets, choice: 0 }];
    c
}

#[test]
fn d074_answers_the_select_of_a_step_the_sim_takes_every_match_for_and_no_other_case() {
    let db = optcg_cards::testing::set_db("1.46b");
    assert_eq!(uta_with_nothing_to_take().who_in(&db, Site::EngineOnlyDecision), Some("D074"));
    let mut c = uta_with_nothing_to_take();
    c.options.push(Action::Pick(5));
    assert_eq!(c.who_in(&db, Site::EngineOnlyDecision), None, "a card to choose: the question is real");
    let mut c = uta_with_nothing_to_take();
    let i = c.index;
    c.rec.moves[i].state["effect"]["step"] = json!(1);
    assert_eq!(c.who_in(&db, Site::EngineOnlyDecision), None, "the recording asks it too");
    let mut c = uta_with_nothing_to_take();
    c.effect = Some(EngineEffect { card: -1, card_id: "OP02-001".to_owned(), action: 0, step: 1, targets: Vec::new() });
    assert_eq!(c.who_in(&db, Site::EngineOnlyDecision), None, "a card that follows the sim's data");
    let mut c = uta_with_nothing_to_take();
    let i = c.index;
    c.rec.moves[i].state["effect"]["card"] = json!(-2);
    assert_eq!(c.who_in(&db, Site::EngineOnlyDecision), None, "another effect");
}

/// Game 1000006 moves 8 to 10, doctored (D081): the engine runs OP08-119's effect at step 2, and Katakuri (-80, seat 1,
/// one DON!! given), whom its step 1 K.O.'d, lies in the engine's trash with his DON!! back in the cost area, rested.
/// The recording, which still has him on the field, has an order question listing Katakuri's effect and Mr. 8's
/// replacement (OP18-054, 170, seat 0, an empty hand), then Mr. 8's prompt answered with Cancel, then the engine's
/// effect at step 2, with Katakuri in the trash as the engine has him.
fn kaido_with_a_replacement_that_cannot_be_paid() -> Case {
    let mut c = Case::new(1000006, 8);
    let i = c.index;
    let mut katakuri = card_json(-80, "ST34-001", false);
    katakuri["don"] = json!(1);
    let mr8 = card_json(170, "OP18-054", false);
    let mut t = c.rec.moves[i].state.clone();
    t["players"][1]["characters"] = json!([katakuri.clone()]);
    t["players"][0]["characters"] = json!([mr8.clone()]);
    t["players"][0]["hand"] = json!([]);
    c.engine["players"][0]["characters"] = json!([mr8]);
    c.engine["players"][0]["hand"] = json!([]);
    let click = |h: i64| json!({"kind": "click", "card": h});
    let mut order = t.clone();
    order["effect"] = Value::Null;
    order["action_choices"] = json!([{"uid": 1000000, "id": "ST34-001"}, {"uid": 1000001, "id": "OP18-054"}]);
    let mut prompt = t.clone();
    prompt["effect"] = json!({"card": 170, "step": 0, "targets": [170]});
    prompt["action_choices"] = json!([]);
    let mut next = t.clone();
    next["effect"] = json!({"card": -90, "step": 2, "targets": [-80]});
    next["action_choices"] = json!([]);
    next["players"][1]["characters"] = json!([]);
    let mut dead = katakuri;
    dead["don"] = json!(0);
    let mut trash = c.engine["players"][1]["trash"].as_array().cloned().unwrap_or_default();
    trash.push(dead);
    next["players"][1]["trash"] = json!(trash);
    let rested = c.engine["players"][1]["don_rested"].as_u64().unwrap_or(0);
    next["players"][1]["don_rested"] = json!(rested + 1);
    c.engine["players"][1]["characters"] = json!([]);
    c.engine["players"][1]["trash"] = next["players"][1]["trash"].clone();
    c.engine["players"][1]["don_rested"] = json!(rested + 1);
    for (k, (state, actions, chosen)) in [
        (order, vec![click(1000000), click(1000001)], 0),
        (prompt, vec![cancel()], 0),
        (next, vec![json!({"kind": "button", "button": "V3Choice", "choice": 0})], 0),
    ]
    .into_iter()
    .enumerate()
    {
        let m = &mut c.rec.moves[i + k];
        m.state = state;
        m.actions = actions;
        m.chosen = chosen;
    }
    c.recorded = optcg_simfmt::normalize(&c.rec.moves[i].state, c.rec.version);
    c.effect = Some(EngineEffect { card: -90, card_id: "OP08-119".to_owned(), action: 0, step: 2, targets: vec![-80] });
    c
}

#[test]
fn d081_skips_the_clicks_and_the_unpayable_prompt_until_the_engines_own_effect_and_no_other_case() {
    let db = optcg_cards::testing::set_db("1.46b");
    let c = kaido_with_a_replacement_that_cannot_be_paid();
    assert_eq!(c.who_in(&db, Site::RecordedOnly), Some("D081"));
    assert_eq!(shared().skip_recorded(&MatchCtx { db: &db, ..c.ctx(Site::RecordedOnly) }), Some(("D081", 2)), "the click and the prompt");
    let near = |what: &str, edit: &dyn Fn(&mut Case)| {
        let mut c = kaido_with_a_replacement_that_cannot_be_paid();
        edit(&mut c);
        assert_eq!(c.who_in(&db, Site::RecordedOnly), None, "{what}");
    };
    let i = c.index;
    near("a click on the effect of a card the engine's effect didn't take", &|c| c.rec.moves[i].state["action_choices"][0]["id"] = json!("OP02-060"));
    near("the owner can pay: the engine asks the replacement too", &|c| c.rec.moves[i + 1].state["players"][0]["hand"] = json!([card_json(5, "OP02-060", false)]));
    near("a click that starts an effect of another card", &|c| {
        c.rec.moves[i + 1].state["effect"] = json!({"card": -85, "step": 0, "targets": []});
        c.rec.moves[i + 1].state["players"][1]["characters"] = json!([card_json(-80, "ST34-001", false), card_json(-85, "OP02-060", false)]);
    });
    near("the prompt is answered with a card", &|c| {
        c.rec.moves[i + 1].actions = vec![cancel(), json!({"kind": "click", "card": 10})];
        c.rec.moves[i + 1].chosen = 1;
    });
    near("the recording's effect is at another step than the engine's", &|c| c.rec.moves[i + 2].state["effect"]["step"] = json!(3));
    near("another kind of decision beside the clicks", &|c| c.rec.moves[i].actions.push(cancel()));
    near("the engine runs no effect", &|c| c.effect = None);
    near("no prompt was cancelled: only clicks", &|c| {
        c.rec.moves[i + 1].state["effect"] = Value::Null;
        c.rec.moves[i + 1].actions = vec![json!({"kind": "click", "card": 1000000})];
    });
    near("the K.O.'d card isn't in a trash at the end: the sim didn't carry it out", &|c| {
        c.rec.moves[i + 2].state["players"][1]["trash"].as_array_mut().unwrap().retain(|x| x["uid"] != json!(-80));
    });
    near("the K.O.'d card is not the engine's K.O. of that step: the step before was none", &|c| {
        c.effect = Some(EngineEffect { card: -90, card_id: "OP08-119".to_owned(), action: 0, step: 0, targets: vec![-80] });
    });
    near("the effect's target is still on the engine's field: the engine K.O.'d nothing", &|c| {
        let mut k = card_json(-80, "ST34-001", false);
        k["don"] = json!(1);
        c.engine["players"][1]["characters"] = json!([k]);
        c.engine["players"][1]["trash"].as_array_mut().unwrap().retain(|x| x["uid"] != json!(-80));
    });
    near("another listed card that is neither taken nor a replacement", &|c| {
        c.rec.moves[i].state["action_choices"] =
            json!([{"uid": 1000000, "id": "ST34-001"}, {"uid": 1000001, "id": "OP02-060"}, {"uid": 1000002, "id": "OP18-054"}]);
        c.rec.moves[i].actions = vec![json!({"kind": "click", "card": 1000000}), json!({"kind": "click", "card": 1000001}), json!({"kind": "click", "card": 1000002})];
    });
    near("the previous step was not a K.O.", &|c| {
        c.effect = Some(EngineEffect { card: -90, card_id: "OP08-119".to_owned(), action: 0, step: 3, targets: vec![-80] });
        c.rec.moves[i + 2].state["effect"]["step"] = json!(3);
    });
    // What D081 no longer checks itself: the table at the end of the run is compared as any other decision
    // (`rec_fix7.rs`, run 3 game 126 doctored at 200).
    let mut c = kaido_with_a_replacement_that_cannot_be_paid();
    c.rec.moves[i + 2].state["players"][1]["trash"].as_array_mut().unwrap().push(card_json(-99, "OP02-060", false));
    assert_eq!(shared().skip_recorded(&MatchCtx { db: &db, ..c.ctx(Site::RecordedOnly) }), Some(("D081", 2)), "one card too many is the compare's");
    let c = kaido_with_a_replacement_that_cannot_be_paid();
    assert_eq!(c.who_in(&db, Site::WholeDecision), None, "another site");
}

/// Nothing taken (the effect's previous step is no K.O.) is No, not Open: Open would make the live look-ahead wait on.
/// And the engine's own record (`Game::effect_kos`): a pick the engine never K.O.'d ("can't be K.O.'d") is not taken,
/// even where both tables show it in the trash (here a real game whose effects K.O.'d nothing stands for it).
#[test]
fn rv8_d081_nothing_taken_is_no_not_open_and_a_pick_the_engine_never_queued_is_not_taken() {
    use optcg_conform::differences::{D081Run, d081_run};
    let db = optcg_cards::testing::set_db("1.46b");
    let c = kaido_with_a_replacement_that_cannot_be_paid();
    assert!(matches!(d081_run(&MatchCtx { db: &db, ..c.ctx(Site::RecordedOnly) }), D081Run::End(..)), "the case, with no engine game");
    let mut c = kaido_with_a_replacement_that_cannot_be_paid();
    c.effect = Some(EngineEffect { card: -90, card_id: "OP08-119".to_owned(), action: 0, step: 3, targets: vec![-80] });
    c.rec.moves.truncate(c.index + 2); // the recording ends in the click and the Cancelled prompt
    let i = c.index;
    c.rec.moves[i].state["action_choices"] = json!([{"uid": 1000001, "id": "OP18-054"}]); // only a replacement listed
    assert!(matches!(d081_run(&MatchCtx { db: &db, ..c.ctx(Site::RecordedOnly) }), D081Run::No), "no K.O. step before: No, not Open");
    let mut c = kaido_with_a_replacement_that_cannot_be_paid();
    c.game = Some(shirahoshi_marked().0.game.expect("a game"));
    assert!(matches!(d081_run(&MatchCtx { db: &db, ..c.ctx(Site::RecordedOnly) }), D081Run::No), "the engine's effect K.O.'d nothing");
    assert_eq!(c.who_in(&db, Site::RecordedOnly), None);
}

/// The re-review's near miss (`rv7c_d081_listed_target_stayed_on_the_field`): the effect's targets are -80 and -81, both
/// in the engine's trash; the order question lists only -81's effect beside Mr. 8's replacement; the recording K.O.s -80
/// and keeps -81 on the field. The run must end with every card the engine K.O.'d in a trash.
#[test]
fn rv7c_d081_listed_target_stayed_on_the_field() {
    let db = optcg_cards::testing::set_db("1.46b");
    let mut c = kaido_with_a_replacement_that_cannot_be_paid();
    let i = c.index;
    let other = card_json(-81, "OP02-060", false);
    c.engine["players"][1]["trash"].as_array_mut().unwrap().push(other.clone());
    for k in 0..2 {
        c.rec.moves[i + k].state["players"][1]["characters"].as_array_mut().unwrap().push(other.clone());
    }
    c.rec.moves[i + 2].state["players"][1]["characters"] = json!([other]);
    c.rec.moves[i].state["action_choices"] = json!([{"uid": 1000000, "id": "OP02-060"}, {"uid": 1000001, "id": "OP18-054"}]);
    c.effect = Some(EngineEffect { card: -90, card_id: "OP08-119".to_owned(), action: 0, step: 2, targets: vec![-80, -81] });
    assert_eq!(c.who_in(&db, Site::RecordedOnly), None, "the listed card was never K.O.'d");
}

// Reviewer's near misses of D081 (rec-fix 7 follow-up review, `A/rv7b`), kept as tests.

/// Another copy of a card the effect took, still on the field in both tables and not among the effect's targets:
/// its waiting effect is valid, so a click on it is no stale click.
#[test]
fn rv7b_d081_refuses_a_click_on_an_untaken_copy_of_a_taken_card() {
    let db = optcg_cards::testing::set_db("1.46b");
    let mut c = kaido_with_a_replacement_that_cannot_be_paid();
    let i = c.index;
    for k in 0..3 {
        let chars = c.rec.moves[i + k].state["players"][1]["characters"].as_array().cloned().unwrap_or_default();
        let mut with_copy = chars;
        with_copy.push(card_json(-81, "ST34-001", false));
        c.rec.moves[i + k].state["players"][1]["characters"] = json!(with_copy);
    }
    let engine_chars = c.engine["players"][1]["characters"].as_array().cloned().unwrap();
    let mut with_copy = engine_chars;
    with_copy.push(card_json(-81, "ST34-001", false));
    c.engine["players"][1]["characters"] = json!(with_copy);
    assert_eq!(c.who_in(&db, Site::RecordedOnly), None, "the listed ST34-001 may be the copy still on the field");
}

/// The only listed effect is an unpayable replacement whose card is itself among the effect's targets: that is D016's or
/// D039's case (an unpayable replacement asked and cancelled), with no stale effect of a taken card.
#[test]
fn rv7b_d081_leaves_a_lone_unpayable_replacement_to_d016_and_d039() {
    let db = optcg_cards::testing::set_db("1.46b");
    let mut c = kaido_with_a_replacement_that_cannot_be_paid();
    let i = c.index;
    c.rec.moves[i].state["action_choices"] = json!([{"uid": 1000000, "id": "OP18-054"}]);
    c.rec.moves[i].actions = vec![json!({"kind": "click", "card": 1000000})];
    c.effect = Some(EngineEffect { card: -90, card_id: "OP08-119".to_owned(), action: 0, step: 2, targets: vec![-80, 170] });
    assert_ne!(c.who_in(&db, Site::RecordedOnly), Some("D081"), "no waiting effect of a taken non-replacement card is listed");
}

/// D083 on a real game, seat 1's Characters all OP02-060 Mohji: one is K.O.'d in a battle by OP05-087 Hakuba, one by a
/// first ST38-017 ("K.O. up to 1 of your opponent's Characters with a cost of 5 or less. Then, K.O. up to 1 of your
/// Characters with a type including "Baroque Works""), and one by a second ST38-017, which now asks its step 2 (ST38-007
/// Drophy is the Character it may take). The engine's table there, and the sim's: the last Mohji still on its owner's
/// field. Returns the case and the three Mohji: (in battle, by the first effect, by this effect).
fn kod_on_field() -> (Case, [i64; 3]) {
    use optcg_core::actions::ButtonKind;
    use optcg_core::testing::{Scenario, uid};
    let deck = ["OP02-060"; 12];
    let mut g = Scenario::new(optcg_cards::testing::set_db("1.46b"), ["OP17-039", "OP09-042"])
        .turn(3, Seat::P0)
        .deck(Seat::P0, &deck)
        .deck(Seat::P1, &deck)
        .life(Seat::P0, &["OP02-060", "OP02-060"])
        .life(Seat::P1, &["OP02-060", "OP02-060"])
        .don(Seat::P0, 10, 0, 0)
        .don(Seat::P1, 10, 0, 0)
        .hand(Seat::P0, &["ST38-017", "ST38-017"])
        .field(Seat::P0, &["OP05-087", "ST38-007"])
        .field(Seat::P1, &["OP02-060", "OP02-060"])
        .rested_field(Seat::P1, &["OP02-060"])
        .build();
    let mohji: Vec<Uid> = g.zone(Seat::P1, ZoneKind::Characters).into_iter().map(|(u, _)| u).collect();
    let rested = *mohji.iter().find(|&&u| g.card(u).rested).expect("a rested Mohji");
    let active: Vec<Uid> = mohji.iter().copied().filter(|&u| u != rested).collect();
    let answer = |g: &mut optcg_core::Game, want: Option<Uid>| {
        let o = g.decision().options.clone();
        let pick = want.map(Action::Pick).filter(|a| o.contains(a));
        let a = pick.unwrap_or_else(|| {
            o.iter()
                .copied()
                .find(|a| matches!(a, Action::Button { kind: ButtonKind::NoBlocker | ButtonKind::ResolveAttack, .. }))
                .or_else(|| o.iter().copied().find(|a| !matches!(a, Action::Button { kind: ButtonKind::Cancel, .. } | Action::Pick(_))))
                .unwrap_or(o[0])
        });
        g.apply(&a).expect("answers");
    };
    let hakuba = uid(&g, Seat::P0, ZoneKind::Characters, "OP05-087");
    g.apply(&Action::Attack(hakuba)).expect("attacks");
    g.apply(&Action::Pick(rested)).expect("the rested Mohji");
    for _ in 0..8 {
        if g.zone(Seat::P1, ZoneKind::Trash).iter().any(|(u, _)| *u == rested) && g.effect().is_none() && g.decision().actor == Seat::P0 {
            break;
        }
        answer(&mut g, None);
    }
    let hand: Vec<Uid> = g.zone(Seat::P0, ZoneKind::Hand).into_iter().map(|(u, _)| u).collect();
    for (event, target) in [(hand[0], active[0]), (hand[1], active[1])] {
        g.apply(&Action::Activate { card: event, choice: 0 }).expect("ST38-017");
        for _ in 0..6 {
            if g.effect().is_none_or(|e| e.step >= 2) {
                break;
            }
            answer(&mut g, Some(target));
        }
        if event == hand[0] {
            for _ in 0..6 {
                if g.effect().is_none() {
                    break;
                }
                answer(&mut g, None);
            }
        }
    }
    assert_eq!(g.effect().map(|e| (e.card, e.step)), Some((hand[1], 2)), "the second ST38-017 asks its step 2");
    let kod: Vec<Uid> = g.effect_kos().map(|k| k.cards.into_iter().map(|(u, _)| u).collect()).unwrap_or_default();
    assert_eq!(kod, vec![active[1]], "the engine's record: this effect's K.O. only");
    let mut c = Case::new(1000006, 8);
    let version = c.rec.version;
    c.engine = optcg_simfmt::normalize(&optcg_simfmt::export_state(&g), version);
    let mut rec = c.engine.clone();
    let trash = rec["players"][1]["trash"].as_array_mut().unwrap();
    let at = trash.iter().position(|x| x["uid"] == json!(i64::from(active[1]))).expect("in the engine's trash");
    let card = trash.remove(at);
    rec["players"][1]["characters"].as_array_mut().unwrap().push(card);
    c.recorded = rec;
    let e = g.effect().expect("an effect");
    c.effect = Some(EngineEffect { card: e.card, card_id: "ST38-017".to_owned(), action: e.action, step: e.step, targets: e.targets.clone() });
    c.game = Some(g);
    (c, [rested, active[0], active[1]].map(i64::from))
}

#[test]
fn d083_puts_back_on_the_field_only_what_the_resolving_effect_kod() {
    let db = optcg_cards::testing::set_db("1.46b");
    let (c, [battle, first, this]) = kod_on_field();
    assert_eq!(c.who_in(&db, Site::LeftOut(LeftOut::KodOnField)), Some("D083"));
    assert_eq!(c.adjusted(LeftOut::KodOnField), c.recorded, "the engine's table with the card back is the recording's");
    let back = |c: &mut Case, uid: i64| {
        let trash = c.recorded["players"][1]["trash"].as_array_mut().unwrap();
        let at = trash.iter().position(|x| x["uid"] == json!(uid)).expect("in the trash");
        let card = trash.remove(at);
        c.recorded["players"][1]["characters"].as_array_mut().unwrap().push(card);
    };
    let still_differs = |what: &str, edit: &dyn Fn(&mut Case)| {
        let (mut c, _) = kod_on_field();
        edit(&mut c);
        assert!(c.who_in(&db, Site::LeftOut(LeftOut::KodOnField)).is_none() || c.adjusted(LeftOut::KodOnField) != c.recorded, "{what}");
    };
    still_differs("a Mohji K.O.'d in battle is on the recorded field too", &|c| back(c, battle));
    still_differs("a Mohji the first effect K.O.'d is on the recorded field too", &|c| back(c, first));
    still_differs("another card differs: Hakuba's power", &|c| {
        let chars = c.recorded["players"][0]["characters"].as_array_mut().unwrap();
        chars[0]["power"] = json!(chars[0]["power"].as_i64().unwrap() + 1000);
    });
    let refused = |what: &str, edit: &dyn Fn(&mut Case)| {
        let (mut c, _) = kod_on_field();
        edit(&mut c);
        assert_eq!(c.who_in(&db, Site::LeftOut(LeftOut::KodOnField)), None, "{what}");
    };
    refused("its DON!! don't match: one given in the recording, none in the engine", &|c| {
        let chars = c.recorded["players"][1]["characters"].as_array_mut().unwrap();
        let k = chars.iter_mut().find(|x| x["uid"] == json!(this)).unwrap();
        k["don"] = json!(1);
    });
    refused("the engine resolves another effect", &|c| {
        c.effect = Some(EngineEffect { card: 999, card_id: "OP02-060".to_owned(), action: 0, step: 0, targets: Vec::new() });
    });
    refused("the recording asks another effect", &|c| c.recorded["effect"]["card"] = json!(999));
    refused("no engine game to say what it K.O.'d", &|c| c.game = None);
    // The options: a recorded pick of the K.O.'d card is excused as listed, never as the recorded move.
    let (mut c, _) = kod_on_field();
    let click = |u: i64| json!({"kind": "click", "card": u});
    let i = c.index;
    c.rec.moves[i].actions = vec![click(this), cancel()];
    c.rec.moves[i].chosen = 1;
    assert_eq!(c.who_in(&db, Site::RecordedExtra { action: &click(this) }), Some("D083"));
    assert_eq!(c.who_in(&db, Site::RecordedExtra { action: &click(first) }), None, "a card another effect K.O.'d");
    c.rec.moves[i].chosen = 0;
    assert_eq!(c.who_in(&db, Site::RecordedExtra { action: &click(this) }), None, "the recorded move picks the K.O.'d card");
}

/// D084: the recorded move picks a Character that D083 holds (the engine's effect K.O.'d it, the sim still has it on its
/// field), and an earlier decision of the same effect, at an earlier step that K.O.s, clicked it too. Each near miss
/// turns one of the entry's checks off by its case, and `d084` is called itself, so D083's earlier claim of a listing
/// can't stand in for it. ST38-017's steps: 0 pays, 1 and 2 K.O.
#[test]
fn d084_stops_only_a_pick_of_a_card_the_recordings_own_earlier_step_took() {
    let db = optcg_cards::testing::set_db("1.46b");
    let click = |u: i64| json!({"kind": "click", "card": u});
    let not_a_click = |u: i64| json!({"kind": "button", "button": "Cancel", "choice": -1, "card": u});
    // The recorded move picks `pick`; the decision before it, of effect card `effect_card` at step `at_step`, chose `earlier`.
    let case = |earlier: Value, at_step: u64, effect_card: Option<i64>, pick: Value| {
        let (mut c, _) = kod_on_field();
        let i = c.index;
        c.recorded["effect"]["step"] = json!(2);
        let card = c.recorded["effect"]["card"].clone();
        c.rec.moves[i].state["effect"] = c.recorded["effect"].clone();
        c.rec.moves[i].actions = vec![pick, cancel()];
        c.rec.moves[i].chosen = 0;
        let mut before = c.rec.moves[i].clone();
        before.state["effect"] = json!({"card": effect_card.map_or(card, |x| json!(x)), "step": at_step, "targets": []});
        before.actions = vec![cancel(), earlier];
        before.chosen = 1;
        c.rec.moves[i - 1] = before;
        c
    };
    let (_, [_, first, this]) = kod_on_field();
    let asked = |c: &Case, pick: &Value| -> bool {
        let d084 = optcg_conform::differences::MATCHERS.iter().find(|(id, _)| *id == "D084").expect("D084").1;
        let site = Site::RecordedExtra { action: Box::leak(Box::new(pick.clone())) };
        d084(&MatchCtx { db: &db, ..c.ctx(site) })
    };
    let (p, e) = (click(this), click(this));
    let c = case(e.clone(), 1, None, p.clone());
    assert_eq!(c.who_in(&db, Site::RecordedExtra { action: &p }), Some("D084"));
    assert!(asked(&c, &p));
    let none = |what: &str, c: Case, pick: &Value| {
        assert!(!asked(&c, pick), "{what}");
        assert_ne!(c.who_in(&db, Site::RecordedExtra { action: pick }), Some("D084"), "{what}");
    };
    none("the earlier decision is at the same step", case(e.clone(), 2, None, p.clone()), &p);
    none("the earlier click is at a step that doesn't K.O. (step 0 pays)", case(e.clone(), 0, None, p.clone()), &p);
    none("the earlier decision is of another effect", case(e.clone(), 1, Some(999), p.clone()), &p);
    none("the earlier step clicked another card", case(click(first), 1, None, p.clone()), &p);
    // The held check: X was clicked at the K.O. step and is picked again, but the engine's effect did not K.O. it.
    none("the picked card is not one the engine's effect K.O.'d", case(click(first), 1, None, click(first)), &click(first));
    // The recorded-move check, called itself: D083 claims such a listing first, so `who_in` can't show it.
    let mut c = case(e.clone(), 1, None, p.clone());
    let i = c.index;
    c.rec.moves[i].chosen = 1;
    assert!(!asked(&c, &p), "the recorded move is another (Cancel)");
    assert_eq!(c.who_in(&db, Site::RecordedExtra { action: &p }), Some("D083"), "D083 excuses the listing");
    // The click checks: an action with a card that is no click, as the recorded move or as the earlier decision's.
    let nc = not_a_click(this);
    none("the recorded move is no click", case(e.clone(), 1, None, nc.clone()), &nc);
    none("the earlier decision's choice is no click", case(nc.clone(), 1, None, p.clone()), &p);
}

/// Game 1000006 moves 8 and 9, doctored: Kyo's (-80) prompt at 8 is declined, and decision 9 is the Counter Step
/// of a battle whose attacked card (-999) is not on the field, where ResolveAttack is pressed; the engine is in the
/// main phase of the same turn with no battle (D079).
fn counter_step_after_a_declined_replacement() -> Case {
    let mut c = Case::new(1000006, 9);
    let i = c.index;
    c.rec.moves[i - 1].state["effect"] = json!({"card": -80, "step": 0, "targets": []});
    c.rec.moves[i - 1].actions = vec![cancel(), json!({"kind": "click", "card": 10})];
    c.rec.moves[i - 1].chosen = 0;
    let m = &mut c.rec.moves[i];
    m.state["phase"] = json!("Attack_WaitOnCounters");
    m.state["effect"] = Value::Null;
    m.state["attacker"] = json!(30);
    m.state["defender"] = json!(-999);
    m.actions = vec![json!({"kind": "button", "button": "ResolveAttack", "choice": -1})];
    m.chosen = 0;
    c.recorded = optcg_simfmt::normalize(&c.rec.moves[i].state, c.rec.version);
    c.engine = c.recorded.clone();
    c.engine["phase"] = json!("PlayerTurn_Action");
    c.engine["attacker"] = Value::Null;
    c.engine["defender"] = Value::Null;
    c
}

#[test]
fn d079_skips_the_counter_step_after_a_declined_replacement_and_no_other_case() {
    let c = counter_step_after_a_declined_replacement();
    assert_eq!(c.who(Site::RecordedOnly), Some("D079"));
    assert_eq!(shared().skip_recorded(&c.ctx(Site::RecordedOnly)), Some(("D079", 1)));
    let mut c = counter_step_after_a_declined_replacement();
    let i = c.index;
    c.rec.moves[i - 1].chosen = 1;
    assert_eq!(c.who(Site::RecordedOnly), None, "the replacement wasn't declined");
    let mut c = counter_step_after_a_declined_replacement();
    let i = c.index;
    c.rec.moves[i].actions = vec![json!({"kind": "click", "card": 10}), json!({"kind": "button", "button": "ResolveAttack", "choice": -1})];
    c.rec.moves[i].chosen = 0;
    assert_eq!(c.who(Site::RecordedOnly), None, "a Counter card is played, not ResolveAttack");
    let mut c = counter_step_after_a_declined_replacement();
    let i = c.index;
    c.rec.moves[i].state["defender"] = json!(-80);
    c.rec.moves[i].state["players"][1]["characters"][0]["uid"] = json!(-80);
    c.recorded = optcg_simfmt::normalize(&c.rec.moves[i].state, c.rec.version);
    assert_eq!(c.who(Site::RecordedOnly), None, "the attacked card is on the field");
    let mut c = counter_step_after_a_declined_replacement();
    c.engine["phase"] = json!("Attack_WaitOnCounters");
    assert_eq!(c.who(Site::RecordedOnly), None, "the engine's battle goes on too");
    let mut c = counter_step_after_a_declined_replacement();
    c.rec.moves[c.index - 1].state["players"][1]["characters"][0]["id"] = json!("OP02-060");
    assert_eq!(c.who(Site::RecordedOnly), None, "a card with no replacement");
    let mut c = counter_step_after_a_declined_replacement();
    let i = c.index;
    c.rec.moves[i].state["effect"] = json!({"card": -80, "step": 0, "targets": []});
    assert_eq!(c.who(Site::RecordedOnly), None, "an effect is running");
}

/// OP09-068 Chopper's step 1 ("return 1 or more DON!!") is running for seat 0: two DON!! cards given to a Character, one
/// of them already named in the effect's targets as chosen (D078).
fn optional_return_don() -> Case {
    let mut c = Case::new(1000006, 7);
    let i = c.index;
    let st = &mut c.rec.moves[i].state;
    st["players"][0]["characters"] = json!([card_json(30, "OP09-068", false)]);
    st["effect"] = json!({"card": 30, "step": 1, "targets": [10004]});
    st["don_cards"] = json!([[
        {"uid": 10001, "rested": false, "held": false, "on": null},
        {"uid": 10004, "rested": false, "held": false, "on": 30},
        {"uid": 10003, "rested": false, "held": false, "on": 30}
    ], []]);
    c
}

fn click(card: i64) -> Value {
    json!({"kind": "click", "card": card})
}

/// The sim counts the DON!! card it returned from a card as the other one given to it, so the engine lists the
/// second one (D078). Nothing else is excused.
#[test]
fn d078_excuses_the_second_given_don_the_sim_counts_as_chosen_and_no_other_case() {
    let c = optional_return_don();
    assert_eq!(c.who(Site::EngineExtra { action: &click(10004) }), Some("D078"));
    assert_eq!(c.who(Site::EngineExtra { action: &click(10003) }), None, "a given DON!! the effect doesn't name");
    assert_eq!(c.who(Site::EngineExtra { action: &click(10001) }), None, "a DON!! that isn't given");
    assert_eq!(c.who(Site::EngineExtra { action: &click(10099) }), None, "a DON!! the table doesn't list");
    assert_eq!(c.who(Site::EngineExtra { action: &ability(30) }), None, "not a click");
    assert_eq!(c.who(Site::RecordedExtra { action: &click(10004) }), None, "the recording listing it is no excuse");
    let mut c = optional_return_don();
    let i = c.index;
    c.rec.moves[i].state["effect"]["step"] = json!(0);
    assert_eq!(c.who(Site::EngineExtra { action: &click(10004) }), None, "step 0 is a price of \"DON!! -1\", not the optional return");
    let mut c = optional_return_don();
    let i = c.index;
    c.rec.moves[i].state["effect"]["targets"] = json!([]);
    assert_eq!(c.who(Site::EngineExtra { action: &click(10004) }), None, "named by no target");
    let mut c = optional_return_don();
    let i = c.index;
    c.rec.moves[i].state["players"][0]["characters"] = json!([card_json(30, "OP02-060", false)]);
    assert_eq!(c.who(Site::EngineExtra { action: &click(10004) }), None, "a card whose step doesn't return DON!!");
}

/// Seat 0 holds `id` in its hand at the main phase with `don` active DON!!, as the recording of game
/// 1000006 move 7 has the table.
fn event_in_hand(id: &str, don: u64) -> Case {
    let mut c = buggy_main();
    set_active_don(&mut c, don);
    for t in [&mut c.recorded, &mut c.engine] {
        t["players"][0]["hand"] = json!([card_json(5, id, false)]);
    }
    c
}

/// EB04-060: cost 0 in the data, and its [Main] rests 2 DON!! in the first step. Listed with fewer active
/// DON!! than that (D070); with 2 the engine offers it too, and no other Event is excused.
#[test]
fn d070_excuses_an_event_listed_with_too_few_don_and_no_other_case() {
    let db = optcg_cards::testing::set_db("1.46b");
    let a = ability(5);
    for don in [0, 1] {
        let c = event_in_hand("EB04-060", don);
        assert_eq!(c.who_in(&db, Site::RecordedExtra { action: &a }), Some("D070"), "{don} DON!!");
        assert_eq!(c.who_in(&db, Site::Forbidden { action: &a }), Some("D070"), "{don} DON!!");
    }
    let c = event_in_hand("EB04-060", 2);
    assert_eq!(c.who_in(&db, Site::RecordedExtra { action: &a }), None, "2 DON!! pay for it");
    let c = event_in_hand("EB01-020", 0);
    assert_eq!(c.who_in(&db, Site::RecordedExtra { action: &a }), None, "an Event whose cost is its DON!! step: the sim asks the cost");
    let c = event_in_hand("OP02-060", 0);
    assert_eq!(c.who_in(&db, Site::RecordedExtra { action: &a }), None, "a Character");
    let mut c = event_in_hand("EB04-060", 1);
    c.recorded["phase"] = json!("Attack_WaitOnCounters");
    assert_eq!(c.who_in(&db, Site::RecordedExtra { action: &a }), None, "not the main phase");
    let mut c = event_in_hand("EB04-060", 1);
    c.recorded["effect"] = json!({"card": 5, "step": 0, "targets": []});
    assert_eq!(c.who_in(&db, Site::RecordedExtra { action: &a }), None, "an effect is running");
    let c = event_in_hand("EB04-060", 1);
    assert_eq!(c.who_in(&db, Site::RecordedExtra { action: &ability(77) }), None, "a card that is not in the hand");
}

/// Game 1000006 move 8, doctored: the second seat's Leader is Foxy (OP07-059, "[When Attacking] DON!! -3")
/// and the sim asks "use this?" for step 0 with `don` DON!! in its cost area.
fn foxy_prompt(don: u64) -> Case {
    let mut c = Case::new(1000006, 8);
    let t = &mut c.recorded;
    t["actor"] = json!(1);
    t["phase"] = json!("Attack_WaitOnBlocker");
    t["effect"] = json!({"card": -1, "step": 0, "targets": []});
    t["players"][1]["leader"]["id"] = json!("OP07-059");
    t["players"][1]["don_active"] = json!(don);
    t["players"][1]["don_rested"] = json!(0);
    t["players"][1]["leader"]["don"] = json!(0);
    for ch in t["players"][1]["characters"].as_array_mut().unwrap() {
        ch["don"] = json!(0);
    }
    let cancel = json!({"kind": "button", "button": "Cancel", "choice": -1});
    let ask = json!({"kind": "button", "button": "UseV3OnPlay", "choice": -1});
    c.rec.moves[8].actions = vec![cancel, ask];
    c.rec.moves[8].chosen = 1;
    c
}

#[test]
fn d071_skips_the_question_of_an_effect_whose_don_price_the_field_cannot_pay() {
    for don in [0, 1, 2] {
        assert_eq!(foxy_prompt(don).who(Site::RecordedOnly), Some("D071"), "{don} DON!! for DON!! -3");
    }
    assert_eq!(foxy_prompt(3).who(Site::RecordedOnly), None, "3 DON!! can pay");
    let mut c = foxy_prompt(2);
    c.recorded["players"][1]["leader"]["don"] = json!(1);
    assert_eq!(c.who(Site::RecordedOnly), None, "a DON!! given to the Leader is on the field too: 3");
    let mut c = foxy_prompt(2);
    c.recorded["players"][1]["don_rested"] = json!(1);
    assert_eq!(c.who(Site::RecordedOnly), None, "a rested DON!! is on the field too");
    let mut c = foxy_prompt(2);
    c.recorded["players"][1]["leader"]["id"] = json!("OP02-001");
    assert_eq!(c.who(Site::RecordedOnly), None, "a Leader with no such price");
    let mut c = foxy_prompt(2);
    c.recorded["effect"]["step"] = json!(1);
    assert_eq!(c.who(Site::RecordedOnly), None, "not the question of step 0");
    let mut c = foxy_prompt(2);
    c.rec.moves[8].actions.push(json!({"kind": "click", "card": 10}));
    assert_eq!(c.who(Site::RecordedOnly), None, "a prompt that offers more than the two buttons");
    let mut c = foxy_prompt(2);
    c.recorded["actor"] = json!(0);
    assert_eq!(c.who(Site::RecordedOnly), None, "asked of the other player");
    // OP10-071 has the shape in its [On Play] and a "use this?" with another price in its [On Your Opponent's
    // Attack]: which ability the table's question is, only the phase says.
    let mut c = foxy_prompt(0);
    c.recorded["players"][1]["leader"]["id"] = json!("OP10-071");
    assert_eq!(c.who(Site::RecordedOnly), None, "in a battle the question isn't its [On Play]");
    c.recorded["phase"] = json!("PlayerTurn_Action");
    assert_eq!(c.who(Site::RecordedOnly), Some("D071"), "in the main phase it is");
    let mut c = foxy_prompt(2);
    c.recorded["phase"] = json!("PlayerTurn_Action");
    assert_eq!(c.who(Site::RecordedOnly), None, "Foxy's [When Attacking] isn't asked in the main phase");
    let mut c = foxy_prompt(2);
    c.effect = Some(EngineEffect { card: -1, card_id: "OP07-059".to_owned(), action: 0, step: 0, targets: Vec::new() });
    assert_eq!(c.who(Site::RecordedOnly), None, "the engine asks it too");
}

/// Run 3 game 94 at 189: OP09-076 Zoro is played by Katakuri's [On K.O.] in the middle of a battle, and its [On Play]
/// asks "use this?" with no DON!! on the field for its "DON!! -N". Only a Character the table marks as just played
/// asks an [On Play] in a battle (D071).
#[test]
fn d071_skips_the_on_play_of_a_character_an_effect_played_in_a_battle() {
    let battle = |sick: bool| {
        let mut c = foxy_prompt(0);
        c.recorded["players"][1]["leader"] = json!({});
        c.recorded["players"][1]["characters"] = json!([card_json(-90, "OP09-076", sick)]);
        c.recorded["effect"] = json!({"card": -90, "step": 0, "targets": []});
        if sick {
            let i = c.index;
            c.rec.moves[i].log.push("[Opponent] Charlotte Katakuri [<mark><link=\"ST34-001\">ST34-001</link></mark>]: Deploy Roronoa Zoro [<mark><link=\"OP09-076\">OP09-076</link></mark>]".to_owned());
        }
        c
    };
    assert_eq!(battle(true).who(Site::RecordedOnly), Some("D071"), "an effect's own Deploy line names it");
    assert_eq!(battle(false).who(Site::RecordedOnly), None, "a Character no effect deployed just now (sick since its owner's last turn)");
    // The id before "Deploy" is the source's: the deploying card itself, or an older copy of the deployed id, isn't what was played.
    let mut c = battle(false);
    let i = c.index;
    c.rec.moves[i].log.push("[Opponent] Roronoa Zoro [<mark><link=\"OP09-076\">OP09-076</link></mark>]: Deploy Brook [<mark><link=\"OP09-073\">OP09-073</link></mark>]".to_owned());
    c.recorded["players"][1]["characters"][0]["sick"] = json!(true);
    assert_eq!(c.who(Site::RecordedOnly), None, "the deploying card is the one asking");
    let mut c = battle(true);
    c.recorded["players"][1]["characters"][0]["sick"] = json!(false);
    assert_eq!(c.who(Site::RecordedOnly), None, "the Deploy line names the id, but the table doesn't mark this copy as played this round");
}

/// OP09-072 Franky: "[On Play] You may DON!! -2, trash 1 card from your hand: draw 2". The sim asks "use this?" with an
/// empty hand, then refuses the step that trashes (`CanUseV3ActionStep` 3823, run 8 game 281 at 138).
fn franky_prompt(hand: usize, don: u64) -> Case {
    let mut c = foxy_prompt(don);
    let t = &mut c.recorded;
    t["phase"] = json!("PlayerTurn_Action");
    t["players"][1]["leader"]["id"] = json!("OP09-072");
    t["players"][1]["hand"] = json!((0..hand).map(|k| card_json(40 + k as i64, "OP02-060", false)).collect::<Vec<_>>());
    c
}

#[test]
fn d071_skips_the_question_of_an_effect_whose_hand_price_the_hand_cannot_pay() {
    assert_eq!(franky_prompt(0, 9).who(Site::RecordedOnly), Some("D071"), "an empty hand");
    assert_eq!(franky_prompt(1, 9).who(Site::RecordedOnly), None, "one card pays");
    assert_eq!(franky_prompt(0, 1).who(Site::RecordedOnly), Some("D071"), "too few DON!! as well");
    assert_eq!(franky_prompt(1, 1).who(Site::RecordedOnly), Some("D071"), "one card, but DON!! -2 with 1 DON!!");
    let mut c = franky_prompt(0, 9);
    c.recorded["phase"] = json!("Attack_WaitOnBlocker");
    assert_eq!(c.who(Site::RecordedOnly), None, "Franky's [On Play] isn't asked in a battle");
}

/// D033 in the Counter Step: the attacked card (OP14-111 here) was K.O.'d by a Counter Event, lies in the
/// trash, and both tables ask its [On K.O.]; the engine's battle still stands, the sim's is over.
fn on_ko_after_a_counter_event() -> Case {
    let mut c = kid();
    for t in [&mut c.recorded, &mut c.engine] {
        t["players"][0]["characters"] = json!([]);
        t["players"][0]["trash"] = json!([rv_card(4999, "OP14-111")]);
        t["effect"] = json!({"card": 4999, "step": 0, "targets": []});
    }
    c.engine["phase"] = json!("Attack_WaitOnCounters");
    c
}

#[test]
fn d033_takes_the_on_ko_of_a_card_a_counter_event_removed_and_no_other_case() {
    let db = optcg_cards::testing::set_db("1.46b");
    let c = on_ko_after_a_counter_event();
    assert_eq!(c.who_in(&db, Site::Table), Some("D033"));
    type Change = fn(&mut Case);
    let near: [(&str, Change); 5] = [
        ("the card isn't in the trash", |c| {
            for t in [&mut c.recorded, &mut c.engine] {
                t["players"][0]["trash"] = json!([]);
                t["players"][0]["hand"] = json!([rv_card(4999, "OP14-111")]);
            }
        }),
        ("a card with no [On K.O.]", |c| {
            for t in [&mut c.recorded, &mut c.engine] {
                t["players"][0]["trash"][0]["id"] = json!("OP02-060");
            }
        }),
        ("the question is another card's", |c| {
            for t in [&mut c.recorded, &mut c.engine] {
                t["effect"]["card"] = json!(4998);
                t["players"][0]["trash"][0]["uid"] = json!(4998);
            }
        }),
        ("the engine's table has more differences", |c| c.engine["players"][0]["don_active"] = json!(9)),
        ("the engine's attacker is still on the field", |c| c.engine["defender"] = json!(1)),
    ];
    for (what, f) in near {
        let mut c = on_ko_after_a_counter_event();
        f(&mut c);
        assert_eq!(c.who_in(&db, Site::Table), None, "{what}");
    }
}

// D062: the two limits of its matcher. The cases are games of the trial with the recorded table changed by one card.

fn old_game(name: &str) -> RecordedGame {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name);
    optcg_conform::load::load_games(&[path]).games.into_iter().next().expect("one game")
}

/// Whether D062 excuses the engine listing `card`'s first ability at decision `index` of `game`, as its table is.
fn d062_excuses(game: &RecordedGame, index: usize, table: &Value, card: i64) -> bool {
    let db = optcg_cards::testing::set_db("1.46b");
    let action = json!({ "kind": "ability", "choice": 0, "card": card });
    let engine = table.clone();
    let ctx = MatchCtx {
        db: &db,
        rec: game,
        index,
        recorded_table: table,
        engine_table: &engine,
        engine_options: &[],
        engine_effect: None,
        resolving_trigger: None,
        outcome: None,
        ordering: None,
        battle_boosts: &[],
        trigger_trash: &[],
        sim_line: false,
        sim_action: None,
        names_line: false,
        game: None,
        site: Site::EngineExtra { action: &action },
    };
    shared().excuse(&ctx) == Some("D062")
}

/// Trial 1 game 0, decision 64: OP01-055 ("rest 2 of your Characters") with 1 untapped Character is listed by
/// the engine only. With exactly 2 untapped the sim lists it too, so nothing is excused.
#[test]
fn d062_price_of_characters_is_excused_below_the_count_and_not_at_it() {
    let game = old_game("trial1-0.json.gz");
    let mut table = optcg_simfmt::normalize(&game.moves[64].state, game.version);
    assert!(d062_excuses(&game, 64, &table, -110), "1 untapped of 2 needed");
    let first = table["players"][1]["characters"][0].clone();
    let mut second = first.clone();
    second["uid"] = json!(-7777);
    table["players"][1]["characters"].as_array_mut().unwrap().push(second);
    assert!(!d062_excuses(&game, 64, &table, -110), "exactly 2 untapped: the sim lists it");
}

/// Trial 2 game 8, decision 216: OP05-028 ("K.O. up to 1 ... cost 2 or less") with no opponent Character of cost
/// 2 or less. An opponent Character of exactly cost 2 is in reach, so nothing is excused; cost 3 is not.
#[test]
fn d062_ko_with_no_target_is_excused_above_the_cost_and_not_at_it() {
    let game = old_game("trial2-8.json.gz");
    let mut table = optcg_simfmt::normalize(&game.moves[216].state, game.version);
    assert!(d062_excuses(&game, 216, &table, 90), "no opponent Character of cost 2 or less");
    table["players"][1]["characters"][2]["cost"] = json!(3);
    assert!(d062_excuses(&game, 216, &table, 90), "cost 3 is out of reach of cost 2 or less");
    table["players"][1]["characters"][2]["cost"] = json!(2);
    assert!(!d062_excuses(&game, 216, &table, 90), "exactly cost 2: the sim lists it");
}

/// Wave 7: the order question of replacements whose price can't be paid, for "rest 2 of your cards instead"
/// (OP15-035 Laboon, OP16-033 Morley: the active Leader, Stage and Characters plus the active DON!! number fewer than
/// two) and for ST29-008 Nami ("turn 1 card from the top of your Life cards face-up", the top card already face up).
/// The sim queues them and asks the order click; the engine offers nothing.
#[test]
fn d039_wave7_also_skips_the_order_question_of_laboon_with_too_few_active_cards_and_nami_with_the_top_card_up() {
    let db = optcg_cards::testing::set_db("1.46b");
    let with = |ids: [&str; 2], f: &dyn Fn(&mut Value, usize)| {
        let mut c = order_of_nicos();
        let i = c.index;
        c.rec.moves[i].state["action_choices"] = json!([{"id": ids[0]}, {"id": ids[1]}]);
        let actor = c.recorded["actor"].as_u64().expect("an actor") as usize;
        f(&mut c.recorded, actor);
        c
    };
    let all_rested_with = |dons: u64| {
        move |t: &mut Value, a: usize| {
            t["players"][a]["don_active"] = json!(dons);
            t["players"][a]["leader"]["rested"] = json!(true);
            if let Some(list) = t["players"][a]["characters"].as_array_mut() {
                list.iter_mut().for_each(|c| c["rested"] = json!(true));
            }
            t["players"][a]["stage"] = json!([]);
        }
    };
    let who = |c: &Case| c.who_in(&db, Site::RecordedOnly);
    assert_eq!(who(&with(["OP15-035", "OP15-035"], &all_rested_with(1))), Some("D039"), "Laboon, one active DON!! and nothing else standing");
    assert_eq!(who(&with(["OP15-035", "OP15-035"], &all_rested_with(2))), None, "two active DON!! pay");
    let up = |top_up: bool| {
        move |t: &mut Value, a: usize| {
            // The table lists the Life cards bottom first: the last one is the top card.
            let (mut bottom, mut top) = (card_json(7, "OP02-061", false), card_json(8, "OP02-062", false));
            bottom["face_up"] = json!(false);
            top["face_up"] = json!(top_up);
            t["players"][a]["life"] = json!([bottom, top]);
        }
    };
    assert_eq!(who(&with(["ST29-008", "ST29-008"], &up(true))), Some("D039"), "Nami with the top card face up");
    assert_eq!(who(&with(["ST29-008", "ST29-008"], &up(false))), None, "Nami with it face down");
    let bottom_up = |t: &mut Value, a: usize| {
        t["players"][a]["life"] = json!([{"uid": 7, "id": "OP02-061", "face_up": true}, {"uid": 8, "id": "OP02-062", "face_up": false}]);
    };
    assert_eq!(who(&with(["ST29-008", "ST29-008"], &bottom_up)), None, "Nami with the top card face down and the bottom one up");
}

// Wave 7: the cards by their print that follow the words a second step further ----------------------

fn named(id: &str, c: &Case, db: &optcg_cards::CardDb, site: Site<'_>, sim_line: bool) -> bool {
    named_in(id, c, db, site, sim_line, None)
}

/// [`named`] where the same game on the sim's cards runs the effect's ability `sim_action`.
fn named_in(id: &str, c: &Case, db: &optcg_cards::CardDb, site: Site<'_>, sim_line: bool, sim_action: Option<u8>) -> bool {
    let ctx = MatchCtx {
        db,
        rec: &c.rec,
        index: c.index,
        recorded_table: &c.recorded,
        engine_table: &c.engine,
        engine_options: &c.options,
        engine_effect: c.effect.as_ref(),
        resolving_trigger: None,
        outcome: None,
        ordering: None,
        battle_boosts: &c.boosts,
        trigger_trash: &c.triggers,
        sim_line,
        sim_action,
        names_line: false,
        game: None,
        site,
    };
    MATCHERS.iter().find(|(i, _)| *i == id).unwrap_or_else(|| panic!("no matcher {id}")).1(&ctx)
}

/// A Character of seat 0 whose [On Play] is at its step `step`, asking for one of its options, in the recorded table.
fn asking(id: &str, step: u8, own: Vec<Value>, theirs: Vec<Value>) -> Case {
    let mut c = buggy_main();
    let mut asker = card_json(5, id, false);
    asker["cost"] = json!(3);
    let mut mine = vec![asker];
    mine.extend(own);
    c.recorded["players"][0]["characters"] = json!(mine);
    c.recorded["players"][1]["characters"] = json!(theirs);
    c.recorded["effect"] = json!({"card": 5, "step": step, "targets": []});
    c.effect = Some(EngineEffect { card: 5, card_id: id.to_owned(), action: 0, step, targets: Vec::new() });
    c
}

/// OP09-014 Limejuice ("up to 1 [Blocker] Character that has 4000 power or less"): the sim also lists a Character that
/// has no [Blocker] (the data reads the power only); the extra option is excused where the card has no [Blocker] passive
/// in force, and a card with one (Doflamingo) is no extra the words rule out.
#[test]
fn d068_excuses_a_card_without_blocker_for_limejuice_and_not_one_with_it() {
    let sim_db = optcg_cards::testing::set_db("1.46b");
    let (mohji, wall) = (card_json(77, "OP02-060", false), card_json(78, "OP09-031", false));
    let c = asking("OP09-014", 0, vec![], vec![mohji, wall]);
    let click = |uid: i64| json!({"kind": "click", "card": uid});
    assert!(named("D068", &c, &sim_db, Site::RecordedExtra { action: &click(77) }, false), "Mohji has no [Blocker]");
    assert!(!named("D068", &c, &sim_db, Site::RecordedExtra { action: &click(78) }, false), "Doflamingo has one");
    let mut negated = c.clone();
    negated.recorded["players"][1]["characters"][1]["silenced"] = json!(true);
    assert!(named("D068", &negated, &sim_db, Site::RecordedExtra { action: &click(78) }, false), "a negated [Blocker] is none");
}

/// D067's engine-only reading: the "add up to 1 DON!!" choice of an old-format card (OP03-072's [Trigger], action 1 step 1;
/// OP05-067's [When Attacking], action 0 step 0) is the engine's own question; a newer card's DON!! choice (OP16-063
/// Kuzan's "add up to 2", which the sim asks too) and another step of the old card are not.
#[test]
fn d067_answers_the_old_don_question_only() {
    let set = optcg_cards::testing::set_db("1.46b");
    let at = |id: &str, action: u8, step: u8| {
        let mut c = buggy_main();
        c.effect = Some(EngineEffect { card: 5, card_id: id.to_owned(), action, step, targets: Vec::new() });
        c
    };
    assert!(named("D067", &at("OP03-072", 1, 1), &set, Site::EngineOnlyDecision, false), "OP03-072's [Trigger]");
    assert!(named("D067", &at("OP05-067", 0, 0), &set, Site::EngineOnlyDecision, false), "OP05-067's [When Attacking]");
    assert!(!named("D067", &at("OP16-063", 0, 0), &set, Site::EngineOnlyDecision, false), "a newer card");
    assert!(!named("D067", &at("OP03-072", 1, 2), &set, Site::EngineOnlyDecision, false), "the step that adds");
    assert!(!named("D067", &at("OP03-072", 1, 1), &set, Site::Table, false), "only the engine's own question");
    let yes = optcg_conform::differences::d067_answer(&[
        Action::Button { kind: optcg_core::ButtonKind::V3Choice, choice: 0 },
        Action::Button { kind: optcg_core::ButtonKind::V3Choice, choice: 1 },
    ]);
    assert_eq!(yes, Some(Action::Button { kind: optcg_core::ButtonKind::V3Choice, choice: 1 }));
}

/// OP06-014 Ratchet ("You may trash any number of {FILM} type cards from your hand", D068's by-text line): the sim lists
/// a hand card of any type. rec11 run 4 game 147 at 171 picks OP08-004 Kuromarimo, {Drum Kingdom}; a {FILM} card (ST05-013
/// Bins) is no extra the words rule out.
#[test]
fn d068_excuses_a_card_outside_ratchets_type_and_not_one_of_it() {
    let sim_db = optcg_cards::testing::set_db("1.46b");
    let mut c = asking("OP06-014", 0, vec![], vec![]);
    c.recorded["players"][0]["hand"] = json!([card_json(77, "OP08-004", false), card_json(78, "ST05-013", false)]);
    let click = |uid: i64| json!({"kind": "click", "card": uid});
    assert!(named("D068", &c, &sim_db, Site::RecordedExtra { action: &click(77) }, false), "Kuromarimo isn't {{FILM}}");
    assert!(!named("D068", &c, &sim_db, Site::RecordedExtra { action: &click(78) }, false), "Bins is");
}

/// OP06-103 Kawamatsu ("Characters with 0 power", the official answer: a Character at below 0 can't be chosen): the sim
/// also lists a Character below 0; it is excused only for a recorded power below 0.
#[test]
fn d068_excuses_a_character_below_zero_for_kawamatsu_and_no_other() {
    let sim_db = optcg_cards::testing::set_db("1.46b");
    let with_power = |p: i64| {
        let mut ch = card_json(77, "OP02-060", false);
        ch["power"] = json!(p);
        asking("OP06-103", 1, vec![ch], vec![])
    };
    let click = json!({"kind": "click", "card": 77});
    assert!(named("D068", &with_power(-1000), &sim_db, Site::RecordedExtra { action: &click }, false));
    assert!(!named("D068", &with_power(1000), &sim_db, Site::RecordedExtra { action: &click }, false), "1000 power is the engine's to refuse too");
}

/// EB01-045 Brook ("your opponent has a Character with a cost of 0"): the sim gives [Rush] for an own Character at cost 0
/// alone; the engine doesn't. The game stops there when the recorded table is the engine's but for Brook's attack
/// mark. Not when the opponent has a cost-0 Character too (the engine would give [Rush] as well), and not when nobody has.
#[test]
fn d069_stops_at_brooks_rush_for_an_own_cost_zero_character_alone() {
    let sim_db = optcg_cards::testing::set_db("1.46b");
    let zero = || {
        let mut z = card_json(6, "OP02-060", false);
        z["cost"] = json!(0);
        z
    };
    let case = |own: bool, theirs: bool| {
        let mut c = asking("EB01-045", 0, if own { vec![zero()] } else { vec![] }, if theirs { vec![zero()] } else { vec![] });
        c.recorded["effect"] = Value::Null;
        c.effect = None;
        c.engine = c.recorded.clone();
        c.engine["players"][0]["characters"][0]["sick"] = json!(true);
        c
    };
    assert!(named("D069", &case(true, false), &sim_db, Site::WholeDecision, true), "an own cost-0 Character alone");
    assert!(!named("D069", &case(true, true), &sim_db, Site::WholeDecision, true), "the opponent has one too");
    assert!(!named("D069", &case(false, false), &sim_db, Site::WholeDecision, true), "nobody has one");
    assert!(!named("D069", &case(true, false), &sim_db, Site::WholeDecision, false), "the same game on the sim's cards must give the recorded decision");
}

// Wave 7, fix round 1 ---------------------------------------------------------------------------

/// The Block Step of an attack by `attacker` (uid 5 of seat 0) on seat 1's Leader, seat 1 with two Characters that have a
/// [Blocker] passive (OP09-031 Doflamingo, uids 77 and 78). `engine` and `recorded` are the Blockers each side lists.
fn block_step(attacker: &str, recorded: &[i64], engine: &[i64]) -> Case {
    let mut c = buggy_main();
    for t in [&mut c.recorded, &mut c.engine] {
        t["phase"] = json!("Attack_WaitOnBlocker");
        t["attacker"] = json!(5);
        t["players"][0]["characters"] = json!([card_json(5, attacker, false)]);
        t["players"][1]["characters"] = json!([card_json(77, "OP09-031", false), card_json(78, "OP09-031", false)]);
    }
    let i = c.index;
    c.rec.moves[i].actions = std::iter::once(json!({"kind": "button", "name": "NoBlocker"}))
        .chain(recorded.iter().map(|&u| json!({"kind": "click", "card": u})))
        .collect();
    c.options = std::iter::once(Action::Button { kind: optcg_core::ButtonKind::NoBlocker, choice: -1 })
        .chain(engine.iter().map(|&u| Action::Pick(u as Uid)))
        .collect();
    c
}

/// D077 excuses only a passive [Unblockable] whose condition can change (Karoo's power, ST01-012's DON!!), and only where
/// one side lists no Blocker and the other lists exactly the ready Blockers. Not Onigumo, whose [Unblockable] has no
/// condition, either way; not a list of Karoo's that differs by one Blocker; not an attacker without the passive.
#[test]
fn d077_excuses_only_the_all_or_nothing_difference_of_a_conditional_unblockable() {
    let set = optcg_cards::testing::set_db("1.46b");
    let click = |uid: i64| json!({"kind": "click", "card": uid});
    let (a77, a78) = (click(77), click(78));
    let karoo = block_step("OP18-004", &[], &[77, 78]);
    assert!(named("D077", &karoo, &set, Site::EngineExtra { action: &a77 }, false), "Karoo: the engine lists both Blockers, the sim none");
    let mut karoo = block_step("OP18-004", &[77, 78], &[]);
    for t in [&mut karoo.recorded, &mut karoo.engine] {
        t["players"][0]["characters"][0]["power"] = json!(7000);
    }
    assert!(named("D077", &karoo, &set, Site::RecordedExtra { action: &a77 }, false), "Karoo at 7000: the sim lists them, the engine none (read live)");
    karoo.recorded["players"][0]["characters"][0]["power"] = json!(6000);
    assert!(!named("D077", &karoo, &set, Site::RecordedExtra { action: &a77 }, false), "Karoo at 6000: the engine's none contradicts its own reading");
    // The live reading from the table: with it on, the engine listing every Blocker is the engine that forgot the keyword.
    let at = |id: &str, field: &str, n: i64| {
        let mut c = block_step(id, &[], &[77, 78]);
        for t in [&mut c.recorded, &mut c.engine] {
            t["players"][0]["characters"][0][field] = json!(n);
        }
        c
    };
    assert!(!named("D077", &at("OP18-004", "power", 8000), &set, Site::EngineExtra { action: &a77 }, false), "Karoo at 8000, the engine lists both");
    assert!(named("D077", &at("OP18-004", "power", 5000), &set, Site::EngineExtra { action: &a77 }, false), "Karoo at 5000, below the threshold");
    assert!(!named("D077", &at("ST01-012", "don", 2), &set, Site::EngineExtra { action: &a77 }, false), "ST01-012 with 2 DON!! given");
    assert!(named("D077", &at("ST01-012", "don", 1), &set, Site::EngineExtra { action: &a77 }, false), "ST01-012 with 1");
    let onigumo = block_step("OP18-098", &[], &[77, 78]);
    assert!(!named("D077", &onigumo, &set, Site::EngineExtra { action: &a77 }, false), "Onigumo, the engine lists Blockers");
    let onigumo = block_step("OP18-098", &[77, 78], &[]);
    assert!(!named("D077", &onigumo, &set, Site::RecordedExtra { action: &a78 }, false), "Onigumo, the sim lists Blockers");
    let both = block_step("OP18-004", &[77], &[77, 78]);
    assert!(!named("D077", &both, &set, Site::EngineExtra { action: &a78 }, false), "Karoo, the sim lists 77, the engine 77 and 78");
    let one = block_step("OP18-004", &[], &[77]);
    assert!(!named("D077", &one, &set, Site::EngineExtra { action: &a77 }, false), "Karoo, the engine lists only one of the two ready Blockers");
    let dof = block_step("OP09-031", &[], &[77, 78]);
    assert!(!named("D077", &dof, &set, Site::EngineExtra { action: &a77 }, false), "Doflamingo attacking");
}

// The wave's cards by their print, whose skipped step the sim still ran: the drawn cards, the power, the question.

/// The recorded table of a card of seat 0 whose step `step` the sim ran (`recorded`) and the engine's, which the words
/// stopped before it (`engine`): `own` Characters beside it, `theirs` Characters of the opponent's.
fn skipped_step(id: &str, step: u8, own: Vec<Value>, theirs: Vec<Value>) -> Case {
    let mut c = asking(id, step, own, theirs);
    c.engine = c.recorded.clone();
    c.engine["effect"] = Value::Null;
    c.effect = None;
    c
}

fn at_cost(uid: i64, id: &str, cost: i64) -> Value {
    let mut c = card_json(uid, id, false);
    c["cost"] = json!(cost);
    c
}

fn plain_cards(first: i64, n: usize) -> Vec<Value> {
    (0..n).map(|i| card_json(first + i as i64, "OP02-060", false)).collect()
}

/// OP08-086 Ginrummy ("your opponent has a Character with a cost of 0: draw 2 cards and trash 2"): with an own cost-0 Character
/// alone the sim drew 2 and asks for the trash; the engine's hand is two cards short and its deck two longer, and it asks
/// nothing. The game stops there only where the tables differ by exactly those two cards; one card off is a fault.
#[test]
fn d069_stops_at_ginrummys_two_drawn_cards_and_no_other_difference_of_the_hand() {
    let set = optcg_cards::testing::set_db("1.46b");
    let case = |drew: usize| {
        let mut c = skipped_step("OP08-086", 0, vec![at_cost(6, "OP02-060", 0)], vec![]);
        c.recorded["effect"] = json!({"card": 5, "step": 1, "targets": []});
        c.recorded["players"][0]["hand"] = json!(plain_cards(100, 2));
        c.recorded["players"][0]["deck"] = json!(plain_cards(200, 3));
        c.engine["players"][0]["hand"] = json!(plain_cards(100, 2 - drew.min(2)));
        c.engine["players"][0]["deck"] = json!(plain_cards(200, 3 + drew));
        c
    };
    assert!(named("D069", &case(2), &set, Site::WholeDecision, true), "two cards drawn by the sim");
    assert!(!named("D069", &case(1), &set, Site::WholeDecision, true), "one card is not what the step draws");
}

/// OP17-066 Orochi ("If you have a Character with a cost of 10 or more", the owner's own): the sim counted the opponent's
/// cost-10 Character (rec6/out3 game 6, decision 101: its owner's highest cost 5, the opponent's 10) and drew 2.
#[test]
fn d069_stops_at_orochis_draw_when_only_the_opponent_has_the_cost_ten() {
    let set = optcg_cards::testing::set_db("1.46b");
    let case = |own_cost: i64, drew: usize| {
        let mut c = skipped_step("OP17-066", 1, vec![at_cost(6, "OP02-060", own_cost)], vec![at_cost(7, "OP02-060", 10)]);
        c.recorded["effect"] = json!({"card": 5, "step": 2, "targets": []});
        c.recorded["players"][0]["hand"] = json!(plain_cards(100, 2));
        c.recorded["players"][0]["deck"] = json!(plain_cards(200, 3));
        c.engine["players"][0]["hand"] = json!(plain_cards(100, 2 - drew));
        c.engine["players"][0]["deck"] = json!(plain_cards(200, 3 + drew));
        c
    };
    assert!(named("D069", &case(5, 2), &set, Site::WholeDecision, true), "only the opponent has cost 10");
    assert!(!named("D069", &case(10, 2), &set, Site::WholeDecision, true), "the owner has one too: the engine would draw");
    assert!(!named("D069", &case(5, 1), &set, Site::WholeDecision, true), "one card is not the two drawn");
}

/// OP06-090 Hogback ("return 2 cards from your trash"): with one card in the look list the sim moved it and asked for the
/// next; the engine's effect ended at the price. Two cards in the list are no case.
#[test]
fn d069_stops_at_hogbacks_look_list_shorter_than_his_price() {
    let set = optcg_cards::testing::set_db("1.46b");
    let case = |listed: usize| {
        let mut c = skipped_step("OP06-090", 2, vec![], vec![]);
        c.recorded["effect"] = json!({"card": 5, "step": 2, "targets": []});
        c.recorded["shown"] = json!(plain_cards(300, listed));
        if listed >= 2 {
            // The price is paid: the engine is at the very same step of the effect.
            c.engine = c.recorded.clone();
            c.effect = Some(EngineEffect { card: 5, card_id: "OP06-090".to_owned(), action: 0, step: 2, targets: Vec::new() });
        }
        c
    };
    assert!(named("D069", &case(1), &set, Site::WholeDecision, true), "one card listed");
    assert!(!named("D069", &case(2), &set, Site::WholeDecision, true), "two cards pay the price");
}

/// OP07-087 Baskerville (+3000 power with an own cost-0 Character alone) and P-065 Chopper (+2000 until the start of the
/// next turn): the sim's power is the engine's plus exactly that, and the game stops; another amount is a fault.
#[test]
fn d069_stops_at_the_power_baskerville_and_chopper_get_from_the_sim_and_no_other() {
    let set = optcg_cards::testing::set_db("1.46b");
    for (id, plus) in [("OP07-087", 3000i64), ("P-065", 2000)] {
        let case = |given: i64| {
            let mut c = skipped_step(id, 0, vec![at_cost(6, "OP02-060", 0)], vec![]);
            c.recorded["effect"] = Value::Null;
            c.recorded["players"][0]["characters"][0]["power"] = json!(3000 + given);
            c.engine = c.recorded.clone();
            c.engine["players"][0]["characters"][0]["power"] = json!(3000);
            c
        };
        assert!(named("D069", &case(plus), &set, Site::WholeDecision, true), "{id}: exactly {plus} more");
        assert!(!named("D069", &case(plus + 1000), &set, Site::WholeDecision, true), "{id}: another amount");
    }
}

// Taken over from the review's probes (d016_perona_by_data) -------------------------------------

/// Game 1000006 move 8 doctored as `kyo_cant_pay`, with OP15-090 Perona in Kyo's place ("If your Character with 7000
/// base power or less would be removed from the field by your opponent's effect, you may trash 1 card from your hand
/// instead") and `hand` cards in her owner's hand; the recorded answer is Cancel.
fn perona_prompt(hand: usize) -> Case {
    let mut c = Case::new(1000006, 8);
    c.rec.moves[7].state["effect"] = json!({"card": 30, "step": 0, "targets": []});
    for k in [7usize, 8] {
        if let Some(list) = c.rec.moves[k].state["players"][1]["characters"].as_array_mut() {
            for ch in list.iter_mut().filter(|ch| ch["uid"] == json!(-80)) {
                ch["id"] = json!("OP15-090");
            }
        }
    }
    let m = &mut c.rec.moves[8];
    kyo_prompt(&mut m.state, -80, hand, &[-80]);
    m.actions = if hand > 0 { vec![cancel(), hand_click(&m.state)] } else { vec![cancel()] };
    m.chosen = 0;
    c.recorded = optcg_simfmt::normalize(&c.rec.moves[8].state, c.rec.version);
    c
}

/// D016 finds OP15-090 Perona by her data (worker's concern 8: no test). With an empty hand the sim's prompt is skipped
/// (the engine asks nothing); with one card she can pay, and nothing is excused.
#[test]
fn d016_perona_by_data() {
    let set = optcg_cards::testing::set_db("1.46b");
    let empty = perona_prompt(0);
    let one = perona_prompt(1);
    assert_eq!(empty.who_in(&set, Site::RecordedOnly), Some("D016"));
    assert_eq!(one.who_in(&set, Site::RecordedOnly), None);
}

/// Limejuice's D068 reading is the engine's live one for a passive [Blocker] that has a condition of its own: Cosette
/// (OP06-072) under a {GERMA 66} Leader has it only with 2 or more DON!! fewer than the opponent's. Below the border the
/// engine rightly doesn't list her, and the sim's extra option is excused; at the border she is listed by both.
#[test]
fn d068_reads_a_blockers_own_condition_for_limejuice() {
    let sim_db = optcg_cards::testing::set_db("1.46b");
    let click = json!({"kind": "click", "card": 77});
    let case = |own_deck: i64| {
        let mut c = asking("OP09-014", 0, vec![], vec![card_json(77, "OP06-072", false)]);
        c.recorded["players"][1]["leader"]["id"] = json!("OP06-042");
        c.recorded["players"][1]["don_deck"] = json!(own_deck);
        c.recorded["players"][0]["don_deck"] = json!(0);
        c
    };
    assert!(named("D068", &case(0), &sim_db, Site::RecordedExtra { action: &click }, false), "10 against 10: no [Blocker]");
    assert!(!named("D068", &case(3), &sim_db, Site::RecordedExtra { action: &click }, false), "7 against 10: she has it");
}

/// The narrowed rule takes the ability the recorded effect belongs to from the same game on the sim's cards
/// (`MatchCtx::sim_action`). OP06-013 and EB05-025's changed [Trigger] (ability 1) shares steps 1 and 2 with their
/// unchanged [On Play] (ability 0); OP10-071's changed [On Your Opponent's Attack] (ability 1) shares step 1 with its [On Play].
/// Without the ability, a step is the changed one only if every ability that has it changed there.
#[test]
fn d069_asks_the_ability_the_recorded_effect_belongs_to() {
    let set = optcg_cards::testing::set_db("1.46b");
    let said = |id: &str, step: u8, action: Option<u8>| named_in("D069", &skipped_step(id, step, vec![], vec![]), &set, Site::WholeDecision, true, action);
    for id in ["OP06-013", "EB05-025"] {
        for step in [1u8, 2] {
            assert!(said(id, step, Some(1)), "{id} [Trigger] at step {step}");
            assert!(!said(id, step, Some(0)), "{id} [On Play] at step {step}");
        }
    }
    assert!(said("OP10-071", 1, Some(1)), "OP10-071 [On Your Opponent's Attack] at its changed step");
    assert!(!said("OP10-071", 1, Some(0)), "OP10-071 [On Play] at step 1");
    assert!(said("OP12-058", 1, Some(1)) && said("OP12-058", 1, Some(0)), "OP12-058: both abilities differ at step 1");
    for step in [0u8, 1, 2] {
        assert!(!said("OP10-071", step, None), "OP10-071 at step {step} with no ability to name");
    }
    assert!(said("OP06-090", 2, None), "Hogback has one ability");
}

// Rec-fix 8 ------------------------------------------------------------------------------------------

/// OP09-014 Limejuice ("up to 1 [Blocker] Character that has 4000 power or less") in a game where OP10-099 Kid's [End of
/// Your Turn] gave ST36-001 Cavendish [Blocker] until the end of the opponent's next turn (run 5 game 80 at 72). The table
/// shows no passive [Blocker] on him, but the engine's own game has the given one: offering him is right, and D068 may not
/// forbid it. A Character with no [Blocker] at all stays forbidden and its listing by the sim stays excused.
#[test]
fn d068_does_not_forbid_a_character_whose_blocker_an_effect_gave() {
    use optcg_core::actions::ButtonKind;
    use optcg_core::testing::{Scenario, uid};
    let deck = ["OP02-060"; 12];
    let mut g = Scenario::new(optcg_cards::testing::set_db("1.46b"), ["OP17-039", "OP10-099"])
        .turn(3, Seat::P1)
        .deck(Seat::P0, &deck)
        .deck(Seat::P1, &deck)
        .life(Seat::P0, &["OP02-060"])
        .life(Seat::P1, &["OP02-060", "OP02-060"])
        .don(Seat::P0, 10, 0, 0)
        .don(Seat::P1, 10, 0, 0)
        .field(Seat::P1, &["ST36-001", "OP02-060"])
        .build();
    let (cavendish, mohji) = (uid(&g, Seat::P1, ZoneKind::Characters, "ST36-001"), uid(&g, Seat::P1, ZoneKind::Characters, "OP02-060"));
    g.apply(&Action::EndTurn).expect("the turn ends");
    for _ in 0..8 {
        if g.effect().is_none() && g.decision().actor == Seat::P0 {
            break;
        }
        let o = g.decision().options.clone();
        let a = o
            .iter()
            .copied()
            .find(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay, .. }))
            .or_else(|| o.contains(&Action::Pick(cavendish)).then_some(Action::Pick(cavendish)))
            .unwrap_or(o[0]);
        g.apply(&a).expect("answers");
    }
    assert!(optcg_core::keywords::has_blocker(&g, cavendish) && !optcg_core::keywords::has_blocker(&g, mohji), "Kid gave Cavendish [Blocker]");
    let db = optcg_cards::testing::set_db("1.46b");
    let mut c = asking("OP09-014", 0, vec![], vec![card_json(i64::from(cavendish), "ST36-001", false), card_json(i64::from(mohji), "OP02-060", false)]);
    c.game = Some(g);
    let click = |u: Uid| json!({"kind": "click", "card": i64::from(u)});
    assert_eq!(c.who_in(&db, Site::Forbidden { action: &click(cavendish) }), None, "the engine offers a Character the print allows");
    assert_eq!(c.who_in(&db, Site::RecordedExtra { action: &click(cavendish) }), None, "and the sim's list holds nothing the words rule out");
    assert_eq!(c.who_in(&db, Site::Forbidden { action: &click(mohji) }), Some("D068"), "a Character with no [Blocker] is still forbidden");
    assert_eq!(c.who_in(&db, Site::RecordedExtra { action: &click(mohji) }), Some("D068"), "and the sim's listing of it still excused");
    let mut c2 = c.clone();
    c2.game = None;
    assert_eq!(c2.who_in(&db, Site::Forbidden { action: &click(cavendish) }), Some("D068"), "with no game, the table's passives are all there is");
}

/// A printed cost of `n` on a Character of the pool: its id.
fn id_of_printed_cost(db: &optcg_cards::CardDb, n: i8) -> String {
    (0..db.len() as u16)
        .map(|i| db.def(optcg_cards::CardIdx(i)))
        .find(|d| d.kind == optcg_cards::CardKind::Character && d.cost == n && !d.legacy)
        .unwrap_or_else(|| panic!("a Character of printed cost {n}"))
        .id
        .clone()
}

/// ST38-013 Mr.5 (Gem) ("your opponent has 2 or more Characters with a base cost of 4 or more": the printed cost, CR 4-9-2):
/// the sim K.O.s with the Leader's type alone. The game stops at the K.O. question only where the opponent has fewer than 2
/// Characters of printed cost 4 or more, whatever their cost is now.
#[test]
fn d069_stops_at_mr_5s_k_o_by_the_printed_cost_of_the_opponents_characters() {
    let set = optcg_cards::testing::set_db("1.46b");
    let (four, three, one) = (id_of_printed_cost(&set, 4), id_of_printed_cost(&set, 3), id_of_printed_cost(&set, 1));
    let stops = |theirs: Vec<Value>| {
        let c = skipped_step("ST38-013", 0, vec![], theirs);
        named("D069", &c, &set, Site::WholeDecision, true)
    };
    assert!(stops(vec![]), "no such Character");
    assert!(stops(vec![at_cost(7, &four, 4)]), "1 such Character stops");
    assert!(stops(vec![at_cost(7, &four, 4), at_cost(8, &one, 1)]), "one beside a printed cost 1 stops");
    assert!(!stops(vec![at_cost(7, &four, 4), at_cost(8, &four, 4)]), "2 such Characters: the K.O. is allowed");
    assert!(!stops(vec![at_cost(7, &four, 1), at_cost(8, &four, 2)]), "printed cost 4 cut to 1 and 2 still counts: no stop");
    assert!(!stops(vec![at_cost(7, &four, 0), at_cost(8, &four, 4)]), "one cut to 0 and one at 4: two of printed cost 4");
    assert!(stops(vec![at_cost(7, &three, 5), at_cost(8, &three, 5)]), "printed cost 3 raised to 5 twice: still a stop");
}

/// D068's reading for Limejuice trusts the engine for the [Blocker] an effect gave only (rec-fix 8, M3): a passive [Blocker]
/// the engine alone holds (Cosette at 7 DON!! against 10 in the engine's game, 10 against 10 in the table) is still read from
/// the table, so an offer of her is forbidden.
#[test]
fn d068_reads_a_passive_blocker_from_the_table_even_when_the_engine_holds_it() {
    use optcg_core::testing::{Scenario, uid};
    let deck = ["OP02-060"; 12];
    let g = Scenario::new(optcg_cards::testing::set_db("1.46b"), ["OP17-039", "OP06-042"])
        .turn(3, Seat::P0)
        .deck(Seat::P0, &deck)
        .deck(Seat::P1, &deck)
        .life(Seat::P0, &["OP02-060"])
        .life(Seat::P1, &["OP02-060"])
        .don(Seat::P0, 10, 0, 0)
        .don(Seat::P1, 7, 0, 3)
        .field(Seat::P1, &["OP06-072"])
        .build();
    let cosette = uid(&g, Seat::P1, ZoneKind::Characters, "OP06-072");
    assert!(optcg_core::keywords::has_blocker(&g, cosette), "the engine holds her passive [Blocker]");
    let db = optcg_cards::testing::set_db("1.46b");
    let mut c = asking("OP09-014", 0, vec![], vec![card_json(i64::from(cosette), "OP06-072", false)]);
    c.recorded["players"][1]["leader"]["id"] = json!("OP06-042");
    c.recorded["players"][1]["don_deck"] = json!(0);
    c.recorded["players"][0]["don_deck"] = json!(0);
    c.game = Some(g);
    let click = json!({"kind": "click", "card": i64::from(cosette)});
    assert_eq!(c.who_in(&db, Site::Forbidden { action: &click }), Some("D068"), "the table shows 10 against 10: no [Blocker]");
}

// D087 to D089: EB05-052 Gloriosa, "If you would take damage, you may trash this Character instead." No recording holds
// her; the cases are the sim's code (reports/wave8a-check.md 1.6, 1.7) put into a table.

/// The decision before this one asked Gloriosa (uid 5, seat 0) her first step, in `phase`, and `button` was pressed.
fn gloriosa_before(phase: &str, button: &str) -> Case {
    let mut c = buggy_main();
    let i = c.index - 1;
    let mut before = c.recorded.clone();
    before["players"][0]["characters"] = json!([card_json(5, "EB05-052", false)]);
    before["effect"] = json!({"card": 5, "step": 0, "targets": []});
    before["phase"] = json!(phase);
    c.rec.moves[i].state = before;
    c.rec.moves[i].actions = vec![
        json!({"kind": "button", "button": "Cancel", "choice": -1}),
        json!({"kind": "button", "button": "UseV3OnPlay", "choice": -1}),
    ];
    c.rec.moves[i].chosen = usize::from(button != "Cancel");
    c
}

fn matcher(id: &str) -> optcg_conform::differences::Matcher {
    MATCHERS.iter().find(|(i, _)| *i == id).unwrap_or_else(|| panic!("no matcher {id}")).1
}

/// D087: refused against an effect's damage, the sim deals nothing; the engine dealt it (one Life card fewer), or won the
/// game for the dealer at 0 Life.
#[test]
fn d087_stops_where_the_sim_dropped_refused_effect_damage() {
    let set = optcg_cards::testing::set_db("1.46b");
    let dealt = |phase: &str, button: &str| {
        let mut c = gloriosa_before(phase, button);
        c.engine["players"][0]["life"].as_array_mut().expect("Life cards").pop();
        c
    };
    assert!(named("D087", &dealt("PlayerTurn_Action", "Cancel"), &set, Site::WholeDecision, false), "refused in the Main Phase");
    assert!(named("D087", &dealt("Attack_WaitOnBlocker", "Cancel"), &set, Site::WholeDecision, false), "refused in the Block Step");
    assert!(!named("D087", &dealt("Attack_WaitOnCounters", "Cancel"), &set, Site::WholeDecision, false), "an attack's damage: the sim deals it too");
    assert!(!named("D087", &dealt("PlayerTurn_Action", "UseV3OnPlay"), &set, Site::WholeDecision, false), "used, not refused");
    assert!(!named("D087", &gloriosa_before("PlayerTurn_Action", "Cancel"), &set, Site::WholeDecision, false), "the engine dealt nothing either");
    let mut not_gloriosa = dealt("PlayerTurn_Action", "Cancel");
    let i = not_gloriosa.index - 1;
    not_gloriosa.rec.moves[i].state["players"][0]["characters"] = json!([card_json(5, "OP02-060", false)]);
    assert!(!named("D087", &not_gloriosa, &set, Site::WholeDecision, false), "the prompt of another card");
    // At 0 Life the engine's dealer wins; the sim's game goes on.
    let mut out = gloriosa_before("PlayerTurn_Action", "Cancel");
    let i = out.index - 1;
    out.rec.moves[i].state["players"][0]["life"] = json!([]);
    out.recorded["players"][0]["life"] = json!([]);
    out.outcome = Some(Outcome { winner: Some(Seat::P1), reason: EndReason::LifeOut });
    assert!(matcher("D087")(&out.ctx(Site::WholeDecision)), "the dealer won in the engine");
    out.outcome = Some(Outcome { winner: Some(Seat::P0), reason: EndReason::LifeOut });
    assert!(!matcher("D087")(&out.ctx(Site::WholeDecision)), "the wrong winner");
}

/// D088: the first Gloriosa used, the sim asks the second; the engine has nothing left to replace.
#[test]
fn d088_stops_where_the_sim_asks_a_second_gloriosa() {
    let set = optcg_cards::testing::set_db("1.46b");
    let second = |button: &str| {
        let mut c = gloriosa_before("PlayerTurn_Action", button);
        let i = c.index - 1;
        let both = json!([card_json(5, "EB05-052", false), card_json(6, "EB05-052", false)]);
        c.rec.moves[i].state["players"][0]["characters"] = both.clone();
        c.recorded["players"][0]["characters"] = json!([card_json(6, "EB05-052", false)]);
        c.recorded["effect"] = json!({"card": 6, "step": 0, "targets": []});
        c.engine["players"][0]["characters"] = json!([card_json(6, "EB05-052", false)]);
        c
    };
    assert!(named("D088", &second("UseV3OnPlay"), &set, Site::WholeDecision, false), "the second asked after the first was used");
    assert!(!named("D088", &second("Cancel"), &set, Site::WholeDecision, false), "the first refused: the engine asks the second too");
    let mut asking = second("UseV3OnPlay");
    asking.effect = Some(EngineEffect { card: 6, card_id: "EB05-052".to_owned(), action: 0, step: 0, targets: Vec::new() });
    assert!(!named("D088", &asking, &set, Site::WholeDecision, false), "the engine asks her as well");
    let mut same = second("UseV3OnPlay");
    same.recorded["effect"] = json!({"card": 5, "step": 0, "targets": []});
    same.recorded["players"][0]["characters"] = json!([card_json(5, "EB05-052", false)]);
    assert!(!named("D088", &same, &set, Site::WholeDecision, false), "the same Gloriosa again");
}

/// Review I2, taken over: D088's window. The first Gloriosa (uid 5) was used two decisions before; between, another effect
/// (P1's EB03-055, uid 30, K.O.'d) started a second damage; now the recording asks the second Gloriosa (uid 6), and the
/// engine asks nothing because it dealt that second damage without offering her (its Life one card shorter). That engine
/// would be wrong, and D088 must not excuse it.
#[test]
fn d088_near_a_fresh_damage_in_the_window() {
    let set = optcg_cards::testing::set_db("1.46b");
    assert!(!named("D088", &fresh_damage_case(true), &set, Site::WholeDecision, false), "D088 excuses an engine that skipped the replacement for a second damage");
}

/// The review's case, with the engine's Life shorter (`short_life`) or not.
fn fresh_damage_case(short_life: bool) -> Case {
    let mut c = gloriosa_before("PlayerTurn_Action", "UseV3OnPlay");
    let i = c.index - 1;
    let both = json!([card_json(5, "EB05-052", false), card_json(6, "EB05-052", false)]);
    c.rec.moves[i].state["players"][0]["characters"] = both;
    // Move i-1 becomes move i-2; move i-1 is P1's Robin saying yes to her damage.
    c.rec.moves[i - 1] = c.rec.moves[i].clone();
    let mut robin = c.rec.moves[i].state.clone();
    robin["players"][0]["characters"] = json!([card_json(6, "EB05-052", false)]);
    robin["players"][1]["trash"] = json!([card_json(30, "EB03-055", false)]);
    robin["effect"] = json!({"card": 30, "step": 0, "targets": []});
    c.rec.moves[i].state = robin;
    c.rec.moves[i].chosen = 1;
    c.recorded["players"][0]["characters"] = json!([card_json(6, "EB05-052", false)]);
    c.recorded["effect"] = json!({"card": 6, "step": 0, "targets": []});
    c.engine["players"][0]["characters"] = json!([card_json(6, "EB05-052", false)]);
    if short_life {
        c.engine["players"][0]["life"].as_array_mut().expect("Life cards").pop();
    }
    c
}

/// I2's two clauses, each alone: another effect started in the window (the Life alike), or the engine's Life differs
/// (no other effect). Either one keeps D088 off.
#[test]
fn d088_needs_the_same_damage_and_the_same_life() {
    let set = optcg_cards::testing::set_db("1.46b");
    assert!(!named("D088", &fresh_damage_case(false), &set, Site::WholeDecision, false), "another effect started in the window");
    let mut c = gloriosa_before("PlayerTurn_Action", "UseV3OnPlay");
    let i = c.index - 1;
    c.rec.moves[i].state["players"][0]["characters"] = json!([card_json(5, "EB05-052", false), card_json(6, "EB05-052", false)]);
    c.recorded["players"][0]["characters"] = json!([card_json(6, "EB05-052", false)]);
    c.recorded["effect"] = json!({"card": 6, "step": 0, "targets": []});
    c.engine["players"][0]["characters"] = json!([card_json(6, "EB05-052", false)]);
    assert!(named("D088", &c, &set, Site::WholeDecision, false), "the case itself");
    c.engine["players"][0]["life"].as_array_mut().expect("Life cards").pop();
    assert!(!named("D088", &c, &set, Site::WholeDecision, false), "the engine dealt a damage the sim replaced");
}

/// Review M2: in `Attack_WaitOnCounters` the damage a replacement was asked about is an effect's when the decision before
/// it resolved a card that deals damage (EB03-055, K.O.'d in the Counter Step), and an attack's when it pressed
/// `ResolveAttack`. D087 and D089 read the former there too, never the latter.
#[test]
fn d087_and_d089_read_effect_damage_in_the_counter_step() {
    let set = optcg_cards::testing::set_db("1.46b");
    let in_counter_step = |button: &str, effect_damage: bool| {
        let mut c = gloriosa_before("Attack_WaitOnCounters", button);
        let i = c.index - 2;
        if effect_damage {
            c.rec.moves[i].state["players"][1]["trash"] = json!([card_json(-9030, "EB03-055", false)]);
            c.rec.moves[i].state["effect"] = json!({"card": -9030, "step": 0, "targets": []});
            c.rec.moves[i].actions = vec![json!({"kind": "button", "button": "UseV3OnPlay", "choice": -1})];
        } else {
            c.rec.moves[i].actions = vec![json!({"kind": "button", "button": "ResolveAttack", "choice": -1})];
        }
        c.rec.moves[i].chosen = 0;
        c.rec.moves[i + 1].state["attacker"] = json!(9);
        c
    };
    let dealt = |mut c: Case| {
        c.engine["players"][0]["life"].as_array_mut().expect("Life cards").pop();
        c
    };
    assert!(named("D087", &dealt(in_counter_step("Cancel", true)), &set, Site::WholeDecision, false), "effect damage refused in the Counter Step");
    assert!(!named("D087", &dealt(in_counter_step("Cancel", false)), &set, Site::WholeDecision, false), "the attack's damage");
    let ended = |mut c: Case| {
        c.recorded["attacker"] = Value::Null;
        c.engine["attacker"] = json!(9);
        c
    };
    assert!(named("D089", &ended(in_counter_step("UseV3OnPlay", true)), &set, Site::WholeDecision, false), "effect damage replaced in the Counter Step");
    assert!(!named("D089", &ended(in_counter_step("UseV3OnPlay", false)), &set, Site::WholeDecision, false), "the attack's damage");
}

/// D089: used against an effect's damage in the Block Step, the sim ends the attack; the engine's attack goes on.
#[test]
fn d089_stops_where_the_sim_ended_the_attack_in_the_block_step() {
    let set = optcg_cards::testing::set_db("1.46b");
    let ended = |phase: &str, button: &str| {
        let mut c = gloriosa_before(phase, button);
        let i = c.index - 1;
        c.rec.moves[i].state["attacker"] = json!(9);
        c.recorded["attacker"] = Value::Null;
        c.engine["attacker"] = json!(9);
        c
    };
    assert!(named("D089", &ended("Attack_WaitOnBlocker", "UseV3OnPlay"), &set, Site::WholeDecision, false));
    assert!(named("D089", &ended("Attack_BeforeBlocker", "UseV3OnPlay"), &set, Site::WholeDecision, false));
    assert!(!named("D089", &ended("PlayerTurn_Action", "UseV3OnPlay"), &set, Site::WholeDecision, false), "no attack on");
    assert!(!named("D089", &ended("Attack_WaitOnBlocker", "Cancel"), &set, Site::WholeDecision, false), "refused");
    let mut both = ended("Attack_WaitOnBlocker", "UseV3OnPlay");
    both.engine["attacker"] = Value::Null;
    assert!(!named("D089", &both, &set, Site::WholeDecision, false), "the engine's attack is over as well");
}
