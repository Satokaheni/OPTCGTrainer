//! The replay test run one decision at a time, as a live sim game is followed: each decision is
//! synced without its pick, the pick comes after, and nothing later is known.

mod common;

use std::sync::Arc;

use common::*;
use optcg_cards::{CardIdx, CardKind, NOT_TESTED};
use optcg_conform::load::{RecordedGame, load_games};
use optcg_conform::replay::{GameReport, ReplayOptions, lists_put_back_picks, replay};
use optcg_conform::{Follow, FollowError, FollowSetup, FollowStatus};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Action, Seat, ZoneKind};
use serde_json::{Value, json};

fn opts() -> ReplayOptions {
    ReplayOptions {
        search_nodes: 400,
        ..ReplayOptions::default()
    }
}

/// What the replay driver gives a follow for `rec`.
fn setup_of(rec: &RecordedGame) -> FollowSetup {
    let o = opts();
    let deck = |name: &String| {
        std::fs::read_to_string(o.decks_dir.join(format!("{name}.txt"))).expect("the deck list")
    };
    FollowSetup {
        decks: [deck(&rec.decks[0]), deck(&rec.decks[1])],
        first: rec.first,
        human_seat: rec.human_seat,
        put_back_picks: Seat::BOTH.map(|s| lists_put_back_picks(rec, s)),
        flagged: rec.moves.iter().any(|m| m.forced || m.last_noop.is_some()),
        version: rec.version,
        seed: o.seed,
        search_depth: o.search_depth,
        search_nodes: o.search_nodes,
        allow_unsupported: o.allow_unsupported,
        needs_tested_list: false,
    }
}

/// Each recorded decision as the recorder writes it but without its pick, and the pick.
fn decisions(rec: &RecordedGame) -> Vec<(Value, Value)> {
    let file = rec.to_value();
    file["moves"]
        .as_array()
        .expect("moves")
        .iter()
        .map(|m| {
            let pick = m["actions"][m["chosen"].as_u64().expect("chosen") as usize].clone();
            let mut decision = m.clone();
            decision.as_object_mut().expect("a move").remove("chosen");
            (decision, pick)
        })
        .collect()
}

fn start(rec: &RecordedGame) -> Follow {
    Follow::start(db(), Arc::new(diffs()), setup_of(rec), &decisions(rec)[0].0)
        .unwrap_or_else(|e| panic!("game {}: {e}", rec.game))
}

/// Follows `rec` as the replay does: each decision synced, then its pick applied, then the game's
/// end, stopping where the follow breaks. The statuses are those of decisions 1 on, then the end.
fn follow_by_hand(rec: &RecordedGame) -> (Follow, Vec<FollowStatus>) {
    let moves = decisions(rec);
    let mut follow = start(rec);
    let mut statuses = Vec::new();
    for (k, (decision, pick)) in moves.iter().enumerate() {
        if k > 0 {
            let status = follow.sync(decision);
            let ok = status.ok;
            statuses.push(status);
            if !ok {
                return (follow, statuses);
            }
        }
        if follow.apply(pick).is_err() {
            return (follow, statuses);
        }
    }
    statuses.push(follow.finish(rec.winner, &rec.reason));
    (follow, statuses)
}

/// Every field of the two reports but what a follow isn't told: the file, the game id, and how
/// many decisions the recording has past where the follow stopped.
fn assert_same_report(followed: &GameReport, replayed: &GameReport) {
    let a = serde_json::to_value(followed).expect("a report");
    let b = serde_json::to_value(replayed).expect("a report");
    let fields = b.as_object().expect("a report's fields");
    let keys = |v: &Value| v.as_object().expect("fields").keys().cloned().collect::<Vec<_>>();
    assert_eq!(keys(&a), keys(&b));
    for (field, want) in fields {
        if ["source", "game", "total_decisions"].contains(&field.as_str()) {
            continue;
        }
        assert_eq!(
            &a[field], want,
            "game {} ({}): {field}",
            replayed.game, replayed.source
        );
    }
}

fn recording(dir: &str, file: &str) -> RecordedGame {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(dir)
        .join(file);
    let loaded = load_games(&[path]);
    assert!(loaded.unreadable.is_empty(), "{:?}", loaded.unreadable);
    loaded.games.into_iter().next().expect("one game")
}

// ---------------------------------------------------------------------------------------------

#[test]
fn a_saved_game_followed_one_decision_at_a_time_matches_its_replay() {
    assert_eq!(saved_games().len(), 24);
    for rec in saved_games() {
        let (follow, _) = follow_by_hand(rec);
        assert_same_report(follow.report(), &replay(db(), rec, &diffs(), &opts()));
    }
}

/// Rocks's decisions in Zach's games, mid-effect ones included, are all decisions the engine waits
/// at, so a look-ahead can copy the game at each one.
#[test]
fn every_ai_decision_of_the_saved_games_is_one_the_engine_waits_at() {
    let mut checked = 0;
    for rec in saved_games() {
        let (_, statuses) = follow_by_hand(rec);
        for (k, m) in rec.moves.iter().enumerate().skip(1) {
            if Some(m.actor) != rec.human_seat {
                let status = &statuses[k - 1];
                let game = rec.game;
                assert!(status.ok && status.at_decision, "game {game} decision {k}: {status:?}");
                checked += 1;
            }
        }
    }
    assert!(checked > 1000, "{checked} decisions of the AI seat");
}

/// The saved games have none of the decisions only the sim asks (D016, D018, D020, D021) and no
/// battle D022 ends early. These recordings have each.
#[test]
fn recordings_with_decisions_only_the_sim_asks_follow_as_they_replay() {
    for (dir, file, entry) in [
        ("recordings-1.45b", "19.json.gz", "D016"),
        ("recordings-1.45b", "26.json.gz", "D018"),
        ("recordings-1.45b", "91.json.gz", "D020"),
        ("recordings", "0.json.gz", "D021"),
        ("recordings", "122.json.gz", "D022"),
    ] {
        let rec = recording(dir, file);
        let (follow, _) = follow_by_hand(&rec);
        let replayed = replay(db(), &rec, &diffs(), &opts());
        assert!(replayed.excused.contains_key(entry), "{file}: {:?}", replayed.excused);
        assert_same_report(follow.report(), &replayed);
    }
}

#[test]
fn the_follow_never_holds_a_decision_it_was_not_given() {
    for rec in [recording("recordings-1.45b", "19.json.gz"), saved(1000012)] {
        let moves = decisions(&rec);
        let mut follow = start(&rec);
        for (k, (decision, pick)) in moves.iter().enumerate() {
            if k > 0 {
                let status = follow.sync(decision);
                assert!(status.ok, "game {} decision {k}: {status:?}", rec.game);
            }
            let given = k + 1;
            assert_eq!(follow.recorded().moves.len(), given, "game {}", rec.game);
            let reached = follow.report().decisions as usize;
            assert!(reached <= given, "game {}: {reached} of {given}", rec.game);
            follow.apply(pick).expect("the pick is one of the decision's actions");
        }
    }
}

/// Game 1000006, Rocks's turn at sim turn 3: decision 33 is its first main-phase decision.
#[test]
fn a_forced_break_restarts_at_the_next_table_with_no_effect() {
    let rec = saved(1000006);
    let moves = decisions(&rec);
    let k = 33;
    let turn = |j: usize| {
        let s = &moves[j].0["state"];
        (s["turn"].clone(), s["turn_player"].clone())
    };
    assert_eq!(moves[k].0["state"]["phase"], "PlayerTurn_Action");
    assert_ne!(turn(k - 1), turn(k), "decision {k} begins a turn");

    let mut follow = start(&rec);
    follow.apply(&moves[0].1).expect("followed");
    for (decision, pick) in &moves[1..k] {
        assert!(follow.sync(decision).ok);
        follow.apply(pick).expect("followed");
    }
    let mut changed = moves[k].0.clone();
    let actor = changed["actor"].as_u64().expect("an actor") as usize;
    let card = &mut changed["state"]["players"][actor]["hand"][0]["id"];
    assert_ne!(*card, "OP17-040");
    *card = json!("OP17-040");
    let status = follow.sync(&changed);
    assert!(!status.ok, "{status:?}");
    let difference = status.difference.expect("a difference");
    assert!(difference.starts_with(&format!("decision {k}")), "{difference}");
    assert_eq!(follow.report().failure.as_ref().map(|f| f.decision), Some(k as u32));
    assert!(matches!(follow.apply(&moves[k].1), Err(FollowError::Broken)));

    let no_effect = |j: usize| {
        let s = &moves[j].0["state"];
        let none = |key: &str| s[key].as_array().is_none_or(Vec::is_empty);
        s["effect"].is_null() && none("shown") && none("action_choices")
    };
    let d = (k + 1..moves.len()).find(|&j| no_effect(j)).expect("a table with no effect");
    for (decision, pick) in &moves[k + 1..d] {
        assert!(!follow.sync(decision).ok);
        assert!(matches!(follow.apply(pick), Err(FollowError::Broken)));
    }
    follow.restart(&moves[d].0).expect("the table is imported");
    follow.apply(&moves[d].1).expect("followed again");
    let rest: Vec<usize> = (d + 1..moves.len()).take_while(|&j| turn(j) == turn(k)).collect();
    assert!(rest.len() >= 3, "decisions left in the turn: {rest:?}");
    for j in rest {
        let status = follow.sync(&moves[j].0);
        assert!(status.ok && status.at_decision, "decision {j}: {status:?}");
        follow.apply(&moves[j].1).expect("followed");
    }
}

/// `status` is that of the last decision `start`, `sync` or `restart` took: right after the start,
/// after a break and after the restart that follows it.
#[test]
fn status_is_that_of_the_last_decision_taken() {
    let rec = saved(1000006);
    let moves = decisions(&rec);
    let k = 33;
    let mut follow = start(&rec);
    let at_start = follow.status();
    assert!(at_start.ok && at_start.at_decision, "{at_start:?}");
    follow.apply(&moves[0].1).expect("followed");
    for (decision, pick) in &moves[1..k] {
        assert!(follow.sync(decision).ok);
        follow.apply(pick).expect("followed");
    }
    let mut changed = moves[k].0.clone();
    changed["state"]["players"][1]["hand"][0]["id"] = json!("OP17-040");
    changed["state"]["players"][0]["hand"][0]["id"] = json!("OP17-040");
    let synced = follow.sync(&changed);
    assert!(!synced.ok);
    let broken = follow.status();
    assert_eq!(broken, synced);
    assert!(broken.difference.is_some() && !broken.at_decision, "{broken:?}");

    let no_effect = |j: usize| {
        let s = &moves[j].0["state"];
        let none = |key: &str| s[key].as_array().is_none_or(Vec::is_empty);
        s["effect"].is_null() && none("shown") && none("action_choices")
    };
    let d = (k + 1..moves.len()).find(|&j| no_effect(j)).expect("a table with no effect");
    let mut bad = moves[d].0.clone();
    bad["actions"].as_array_mut().expect("actions").push(json!({"kind": "no_such_click"}));
    follow.restart(&bad).expect("the table is imported");
    let after_bad = follow.status();
    assert!(!after_bad.ok && after_bad.difference.is_some() && !after_bad.at_decision, "{after_bad:?}");

    follow.restart(&moves[d].0).expect("the table is imported");
    let after = follow.status();
    assert!(after.ok && after.at_decision && after.difference.is_none(), "{after:?}");
}

#[test]
fn restart_refuses_a_mid_effect_table() {
    let rec = saved(1000006);
    let moves = decisions(&rec);
    let mid = moves
        .iter()
        .map(|(d, _)| d)
        .find(|d| !d["state"]["effect"].is_null())
        .expect("a decision inside an effect");
    let mut follow = start(&rec);
    assert!(matches!(follow.restart(mid), Err(FollowError::TableRefused(_))));
    assert_eq!(follow.recorded().moves.len(), 1, "a refused restart changes nothing");
    follow.apply(&moves[0].1).expect("still followed");
    assert!(follow.sync(&moves[1].0).ok);
}

#[test]
fn a_refused_deck_names_its_cards() {
    let db = db();
    let unchecked = (0..db.len() as u16)
        .map(|i| db.def(CardIdx(i)))
        .find(|d| {
            d.kind == CardKind::Character
                && d.unsupported.is_empty()
                && !d.tested
                && !d.actions.is_empty()
        })
        .expect("a Character with an effect that isn't on the tested list")
        .id
        .clone();
    let rec = saved(1000000);
    let mut setup = FollowSetup { needs_tested_list: true, ..setup_of(&rec) };
    let rocks = rec.decks.iter().position(|d| d == "rocks").expect("Rocks's seat");
    let mut lines: Vec<String> = setup.decks[rocks].lines().map(str::to_owned).collect();
    let last = lines.pop().expect("a deck line");
    let (count, _) = last.split_once('x').expect("NxCARDID");
    lines.push(format!("{count}x{unchecked}"));
    setup.decks[rocks] = lines.join("\n");
    match Follow::start(db.clone(), Arc::new(diffs()), setup, &decisions(&rec)[0].0) {
        Err(FollowError::DeckRefused(cards)) => {
            assert_eq!(cards.keys().collect::<Vec<_>>(), [&unchecked]);
            assert!(cards[&unchecked].contains(NOT_TESTED), "{cards:?}");
            let message = FollowError::DeckRefused(cards).to_string();
            assert!(message.contains(&unchecked), "{message}");
        }
        Err(e) => panic!("refused for another reason: {e}"),
        Ok(_) => panic!("the deck was accepted"),
    }
}

#[test]
fn a_follow_can_move_to_another_thread() {
    fn sends<T: Send + 'static>() {}
    sends::<Follow>();
}

// Synthetic recordings, made from the engine itself ---------------------------------------------

fn plain_card() -> String {
    let db = db();
    (0..db.len() as u16)
        .map(|i| db.def(CardIdx(i)))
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

fn chosen(m: &mut optcg_conform::load::RecordedMove, is: impl Fn(&Value) -> bool) {
    m.chosen = m.actions.iter().position(is).expect("the pick is listed");
}

/// Zach attacks, then cancels at the target (D007). The follow takes the attack, so the engine asks
/// the target with the sim. When the table after shows the attack undone, both picks are undone.
#[test]
fn an_attack_cancelled_at_its_target_is_undone() {
    let card = plain_card();
    let g0 = Scenario::new(db(), ["OP09-042", "OP17-039"])
        .don(Seat::P0, 3, 0, 7)
        .deck(Seat::P0, &[card.as_str(); 3])
        .deck(Seat::P1, &[card.as_str(); 3])
        .build();
    let leader = uid(&g0, Seat::P0, ZoneKind::Leader, "OP09-042");
    let mut m0 = move_of(&g0, 0, &[], 0);
    chosen(&mut m0, |a| a["kind"] == "attack" && a["card"] == leader);
    let mut g1 = g0.clone();
    g1.apply(&Action::Attack(leader)).expect("attack");
    let cancel = json!({"kind": "button", "button": "Cancel", "choice": -1});
    let mut m1 = move_of(&g1, 1, std::slice::from_ref(&cancel), 0);
    chosen(&mut m1, |a| *a == cancel);
    let mut m2 = move_of(&g0, 2, &[], 0);
    chosen(&mut m2, |a| a["kind"] == "end_turn");
    let mut rec = partial_game(Seat::P0, vec![m0, m1, m2]);
    rec.human_seat = Some(Seat::P0);

    let (follow, statuses) = follow_by_hand(&rec);
    let at_target = &statuses[0];
    assert!(at_target.ok && at_target.at_decision, "{at_target:?}");
    assert!(at_target.excused.contains(&"D007"), "the Cancel only the sim lists: {at_target:?}");
    let after = &statuses[1];
    assert!(after.ok && after.at_decision, "{after:?}");
    assert!(after.excused.contains(&"D007"), "the attack and its Cancel, undone: {after:?}");
    let report = follow.report();
    assert!(report.failure.is_none(), "{:?}", report.failure);
    assert_eq!((report.matched, report.excused.get("D007")), (2, Some(&1)));
    assert_same_report(report, &replay(db(), &rec, &diffs(), &opts()));
}

/// The answer of "the same game on the sim's own cards" is kept for the decision it was asked at. A D007 undo goes
/// back to before two picks, and the decisions it asks again are other questions: the kept answer goes with it.
#[test]
fn an_undo_forgets_the_kept_sim_line() {
    let card = plain_card();
    let g0 = Scenario::new(db(), ["OP09-042", "OP17-039"])
        .don(Seat::P0, 3, 0, 7)
        .deck(Seat::P0, &[card.as_str(); 3])
        .deck(Seat::P1, &[card.as_str(); 3])
        .build();
    let leader = uid(&g0, Seat::P0, ZoneKind::Leader, "OP09-042");
    let mut m0 = move_of(&g0, 0, &[], 0);
    chosen(&mut m0, |a| a["kind"] == "attack" && a["card"] == leader);
    let mut g1 = g0.clone();
    g1.apply(&Action::Attack(leader)).expect("attack");
    let cancel = json!({"kind": "button", "button": "Cancel", "choice": -1});
    let mut m1 = move_of(&g1, 1, std::slice::from_ref(&cancel), 0);
    chosen(&mut m1, |a| *a == cancel);
    let mut m2 = move_of(&g0, 2, &[], 0);
    chosen(&mut m2, |a| a["kind"] == "end_turn");
    let mut rec = partial_game(Seat::P0, vec![m0, m1, m2]);
    rec.human_seat = Some(Seat::P0);

    let moves = decisions(&rec);
    let mut follow = start(&rec);
    for (k, (decision, pick)) in moves.iter().enumerate() {
        if k > 0 {
            assert!(follow.sync(decision).ok);
        }
        if k == 2 {
            assert_eq!(follow.remembered_sim_line(), None, "the undo settled at the decision after next");
        }
        follow.apply(pick).expect("the pick");
        if k == 1 {
            follow.remember_sim_line(1, true);
        }
    }
}

/// D016: the sim asks Rocks about Kyo with 1 card in hand, and Rocks cancels. The engine never
/// asks. The follow can't tell until the prompt is over, so the engine isn't at it meanwhile.
#[test]
fn a_prompt_only_the_sim_asks_is_held_until_it_ends() {
    let card = plain_card();
    let g0 = Scenario::new(db(), ["OP09-042", "OP17-039"])
        .don(Seat::P0, 10, 0, 0)
        .deck(Seat::P0, &[card.as_str(); 3])
        .deck(Seat::P1, &[card.as_str(); 3])
        .hand(Seat::P0, &["OP09-051"])
        .hand(Seat::P1, &[card.as_str()])
        .field(Seat::P1, &["OP17-045", card.as_str()])
        .build();
    let buggy = uid(&g0, Seat::P0, ZoneKind::Hand, "OP09-051");
    let kyo = uid(&g0, Seat::P1, ZoneKind::Characters, "OP17-045");
    let target = g0
        .zone(Seat::P1, ZoneKind::Characters)
        .iter()
        .map(|&(u, _)| u)
        .find(|&u| u != kyo)
        .expect("another Character");
    let mut g = g0.clone();
    let mut moves = Vec::new();
    for pick in [Action::Deploy(buggy), Action::Pick(target)] {
        let mut m = move_of(&g, moves.len() as u32, &[], 0);
        m.chosen = g.decision().options.iter().position(|o| *o == pick).expect("legal");
        moves.push(m);
        g.apply(&pick).expect("legal");
    }
    let mut prompt = move_of(&g, 2, &[], 0);
    prompt.state = moves[1].state.clone();
    prompt.actor = Seat::P1;
    prompt.state["actor"] = json!(1);
    prompt.state["effect"] = json!({"card": kyo, "step": 0, "targets": [target]});
    prompt.actions = vec![json!({"kind": "button", "button": "Cancel", "choice": -1})];
    prompt.chosen = 0;
    moves.push(prompt);
    moves.push(move_of(&g, 3, &[], 0));
    let mut rec = partial_game(Seat::P0, moves);
    rec.human_seat = Some(Seat::P0);

    let (follow, statuses) = follow_by_hand(&rec);
    let at_prompt = &statuses[1];
    assert!(at_prompt.ok && !at_prompt.at_decision, "{at_prompt:?}");
    assert!(at_prompt.excused.is_empty(), "{at_prompt:?}");
    let after = &statuses[2];
    assert!(after.ok && after.at_decision, "{after:?}");
    assert!(after.excused.contains(&"D016"), "{after:?}");
    assert_same_report(follow.report(), &replay(db(), &rec, &diffs(), &opts()));
}

/// Run 3 game 129, decision 11: the first damage of a [Double Attack] asks its [Trigger] in the state
/// `Life_DoubleTriggering`. A follow that compares the recorded name with the engine's must be at that
/// decision, or a look-ahead that reads `at_decision` sits it out.
#[test]
fn the_follow_is_at_the_first_trigger_question_of_a_double_attack() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rec6-double-129.json.gz");
    let loaded = load_games(&[path]);
    assert!(loaded.unreadable.is_empty(), "{:?}", loaded.unreadable);
    let rec = loaded.games.into_iter().next().expect("one game");
    let moves = decisions(&rec);
    let mut setup = FollowSetup {
        decks: Default::default(),
        first: rec.first,
        human_seat: rec.human_seat,
        put_back_picks: Seat::BOTH.map(|s| lists_put_back_picks(&rec, s)),
        flagged: rec.moves.iter().any(|m| m.forced || m.last_noop.is_some()),
        version: rec.version,
        seed: 1,
        search_depth: 6,
        search_nodes: 400,
        allow_unsupported: true,
        needs_tested_list: false,
    };
    let texts = rec.deck_texts.clone().expect("the fixture has its deck lists");
    setup.decks = texts;
    let mut follow = Follow::start(optcg_cards::testing::set_db("1.46b"), Arc::new(diffs()), setup, &moves[0].0)
        .expect("the follow starts");
    for (k, (decision, pick)) in moves.iter().enumerate().take(12) {
        if k > 0 {
            let status = follow.sync(decision);
            assert!(status.ok, "decision {k}: {status:?}");
            if k == 11 {
                assert_eq!(rec.moves[k].state["phase"], "Life_DoubleTriggering");
                assert!(status.at_decision, "decision {k}: {status:?}");
            }
        }
        follow.apply(pick).expect("the pick");
    }
}
