//! Who earns a place on a set's tested list, and how a run grows the list.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use common::*;
use optcg_cards::{CardDef, CardIdx, CardKind, v3};
use optcg_conform::load::{Recorded, RecordedGame, RecordedMove, load_games};
use optcg_conform::replay::{GameReport, Mismatch, MismatchKind, ReplayOptions, replay};
use optcg_conform::run::{Config, run};
use optcg_conform::tested::{
    CardUse, GAMES_PER_ABILITY, GAMES_PER_CARD, GameUses, Uses, counts, earned, grow_list, listed_in_failures, note_move,
    recorded_uses, short_of, steps_to_see, tally, used_in_failures,
};
use optcg_core::effects::order::can_act;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Action, ButtonKind, Game, Seat, ZoneKind};
use serde_json::{Value, json};

fn opts() -> ReplayOptions {
    ReplayOptions { allow_unsupported: true, search_nodes: 400, ..ReplayOptions::default() }
}

fn play(game: &RecordedGame) -> GameReport {
    replay(db(), game, &diffs(), &opts())
}

/// A card with one [On Play] that draws 1 card and nothing else, which is not on the old set's
/// tested list. Its effect acts whenever it is played, since a deck has a card to draw.
const NEW_CARD: &str = "EB01-023";
/// A card whose [On Play] takes up to 1 of the opponent's Characters, not on the old list either.
const TAKER: &str = "OP07-012";
/// A card named Edward Weevil with no effect of its own, which the [On Play] of `BUCKIN` takes.
const WEEVIL: &str = "ST03-002";
/// A tested card with an [On Play] first, and a Character with no effect data.
const BUCKIN: &str = "OP08-051";
const STUSSY: &str = "OP17-054";
const XEBEC: &str = "OP17-118";
const CABAJI: &str = "ST25-002";

fn buggy_scenario() -> Scenario {
    Scenario::new(db(), ["OP09-042", "OP17-039"])
        .don(Seat::P0, 5, 0, 5)
        .deck(Seat::P0, &[BUCKIN; 3])
        .deck(Seat::P1, &[BUCKIN; 3])
}

/// A game of one decision, whose pick is the first option `pick` accepts.
fn one_pick(g: &optcg_core::Game, pick: impl Fn(&Value) -> bool) -> RecordedGame {
    let mut m = move_of(g, 0, &[], 0);
    m.chosen = m.actions.iter().position(pick).expect("the decision offers that pick");
    partial_game(Seat::P0, vec![m])
}

fn deploying(id: &str) -> RecordedGame {
    let g = buggy_scenario().hand(Seat::P0, &[id]).build();
    let card = uid(&g, Seat::P0, ZoneKind::Hand, id);
    one_pick(&g, |a| a["kind"] == "deploy" && a["card"] == card)
}

fn end_turn(g: &optcg_core::Game) -> RecordedGame {
    one_pick(g, |a| a["kind"] == "end_turn")
}

/// A game of two decisions: the card is played, then the turn ends. The table after the play is
/// compared, so what the play did counts.
fn deploying_then_ending(id: &str) -> RecordedGame {
    let g = buggy_scenario().hand(Seat::P0, &[id]).build();
    let card = uid(&g, Seat::P0, ZoneKind::Hand, id);
    let mut first = move_of(&g, 0, &[], 0);
    first.chosen = first.actions.iter().position(|a| a["kind"] == "deploy" && a["card"] == card).expect("deploy");
    let mut after = g.clone();
    after.apply(&Action::Deploy(card)).expect("deploy");
    let mut second = move_of(&after, 1, &[], 0);
    second.chosen = second.actions.iter().position(|a| a["kind"] == "end_turn").expect("end turn");
    partial_game(Seat::P0, vec![first, second])
}

fn abilities(report: &GameReport, id: &str) -> Vec<u8> {
    report.uses.get(id).unwrap_or_else(|| panic!("{id} was not used: {:?}", report.uses)).abilities.iter().copied().collect()
}

fn on_play_index(id: &str) -> u8 {
    let db = db();
    let def = db.def(db.idx(id).expect("a card"));
    def.actions.iter().position(|a| a.proc.on_play).expect("an [On Play]") as u8
}

// ---------------------------------------------------------------------------------------------
// The bar

fn has_effect(step: &v3::Step) -> bool {
    can_act(&step.effect)
}

/// A Character with every piece and `n` abilities, each with a step that has an effect.
fn def_with_actions(n: usize) -> CardDef {
    let db = db();
    (0..db.len() as u16)
        .map(|i| db.def(CardIdx(i)))
        .find(|d| {
            d.kind == CardKind::Character
                && d.unsupported.is_empty()
                && d.actions.len() == n
                && d.actions.iter().all(|a| a.steps.iter().any(has_effect))
        })
        .unwrap_or_else(|| panic!("a card with {n} abilities that all do something"))
        .clone()
}

/// What a card has to show to be short of nothing, with each ability counted in `per_ability` games
/// and every step of it acting in as many.
fn uses(def: &CardDef, games: u32, per_ability: &[(u8, u32)]) -> Uses {
    let steps = steps_to_see(def)
        .into_iter()
        .filter_map(|(a, s)| per_ability.iter().find(|(x, _)| *x == a).map(|&(_, n)| ((a, s), n)))
        .collect();
    Uses { games, abilities: per_ability.iter().copied().collect(), steps }
}

#[test]
fn ten_clean_games_and_three_per_ability_earn_a_place() {
    assert_eq!((GAMES_PER_CARD, GAMES_PER_ABILITY), (10, 3));
    let card = def_with_actions(2);
    assert_eq!(short_of(&card, &uses(&card, 10, &[(0, 3), (1, 3)])), None);
    assert_eq!(short_of(&card, &uses(&card, 40, &[(0, 40), (1, 9)])), None);

    let few_games = short_of(&card, &uses(&card, 9, &[(0, 3), (1, 3)])).expect("9 games are too few");
    assert!(few_games.contains("9 of 10 games"), "{few_games}");
    assert!(!few_games.contains("ability"), "{few_games}");
}

#[test]
fn with_two_games_for_one_ability_short_of_names_that_ability() {
    let card = def_with_actions(2);
    let why = short_of(&card, &uses(&card, 12, &[(0, 12), (1, 2)])).expect("ability 1 is short");
    assert!(why.contains("ability 1 used in 2 of 3 games"), "{why}");
    assert!(!why.contains("ability 0"), "{why}");
    let never = short_of(&card, &uses(&card, 12, &[(0, 12)])).expect("ability 1 was never used");
    assert!(never.contains("ability 1 used in 0 of 3 games"), "{never}");
}

#[test]
fn a_step_that_never_acted_is_named_with_what_it_does() {
    let db = db();
    let (card, ability, step) = (0..db.len() as u16)
        .map(|i| db.def(CardIdx(i)))
        .filter(|d| d.kind == CardKind::Character && d.unsupported.is_empty())
        .find_map(|d| {
            let seen = steps_to_see(d);
            let many = seen.iter().find(|(a, _)| seen.iter().filter(|(b, _)| b == a).count() >= 2)?;
            Some((d.clone(), many.0, seen.iter().rev().find(|(a, _)| *a == many.0)?.1))
        })
        .expect("a card with an ability of two steps that have an effect");
    let mut shown = uses(&card, 12, &[]);
    for (a, _) in steps_to_see(&card) {
        shown.abilities.insert(a, 12);
    }
    for (a, s) in steps_to_see(&card) {
        if (a, s) != (ability, step) {
            shown.steps.insert((a, s), 12);
        }
    }
    let why = short_of(&card, &shown).expect("one step never acted");
    let named = format!("ability {ability} step {step} never acted (");
    assert!(why.contains(&named), "{why}");
    assert!(!why.contains("no setting"), "the words say what the step does: {why}");
    assert_eq!(why.matches("never acted").count(), 1, "only that step is named: {why}");
}

/// The abilities of a card by id, for the cards the sim's data gives a replacement with an empty step.
fn replacement_card(db: &optcg_cards::CardDb, id: &str) -> CardDef {
    db.def(db.idx(id).unwrap_or_else(|| panic!("no card {id}"))).clone()
}

#[test]
fn an_ability_whose_effect_is_its_timing_counts_when_it_replaced_something() {
    let db = db();
    let luffy = replacement_card(&db, "OP10-118");
    let timing = luffy.actions.iter().position(optcg_core::effects::order::effect_is_timing).expect("a replacement with an empty step");
    let ability = timing as u8;
    let last = (luffy.actions[timing].steps.len() - 1) as u8;
    let mut seen = uses(&luffy, 12, &(0..luffy.actions.len() as u8).map(|a| (a, 12)).collect::<Vec<_>>());
    seen.steps.remove(&(ability, last));
    let why = short_of(&luffy, &seen).expect("the replacement was never seen to replace a move");
    assert!(why.contains(&format!("ability {ability} step {last} never acted (it replaces a move)")), "{why}");
    seen.steps.insert((ability, last), 1);
    assert_eq!(short_of(&luffy, &seen), None, "once it replaced a move in 3 games it is seen");

    let nothing = replacement_card(&db, "OP16-042");
    assert_eq!(short_of(&nothing, &Uses { games: 10, ..Uses::default() }), None, "no effect and no timing asks for nothing");
}

#[test]
fn an_ability_with_no_effect_asks_for_nothing() {
    let mut card = def_with_actions(1);
    card.actions = vec![v3::Action { steps: vec![v3::Step::default()], ..v3::Action::default() }, v3::Action::default()];
    assert_eq!(short_of(&card, &Uses { games: 10, ..Uses::default() }), None);
    assert!(short_of(&card, &Uses { games: 9, ..Uses::default() }).is_some(), "the card still needs its 10 games");
}

fn action_of(steps: &[(bool, bool)]) -> v3::Action {
    let step = |&(required, effect): &(bool, bool)| v3::Step {
        details: v3::Details { required, ..v3::Details::default() },
        effect: v3::Effect { draw_cards: u8::from(effect), ..v3::Effect::default() },
        ..v3::Step::default()
    };
    v3::Action { steps: steps.iter().map(step).collect(), ..v3::Action::default() }
}

#[test]
fn an_ability_counts_when_a_step_after_its_cost_acted() {
    let paid_then_effect = action_of(&[(true, true), (false, true)]);
    assert!(!counts(&paid_then_effect, |s| s == 0), "the cost alone is not the effect");
    assert!(counts(&paid_then_effect, |s| s == 1));
    assert!(counts(&paid_then_effect, |s| s <= 1));
    assert!(!counts(&paid_then_effect, |_| false));

    let no_cost = action_of(&[(false, true), (false, true)]);
    assert!(counts(&no_cost, |s| s == 0), "no leading required step, so any step counts");

    let all_cost = action_of(&[(true, true), (true, true)]);
    assert!(!counts(&all_cost, |s| s == 0));
    assert!(counts(&all_cost, |s| s == 1), "an ability that is all cost counts when its last step acted");

    assert!(!counts(&action_of(&[]), |_| true), "an ability with no step does nothing");
}

#[test]
fn each_branch_of_a_choice_is_asked_for() {
    let mut card = def_with_actions(1);
    let choice = v3::Step {
        effect: v3::Effect {
            choices: vec![
                v3::Choice { button_text: "one".to_owned(), jump_to_step: 1, by_text_not_offered: false },
                v3::Choice { button_text: "two".to_owned(), jump_to_step: 2, by_text_not_offered: false },
            ],
            ..v3::Effect::default()
        },
        ..v3::Step::default()
    };
    let branch = |n: u8| v3::Step { effect: v3::Effect { draw_cards: n, ..v3::Effect::default() }, ..v3::Step::default() };
    card.actions = vec![v3::Action { steps: vec![choice, branch(1), branch(2)], ..v3::Action::default() }];
    let acted = |steps: &[u8]| Uses {
        games: 10,
        abilities: [(0, 5)].into(),
        steps: steps.iter().map(|&s| ((0, s), 1)).collect(),
    };
    assert_eq!(short_of(&card, &acted(&[1, 2])), None, "the choice itself changes nothing, so it is not asked for");
    let why = short_of(&card, &acted(&[0, 1])).expect("the second branch was never taken");
    assert!(why.contains("ability 0 step 2 never acted (draw cards 2)"), "{why}");
    assert!(!why.contains("step 1 never") && !why.contains("step 0 never"), "{why}");
    assert!(short_of(&card, &acted(&[0, 1])).is_some());
}

#[test]
fn a_card_with_no_effect_data_needs_no_place() {
    let db = db();
    let plain = (0..db.len() as u16)
        .map(|i| db.def(CardIdx(i)))
        .find(|d| d.kind == CardKind::Character && d.actions.is_empty() && d.unsupported.is_empty())
        .expect("a vanilla Character");
    assert_eq!(short_of(plain, &Uses::default()), None);
    let by_card: BTreeMap<String, Uses> = [(plain.id.clone(), Uses { games: 50, ..Uses::default() })].into();
    assert!(earned(&db, &by_card).is_empty(), "nothing to list for a card with no rule of its own");
}

#[test]
fn a_card_the_engine_lacks_a_piece_for_cannot_earn_a_place() {
    let db = db();
    let blocked = (0..db.len() as u16)
        .map(|i| db.def(CardIdx(i)))
        .find(|d| !d.actions.is_empty() && !d.unsupported.is_empty())
        .expect("a card with a missing piece");
    let all: Vec<(u8, u32)> = (0..blocked.actions.len() as u8).map(|a| (a, 99)).collect();
    let why = short_of(blocked, &uses(blocked, 99, &all)).expect("short");
    assert!(why.contains("the engine lacks"), "{why}");
}

fn clean_game(game: i64, used: &[(&str, &[u8])]) -> GameReport {
    let mut r = GameReport::new(&format!("x/{game}.json"), game, 10);
    r.recorded = Recorded::on_set("1.44a");
    for (id, abilities) in used {
        let card = CardUse {
            abilities: abilities.iter().copied().collect(),
            steps: abilities.iter().map(|&a| (a, 0)).collect(),
        };
        r.uses.insert((*id).to_owned(), card);
    }
    r
}

fn failed(mut r: GameReport) -> GameReport {
    r.failure = Some(Mismatch {
        decision: 3,
        step: 4,
        what: MismatchKind::Table,
        cause: "table: players.hand".to_owned(),
        detail: String::new(),
        expected: Value::Null,
        got: Value::Null,
    });
    r
}

fn counted_in(games: u32, abilities: &[(u8, u32)]) -> Uses {
    Uses {
        games,
        abilities: abilities.iter().copied().collect(),
        steps: abilities.iter().map(|&(a, n)| ((a, 0), n)).collect(),
    }
}

#[test]
fn a_game_with_an_unexplained_difference_counts_for_no_card() {
    let reports = vec![
        clean_game(1, &[("A-1", &[0])]),
        failed(clean_game(2, &[("A-1", &[0]), ("B-2", &[0])])),
        clean_game(3, &[("A-1", &[0, 1])]),
    ];
    let counted = tally(&reports, "1.44a");
    assert_eq!(counted.keys().collect::<Vec<_>>(), ["A-1"], "{counted:?}");
    assert_eq!(counted["A-1"], counted_in(2, &[(0, 2), (1, 1)]));
}

#[test]
fn a_game_that_left_the_rules_counts_as_far_as_it_was_compared() {
    let mut left = clean_game(1, &[("A-1", &[0])]);
    left.left_rules = Some((7, "D020".to_owned()));
    assert_eq!(tally(&[left], "1.44a")["A-1"], counted_in(1, &[(0, 1)]));
}

#[test]
fn a_game_counts_only_for_the_sim_it_was_recorded_on() {
    let made = |game: i64, recorded: Recorded| {
        let mut r = clean_game(game, &[("A-1", &[0])]);
        r.recorded = recorded;
        r
    };
    let sim = |v: &str| Recorded { set: None, sim: Some(v.to_owned()) };
    let reports = vec![
        made(1, Recorded::on_set("1.45b")),
        made(2, sim("1.45b")),
        made(3, Recorded::on_set("1.44a")),
        made(4, sim("1.45a")),
        made(5, Recorded::default()),
        made(6, Recorded { set: Some("1.45b.2".to_owned()), sim: Some("1.45b".to_owned()) }),
    ];
    assert_eq!(tally(&reports, "1.45b")["A-1"].games, 2, "the game that names the set and the older one whose sim it is");
    assert_eq!(tally(&reports, "1.45b.2")["A-1"].games, 2, "a set named in the file is that set exactly, and a game that names none is the sim's");
    assert_eq!(tally(&reports, "1.44a")["A-1"].games, 1, "a 1.45a game is nobody's but 1.45a's");
    assert!(tally(&reports, "1.46a").is_empty());
    assert!(Recorded::on_set("1.45b").counts_for("1.45b") && !Recorded::on_set("1.45b").counts_for("1.45b.2"));
    assert!(sim("1.46a").counts_for("1.46a.2"), "a later cut of the sim's data is the same sim");
}

#[test]
fn the_sim_of_a_recording_is_read_from_its_set_or_its_label() {
    let mut game = deploying(NEW_CARD);
    assert_eq!(game.recorded(), Recorded::default());
    game.label = Some("sim-1.45b-recorder".to_owned());
    assert_eq!(game.recorded(), Recorded { set: None, sim: Some("1.45b".to_owned()) });
    game.label = Some("sim-1.45b-recorder-own-copy".to_owned());
    assert_eq!(game.recorded().sim.as_deref(), Some("1.45b"));
    game.label = Some("sim-1.45a-recorder".to_owned());
    assert_eq!(game.recorded().sim.as_deref(), Some("1.45a"));
    game.label = Some("human".to_owned());
    assert_eq!(game.recorded().sim, None);
    game.set = Some("1.46a".to_owned());
    assert!(game.recorded().counts_for("1.46a") && !game.recorded().counts_for("1.45b"));
}

#[test]
fn a_real_failed_replay_counts_for_no_card() {
    let g = buggy_scenario().hand(Seat::P0, &[NEW_CARD]).build();
    let card = uid(&g, Seat::P0, ZoneKind::Hand, NEW_CARD);
    let mut m = move_of(&g, 0, &[json!({"kind": "button", "button": "TopDeckToBottom", "choice": -1})], 0);
    m.chosen = m.actions.iter().position(|a| a["kind"] == "deploy" && a["card"] == card).expect("deploy");
    let report = play(&partial_game(Seat::P0, vec![m]));
    assert!(report.failure.is_some(), "the extra recorded option is a difference nothing explains");
    assert!(tally(&[report], "1.44a").is_empty());
}

// ---------------------------------------------------------------------------------------------
// What counts as a use

#[test]
fn a_played_card_and_an_effect_that_acts_count_as_a_use() {
    let report = play(&deploying_then_ending(NEW_CARD));
    assert!(report.failure.is_none(), "{:?}", report.failure);
    assert_eq!(abilities(&report, NEW_CARD), [on_play_index(NEW_CARD)]);
    assert!(report.deck_cards.contains("OP09-042") && report.deck_cards.contains("OP17-039"), "{:?}", report.deck_cards);
}

/// The sim's last pick in a recording is followed by no table, so what it did is unchecked.
#[test]
fn a_use_in_the_last_move_counts_only_when_the_table_after_it_was_compared() {
    let last = play(&deploying(NEW_CARD));
    assert!(last.failure.is_none(), "{:?}", last.failure);
    assert!(!last.uses.contains_key(NEW_CARD), "nothing compared the table after the play: {:?}", last.uses);

    let followed = play(&deploying_then_ending(NEW_CARD));
    assert!(followed.uses.contains_key(NEW_CARD), "{:?}", followed.uses);
}

/// A game that fails keeps what it used since its last good table, so the run can name the cards
/// to blame.
#[test]
fn a_failed_game_names_the_cards_played_since_its_last_good_table() {
    let g = buggy_scenario().hand(Seat::P0, &[NEW_CARD]).build();
    let card = uid(&g, Seat::P0, ZoneKind::Hand, NEW_CARD);
    let mut first = move_of(&g, 0, &[], 0);
    first.chosen = first.actions.iter().position(|a| a["kind"] == "deploy" && a["card"] == card).expect("deploy");
    let mut after = g.clone();
    after.apply(&Action::Deploy(card)).expect("deploy");
    let mut second = move_of(&after, 1, &[json!({"kind": "button", "button": "TopDeckToBottom", "choice": -1})], 0);
    second.chosen = second.actions.iter().position(|a| a["kind"] == "end_turn").expect("end turn");
    let report = play(&partial_game(Seat::P0, vec![first, second]));
    assert!(report.failure.is_some(), "the recorded option the engine lacks is a difference nothing explains");
    assert!(used_in_failures(&[report]).contains_key(NEW_CARD));
}

/// A game of one decision that the sim played `NEW_CARD` in, at a table where the engine has no DON!!
/// to play it with: the recorded pick is an option the engine doesn't offer.
fn unoffered_play() -> RecordedGame {
    let g = buggy_scenario().don(Seat::P0, 0, 10, 0).hand(Seat::P0, &[NEW_CARD]).build();
    let card = uid(&g, Seat::P0, ZoneKind::Hand, NEW_CARD);
    let mut m = move_of(&g, 0, &[json!({"kind": "deploy", "card": card})], 0);
    m.chosen = m.actions.len() - 1;
    partial_game(Seat::P0, vec![m])
}

#[test]
fn a_card_the_sim_played_and_the_engine_did_not_offer_is_blamed_for_the_failure() {
    let report = play(&unoffered_play());
    assert!(report.failure.is_some(), "the engine doesn't offer the play");
    assert!(report.uses.is_empty(), "the engine used nothing: {:?}", report.uses);
    assert!(used_in_failures(&[report]).contains_key(NEW_CARD));
}

#[test]
fn a_card_played_when_the_engine_panicked_is_blamed_for_the_failure() {
    let panicking = ReplayOptions { panic_at_decision: Some(1), ..opts() };
    let report = replay(db(), &deploying_then_ending(NEW_CARD), &diffs(), &panicking);
    assert!(matches!(report.failure.as_ref().map(|f| &f.what), Some(MismatchKind::Panic)), "{:?}", report.failure);
    assert!(used_in_failures(&[report]).contains_key(NEW_CARD));
}

#[test]
fn a_card_a_failure_names_is_blamed_for_it() {
    let mut r = failed(clean_game(1, &[]));
    r.failure.as_mut().expect("a failure").detail = "only the recording has deploy EB01-023 (hand); OP17-118 has Counter 2000".to_owned();
    let blamed = used_in_failures(&[r]);
    assert!(blamed.contains_key("EB01-023") && blamed.contains_key("OP17-118"), "{blamed:?}");
    assert!(!blamed.contains_key("Counter"), "{blamed:?}");
}

#[test]
fn the_cards_a_recording_shows_used_up_to_the_failed_decision_are_named() {
    let table = |effect: Value, phase: &str| {
        json!({"phase": phase, "effect": effect, "players": [
            {"leader": {"uid": 1, "id": "L-001"}, "characters": [], "hand": [{"uid": 10, "id": "A-001"}, {"uid": 11, "id": "B-002"}], "trash": [{"uid": 12, "id": "C-003"}]},
            {"leader": {"uid": 2, "id": "L-002"}, "characters": [{"uid": 20, "id": "D-004"}], "hand": [], "trash": []}]})
    };
    let decision = |state: Value, pick: Value| RecordedMove {
        by: "test".to_owned(),
        step: 0,
        actor: Seat::P0,
        state,
        log: Vec::new(),
        actions: vec![pick],
        chosen: 0,
        forced: false,
        last_noop: None,
    };
    let rec = RecordedGame::new(
        "test",
        Seat::P0,
        ["a", "b"],
        vec![
            decision(table(Value::Null, "PlayerTurn_Action"), json!({"kind": "deploy", "card": 10})),
            decision(table(json!({"card": 20, "step": 0}), "PlayerTurn_Action"), json!({"kind": "click", "card": 12})),
            decision(table(Value::Null, "Attack_WaitOnCounters"), json!({"kind": "click", "card": 11})),
            decision(table(Value::Null, "PlayerTurn_Action"), json!({"kind": "ability", "card": 1})),
        ],
    );
    let ids = |upto: usize| recorded_uses(&rec, upto).into_iter().collect::<Vec<_>>();
    assert_eq!(ids(0), ["A-001"], "played");
    assert_eq!(ids(1), ["A-001", "D-004"], "the card whose effect resolved; a card picked as its target is not used");
    assert_eq!(ids(2), ["A-001", "B-002", "D-004"], "countered with");
    assert_eq!(ids(3), ["A-001", "B-002", "D-004", "L-001"], "activated, up to and including the decision that failed");
    assert_eq!(ids(99), ids(3), "a failure past the last decision reads them all");
}

#[test]
fn a_game_with_an_unoffered_play_holds_the_card_back_in_a_run_that_would_add_it() {
    let dir = temp_dir("list-unoffered");
    let mut games: Vec<String> =
        (0..10).map(|i| write_game(&dir, &format!("g{i}.json"), deploying_then_ending(NEW_CARD), 100 + i)).collect();
    games.push(write_game(&dir, "bad.json", unoffered_play(), 500));
    let list = list_in(&dir);
    let run_with = Config { tested_out: Some(list.clone()), ..config(&dir, games) };
    assert_eq!(run(&run_with).expect("runs"), 1, "a game failed");
    assert!(!list.exists() || !ids_in(&list).contains(&NEW_CARD.to_owned()), "the card the failing game played is held back");
    let md = fs::read_to_string(dir.join("conform-test.tested.md")).expect("the list's report");
    assert!(md.contains(NEW_CARD) && md.contains("used in game 500"), "{md}");
}

#[test]
fn a_game_whose_set_and_label_name_different_versions_counts_for_nothing_and_the_report_says_so() {
    let dir = temp_dir("list-disagree");
    let list = list_in(&dir);
    let games: Vec<String> = (0..10)
        .map(|i| {
            let mut game = deploying_then_ending(NEW_CARD);
            game.set = Some("1.44a".to_owned());
            game.label = Some("sim-1.46b-recorder".to_owned());
            game.game = 100 + i;
            let path = dir.join(format!("d{i}.json"));
            fs::write(&path, game.to_value().to_string()).expect("a game file");
            path.display().to_string()
        })
        .collect();
    assert_eq!(run(&Config { tested_out: Some(list.clone()), ..config(&dir, games) }).expect("runs"), 0);
    assert!(!list.exists(), "ten games that disagree about their sim earn nothing");
    let md = fs::read_to_string(dir.join("conform-test.tested.md")).expect("the list's report");
    assert!(md.contains("disagree"), "{md}");
    let agreeing = Recorded { set: Some("1.44a".to_owned()), sim: Some("1.44a".to_owned()) };
    let clashing = Recorded { set: Some("1.44a".to_owned()), sim: Some("1.46b".to_owned()) };
    assert!(agreeing.counts_for("1.44a") && !agreeing.disagrees());
    assert!(!clashing.counts_for("1.44a") && clashing.disagrees());
}

/// Plays `card` from a hand and answers what its effect asks, noting each move as the replay does.
fn play_and_answer(g: &mut Game, card: &str, take: bool) -> GameUses {
    g.set_track_acts(true);
    let mut uses = GameUses::new();
    let uid = uid(g, Seat::P0, ZoneKind::Hand, card);
    let deploy = Action::Deploy(uid);
    let events = g.apply(&deploy).expect("deploy");
    note_move(g, &deploy, &events, &mut uses);
    for _ in 0..20 {
        if g.effect().is_none() {
            return uses;
        }
        let options = g.decision().options.clone();
        let pick = options.iter().find(|a| matches!(a, Action::Pick(_)));
        let button = options.iter().find(|a| matches!(a, Action::Button { kind, .. } if *kind != ButtonKind::Cancel));
        let answer = *if take { pick.or(button) } else { button.or(options.first()) }.expect("an option");
        let events = g.apply(&answer).expect("an answer");
        note_move(g, &answer, &events, &mut uses);
    }
    panic!("the effect never ended");
}

#[test]
fn an_ability_that_starts_and_finds_nothing_to_act_on_does_not_count() {
    let mut alone = buggy_scenario().hand(Seat::P0, &[BUCKIN]).build();
    let used = play_and_answer(&mut alone, BUCKIN, true);
    assert!(used.contains_key(BUCKIN), "the card was played: {used:?}");
    assert!(used[BUCKIN].abilities.is_empty() && used[BUCKIN].steps.is_empty(), "no Edward Weevil to take: {used:?}");

    let mut with = buggy_scenario().hand(Seat::P0, &[BUCKIN]).field(Seat::P0, &[WEEVIL]).build();
    let used = play_and_answer(&mut with, BUCKIN, true);
    assert_eq!(used[BUCKIN].abilities.iter().copied().collect::<Vec<_>>(), [on_play_index(BUCKIN)], "{used:?}");
}

#[test]
fn an_ability_whose_player_chooses_no_card_does_not_count() {
    let table = || buggy_scenario().hand(Seat::P0, &[TAKER]).field(Seat::P1, &[BUCKIN]).build();
    let used = play_and_answer(&mut table(), TAKER, false);
    assert!(used[TAKER].abilities.is_empty(), "the player chose none: {used:?}");
    let used = play_and_answer(&mut table(), TAKER, true);
    assert_eq!(used[TAKER].abilities.iter().copied().collect::<Vec<_>>(), [on_play_index(TAKER)], "{used:?}");
}

#[test]
fn an_activated_ability_counts_once_a_step_of_it_acted() {
    let mut g = buggy_scenario().field(Seat::P0, &[STUSSY]).hand(Seat::P0, &[]).field(Seat::P1, &[BUCKIN]).build();
    g.set_track_acts(true);
    let card = uid(&g, Seat::P0, ZoneKind::Characters, STUSSY);
    let db = db();
    let activate = db.def(db.idx(STUSSY).unwrap()).actions.iter().position(|a| a.proc.activate_main).unwrap() as u8;
    let mut uses = GameUses::new();
    let start = Action::Activate { card, choice: activate };
    let events = g.apply(&start).expect("activate");
    note_move(&mut g, &start, &events, &mut uses);
    for _ in 0..20 {
        if g.effect().is_none() {
            break;
        }
        let options = g.decision().options.clone();
        let answer = *options.iter().find(|a| matches!(a, Action::Pick(_))).unwrap_or(&options[0]);
        let events = g.apply(&answer).expect("an answer");
        note_move(&mut g, &answer, &events, &mut uses);
    }
    assert!(uses[STUSSY].abilities.contains(&activate), "{uses:?}");
}

#[test]
fn a_card_trashed_for_its_counter_counts() {
    let mut g = buggy_scenario().hand(Seat::P1, &[BUCKIN]).life(Seat::P1, &[BUCKIN; 3]).build();
    let leader = uid(&g, Seat::P0, ZoneKind::Leader, "OP09-042");
    let foe = uid(&g, Seat::P1, ZoneKind::Leader, "OP17-039");
    let card = uid(&g, Seat::P1, ZoneKind::Hand, BUCKIN);
    let mut counted = BTreeMap::new();
    for action in [Action::Attack(leader), Action::Pick(foe)] {
        g.apply(&action).expect("the attack");
    }
    let no_blocker = Action::Button { kind: ButtonKind::NoBlocker, choice: -1 };
    g.apply(&no_blocker).expect("no blocker");
    let pick = Action::Pick(card);
    let events = g.apply(&pick).expect("the counter");
    note_move(&mut g, &pick, &events, &mut counted);
    assert_eq!(counted.keys().collect::<Vec<_>>(), [BUCKIN], "a card used only for its Counter value: {counted:?}");
    assert!(counted[BUCKIN].abilities.is_empty());
}

#[test]
fn a_card_played_from_the_hand_is_used() {
    let g = buggy_scenario().hand(Seat::P0, &[BUCKIN]).build();
    let card = uid(&g, Seat::P0, ZoneKind::Hand, BUCKIN);
    let mut counted = BTreeMap::new();
    let mut after = g.clone();
    let events = after.apply(&Action::Deploy(card)).expect("deploy");
    note_move(&mut after, &Action::Deploy(card), &events, &mut counted);
    assert!(counted.contains_key(BUCKIN));
}

/// The follow tries moves on copies to find the ones the recording lacks. Only the moves it then
/// plays count: the Character it tried to play and put back is not a use.
#[test]
fn a_move_tried_while_searching_is_not_a_use() {
    let g0 = buggy_scenario().hand(Seat::P0, &[NEW_CARD]).build();
    let leader = uid(&g0, Seat::P0, ZoneKind::Leader, "OP09-042");
    let mut m0 = move_of(&g0, 0, &[], 0);
    m0.chosen = m0.actions.iter().position(|a| a["kind"] == "attach" && a["target"] == leader).expect("attach");
    let mut g = g0.clone();
    for _ in 0..3 {
        g.apply(&Action::AttachDon(leader)).expect("attach");
    }
    let mut m1 = move_of(&g, 2, &[], 0);
    m1.chosen = m1.actions.iter().position(|a| a["kind"] == "end_turn").expect("end turn");
    let report = play(&partial_game(Seat::P0, vec![m0, m1]));
    assert!(report.failure.is_none(), "{:?}", report.failure);
    assert_eq!(report.filled.search, 2, "the two attaches were found by searching");
    assert!(!report.uses.contains_key(NEW_CARD), "{:?}", report.uses);
}

#[test]
fn a_field_passive_in_force_at_a_compared_decision_counts_and_one_out_of_force_does_not() {
    let g = buggy_scenario().field(Seat::P0, &[CABAJI, "OP17-040", "OP17-048"]).hand(Seat::P0, &[]).build();
    let report = play(&end_turn(&g));
    assert!(report.failure.is_none(), "{:?}", report.failure);
    let db = db();
    let def = db.def(db.idx(CABAJI).unwrap());
    let opponents_turn = def.actions.iter().position(|a| a.proc.opponent_turn).expect("a passive for the opponent's turn") as u8;
    let ours = abilities(&report, CABAJI);
    assert_eq!(ours, [1 - opponents_turn], "on its owner's turn only the first passive is in force: {ours:?}");
    assert!(report.uses[CABAJI].steps.contains(&(1 - opponents_turn, 0)), "its first step acts while it is in force");
}

#[test]
fn a_hand_passive_is_in_force_in_the_hand_and_not_on_the_field() {
    let in_hand = buggy_scenario().field(Seat::P0, &["OP17-050"]).hand(Seat::P0, &[XEBEC]).build();
    let report = play(&end_turn(&in_hand));
    assert!(report.failure.is_none(), "{:?}", report.failure);
    assert_eq!(abilities(&report, XEBEC), [0], "its Counter change is in force while it is in the hand");

    let on_field = buggy_scenario().field(Seat::P0, &[XEBEC, "OP17-050"]).hand(Seat::P0, &[]).build();
    let report = play(&end_turn(&on_field));
    assert!(report.failure.is_none(), "{:?}", report.failure);
    assert!(!report.uses.contains_key(XEBEC), "a hand passive does nothing on the field: {:?}", report.uses);
}

// ---------------------------------------------------------------------------------------------
// Decks and sets a recording carries

fn rocks_deck_with(card: &str) -> String {
    let text = fs::read_to_string(optcg_cards::repo_path("decks/rocks.txt")).expect("rocks");
    let mut lines: Vec<&str> = text.lines().collect();
    let last = lines.len() - 1;
    let replaced = format!("{}x{card}", lines[last].split_once('x').expect("NxID").0);
    lines[last] = &replaced;
    lines.join("\n")
}

#[test]
fn a_recording_with_its_own_deck_texts_needs_no_deck_files() {
    let mut game = deploying(NEW_CARD);
    game.decks = ["no_such_deck_a".to_owned(), "no_such_deck_b".to_owned()];
    let options = ReplayOptions { search_nodes: 400, ..ReplayOptions::default() };
    let missing = replay(db(), &game, &diffs(), &options);
    assert!(missing.failure.is_some_and(|f| f.what == MismatchKind::Unsupported), "no deck file and no texts");

    let rocks = fs::read_to_string(optcg_cards::repo_path("decks/rocks.txt")).expect("rocks");
    let buggy = fs::read_to_string(optcg_cards::repo_path("decks/buggy_user.txt")).expect("buggy");
    game.deck_texts = Some([buggy, rocks]);
    let report = replay(db(), &game, &diffs(), &options);
    assert!(report.failure.is_none(), "{:?}", report.failure);
}

#[test]
fn a_replay_needs_the_pieces_of_a_card_and_not_its_place_on_the_list() {
    let db = db();
    let moria = db.def(db.idx("OP07-042").expect("a card"));
    assert!(!moria.tested && moria.unsupported.is_empty(), "the card has every piece and is not listed");
    let mut game = deploying(NEW_CARD);
    let rocks = rocks_deck_with("OP07-042");
    let buggy = fs::read_to_string(optcg_cards::repo_path("decks/buggy_user.txt")).expect("buggy");
    game.deck_texts = Some([buggy, rocks]);
    let options = ReplayOptions { search_nodes: 400, ..ReplayOptions::default() };
    let report = replay(db.clone(), &game, &diffs(), &options);
    assert!(report.failure.is_none(), "{:?}", report.failure);
    assert!(report.unsupported.is_empty(), "{:?}", report.unsupported);
}

/// The first decision of a real recording of rocks against buggy_user, with the decks as lists.
fn real_start() -> RecordedGame {
    let loaded = load_games(&[optcg_cards::repo_path("engine/recordings/0.json.gz")]);
    assert!(loaded.unreadable.is_empty(), "{:?}", loaded.unreadable);
    let mut game = loaded.games.into_iter().next().expect("a recording");
    game.moves.truncate(1);
    game.winner = None;
    let text = |name: &str| fs::read_to_string(optcg_cards::repo_path(&format!("decks/{name}.txt"))).expect("a deck");
    game.deck_texts = Some([text(&game.decks[0]), text(&game.decks[1])]);
    game
}

#[test]
fn deck_lists_that_are_not_the_cards_on_the_first_table_are_refused() {
    let options = ReplayOptions { search_nodes: 400, ..ReplayOptions::default() };
    let right = real_start();
    let report = replay(db(), &right, &diffs(), &options);
    assert!(report.failure.is_none(), "the lists are the table's: {:?}", report.failure);

    let mut wrong = right.clone();
    let [_, buggy] = wrong.deck_texts.clone().expect("lists");
    wrong.deck_texts = Some([rocks_deck_with("OP07-042"), buggy]);
    let report = replay(db(), &wrong, &diffs(), &options);
    let failure = report.failure.expect("a list that is not the table's is refused");
    assert_eq!(failure.what, MismatchKind::Load);
    assert!(failure.cause.contains("deck lists don't match"), "{}", failure.cause);
    assert!(failure.detail.contains("seat 0") && failure.detail.contains("OP07-042"), "{}", failure.detail);
    assert_eq!(report.decisions, 0, "nothing was replayed");
}

// ---------------------------------------------------------------------------------------------
// The list, and a run

fn write_game(dir: &Path, name: &str, mut game: RecordedGame, id: i64) -> String {
    game.game = id;
    game.set.get_or_insert_with(|| "1.44a".to_owned());
    let path = dir.join(name);
    fs::write(&path, game.to_value().to_string()).expect("a game file");
    path.display().to_string()
}

fn config(dir: &Path, games: Vec<String>) -> Config {
    Config {
        games,
        diffs: diffs_path(),
        out: dir.join("conform-test").display().to_string(),
        allow_unsupported: true,
        threads: 2,
        set: Some("1.44a".to_owned()),
        retired: dir.join("no-retired-recordings.json"),
        ..Config::default()
    }
}

fn ids_in(path: &Path) -> Vec<String> {
    optcg_cards::tested_ids(&fs::read_to_string(path).expect("the list")).into_iter().map(str::to_owned).collect()
}

fn list_in(dir: &Path) -> std::path::PathBuf {
    dir.join("tested-1.44a.txt")
}

#[test]
fn the_list_only_grows() {
    let dir = temp_dir("list-grows");
    let games: Vec<String> =
        (0..10).map(|i| write_game(&dir, &format!("g{i}.json"), deploying_then_ending(NEW_CARD), 100 + i)).collect();
    let list = list_in(&dir);
    let before = "# kept as it is\nOP17-039\nOP99-999\n";
    fs::write(&list, before).expect("a list");

    let few = Config { tested_out: Some(list.clone()), ..config(&dir, games[..9].to_vec()) };
    assert_eq!(run(&few).expect("runs"), 0);
    assert_eq!(fs::read_to_string(&list).unwrap(), before, "nine games are not enough");

    let enough = Config { tested_out: Some(list.clone()), ..config(&dir, games.clone()) };
    assert_eq!(run(&enough).expect("runs"), 0);
    let after = fs::read_to_string(&list).unwrap();
    assert!(after.starts_with(before), "every line stays where it was: {after:?}");
    assert_eq!(ids_in(&list), ["OP17-039", "OP99-999", NEW_CARD]);

    assert_eq!(run(&enough).expect("runs again"), 0);
    assert_eq!(fs::read_to_string(&list).unwrap(), after, "a card already listed is not added twice");

    let mut absent = dir.clone();
    absent.push("never-made");
    absent.push("tested-1.44a.txt");
    let fresh = Config { tested_out: Some(absent.clone()), ..config(&dir, games) };
    assert_eq!(run(&fresh).expect("runs"), 0);
    assert_eq!(ids_in(&absent), [NEW_CARD], "a list that did not exist is made, with the cards that earned a place");
}

#[test]
fn a_use_in_the_last_move_of_ten_games_earns_nothing() {
    let dir = temp_dir("list-last-move");
    let games: Vec<String> = (0..10).map(|i| write_game(&dir, &format!("g{i}.json"), deploying(NEW_CARD), 100 + i)).collect();
    let list = list_in(&dir);
    let config = Config { tested_out: Some(list.clone()), ..config(&dir, games) };
    assert_eq!(run(&config).expect("runs"), 0);
    assert!(!list.exists(), "no table after the play was compared, so the list was not even made");
}

#[test]
fn a_card_used_in_a_game_that_failed_is_not_added_in_that_run() {
    let dir = temp_dir("list-blamed");
    let mut games: Vec<String> =
        (0..10).map(|i| write_game(&dir, &format!("g{i}.json"), deploying_then_ending(NEW_CARD), 100 + i)).collect();
    let list = list_in(&dir);
    let clean = Config { tested_out: Some(list.clone()), ..config(&dir, games.clone()) };
    assert_eq!(run(&clean).expect("runs"), 0);
    assert_eq!(ids_in(&list), [NEW_CARD], "ten clean games earn it");
    fs::remove_file(&list).expect("start again");

    let g = buggy_scenario().hand(Seat::P0, &[NEW_CARD]).build();
    let card = uid(&g, Seat::P0, ZoneKind::Hand, NEW_CARD);
    let mut first = move_of(&g, 0, &[], 0);
    first.chosen = first.actions.iter().position(|a| a["kind"] == "deploy" && a["card"] == card).expect("deploy");
    let mut after = g.clone();
    after.apply(&Action::Deploy(card)).expect("deploy");
    let mut second = move_of(&after, 1, &[json!({"kind": "button", "button": "TopDeckToBottom", "choice": -1})], 0);
    second.chosen = second.actions.iter().position(|a| a["kind"] == "end_turn").expect("end turn");
    games.push(write_game(&dir, "bad.json", partial_game(Seat::P0, vec![first, second]), 500));
    let mixed = Config { tested_out: Some(list.clone()), ..config(&dir, games) };
    assert_eq!(run(&mixed).expect("runs"), 1, "a game failed");
    assert!(!list.exists() || !ids_in(&list).contains(&NEW_CARD.to_owned()), "the card the failing game played is held back");
    let md = fs::read_to_string(dir.join("conform-test.tested.md")).expect("the list's report");
    assert!(md.contains(NEW_CARD) && md.contains("used in game 500"), "{md}");
}

#[test]
fn games_recorded_on_another_sim_count_for_no_card() {
    let dir = temp_dir("list-other-sim");
    let list = list_in(&dir);
    let write = |name: &str, id: i64, set: Option<&str>, label: Option<&str>| {
        let mut game = deploying_then_ending(NEW_CARD);
        game.set = set.map(str::to_owned);
        game.label = label.map(str::to_owned);
        game.game = id;
        let path = dir.join(name);
        fs::write(&path, game.to_value().to_string()).expect("a game file");
        path.display().to_string()
    };
    let ten = |tag: &str, set: Option<&str>, label: Option<&str>| -> Vec<String> {
        (0..10).map(|i| write(&format!("{tag}{i}.json"), 100 + i, set, label)).collect()
    };
    let run_on = |games: Vec<String>| {
        run(&Config { tested_out: Some(list.clone()), ..config(&dir, games) }).expect("runs")
    };

    assert_eq!(run_on(ten("a", Some("1.45b"), None)), 0, "games that name another set are replayed and clean");
    assert!(!list.exists(), "ten games of the set 1.45b earn nothing on the list of 1.44a");

    assert_eq!(run_on(ten("b", None, Some("sim-1.45a-recorder"))), 0);
    assert!(!list.exists(), "ten games from the sim 1.45a earn nothing on the list of 1.44a");
    let md = fs::read_to_string(dir.join("conform-test.tested.md")).expect("the list's report");
    assert!(md.contains("count for no card") && md.contains("the sim 1.45a"), "{md}");

    assert_eq!(run_on(ten("c", None, None)), 0);
    assert!(!list.exists(), "games that say nothing about their sim count for no list");

    assert_eq!(run_on(ten("d", None, Some("sim-1.44a-recorder"))), 0);
    assert_eq!(ids_in(&list), [NEW_CARD], "a label naming the sim the set came from counts");
}

#[test]
fn a_list_must_be_named_for_the_set_that_was_replayed() {
    let dir = temp_dir("list-name");
    let games = vec![write_game(&dir, "g.json", deploying_then_ending(NEW_CARD), 1)];
    for wrong in ["tested-1.45b.txt", "list.txt", "tested-1.44a.txt.bak"] {
        let config = Config { tested_out: Some(dir.join(wrong)), ..config(&dir, games.clone()) };
        let why = run(&config).expect_err("a list for another set");
        assert!(why.contains("tested-1.44a.txt"), "{why}");
        assert!(!dir.join(wrong).exists());
        assert!(!dir.join("conform-test.json").exists(), "refused before a game was replayed: no report");
    }
}

#[test]
fn the_same_game_with_other_whitespace_is_one_game() {
    let dir = temp_dir("list-whitespace");
    let game = deploying_then_ending(NEW_CARD);
    let mut paths = Vec::new();
    for i in 0..10 {
        let mut g = game.clone();
        g.game = 7;
        g.set = Some("1.44a".to_owned());
        let value = g.to_value();
        let text = if i % 2 == 0 { serde_json::to_string_pretty(&value) } else { serde_json::to_string(&value) }.unwrap();
        let path = dir.join(format!("copy{i}.json"));
        fs::write(&path, format!("{text}{}", " ".repeat(i))).expect("a copy");
        paths.push(path);
    }
    let loaded = load_games(&paths);
    assert!(loaded.unreadable.is_empty(), "{:?}", loaded.unreadable);
    assert_eq!(loaded.games.len(), 1, "ten spellings of one game");

    let list = list_in(&dir);
    let config = Config {
        tested_out: Some(list.clone()),
        ..config(&dir, paths.iter().map(|p| p.display().to_string()).collect())
    };
    assert_eq!(run(&config).expect("runs"), 0);
    assert!(!list.exists(), "one game is not ten");
}

#[test]
fn a_listed_card_in_a_failing_game_is_printed_and_the_run_exits_1() {
    let db = db();
    let listed: BTreeSet<String> = ["OP17-039".to_owned()].into();
    let mut bad = failed(clean_game(4, &[]));
    bad.deck_cards = ["OP17-039".to_owned(), NEW_CARD.to_owned()].into();
    let mut fine = clean_game(5, &[]);
    fine.deck_cards = bad.deck_cards.clone();
    let lines = listed_in_failures(&db, &listed, &[bad, fine]);
    assert_eq!(lines.len(), 1, "OP17-039 is listed and {NEW_CARD} is not, and game 5 did not fail: {lines:?}");
    assert!(lines[0].starts_with("OP17-039 ") && lines[0].contains("game 4"), "{lines:?}");

    let dir = temp_dir("list-failing");
    let g = buggy_scenario().hand(Seat::P0, &[NEW_CARD]).build();
    let card = uid(&g, Seat::P0, ZoneKind::Hand, NEW_CARD);
    let mut m = move_of(&g, 0, &[json!({"kind": "button", "button": "TopDeckToBottom", "choice": -1})], 0);
    m.chosen = m.actions.iter().position(|a| a["kind"] == "deploy" && a["card"] == card).expect("deploy");
    let broken = write_game(&dir, "broken.json", partial_game(Seat::P0, vec![m]), 9);
    let list = list_in(&dir);
    fs::write(&list, "OP17-039\n").expect("a list");
    let config = Config { tested_out: Some(list.clone()), ..config(&dir, vec![broken]) };
    assert_eq!(run(&config).expect("runs"), 1);
    assert_eq!(fs::read_to_string(&list).unwrap(), "OP17-039\n", "a failing game takes nothing off the list");
    let summary = fs::read_to_string(dir.join("conform-test.tested.md")).expect("the list's own report");
    assert!(summary.contains("OP17-039 is on the tested list and was in a game that failed"), "{summary}");
}

#[test]
fn grow_list_keeps_every_line_and_adds_only_new_ids() {
    let dir = temp_dir("grow-list");
    let path = dir.join("list.txt");
    fs::write(&path, "# note\nA-1\nB-2").expect("a list with no last newline");
    let added = grow_list(&path, &["B-2".to_owned(), "C-3".to_owned(), "C-3".to_owned()]).expect("grows");
    assert_eq!(added, ["C-3"]);
    assert_eq!(fs::read_to_string(&path).unwrap(), "# note\nA-1\nB-2\nC-3\n");
    assert!(grow_list(&path, &["A-1".to_owned()]).expect("nothing new").is_empty());
    assert_eq!(fs::read_to_string(&path).unwrap(), "# note\nA-1\nB-2\nC-3\n");
}

// ---------------------------------------------------------------------------------------------
// Retired recordings, and the set a recording names

#[test]
fn a_retired_recording_is_skipped_and_counted() {
    let dir = temp_dir("retired");
    let kept = write_game(&dir, "kept.json", deploying(NEW_CARD), 1);
    let gone = write_game(&dir, "gone.json", deploying(NEW_CARD), 2);
    let retired = dir.join("retired.json");
    fs::write(&retired, json!([{"file": "gone.json", "reason": "the sim changed what this card does"}]).to_string())
        .expect("a retired list");
    let config = Config { retired: retired.clone(), ..config(&dir, vec![kept, gone.clone()]) };
    assert_eq!(run(&config).expect("runs"), 0);
    let report: Value = serde_json::from_str(&fs::read_to_string(dir.join("conform-test.json")).unwrap()).unwrap();
    assert_eq!(report["totals"]["games"], 1, "the retired game is not replayed");
    assert_eq!(report["totals"]["retired"], 1);
    assert_eq!(report["retired"][0]["reason"], "the sim changed what this card does");
    let md = fs::read_to_string(dir.join("conform-test.md")).unwrap();
    assert!(md.contains("retired") && md.contains("gone.json"), "{md}");

    let only = Config { retired: retired.clone(), ..config.clone() };
    let nothing = Config { games: vec![gone], ..only };
    assert!(run(&nothing).is_err(), "a run whose every game is retired replayed nothing, which is not a pass");

    fs::write(&retired, "not json").expect("a broken list");
    let broken = Config { retired, ..config };
    let why = run(&broken).expect_err("a retired list that can't be read is an error");
    assert!(why.contains("retired"), "{why}");
}

#[test]
fn a_game_names_its_set_and_a_set_option_overrides_it() {
    let dir = temp_dir("game-set");
    let mut game = deploying(NEW_CARD);
    game.set = Some("9.9z".to_owned());
    let file = write_game(&dir, "named.json", game, 1);

    let own = Config { set: None, ..config(&dir, vec![file.clone()]) };
    let why = run(&own).expect_err("no such set");
    assert!(why.contains("9.9z"), "{why}");

    let over = config(&dir, vec![file]);
    assert_eq!(run(&over).expect("--set 1.44a replays it anyway"), 0);

    let mut known = deploying(NEW_CARD);
    known.set = Some("1.44a".to_owned());
    let file = write_game(&dir, "known.json", known, 2);
    let own = Config { set: None, ..config(&dir, vec![file]) };
    assert_eq!(run(&own).expect("the game's own set"), 0);
}

#[test]
fn a_root_moves_the_decks_and_the_retired_list_with_it() {
    let root = temp_dir("root-moves");
    let moved = Config::default().with_root(root.clone());
    assert_eq!(moved.root, root);
    assert_eq!(moved.decks_dir, root.join("decks"));
    assert_eq!(moved.retired, root.join("engine/docs/retired_recordings.json"));

    let file = write_game(&root, "g.json", deploying(NEW_CARD), 1);
    let base = Config {
        games: vec![file],
        diffs: diffs_path(),
        out: root.join("conform-test").display().to_string(),
        data_dir: Some(optcg_cards::repo_path("data")),
        threads: 1,
        ..Config::default()
    };
    assert_eq!(run(&base).expect("the repo's decks are there"), 0);
    let rooted = base.with_root(root.clone());
    assert_eq!(run(&rooted).expect("runs"), 1, "this root has no decks/ folder, so the game's decks can't be read");
}

/// Plays `first` and answers with `pick` until no effect is left: what each card's use came to.
fn uses_of(g: &mut Game, first: Action, pick: impl Fn(&Game, &[Action]) -> Action) -> GameUses {
    g.set_track_acts(true);
    let (mut out, mut next) = (GameUses::new(), first);
    for _ in 0..40 {
        let events = g.apply(&next).expect("an offered move");
        note_move(g, &next, &events, &mut out);
        if g.effect().is_none() || g.outcome().is_some() {
            break;
        }
        next = pick(g, &g.decision().options.clone());
    }
    out
}

fn no(a: &Action) -> bool {
    matches!(a, Action::Button { kind: ButtonKind::Cancel, .. })
}

/// A card where one can be taken, else anything but "no".
fn take(options: &[Action]) -> Action {
    *options.iter().find(|a| matches!(a, Action::Pick(_))).or(options.iter().find(|a| !no(a))).unwrap_or(&options[0])
}

/// A table of 1.46b with plenty of DON!! and `field` on the other side.
fn table_146(hand: &[&str], field: &[&str]) -> Game {
    let fill = [BUCKIN; 12];
    Scenario::new(optcg_cards::testing::set_db("1.46b"), ["OP09-042", "OP17-039"])
        .don(Seat::P0, 10, 0, 0)
        .don(Seat::P1, 5, 0, 5)
        .deck(Seat::P0, &fill[..8])
        .deck(Seat::P1, &fill[..8])
        .life(Seat::P0, &fill[..3])
        .life(Seat::P1, &fill[..3])
        .hand(Seat::P0, hand)
        .hand(Seat::P1, &fill[..4])
        .trash(Seat::P0, &fill)
        .trash(Seat::P1, &fill[..5])
        .field(Seat::P1, field)
        .build()
}

/// The move that plays the card `id` from seat 0's hand.
fn play_of(g: &Game, id: &str) -> Action {
    let card = uid(g, Seat::P0, ZoneKind::Hand, id);
    *g.decision()
        .options
        .iter()
        .find(|a| matches!(a, Action::Deploy(u) if *u == card) || matches!(a, Action::Activate { card: c, .. } if *c == card))
        .unwrap_or_else(|| panic!("{id} can be played"))
}

fn counted(out: &GameUses, id: &str) -> Vec<u8> {
    out.get(id).map(|u| u.abilities.iter().copied().collect()).unwrap_or_default()
}

/// An Event whose price is more than trashing itself: paying the rest of it isn't its effect.
#[test]
fn an_event_that_only_paid_doesnt_count() {
    for id in ["EB05-029", "OP08-094"] {
        let mut g = table_146(&[id, BUCKIN, BUCKIN], &[]);
        let first = play_of(&g, id);
        let out = uses_of(&mut g, first, |_, o| take(o));
        assert!(out.contains_key(id), "{id} was played");
        assert_eq!(counted(&out, id), Vec::<u8>::new(), "{id} had nothing to take, it only paid");
    }
}

/// The K.O. of `saver` by the effect of a card that is played, with the other seat answering by `pick`.
fn ko_of(saver: &str, pick: impl Fn(&Game, &[Action]) -> Action + Copy) -> Vec<(GameUses, bool)> {
    let db = optcg_cards::testing::set_db("1.46b");
    let mut out = Vec::new();
    for i in (0..db.len() as u16).map(CardIdx) {
        let d = db.def(i);
        let kos = |a: &v3::Action| (a.proc.on_play || a.proc.activate_main) && a.steps.iter().any(|s| s.effect.ko_card);
        if d.id.is_empty() || !d.unsupported.is_empty() || d.kind == CardKind::Leader || !d.actions.iter().any(kos) {
            continue;
        }
        let mut g = table_146(&[&d.id, BUCKIN, BUCKIN, BUCKIN], &[saver]);
        let card = uid(&g, Seat::P0, ZoneKind::Hand, &d.id);
        let offered = |a: &&Action| matches!(a, Action::Deploy(u) if *u == card) || matches!(a, Action::Activate { card: c, .. } if *c == card);
        let Some(first) = g.decision().options.iter().find(offered).copied() else { continue };
        let uses = uses_of(&mut g, first, pick);
        if uses.contains_key(saver) {
            let stays = g.zone(Seat::P1, ZoneKind::Characters).iter().any(|&(_, c)| g.db().def(c).id == saver);
            out.push((uses, stays));
            if out.len() == 3 {
                break;
            }
        }
    }
    assert!(!out.is_empty(), "something K.O.s {saver}");
    out
}

/// Zoro asks, looks through the trash and puts 3 cards back "instead". He counts when the Character
/// was saved, not when the player looked and then said no.
#[test]
fn a_replacement_counts_only_when_it_replaced_the_move() {
    for (uses, stays) in ko_of("OP17-095", |_, o| take(o)) {
        assert!(stays, "paid in full, the Character stays");
        assert_eq!(counted(&uses, "OP17-095"), vec![1]);
    }
    let backs_out = |g: &Game, o: &[Action]| {
        let mine = g.decision().actor == Seat::P1 && o.iter().any(|a| matches!(a, Action::Pick(_)));
        o.iter().find(|a| mine && no(a)).copied().unwrap_or_else(|| take(o))
    };
    for (uses, stays) in ko_of("OP17-095", backs_out) {
        assert!(!stays, "backed out, the K.O. happens");
        assert_eq!(counted(&uses, "OP17-095"), Vec::<u8>::new());
    }
}

/// Pica's replacement rests 2 DON!! and nothing else: its one other setting is read from passives
/// only. It counts when the K.O. was replaced, and then nothing more is asked of it.
#[test]
fn a_replacement_that_only_pays_can_earn_its_place() {
    let db = optcg_cards::testing::set_db("1.46b");
    let pica = db.def(db.idx("OP10-074").expect("Pica"));
    let mut seen = Uses { games: GAMES_PER_CARD, ..Uses::default() };
    for (uses, stays) in ko_of("OP10-074", |_, o| take(o)) {
        assert!(stays, "the K.O. was replaced");
        assert_eq!(counted(&uses, "OP10-074"), vec![0]);
        for &step in &uses["OP10-074"].steps {
            seen.steps.insert(step, 1);
        }
    }
    seen.abilities.insert(0, GAMES_PER_ABILITY);
    assert_eq!(short_of(pica, &seen), None);
}

/// Every ability that is asked to act can count once each step it is asked for has acted.
#[test]
fn every_ability_asked_for_can_count() {
    let db = optcg_cards::testing::set_db("1.46b");
    let mut checked = 0;
    for i in (0..db.len() as u16).map(CardIdx) {
        let d = db.def(i);
        if d.id.is_empty() || !d.unsupported.is_empty() {
            continue;
        }
        let asked: BTreeSet<(u8, u8)> = steps_to_see(d).into_iter().collect();
        for (n, a) in d.actions.iter().enumerate().filter(|(_, a)| !a.proc.passive && !a.proc.is_replacement()) {
            let mine: BTreeSet<u8> = asked.iter().filter(|s| usize::from(s.0) == n).map(|s| s.1).collect();
            if !mine.is_empty() {
                assert!(counts(a, |s| mine.contains(&(s as u8))), "{} ability {n} can never count", d.id);
                checked += 1;
            }
        }
    }
    assert!(checked > 300, "{checked}");
}

/// "Return this card to your hand: ..." is a price, though the data doesn't mark it required. It
/// doesn't count by itself, and the ability counts once a later step acted.
#[test]
fn giving_up_a_card_of_ones_own_first_is_a_price() {
    let db = optcg_cards::testing::set_db("1.46b");
    for id in ["OP06-016", "OP07-047", "OP08-041", "OP09-008", "P-013", "P-033", "P-074", "ST17-002"] {
        let card = db.def(db.idx(id).unwrap_or_else(|| panic!("no card {id}")));
        let ability = &card.actions[0];
        assert!(!counts(ability, |step| step == 0), "{id} only gave a card up");
        let later = steps_to_see(card).into_iter().filter(|s| s.0 == 0 && s.1 > 0).map(|s| usize::from(s.1)).max();
        let later = later.unwrap_or_else(|| panic!("{id} has a step after its price"));
        assert!(counts(ability, |step| step == later), "{id} did what it is for");
    }
}

/// Taking a card back from the trash is an effect, also as a first step with more after it, and so
/// is an ability's only step, whatever it gives up.
#[test]
fn a_card_from_the_trash_and_an_only_step_are_no_price() {
    let gives = |target: v3::Target, effect: v3::Effect| v3::Step { targets: vec![target], effect, ..v3::Step::default() };
    let own = v3::Target { target_count: 1, friendly_only: true, ..v3::Target::default() };
    let to_hand = v3::Effect { send_to_hand: true, ..v3::Effect::default() };
    let draw = v3::Step { effect: v3::Effect { draw_cards: 1, ..v3::Effect::default() }, ..v3::Step::default() };
    let from_trash = gives(v3::Target { trash_card: true, ..own.clone() }, to_hand.clone());
    let ability = |steps: Vec<v3::Step>| v3::Action { steps, ..v3::Action::default() };
    assert!(counts(&ability(vec![from_trash, draw.clone()]), |s| s == 0));
    let from_field = gives(v3::Target { deployed_character: true, ..own }, to_hand);
    assert!(counts(&ability(vec![from_field.clone()]), |s| s == 0), "its only step is its effect");
    assert!(!counts(&ability(vec![from_field, draw]), |s| s == 0));
}

/// The cards `engine/cards/held-back.txt` names may give a hidden card away, so no list takes them,
/// however often they were used.
#[test]
fn a_card_held_back_by_name_is_never_listed() {
    let dir = std::env::temp_dir().join(format!("optcg-held-back-{}", std::process::id()));
    let list = dir.join("tested-1.46b.txt");
    let ids = ["OP02-066", NEW_CARD, "OP17-053"].map(str::to_owned);
    assert_eq!(grow_list(&list, &ids).expect("writes"), vec![NEW_CARD.to_owned()]);
    assert_eq!(fs::read_to_string(&list).expect("the list"), format!("{NEW_CARD}\n"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn no_tested_list_holds_a_held_back_card() {
    let folder = optcg_cards::repo_path("engine/cards");
    let text = fs::read_to_string(folder.join("held-back.txt")).expect("held-back.txt");
    let held: Vec<&str> = text.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_whitespace().next()).collect();
    assert_eq!(held.len(), 32 + 7 + 1 - 3 + 2 + 4, "32 of the newer format (ten left with the cards that follow their words), the seven old cards kept out of the first wave, and OP10-081 Usopp, whose data and print differ; ST09-015, OP08-054 and OP10-081 follow their print now and are out; EB01-030 Loguetown and OP08-050 Namule (wave 7) put a hand card face down in the deck; wave 8a: OP06-106, OP14-103 and OP11-054 put hand cards face down, and OP06-116's data does more than its print");
    let db = optcg_cards::testing::set_db("1.46b");
    assert!(held.iter().all(|id| db.idx(id).is_some()), "each is a card of the newest set");
    // A hand card that goes face down into the deck, at the bottom or on top, or on top of the Life
    // cards with no reveal (a face-up one is seen by both): the card data says which
    // cards do that, so the list can't miss one (OP17-047 Shiki was listed on 2026-12-20, because it did).
    let missed: Vec<&str> = (0..db.len())
        .map(|i| db.def(optcg_cards::CardIdx(u16::try_from(i).expect("few cards"))))
        .filter(|d| d.unsupported.is_empty())
        .filter(|d| {
            d.actions.iter().flat_map(|a| &a.steps).any(|s| {
                (s.effect.send_to_deck_bottom
                    || s.effect.send_to_deck_top
                    || (s.effect.send_to_top_life || s.effect.send_to_bottom_life)
                        && !s.effect.forced_face_up
                        && !s.effect.reveal_card)
                    && s.targets.iter().any(|t| t.hand_card)
            })
        })
        .map(|d| d.id.as_str())
        .filter(|id| !held.contains(id))
        .collect();
    assert!(missed.is_empty(), "they put a hand card back face down and aren't held back: {missed:?}");
    let mut lists = 0;
    for entry in fs::read_dir(&folder).expect("engine/cards").flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("tested-") {
            lists += 1;
            let list = fs::read_to_string(entry.path()).expect("a list");
            let found: Vec<&str> = list.lines().map(str::trim).filter(|l| held.contains(l)).collect();
            assert!(found.is_empty(), "{name} lists {found:?}");
        }
    }
    assert!(lists >= 2, "{lists}");
}

// The run reads and replays its recordings a part at a time (`Config::part`). Whatever the size of a part, the
// run has to end with the same reports, the same exit code and the same tested list as with one part. --------

/// Twelve games of one card, one of them with an unexplained failure, a second file with the same content as
/// another, and a file that can't be read, after all the others in path order. `second_set` games say 1.45b.
fn games_for_parts(dir: &Path, second_set: bool) -> Vec<String> {
    let mut paths = Vec::new();
    for i in 0..12 {
        // Game 105 fails, with a card of its own, so that the eleven others still earn NEW_CARD a place.
        let mut game = deploying_then_ending(if i == 5 { "OP02-060" } else { NEW_CARD });
        if i == 5 {
            game.moves[0].actions.push(json!({"kind": "button", "button": "TopDeckToBottom", "choice": -1}));
        }
        if second_set && i % 3 == 1 {
            game.set = Some("1.45b".to_owned());
        }
        paths.push(write_game(dir, &format!("g{i:02}.json"), game, 100 + i));
    }
    let bytes = fs::read(dir.join("g04.json")).expect("a game file");
    fs::write(dir.join("g04-copy.json"), bytes).expect("a copy");
    paths.push(dir.join("g04-copy.json").display().to_string());
    fs::write(dir.join("zz-broken.json"), "this is not a game").expect("a broken file");
    paths.push(dir.join("zz-broken.json").display().to_string());
    paths
}

/// What a run leaves behind: its exit code, the report (without the one line that names the files), the tested
/// list and what it says about the list.
fn what_a_run_leaves(dir: &Path, config: &Config) -> (i32, String, String, String) {
    let code = run(config).expect("runs");
    let json = fs::read_to_string(dir.join("conform-test.json")).expect("the report");
    let list = config.tested_out.as_ref().map(|l| fs::read_to_string(l).unwrap_or_default()).unwrap_or_default();
    let said = fs::read_to_string(dir.join("conform-test.tested.md")).unwrap_or_default();
    (code, json, list, said)
}

#[test]
fn a_run_in_parts_leaves_what_a_run_in_one_part_leaves() {
    let dir = temp_dir("parts-one-set");
    let games = games_for_parts(&dir, false);
    let list = list_in(&dir);
    let fresh = || fs::write(&list, "# kept\nOP99-999\n").expect("a list");
    fresh();
    let one = what_a_run_leaves(&dir, &Config { part: 1000, tested_out: Some(list.clone()), ..config(&dir, games.clone()) });
    let report: Value = serde_json::from_str(&one.1).expect("json");
    // Twelve games, the copy counted once, the broken file a failure of its own, game 105 a failure.
    assert_eq!(report["totals"]["games"], 13, "12 games and the unreadable file");
    assert_eq!(report["totals"]["failed"], 2);
    assert_eq!(one.0, 1);
    assert!(one.2.contains(NEW_CARD) && one.2.contains("OP99-999"), "the list grew: {}", one.2);
    for part in [1, 2, 3, 5, 12, 13] {
        fresh();
        let in_parts = what_a_run_leaves(&dir, &Config { part, tested_out: Some(list.clone()), ..config(&dir, games.clone()) });
        assert_eq!(in_parts, one, "parts of {part} games");
    }
}

#[test]
fn a_run_in_parts_over_two_card_sets_leaves_what_a_run_in_one_part_leaves() {
    let dir = temp_dir("parts-two-sets");
    let games = games_for_parts(&dir, true);
    let own_sets = |part: usize| Config { part, set: None, ..config(&dir, games.clone()) };
    let one = what_a_run_leaves(&dir, &own_sets(1000));
    let report: Value = serde_json::from_str(&one.1).expect("json");
    assert_eq!(report["totals"]["games"], 13);
    for part in [1, 2, 3, 5] {
        assert_eq!(what_a_run_leaves(&dir, &own_sets(part)), one, "parts of {part} games");
    }
    // Games of two sets can't grow one list, and it is said before a game is replayed: no report is written.
    let _ = fs::remove_file(dir.join("conform-test.json"));
    for part in [1, 1000] {
        let both = Config { tested_out: Some(list_in(&dir)), ..own_sets(part) };
        let why = run(&both).expect_err("two sets, one list");
        assert!(why.contains("2 sets"), "{why}");
        assert!(!dir.join("conform-test.json").exists(), "refused before the first game");
    }
}
