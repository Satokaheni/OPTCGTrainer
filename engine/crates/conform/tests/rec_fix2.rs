//! The 900 games recorded on 2026-12-21 whose replay stopped at a difference nothing explained.

use optcg_cards::testing::set_db;

/// D042's matcher reads the data: of the redirect steps of 1.46b exactly EB01-038's, OP14-060's and
/// OP16-080's can be left (`NoCancel`, not `Required`, no `FullTargetsRequired`); ST36-005's two are
/// `Required` with full targets, and ST37-012's picks itself with a way out.
#[test]
fn only_three_redirects_can_be_left_with_nothing_chosen() {
    let db = set_db("1.46b");
    let mut leavable = Vec::new();
    for i in 0..db.len() as u16 {
        let def = db.def(optcg_cards::CardIdx(i));
        for a in &def.actions {
            for (si, s) in a.steps.iter().enumerate() {
                if s.effect.become_defender_character
                    && s.details.no_cancel
                    && !s.details.required
                    && !s.details.full_targets_required.contains(&0)
                {
                    leavable.push(format!("{} {si}", def.id));
                }
            }
        }
    }
    leavable.sort();
    assert_eq!(leavable, ["EB01-038 3", "OP14-060 1", "OP16-080 1"]);
}

use std::path::Path;

use optcg_conform::load::{RecordedGame, load_games};
use optcg_conform::replay::{GameReport, ReplayOptions, replay};

mod common;
use common::*;

fn fixture(name: &str) -> RecordedGame {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name);
    let loaded = load_games(&[path]);
    assert!(loaded.unreadable.is_empty(), "{:?}", loaded.unreadable);
    loaded.games.into_iter().next().expect("one game")
}

fn run(game: &RecordedGame) -> GameReport {
    let opts = ReplayOptions { allow_unsupported: true, search_nodes: 400, ..ReplayOptions::default() };
    replay(set_db("1.46b"), game, &diffs(), &opts)
}

/// The replay has no failure and ends where `left` says, or nowhere.
fn replays(name: &str, left: Option<(u32, &str)>) -> GameReport {
    let game = fixture(name);
    let r = run(&game);
    assert!(r.failure.is_none(), "{name}: {:?}", r.failure.map(|f| (f.decision, f.cause, f.detail)));
    assert_eq!(r.left_rules, left.map(|(d, id)| (d, id.to_owned())), "{name}");
    if left.is_none() {
        assert_eq!(r.matched as usize, game.moves.len(), "{name}: every decision matches");
    }
    r
}

/// Games 1 (decision 7) and 43 (decision 55) of run 1: the redirect's choice lists Select with
/// nothing chosen, and the player presses it (D042).
#[test]
fn the_select_button_of_a_redirect_is_excused_and_pressing_it_ends_the_replay() {
    let r = replays("rec2-select-1.json.gz", Some((7, "D042")));
    assert!(r.excused.get("D042").copied().unwrap_or(0) >= 1, "{:?}", r.excused);
    replays("rec2-select-before-43.json.gz", Some((55, "D042")));
}

/// Games 0 and 3 of run 1, decision 1: ST10-003 Kid and OP13-004 Sabo are the first player's
/// Leader, and their power counts the Life the sim has placed already (D004).
#[test]
fn a_leader_that_reads_its_own_life_is_the_same_before_the_life_is_placed() {
    replays("rec2-kid-0.json.gz", None);
    replays("rec2-sabo-3.json.gz", None);
}

/// Game 65 of run 1, decision 117: the same Sabo at the [Trigger] question, one Life fewer (D008).
#[test]
fn a_leader_that_reads_its_own_life_is_the_same_at_the_trigger_question() {
    let r = replays("rec2-trigger-sabo-65.json.gz", None);
    assert!(r.excused.get("D008").copied().unwrap_or(0) >= 1, "{:?}", r.excused);
}

/// Games 133 (decision 101) and 235 (decision 45): Gum Gum Giant's +4000 step is left with Select
/// and nothing chosen, the sim ends the effect and the engine draws 2 (D047).
#[test]
fn a_select_with_nothing_chosen_that_ends_the_sims_effect_ends_the_replay() {
    replays("rec2-giant-133.json.gz", Some((101, "D047")));
    replays("rec2-giant-235.json.gz", Some((45, "D047")));
}

/// Game 251 of run 1, decision 51: Mr. 9 K.O.'s the attacker's OP17-012, and the sim shows the
/// Block Step's window for one frame before it asks her [On K.O.] (D048).
#[test]
fn an_on_ko_effect_the_sim_starts_in_the_block_steps_window_ends_the_replay() {
    replays("rec2-window-251.json.gz", Some((51, "D048")));
}

/// Game 22 of run 2, decision 99: the DON!! that Edward Newgate gives himself from the rested ones
/// is one record, so the tracker's window still reaches the draw of the card Ace & Newgate reveals.
#[test]
fn a_reveal_after_a_rested_don_is_given_is_known_as_the_sim_knows_it() {
    replays("rec2-newgate-22.json.gz", None);
}

/// Game 169 of run 2, decision 59: the same window after Doflamingo's redirect, for EB04-035's
/// effect that the attacker's own DON!! return set off (D048).
#[test]
fn an_effect_of_the_attackers_that_was_waiting_in_the_block_steps_window_ends_the_replay() {
    replays("rec2-window-169.json.gz", Some((59, "D048")));
}
