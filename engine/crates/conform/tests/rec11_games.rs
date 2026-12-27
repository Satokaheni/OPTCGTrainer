//! Recording 11 (1.46b, 2026-12-26): the games the wave 8a build could not explain, each replayed past the decision it
//! stopped at, with near cases made from them. The entries: D008 (game 240), D032 (9 and 45), D033 (159 and 289), D067
//! (3 and 97), D068 (147), D071 (59), D092 (75) and D093 (28); games 134, 251 and 292 need none since ruling 14.
mod common;

use common::diffs;
use optcg_cards::CardSets;
use optcg_conform::load::{RecordedGame, load_games};
use optcg_conform::replay::{GameReport, ReplayOptions, replay};
use serde_json::json;

fn game(run: u8, file: &str) -> RecordedGame {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../../recordings-1.46b/self/rec11/out{run}"))
        .join(file);
    let loaded = load_games(&[path]);
    assert!(loaded.unreadable.is_empty(), "{:?}", loaded.unreadable);
    loaded.games.into_iter().next().expect("one game")
}

fn run(g: &RecordedGame) -> GameReport {
    let cards = CardSets::find(&optcg_cards::repo_path("")).named("1.46b").expect("the 1.46b set");
    replay(cards, g, &diffs(), &ReplayOptions::default())
}

fn failed_at(r: &GameReport) -> Option<u32> {
    r.failure.as_ref().map(|f| f.decision)
}

/// The game gets past decision `at` and counts `id` (or stops there by it).
fn past(r: &GameReport, at: u32, id: &str) {
    assert!(failed_at(r).is_none_or(|d| d > at), "{:?}", r.failure);
    assert!(r.excused.contains_key(id) || r.left_rules.as_ref().is_some_and(|(_, e)| e == id), "{id}: {:?} {:?}", r.excused, r.left_rules);
}

/// Run 1 game 9 (127 to 129) and run 5 game 45 (124 to 127): Saga's queued trash pick leaves `SelectTrashTargets` up.
#[test]
fn d032_saga_left_over_button() {
    past(&run(&game(1, "9.json.gz")), 129, "D032");
    past(&run(&game(5, "45.json.gz")), 127, "D032");
}

/// Run 2 game 3 at 107 (OP05-067's [When Attacking] with an empty DON!! deck) and run 5 game 97 at 64 (OP03-072's
/// [Trigger]): the sim ran the old effect at once; the engine's "add up to 1 DON!!" is answered "yes".
#[test]
fn d067_old_don_question_with_no_span() {
    past(&run(&game(2, "3.json.gz")), 107, "D067");
    past(&run(&game(5, "97.json.gz")), 64, "D067");
}

/// Run 4 game 147 at 171: Ratchet's trash pick of a card that isn't {FILM}. The game stops there by D068.
#[test]
fn d068_ratchet_trashes_a_card_outside_its_type() {
    let r = run(&game(4, "147.json.gz"));
    assert_eq!(r.left_rules, Some((171, "D068".to_owned())), "{:?}", r.failure);
}

/// Run 2 game 134 at 58, run 5 game 251 at 77 and game 292 at 49: Sengoku's Admirals with no DON!! on the field. By
/// ruling 14 the engine lists their unpayable [On Play] in the order question as the sim does, and the picked one does
/// nothing in both: the question is compared, and no entry is needed (D091, written for the old engine, is retired).
#[test]
fn sengoku_order_questions_match_with_no_entry() {
    for (run_no, file, at) in [(2, "134.json.gz", 58), (5, "251.json.gz", 77), (5, "292.json.gz", 49)] {
        let r = run(&game(run_no, file));
        assert!(failed_at(&r).is_none_or(|d| d > at), "{file}: {:?}", r.failure);
        assert!(r.left_rules.as_ref().is_none_or(|(d, _)| *d > at), "{file}: {:?}", r.left_rules);
        assert!(r.decisions > at, "{file}");
    }
}

/// Run 3 game 240 at 198: Hamlet's hand passive at the [Trigger] question.
#[test]
fn d008_hamlets_hand_passive_at_the_trigger_question() {
    past(&run(&game(3, "240.json.gz")), 198, "D008");
}

/// Near: a recorded power the hand can't explain (3000 where the passive turns 5000 into 4000): nothing excuses it.
#[test]
fn d008_near_another_power() {
    let mut g = game(3, "240.json.gz");
    let chars = g.moves[198].state["players"][1]["characters"].as_array_mut().expect("Characters");
    let hamlet = chars.iter_mut().find(|c| c["id"] == "EB01-024").expect("Hamlet");
    hamlet["power"] = json!(3000);
    assert_eq!(failed_at(&run(&g)), Some(198));
}

/// Run 4 game 289 at 45 (EB05-010's effect for the attacker K.O.'d by Mr. 9) and run 5 game 159 at 75 (the second
/// Carrot, trashed as its price): the sim's battle is over, the engine's goes on to the effect's end.
#[test]
fn d033_watcher_and_self_trashed_carrot() {
    past(&run(&game(4, "289.json.gz")), 45, "D033");
    past(&run(&game(5, "159.json.gz")), 75, "D033");
}

/// Near: the recording still names the attacker at the watcher's question; nothing excuses the rest.
#[test]
fn d033_near_the_attack_still_named() {
    let mut g = game(4, "289.json.gz");
    g.moves[45].state["attacker"] = json!(-300);
    assert_eq!(failed_at(&run(&g)), Some(45));
}

/// Run 4 game 59 at 106: Viola's [On K.O.] asked from the trash, with no DON!! on the field.
#[test]
fn d071_on_ko_from_the_trash() {
    past(&run(&game(4, "59.json.gz")), 106, "D071");
}

/// Near: a DON!! on the field pays Viola's price; the question is the engine's to ask too.
#[test]
fn d071_near_a_don_on_the_field() {
    let mut g = game(4, "59.json.gz");
    g.moves[106].state["players"][1]["don_active"] = json!(1);
    assert_eq!(failed_at(&run(&g)), Some(106));
}

/// Run 3 game 75 at 178: OP18-041's effect for ST25-003, K.O.'d after its replacement was declined. The game stops.
#[test]
fn d092_watcher_after_a_declined_replacement() {
    let r = run(&game(3, "75.json.gz"));
    assert_eq!(r.left_rules, Some((178, "D092".to_owned())), "{:?}", r.failure);
}

/// Near: no Cancel before (the replacement used: a card of the hand trashed instead): not D092.
#[test]
fn d092_near_no_cancel() {
    let mut g = game(3, "75.json.gz");
    let m = &mut g.moves[177];
    m.chosen = m.actions.iter().position(|a| a == &json!({"kind": "click", "card": 340})).expect("the other answer");
    let r = run(&g);
    assert_ne!(r.left_rules.as_ref().map(|(_, e)| e.as_str()), Some("D092"), "{:?}", r.failure);
}

/// Run 3 game 28 at 152: EB05-010's effect for Nami, K.O.'d by a Counter Event, asked by the engine in the Counter Step.
#[test]
fn d093_watcher_in_the_counter_step() {
    let r = run(&game(3, "28.json.gz"));
    assert_eq!(r.left_rules, Some((152, "D093".to_owned())), "{:?}", r.failure);
}

/// Near: the recording asks an effect at that decision: not D093.
#[test]
fn d093_near_an_effect_asked() {
    let mut g = game(3, "28.json.gz");
    g.moves[152].state["effect"] = json!({"card": 1, "step": 1, "targets": []});
    let r = run(&g);
    assert_ne!(r.left_rules.as_ref().map(|(_, e)| e.as_str()), Some("D093"), "{:?}", r.failure);
}

/// Review I2 of fix round 1, taken over: Hamlet's +1000 goes to {SMILE} Characters only. With P-043 Luffy ({Straw Hat
/// Crew}) 1000 lower in the recording too, the passive doesn't explain it, and the game fails there.
#[test]
fn d008_hand_passive_does_not_excuse_a_card_outside_its_type() {
    let mut g = game(3, "240.json.gz");
    let chars = g.moves[198].state["players"][1]["characters"].as_array_mut().expect("Characters");
    let c = chars.iter_mut().find(|c| c["id"] == "P-043").expect("P-043");
    c["power"] = json!(c["power"].as_i64().expect("power") - 1000);
    let r = run(&g);
    assert_eq!(failed_at(&r), Some(198), "excused: {:?} {:?}", r.excused.get("D008"), r.left_rules);
}

/// Review I3 of fix round 1, taken over: at 152 the recording asks another card's effect (P1's Counter Event, uid -500),
/// not the Leader's. The sim did something there, so D093's story doesn't fit and the game doesn't stop by it.
#[test]
fn d093_near_another_cards_effect_asked() {
    let mut g = game(3, "28.json.gz");
    g.moves[152].state["effect"] = json!({"card": -500, "step": 1, "targets": []});
    let r = run(&g);
    assert_ne!(r.left_rules.as_ref().map(|(_, e)| e.as_str()), Some("D093"), "{:?}", r.failure.as_ref().map(|f| &f.cause));
}

/// M5 of fix round 1: D093 needs the watcher's K.O. inside this Counter Step. With Nami (uid 90) back on P0's field in
/// the recording at 152, no Character of P0's was K.O.'d there: D093 doesn't stop the game, which fails at 152.
#[test]
fn d093_near_no_ko_in_the_counter_step() {
    let mut g = game(3, "28.json.gz");
    let p0 = &mut g.moves[152].state["players"][0];
    let trash = p0["trash"].as_array_mut().expect("the trash");
    let at = trash.iter().position(|c| c["uid"] == json!(90)).expect("Nami in the trash");
    let nami = trash.remove(at);
    p0["characters"].as_array_mut().expect("Characters").push(nami);
    let r = run(&g);
    assert_eq!(failed_at(&r), Some(152), "{:?}", r.left_rules);
}

/// D093 asked about run 3 game 28 at 152 directly, as the follow asks it there: the engine resolves EB05-010's watcher
/// (its uid 1) in the Counter Step, on the recorded table.
fn d093_at_152(g: &RecordedGame) -> bool {
    use optcg_conform::differences::{EngineEffect, MATCHERS, MatchCtx, Site};
    let db = CardSets::find(&optcg_cards::repo_path("")).named("1.46b").expect("the 1.46b set");
    let table = optcg_simfmt::normalize(&g.moves[152].state, g.version);
    let effect = EngineEffect { card: 1, card_id: "EB05-010".to_owned(), action: 0, step: 1, targets: Vec::new() };
    let ctx = MatchCtx {
        db: &db,
        rec: g,
        index: 152,
        recorded_table: &table,
        engine_table: &table,
        engine_options: &[],
        engine_effect: Some(&effect),
        resolving_trigger: None,
        outcome: None,
        ordering: None,
        battle_boosts: &[],
        trigger_trash: &[],
        sim_line: false,
        sim_action: None,
        names_line: false,
        game: None,
        site: Site::WholeDecision,
    };
    MATCHERS.iter().find(|(id, _)| *id == "D093").expect("D093").1(&ctx)
}

/// I3 and N5 of the review of fix round 2: each clause of D093 alone. The case itself holds; without a [Counter] in the
/// Counter Step (its Event's decision asks no effect), with a K.O.'d Character the watcher doesn't cover (EB03-055, a
/// <Strike> one, in Nami's place), or with the [Once Per Turn] watcher asked earlier in the turn, it doesn't.
#[test]
fn d093_each_clause_alone() {
    let g = game(3, "28.json.gz");
    assert!(d093_at_152(&g), "the case itself");
    let mut no_counter = g.clone();
    no_counter.moves[151].state["effect"] = json!(null);
    assert!(!d093_at_152(&no_counter), "no [Counter] in this Counter Step");
    let mut not_covered = g.clone();
    for (i, zone) in [(150, "characters"), (151, "characters")] {
        for c in not_covered.moves[i].state["players"][0][zone].as_array_mut().expect("cards") {
            if c["uid"] == json!(90) {
                c["id"] = json!("EB03-055");
            }
        }
    }
    assert!(!d093_at_152(&not_covered), "a K.O. the watcher doesn't cover");
    let mut used = g.clone();
    used.moves[149].state["effect"] = json!({"card": 1, "step": 1, "targets": []});
    assert!(!d093_at_152(&used), "the watcher was asked earlier in the turn");
}
