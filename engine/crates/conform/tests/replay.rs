mod common;

use common::*;
use optcg_cards::{CardKind, check_deck, load_deck};
use optcg_conform::gaps;
use optcg_conform::replay::{
    GameReport, MismatchKind, ReplayOptions, lists_put_back_picks, replay, replay_all,
};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Action, ButtonKind, Game, Seat, ZoneKind};
use optcg_simfmt::{export_state, log_lines};
use serde_json::json;

fn opts() -> ReplayOptions {
    ReplayOptions {
        allow_unsupported: true,
        search_nodes: 400,
        ..ReplayOptions::default()
    }
}

fn run(game: &optcg_conform::load::RecordedGame) -> GameReport {
    replay(db(), game, &diffs(), &opts())
}

/// A card the rules need nothing special for: no effect, a Counter value, cheap.
fn plain_counter_card() -> &'static str {
    static CARD: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    CARD.get_or_init(find_plain_counter_card).as_str()
}

fn find_plain_counter_card() -> String {
    let db = db();
    (0..db.len() as u16)
        .map(|i| db.def(optcg_cards::CardIdx(i)))
        .find(|d| {
            d.kind == CardKind::Character
                && d.counter == 1000
                && d.cost <= 3
                && d.actions.is_empty()
                && d.unsupported.is_empty()
                && d.text.as_ref().is_some_and(|t| t.effect.is_empty())
        })
        .expect("a vanilla Character with a counter")
        .id
        .clone()
}

fn buggy_scenario() -> Scenario {
    Scenario::new(db(), ["OP09-042", "OP17-039"])
        .don(Seat::P0, 3, 0, 7)
        .deck(Seat::P0, &[plain_counter_card(); 3])
        .deck(Seat::P1, &[plain_counter_card(); 3])
}

// ---------------------------------------------------------------------------------------------
// Real recordings.

#[test]
fn first_saved_game_first_decision_matches() {
    let game = saved(1000000);
    let report = run(&game);
    assert_eq!(report.total_decisions, game.moves.len() as u32);
    assert!(
        report.matched >= 3,
        "the mulligans and the first table match: {:?}",
        report.failure
    );
    if let Some(f) = &report.failure {
        assert!(f.decision >= 3, "decision 0 is not where it breaks: {f:?}");
    }
}

#[test]
fn every_saved_game_starts_matching() {
    for game in saved_games() {
        let report = run(game);
        assert!(
            report.matched >= 3,
            "game {}: {:?}",
            game.game,
            report.failure
        );
        assert_eq!(report.source, game.source);
    }
}

/// Zach's recordings lack the DON!! attaches he made by dragging, so the table at the next
/// decision has DON!! attached that no recorded action gave. The log has them.
#[test]
fn log_names_the_missed_attaches() {
    let rec = saved(1000006);
    // Steps 9 to 11: the first main table after the gap is move 10.
    assert_eq!((rec.moves[9].step, rec.moves[10].step), (9, 11));
    let g =
        optcg_simfmt::import_table(db(), &rec.moves[10].state, rec.first, 1).expect("main table");
    let leader = uid(&g, Seat::P0, ZoneKind::Leader, "OP09-042");
    let got = gaps::from_log(&g, &rec.moves[10].log, &[]);
    assert_eq!(
        got,
        [Action::AttachDon(leader), Action::AttachDon(leader)],
        "Attach 2 Don to Buggy"
    );
    // What the engine itself wrote for its own moves is not a gap.
    let own: Vec<String> = rec.moves[10]
        .log
        .iter()
        .filter(|l| l.contains("RZ1|"))
        .cloned()
        .collect();
    assert!(gaps::from_log(&g, &rec.moves[10].log, &own).is_empty());
}

/// Game 1000010 across the gap at steps 4 to 6 (Zach gives 3 DON!! to Buggy by dragging, which no
/// recorded decision lists): replayed whole, the replay gets past it using the log, never searching.
#[test]
fn gap_filled_from_attach_lines() {
    let game = saved(1000010);
    assert_eq!((game.moves[4].step, game.moves[5].step), (4, 6));
    assert!(
        game.moves[5]
            .log
            .iter()
            .any(|l| l.contains("Attach 3 Don to Buggy"))
    );
    let report = run(&game);
    // The gap is decision 5. Whatever the engine still gets wrong there is not the DON!! the log names.
    assert!(report.decisions > 5);
    if let Some(f) = &report.failure {
        assert!(f.decision >= 5, "broke before the gap: {f:?}");
        assert!(
            !f.cause.contains("don"),
            "the attaches were not filled: {f:?}"
        );
    }
    assert!(
        report.filled.log >= 3,
        "the attach lines fill the gap: {:?}",
        report.filled
    );
    assert_eq!(report.filled.search, 0, "nothing was searched for");
}

// ---------------------------------------------------------------------------------------------
fn recording(dir: &str, file: &str) -> optcg_conform::load::RecordedGame {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(dir)
        .join(file);
    let loaded = optcg_conform::load::load_games(&[path]);
    assert!(loaded.unreadable.is_empty(), "{:?}", loaded.unreadable);
    loaded.games.into_iter().next().expect("one game")
}

#[test]
fn only_recordings_since_the_bridge_listed_put_backs_list_them() {
    let new = recording("recordings-1.45b", "0.json.gz");
    let old = recording("recordings", "0.json.gz");
    let put_back = |g: &optcg_conform::load::RecordedGame| {
        g.moves
            .iter()
            .any(|m| m.actions.iter().any(|a| a["button"] == "FinalizeTopDeck"))
    };
    assert!(
        put_back(&old),
        "the old recording has a put-back (OP09-056/057, OP17-050)"
    );
    for seat in [Seat::P0, Seat::P1] {
        assert!(!lists_put_back_picks(&old, seat), "{seat:?}");
    }
    let ai = [Seat::P0, Seat::P1]
        .into_iter()
        .find(|&s| new.human_seat != Some(s))
        .expect("an AI seat");
    assert!(lists_put_back_picks(&new, ai));
}

/// Recording 0's put-back of OP09-056 (decisions 5-7): the table carries `placed`, and `shown`
/// lists the placed cards first, until Finalize. The replay holds the engine to all of it.
#[test]
fn the_table_matches_at_every_pick_of_a_recorded_put_back() {
    let rec = recording("recordings-1.45b", "0.json.gz");
    for (i, placed, shown) in [
        (5, 0u64, ["OP09-048", "OP16-056", "OP06-058"]),
        (6, 1, ["OP16-056", "OP09-048", "OP06-058"]),
        (7, 2, ["OP16-056", "OP06-058", "OP09-048"]),
    ] {
        let t = &rec.moves[i].state;
        assert_eq!(t["placed"].as_u64(), Some(placed), "decision {i}");
        let ids: Vec<&str> = t["shown"]
            .as_array()
            .expect("shown")
            .iter()
            .map(|c| c["id"].as_str().expect("id"))
            .collect();
        assert_eq!(ids, shown, "decision {i}");
    }
    let report = run(&rec);
    assert!(report.failure.is_none(), "{:?}", report.failure);
    assert_eq!(report.decisions as usize, rec.moves.len());
    assert_eq!(report.excused.get("D003"), None, "no excuse at the put-back");
}

/// The AI seat's picks are listed, so the replay plays them and the order they end in has to match:
/// swapping two of the three cards in the deck the recording shows after Finalize is a failure on
/// the table, not an excuse of D003.
#[test]
fn a_wrong_put_back_order_for_a_listed_seat_is_not_excused() {
    let mut rec = recording("recordings-1.45b", "0.json.gz");
    assert!(lists_put_back_picks(&rec, Seat::P1));
    let deck = rec.moves[8].state["players"][1]["deck"]
        .as_array_mut()
        .expect("the deck");
    deck.swap(0, 1);
    let report = run(&rec);
    let f = report.failure.expect("the swapped order is not the engine's");
    assert_eq!((f.decision, f.what), (8, MismatchKind::Table), "{f:?}");
    assert_eq!(report.excused.get("D003"), None);
}

/// Recordings made before the bridge wrote `placed` and `to_top` replay as before: the engine's
/// table is compared on those keys only when the recorded one has them.
#[test]
fn an_old_recordings_put_back_is_not_held_to_placed() {
    let rec = recording("recordings", "0.json.gz");
    assert!(rec.moves.iter().all(|m| m.state.get("placed").is_none()));
    let report = run(&rec);
    assert!(report.failure.is_none(), "{:?}", report.failure);
}

// Synthetic recordings, made from the engine itself.

/// m0: Buggy's table, picks one DON!! on the Leader; a gap of two attaches the recording lacks, whose
/// lines it carries; m1: the table after all three, picks End Turn.
fn missed_attach_game(with_log: bool) -> optcg_conform::load::RecordedGame {
    let g0 = buggy_scenario().hand(Seat::P0, &[]).build();
    let leader = uid(&g0, Seat::P0, ZoneKind::Leader, "OP09-042");
    let mut m0 = move_of(&g0, 0, &[], 0);
    m0.chosen = m0
        .actions
        .iter()
        .position(|a| a["kind"] == "attach" && a["target"] == leader)
        .expect("attach");
    let mut g = g0.clone();
    let mut events = Vec::new();
    for _ in 0..3 {
        events.extend(g.apply(&Action::AttachDon(leader)).expect("attach"));
    }
    let mut m1 = move_of(&g, 2, &[], 0);
    m1.chosen = m1
        .actions
        .iter()
        .position(|a| a["kind"] == "end_turn")
        .expect("end turn");
    if with_log {
        m1.log = log_lines(&g, &events, &mut 0);
    }
    partial_game(Seat::P0, vec![m0, m1])
}

#[test]
fn replay_fills_a_gap_from_the_log_and_counts_it() {
    let report = run(&missed_attach_game(true));
    assert!(report.failure.is_none(), "{:?}", report.failure);
    assert_eq!((report.matched, report.decisions), (2, 2));
    assert_eq!(
        (report.filled.log, report.filled.search, report.not_compared),
        (2, 0, 0)
    );
}

#[test]
fn replay_searches_when_the_log_is_silent_and_counts_not_compared() {
    let report = run(&missed_attach_game(false));
    assert!(report.failure.is_none(), "{:?}", report.failure);
    assert_eq!((report.filled.log, report.filled.search), (0, 2));
    assert_eq!(report.not_compared, 2, "searched moves are not compared");
}

#[test]
fn the_search_stops_at_its_depth() {
    let report = replay(
        db(),
        &missed_attach_game(false),
        &diffs(),
        &ReplayOptions {
            search_depth: 1,
            ..opts()
        },
    );
    let f = report.failure.expect("two moves are more than depth 1");
    assert_eq!(f.decision, 1, "{f:?}");
    assert!(f.detail.contains("search of up to 1 moves"), "{}", f.detail);
}

#[test]
fn search_finds_the_shortest_path_and_is_bounded() {
    let g = buggy_scenario().hand(Seat::P0, &[]).build();
    let leader = uid(&g, Seat::P0, ZoneKind::Leader, "OP09-042");
    let mut h = g.clone();
    h.apply(&Action::AttachDon(leader)).expect("attach");
    h.apply(&Action::AttachDon(leader)).expect("attach");
    let target = export_state(&h);
    let found = gaps::search(
        &g,
        &target,
        optcg_simfmt::RecordVersion::V3,
        6,
        10_000,
        true,
    )
    .expect("a path");
    assert_eq!(found, [Action::AttachDon(leader); 2]);
    assert!(
        gaps::search(
            &g,
            &target,
            optcg_simfmt::RecordVersion::V3,
            1,
            10_000,
            true
        )
        .is_none()
    );
    assert!(
        gaps::search(&g, &target, optcg_simfmt::RecordVersion::V3, 6, 3, true).is_none(),
        "node limit"
    );
}

/// The bridge plays a lone "no block" itself, so the recording goes from the attacker's pick of a
/// target to the Counter question.
#[test]
fn an_unrecorded_lone_no_blocker_is_answered_for_the_engine() {
    let card = plain_counter_card();
    let g0 = buggy_scenario()
        .don(Seat::P0, 3, 0, 7)
        .hand(Seat::P1, &[card])
        .build();
    let leader = uid(&g0, Seat::P0, ZoneKind::Leader, "OP09-042");
    let foe_leader = uid(&g0, Seat::P1, ZoneKind::Leader, "OP17-039");
    let mut m0 = move_of(&g0, 0, &[], 0);
    m0.chosen = m0
        .actions
        .iter()
        .position(|a| a["kind"] == "attack" && a["card"] == leader)
        .expect("attack");
    let mut g1 = g0.clone();
    g1.apply(&Action::Attack(leader)).expect("attack");
    let mut m1 = move_of(&g1, 1, &[], 0);
    m1.chosen = m1
        .actions
        .iter()
        .position(|a| a["card"] == foe_leader)
        .expect("target");
    let mut g2 = g1.clone();
    g2.apply(&Action::Pick(foe_leader)).expect("target");
    let lone = Action::Button {
        kind: ButtonKind::NoBlocker,
        choice: -1,
    };
    assert_eq!(g2.decision().options, [lone], "only a no block is possible");
    g2.apply(&lone).expect("no block");
    let m2 = move_of(&g2, 2, &[], 0);
    let mut game = partial_game(Seat::P0, vec![m0, m1, m2]);
    game.human_seat = Some(Seat::P0);
    let report = run(&game);
    assert!(report.failure.is_none(), "{:?}", report.failure);
    assert_eq!((report.matched, report.filled.auto), (3, 1));
}

/// The same two decisions with the single options between them unrecorded: P0's only target and
/// P1's only "no block". An AI seat's single option is played for it, unless the recording is the
/// recorder's own, which lists every one of them.
fn skipped_single_options(flagged: bool) -> optcg_conform::load::RecordedGame {
    let card = plain_counter_card();
    let g0 = buggy_scenario().hand(Seat::P1, &[card]).build();
    let leader = uid(&g0, Seat::P0, ZoneKind::Leader, "OP09-042");
    let mut m0 = move_of(&g0, 0, &[], 0);
    m0.chosen = m0
        .actions
        .iter()
        .position(|a| a["kind"] == "attack")
        .expect("attack");
    let mut g = g0.clone();
    g.apply(&Action::Attack(leader)).expect("attack");
    g.apply(&Action::Pick(uid(
        &g0,
        Seat::P1,
        ZoneKind::Leader,
        "OP17-039",
    )))
    .expect("target");
    g.apply(&Action::Button {
        kind: ButtonKind::NoBlocker,
        choice: -1,
    })
    .expect("no block");
    let m1 = move_of(&g, 5, &[], 0);
    let mut moves = vec![m0, m1];
    if flagged {
        for m in &mut moves {
            m.last_noop = Some(false);
        }
    }
    partial_game(Seat::P0, moves)
}

#[test]
fn an_ai_seats_single_options_are_played_for_it_in_old_recordings() {
    let report = run(&skipped_single_options(false));
    assert!(report.failure.is_none(), "{:?}", report.failure);
    assert_eq!(
        (
            report.filled.auto,
            report.filled.search,
            report.not_compared
        ),
        (2, 0, 0)
    );
}

#[test]
fn a_recorder_recording_lists_its_single_options_so_none_is_played_for_the_engine() {
    let report = run(&skipped_single_options(true));
    assert!(report.failure.is_none(), "{:?}", report.failure);
    // Only the bridge's own lone "no block" is answered for it; the rest has to be searched for.
    assert_eq!(report.filled.auto, 0, "{:?}", report.filled);
    assert_eq!((report.filled.search, report.not_compared), (2, 2));
}

#[test]
fn excused_difference_counted_not_failed() {
    let shiki = "OP17-048";
    let g0 = Scenario::new(db(), ["OP09-042", "OP17-039"])
        .hand(Seat::P0, &[shiki])
        .deck(Seat::P0, &[plain_counter_card(); 3])
        .deck(Seat::P1, &[plain_counter_card(); 3])
        .don(Seat::P0, 10, 0, 0)
        .build();
    let deploy = Action::Deploy(uid(&g0, Seat::P0, ZoneKind::Hand, shiki));
    let mut m0 = move_of(&g0, 0, &[], 0);
    m0.chosen = m0
        .actions
        .iter()
        .position(|a| *a == optcg_simfmt::to_sim_action(&g0, &deploy))
        .expect("deploy");
    let mut g1 = g0.clone();
    g1.apply(&deploy).expect("deploy Shiki");
    let shiki_uid = uid(&g1, Seat::P0, ZoneKind::Characters, shiki);
    // The sim lists an Attack the engine can't offer: Shiki was just played, has [Rush: Character],
    // and nothing of the opponent's is rested.
    let extra = json!({"kind": "attack", "card": shiki_uid});
    let mut m1 = move_of(&g1, 1, &[extra], 0);
    m1.chosen = m1
        .actions
        .iter()
        .position(|a| a["kind"] == "end_turn")
        .expect("end turn");
    let game = partial_game(Seat::P0, vec![m0, m1]);
    let report = run(&game);
    assert!(report.failure.is_none(), "{:?}", report.failure);
    assert_eq!(report.excused.get("D002"), Some(&1));
    assert_eq!(report.matched, 2);

    // The same extra option where the sim's reason doesn't hold is a failure: a Character with no
    // [Rush: Character] that was just played.
    let plain = plain_counter_card();
    let g0 = Scenario::new(db(), ["OP09-042", "OP17-039"])
        .hand(Seat::P0, &[plain])
        .deck(Seat::P0, &[plain; 3])
        .deck(Seat::P1, &[plain; 3])
        .don(Seat::P0, 10, 0, 0)
        .build();
    let mut g1 = g0.clone();
    g1.apply(&deploy_of(&g0, plain)).expect("deploy");
    let played = uid(&g1, Seat::P0, ZoneKind::Characters, plain);
    let mut m0 = move_of(&g0, 0, &[], 0);
    m0.chosen = m0
        .actions
        .iter()
        .position(|a| a["kind"] == "deploy")
        .expect("deploy");
    let m1 = move_of(&g1, 1, &[json!({"kind": "attack", "card": played})], 0);
    let f = run(&partial_game(Seat::P0, vec![m0, m1]))
        .failure
        .expect("not excused");
    assert_eq!((f.what, f.decision), (MismatchKind::Options, 1), "{f:?}");
}

fn deploy_of(g: &Game, id: &str) -> Action {
    Action::Deploy(uid(g, Seat::P0, ZoneKind::Hand, id))
}

/// Buggy's Leader ability is listed with 3 active DON!!, picked, and does nothing: the next table is
/// the same, and the sim says so.
fn dead_ability_game(last_noop: Option<bool>) -> optcg_conform::load::RecordedGame {
    let g = buggy_scenario()
        .hand(Seat::P0, &[plain_counter_card()])
        .build();
    let ability = json!({"kind": "ability", "choice": 0, "card": 1});
    let mut m0 = move_of(&g, 0, std::slice::from_ref(&ability), 0);
    m0.chosen = m0.actions.len() - 1;
    let mut m1 = move_of(&g, 1, &[ability], 0);
    m1.chosen = m1
        .actions
        .iter()
        .position(|a| a["kind"] == "end_turn")
        .expect("end turn");
    m1.last_noop = last_noop;
    partial_game(Seat::P0, vec![m0, m1])
}

#[test]
fn a_pick_that_changed_nothing_is_skipped_by_its_entry_and_counted() {
    let report = run(&dead_ability_game(Some(true)));
    assert!(report.failure.is_none(), "{:?}", report.failure);
    assert_eq!(report.matched, 2);
    assert!(
        report.excused.get("D001").copied().unwrap_or(0) >= 2,
        "{:?}",
        report.excused
    );
}

#[test]
fn the_sims_own_no_change_check_must_agree_with_the_entry() {
    let report = run(&dead_ability_game(Some(false)));
    let f = report.failure.expect("the sim says the pick did something");
    assert_eq!(f.decision, 0, "{f:?}");
}

/// A pick the engine takes and that changes the table, which the recording says changed nothing,
/// is never skipped: no entry covers it.
#[test]
fn a_no_change_pick_without_an_entry_fails_loudly() {
    let g = buggy_scenario().build();
    let leader = uid(&g, Seat::P0, ZoneKind::Leader, "OP09-042");
    let mut m0 = move_of(&g, 0, &[], 0);
    m0.chosen = m0
        .actions
        .iter()
        .position(|a| a["kind"] == "attach" && a["target"] == leader)
        .expect("attach");
    let mut m1 = move_of(&g, 1, &[], 0);
    m1.last_noop = Some(true);
    let f = run(&partial_game(Seat::P0, vec![m0, m1]))
        .failure
        .expect("the table changed");
    assert_eq!((f.what, f.decision), (MismatchKind::Table, 1), "{f:?}");
}

#[test]
fn the_engine_refusing_a_recorded_pick_is_a_failure() {
    let g = buggy_scenario().build();
    let mut m0 = move_of(&g, 0, &[json!({"kind": "attack", "card": 424242})], 0);
    m0.chosen = m0.actions.len() - 1;
    let report = run(&partial_game(Seat::P0, vec![m0]));
    let f = report.failure.expect("not an option");
    assert_eq!(f.decision, 0, "{f:?}");
}

// Review focus 5 --------------------------------------------------------------------------------

#[test]
fn unknown_sim_button_is_reported_not_panicking() {
    let mut doctored = saved(1000000);
    doctored.moves[0]
        .actions
        .push(json!({"kind": "button", "button": "TopDeckToBottom", "choice": -1}));
    doctored.game = 1;
    let reports = replay_all(db(), &[doctored, saved(1000001)], &diffs(), &opts(), 2);
    let f = reports[0].failure.as_ref().expect("the game fails");
    assert_eq!((f.what, f.decision), (MismatchKind::Translate, 0));
    assert!(f.detail.contains("TopDeckToBottom"), "{}", f.detail);
    assert!(
        reports[1]
            .failure
            .as_ref()
            .is_none_or(|f| f.what != MismatchKind::Translate)
    );
    assert!(
        reports[1].decisions > 3,
        "the run carries on with the next game"
    );
}

#[test]
fn panic_in_engine_is_caught_per_game() {
    let doctored = {
        let mut g = saved(1000000);
        g.game = 1;
        g
    };
    let boom = ReplayOptions {
        panic_at_decision: Some(2),
        ..opts()
    };
    let reports = replay_all(db(), &[doctored, saved(1000001)], &diffs(), &boom, 1);
    let f = reports[0].failure.as_ref().expect("the panic is a failure");
    assert_eq!((f.what, f.decision), (MismatchKind::Panic, 2));
    assert!(f.detail.contains("injected"), "{}", f.detail);
    assert_eq!(reports[0].decisions, 3, "progress before the panic is kept");
    assert_eq!(
        reports[1].failure.as_ref().map(|f| f.what),
        Some(MismatchKind::Panic),
        "same option for every game"
    );
    let calm = replay_all(db(), &[saved(1000001)], &diffs(), &opts(), 1);
    assert!(
        calm[0]
            .failure
            .as_ref()
            .is_none_or(|f| f.what != MismatchKind::Panic)
    );
}

// Decks -----------------------------------------------------------------------------------------

#[test]
fn a_deck_the_engine_refuses_is_a_failure_unless_development_allows_it() {
    let mut game = saved(1000000);
    game.decks = ["luffy_rg".to_owned(), "rocks".to_owned()];
    // luffy_rg is refused by the card data itself, whatever the engine supports.
    let deck = load_deck(&optcg_cards::repo_path("decks/luffy_rg.txt"), &db()).expect("deck loads");
    let missing = check_deck(&deck, &db()).expect_err("E1 does not cover this deck");

    let strict = replay(db(), &game, &diffs(), &ReplayOptions::default());
    let f = strict.failure.expect("refused");
    assert_eq!(f.what, MismatchKind::Unsupported);
    assert_eq!(strict.decisions, 0, "nothing was played");
    for card in missing.cards.keys().take(3) {
        assert!(f.detail.contains(card.as_str()), "{card} in {}", f.detail);
    }
    assert!(!strict.unsupported.is_empty());

    let lenient = replay(db(), &game, &diffs(), &opts());
    assert!(
        lenient
            .failure
            .as_ref()
            .is_none_or(|f| f.what != MismatchKind::Unsupported)
    );
    assert!(
        !lenient.unsupported.is_empty(),
        "development runs still say what is missing"
    );
}

#[test]
fn a_missing_deck_file_is_unsupported_not_a_panic() {
    let mut game = saved(1000000);
    game.decks = ["nope".to_owned(), "rocks".to_owned()];
    let f = replay(db(), &game, &diffs(), &ReplayOptions::default())
        .failure
        .expect("fails");
    assert_eq!(f.what, MismatchKind::Unsupported);
    assert!(f.detail.contains("nope"), "{}", f.detail);
}

// The end of a game -----------------------------------------------------------------------------

#[test]
fn a_recording_that_ends_in_a_win_the_engine_doesnt_reach_is_an_outcome_failure() {
    let g = buggy_scenario().build();
    let mut m0 = move_of(&g, 0, &[], 0);
    m0.chosen = m0
        .actions
        .iter()
        .position(|a| a["kind"] == "end_turn")
        .expect("end turn");
    let mut game = partial_game(Seat::P0, vec![m0]);
    game.winner = Some(Seat::P0);
    game.reason = "win".to_owned();
    let f = run(&game).failure.expect("the engine's game goes on");
    assert_eq!(f.what, MismatchKind::Outcome, "{f:?}");
}

#[test]
fn a_concession_ends_the_engine_game_the_same_way() {
    let g = buggy_scenario().build();
    let m0 = move_of(&g, 0, &[], 0);
    let mut game = partial_game(Seat::P0, vec![m0]);
    game.winner = Some(Seat::P1);
    game.reason = "concede".to_owned();
    // The first pick is an attach (index 0 or another action); only the outcome check matters here.
    game.moves[0].chosen = game.moves[0]
        .actions
        .iter()
        .position(|a| a["kind"] == "end_turn")
        .expect("end turn");
    let report = run(&game);
    assert!(report.failure.is_none(), "{:?}", report.failure);
}

/// Game 1000012: Zach puts Cross Guild's three cards at the bottom in his own order (D003), then
/// drags 2 DON!! onto Buggy, which the recording only names in the log. The order is read from the
/// next recorded table, after those moves are filled in.
#[test]
fn a_deck_bottom_order_is_read_after_the_moves_the_log_fills() {
    let report = run(&saved(1000012));
    let past = report.failure.as_ref().is_none_or(|f| f.decision > 10);
    assert!(past, "{:?}", report.failure);
    assert!(
        report.excused.get("D003").is_some_and(|&n| n >= 2),
        "{:?}",
        report.excused
    );
}

/// D013: Zach's Gravity Blade puts two of the other seat's Characters at the bottom, and the engine
/// asks their owner to order them. No recording holds that question, whichever seat owns them, so
/// the replay answers it with Finalize and every table after must match.
#[test]
fn the_owners_ordering_question_is_answered_for_either_seat() {
    for human in [Seat::P0, Seat::P1] {
        let card = plain_counter_card();
        let g0 = buggy_scenario()
            .don(Seat::P0, 10, 0, 0)
            .hand(Seat::P0, &["OP06-058"])
            .field(Seat::P1, &[card, card])
            .build();
        let tiger = uid(&g0, Seat::P0, ZoneKind::Hand, "OP06-058");
        let theirs = g0.zone(Seat::P1, ZoneKind::Characters);
        let (a, b) = (theirs[0].0, theirs[1].0);
        let activate = Action::Activate {
            card: tiger,
            choice: 0,
        };
        let mut g = g0.clone();
        let mut moves = Vec::new();
        for pick in [activate, Action::Pick(b), Action::Pick(a)] {
            let mut m = move_of(&g, moves.len() as u32, &[], 0);
            m.chosen = g
                .decision()
                .options
                .iter()
                .position(|o| *o == pick)
                .unwrap_or_else(|| panic!("{pick:?} in {:?}", g.decision().options));
            moves.push(m);
            g.apply(&pick).expect("legal");
        }
        assert_eq!(g.decision().actor, Seat::P1, "the owner orders them");
        g.apply(&Action::Button {
            kind: ButtonKind::FinalizeTopDeck,
            choice: -1,
        })
        .expect("keep");
        moves.push(move_of(&g, moves.len() as u32, &[], 0));
        let mut game = partial_game(Seat::P0, moves);
        game.human_seat = Some(human);
        let report = run(&game);
        assert!(report.failure.is_none(), "{human:?}: {:?}", report.failure);
        assert_eq!(
            report.excused.get("D013"),
            Some(&1),
            "{human:?}: {:?}",
            report.excused
        );
    }
}

/// D016: the sim asks Rocks about Kyo with 1 card in hand, and Rocks cancels. The engine never
/// asks; the replay skips the prompt and holds the engine to the table after it.
#[test]
fn a_replacement_prompt_the_engine_never_asks_is_skipped_by_d016() {
    let card = plain_counter_card();
    let g0 = buggy_scenario()
        .don(Seat::P0, 10, 0, 0)
        .hand(Seat::P0, &["OP09-051"])
        .hand(Seat::P1, &[card])
        .field(Seat::P1, &["OP17-045", card])
        .build();
    let buggy = uid(&g0, Seat::P0, ZoneKind::Hand, "OP09-051");
    let kyo = uid(&g0, Seat::P1, ZoneKind::Characters, "OP17-045");
    let target = g0
        .zone(Seat::P1, ZoneKind::Characters)
        .iter()
        .map(|&(u, _)| u)
        .find(|&u| u != kyo)
        .unwrap();
    let mut g = g0.clone();
    let mut moves = Vec::new();
    for pick in [Action::Deploy(buggy), Action::Pick(target)] {
        let mut m = move_of(&g, moves.len() as u32, &[], 0);
        m.chosen = g
            .decision()
            .options
            .iter()
            .position(|o| *o == pick)
            .unwrap_or_else(|| panic!("{pick:?}"));
        moves.push(m);
        g.apply(&pick).expect("legal");
    }
    assert_eq!(
        g.decision().actor,
        Seat::P0,
        "the engine doesn't ask about Kyo"
    );
    // The sim asks with the Character still on the field, waiting in its save queue, which the
    // bridge lists in the effect's targets.
    let mut prompt = move_of(&g, 2, &[], 0);
    prompt.state = moves[1].state.clone();
    prompt.actor = Seat::P1;
    prompt.state["actor"] = json!(1);
    prompt.state["effect"] = json!({"card": kyo, "step": 0, "targets": [target]});
    prompt.actions = vec![json!({"kind": "button", "button": "Cancel", "choice": -1})];
    prompt.chosen = 0;
    moves.push(prompt);
    moves.push(move_of(&g, 3, &[], 0));
    let mut game = partial_game(Seat::P0, moves);
    game.human_seat = Some(Seat::P0);
    let report = run(&game);
    assert!(report.failure.is_none(), "{:?}", report.failure);
    assert_eq!(report.excused.get("D016"), Some(&1), "{:?}", report.excused);
}
