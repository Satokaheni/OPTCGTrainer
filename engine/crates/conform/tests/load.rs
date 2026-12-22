mod common;

use std::fs;
use std::io::Write;

use common::*;
use flate2::Compression;
use flate2::write::GzEncoder;
use optcg_conform::load::{load_games, parse_game, stamp_games};
use optcg_conform::run::expand_globs;
use optcg_core::Seat;
use optcg_simfmt::RecordVersion;
use serde_json::{Value, json};

fn gz(bytes: &[u8]) -> Vec<u8> {
    let mut e = GzEncoder::new(Vec::new(), Compression::default());
    e.write_all(bytes).expect("gzip");
    e.finish().expect("gzip finishes")
}

#[test]
fn dedupes_copied_saved_games() {
    let paths = saved_paths();
    assert_eq!(paths.len(), 36, "three runs hold copies");
    let loaded = load_games(&paths);
    assert!(loaded.unreadable.is_empty());
    assert_eq!(loaded.games.len(), 24);
    let ids: Vec<i64> = loaded.games.iter().map(|g| g.game).collect();
    assert!(ids.windows(2).all(|w| w[0] < w[1]), "sorted by game id: {ids:?}");
}

#[test]
fn reads_gz() {
    let dir = temp_dir("reads-gz");
    let original = repo_path_of("runs/rocks_v3/human_games/1000006.json");
    let copy = dir.join("1000006.json.gz");
    fs::write(&copy, gz(&fs::read(&original).expect("saved game"))).expect("write gz");
    let loaded = load_games(std::slice::from_ref(&copy));
    assert!(loaded.unreadable.is_empty(), "{:?}", loaded.unreadable);
    assert_eq!(loaded.games.len(), 1);
    assert_eq!(loaded.games[0].moves.len(), 154);
    assert_eq!(loaded.games[0].game, 1000006);
    // The same game as plain JSON and as gz is one game.
    let both = load_games(&[copy, original]);
    assert_eq!(both.games.len(), 1);
}

/// A run first looks at each file for its game and card set and lets the parsed game go; a file whose content lies
/// twice counts once (the first), an unreadable one is named apart, and the stamps are ordered by game.
#[test]
fn a_first_look_names_each_game_once_and_the_files_it_cannot_read() {
    let dir = temp_dir("stamps");
    let original = repo_path_of("runs/rocks_v3/human_games/1000006.json");
    let copy = dir.join("1000006.json.gz");
    fs::write(&copy, gz(&fs::read(&original).expect("saved game"))).expect("write gz");
    let broken = dir.join("broken.json");
    fs::write(&broken, "not a game").expect("a broken file");
    let (stamps, unreadable) = stamp_games(&[copy.clone(), original, broken.clone()]);
    assert_eq!(stamps.len(), 1, "the same game as gz and as plain JSON is one");
    assert_eq!((stamps[0].game, &stamps[0].path), (1000006, &copy));
    assert_eq!(unreadable.len(), 1);
    assert_eq!(unreadable[0].0, broken);
}

fn repo_path_of(rel: &str) -> std::path::PathBuf {
    optcg_cards::repo_path(rel)
}

/// The recorder's output: no human seat, `forced` and `last_noop` on every move, and its agents.
fn recorder_game() -> Value {
    let mv = |step: u32, actor: u32, chosen: u32, forced: bool, last_noop: bool| {
        json!({
            "by": "random", "step": step, "actor": actor,
            "state": {"phase": "PlayerTurn_Action", "actor": actor},
            "log": ["RZ1|CHK|1"], "actions": [{"kind": "end_turn"}, {"kind": "attach", "target": 1}],
            "chosen": chosen, "forced": forced, "last_noop": last_noop,
        })
    };
    json!({
        "game": 7, "human_seat": null, "first": 1, "decks": {"0": "rocks", "1": "buggy_user"},
        "winner": 1, "reason": "win", "source": "sim-1.45a-recorder",
        "agents": {"0": "random", "1": "random"},
        "moves": [mv(0, 1, 0, false, false), mv(1, 0, 1, true, false), mv(2, 0, 0, false, true)],
    })
}

#[test]
fn reads_recorder_output() {
    let dir = temp_dir("recorder");
    let path = dir.join("7.json.gz");
    fs::write(&path, gz(recorder_game().to_string().as_bytes())).expect("write");
    let loaded = load_games(&[path]);
    assert!(loaded.unreadable.is_empty(), "{:?}", loaded.unreadable);
    let g = &loaded.games[0];
    assert_eq!((g.game, g.first, g.human_seat, g.winner), (7, Seat::P1, None, Some(Seat::P1)));
    assert_eq!(g.decks, ["rocks".to_owned(), "buggy_user".to_owned()]);
    let flags: Vec<(bool, Option<bool>)> = g.moves.iter().map(|m| (m.forced, m.last_noop)).collect();
    assert_eq!(flags, [(false, Some(false)), (true, Some(false)), (false, Some(true))]);
    assert_eq!(g.moves[1].chosen, 1);
    assert_eq!(g.moves[1].actor, Seat::P0);
}

#[test]
fn saved_games_have_no_forced_or_last_noop() {
    let g = saved(1000006);
    assert!(g.moves.iter().all(|m| !m.forced && m.last_noop.is_none()));
    assert_eq!(g.human_seat, Some(Seat::P0));
}

#[test]
fn record_versions_follow_the_game_id() {
    for g in saved_games() {
        let want = match g.game {
            ..=1000005 => RecordVersion::V1,
            1000006..=1000011 => RecordVersion::V2,
            _ => RecordVersion::V3,
        };
        assert_eq!(g.version, want, "game {}", g.game);
    }
}

#[test]
fn unreadable_file_is_reported_not_skipped() {
    let dir = temp_dir("unreadable");
    let bad = dir.join("broken.json");
    fs::write(&bad, "{not json").expect("write");
    let missing = dir.join("nothing.json");
    let loaded = load_games(&[bad.clone(), missing.clone()]);
    assert!(loaded.games.is_empty());
    let paths: Vec<_> = loaded.unreadable.iter().map(|(p, _)| p.clone()).collect();
    assert_eq!(paths, [bad, missing]);
    assert!(parse_game("x", b"[]").is_err());
}

#[test]
fn globs_expand_stars_in_any_part_of_the_path() {
    let root = repo_path_of("runs");
    let pattern = format!("{}/*/human_games/*.json", root.display());
    let files = expand_globs(&[pattern]).expect("glob expands");
    assert_eq!(files.len(), 36);
    let one = expand_globs(&[format!("{}/rocks_v3/human_games/1000006.js?n", root.display())])
        .expect("glob expands");
    assert_eq!(one.len(), 1);
    assert!(expand_globs(&["/no/such/dir/*.json".to_owned()]).expect("no match is fine").is_empty());
}

#[test]
fn deck_texts_and_the_set_are_read_and_written_when_the_file_has_them() {
    let plain = parse_game("a", recorder_game().to_string().as_bytes()).expect("reads");
    assert_eq!((plain.deck_texts.clone(), plain.set.clone()), (None, None));
    assert!(plain.to_value().get("deck_texts").is_none() && plain.to_value().get("set").is_none());

    let mut v = recorder_game();
    v["deck_texts"] = json!({"0": "1xOP01-001\n50xOP01-016", "1": "1xOP02-001\n50xOP02-013"});
    v["set"] = json!("1.45b");
    let g = parse_game("a", v.to_string().as_bytes()).expect("reads");
    assert_eq!(g.deck_texts.as_ref().map(|t| t[1].as_str()), Some("1xOP02-001\n50xOP02-013"));
    assert_eq!(g.set.as_deref(), Some("1.45b"));
    let again = parse_game("a", g.to_value().to_string().as_bytes()).expect("round trip");
    assert_eq!((again.deck_texts, again.set), (g.deck_texts, g.set));

    for bad in [json!({"0": "x"}), json!("x"), json!({"0": 1, "1": 2})] {
        let mut v = recorder_game();
        v["deck_texts"] = bad;
        assert!(parse_game("a", v.to_string().as_bytes()).is_err());
    }
    let mut v = recorder_game();
    v["set"] = json!(7);
    assert!(parse_game("a", v.to_string().as_bytes()).is_err());
}
