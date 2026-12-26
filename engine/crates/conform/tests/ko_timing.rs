//! D083: the engine K.O.s an effect's Characters when their step is done (CR 10-2-1-2, 2-8-3); the sim holds them on the
//! field, with their DON!!, until the effect ends. Recorded games of 1.46b where that shows, and doctored near misses.

use optcg_cards::testing::set_db;

use std::path::Path;

use optcg_conform::load::{RecordedGame, load_games};
use optcg_conform::replay::{GameReport, ReplayOptions, replay};
use serde_json::{Value, json};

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

/// The replay has no failure, reaches every decision or stops where an entry says the game left the rules (after the
/// decisions this file is about), and D083 is used.
fn replays_with_d083(name: &str) -> GameReport {
    let game = fixture(name);
    let r = run(&game);
    assert!(r.failure.is_none(), "{name}: {:?}", r.failure.map(|f| (f.decision, f.cause, f.detail)));
    if r.left_rules.is_none() {
        assert_eq!(r.decisions as usize, game.moves.len(), "{name}: every decision is reached");
    }
    assert!(r.excused.get("D083").copied().unwrap_or(0) > 0, "{name}: {:?}", r.excused);
    r
}

fn fails_at(game: &RecordedGame, at: usize, what: &str) {
    let f = run(game).failure.unwrap_or_else(|| panic!("{what}: no failure"));
    assert_eq!(f.decision as usize, at, "{what}: {} {}", f.cause, f.detail);
}

fn cards_mut<'a>(state: &'a mut Value, seat: usize, zone: &str) -> &'a mut Vec<Value> {
    state["players"][seat][zone].as_array_mut().expect("a zone")
}

/// Run 1b game 12 at 183 and 184: OP08-119 Kaido and Linlin's "K.O. all other Characters" at its Life questions. The sim
/// still has seat 0's OP11-075 (100) and seat 1's OP17-059 (-280) and OP13-013 (-320) on the field, each of seat 1's with
/// one DON!! given; the engine has them in the trash with those DON!! back, rested. At 185, after the effect, the sim's
/// seat 1 trash has the Life card Kaido trashed (-270) before them: the engine takes that order once.
#[test]
fn kaido_and_linlins_k_o_d_characters_on_the_sims_field_with_their_don() {
    replays_with_d083("ko-kaido-1b-12.json.gz");
}

#[test]
fn kaido_near_misses_fail_where_they_are() {
    let doctored = |edit: &dyn Fn(&mut RecordedGame)| {
        let mut g = fixture("ko-kaido-1b-12.json.gz");
        edit(&mut g);
        g
    };
    let g = doctored(&|g| {
        let k = cards_mut(&mut g.moves[183].state, 1, "characters").iter_mut().find(|c| c["uid"] == json!(-280)).unwrap();
        k["don"] = json!(0);
        for d in g.moves[183].state["don_cards"][1].as_array_mut().unwrap() {
            if d["on"] == json!(-280) {
                d["on"] = Value::Null;
                d["rested"] = json!(true);
            }
        }
        g.moves[183].state["players"][1]["don_rested"] = json!(1);
    });
    fails_at(&g, 183, "the DON!! the recording gives the K.O.'d card are not the ones the engine took back");
    let g = doctored(&|g| {
        let k = cards_mut(&mut g.moves[183].state, 0, "characters").iter_mut().find(|c| c["uid"] == json!(290)).unwrap();
        k["power"] = json!(13000);
    });
    fails_at(&g, 183, "another card differs: Kaido's power");
    let g = doctored(&|g| {
        let trash = cards_mut(&mut g.moves[183].state, 0, "trash");
        let at = trash.iter().position(|c| c["uid"] == json!(480)).unwrap();
        let old = trash.remove(at);
        cards_mut(&mut g.moves[183].state, 0, "characters").push(old);
    });
    fails_at(&g, 183, "a card the effect didn't K.O. (480, trashed long before) is on the recorded field");
    let g = doctored(&|g| {
        for m in &mut g.moves[185..] {
            cards_mut(&mut m.state, 1, "trash").swap(0, 1);
        }
    });
    fails_at(&g, 185, "two cards the effect didn't K.O. swapped in the trash after it");
}

/// Old game 1003 at 39: ST38-017 "K.O. up to 1 of your opponent's Characters with a cost of 5 or less. Then, K.O. up to 1
/// of your Characters with a type including "Baroque Works"" at its step 2: the sim still shows the opponent's OP07-054
/// (-480) on the field.
#[test]
fn st38_017s_first_k_o_on_the_sims_field_at_its_second() {
    replays_with_d083("ko-poison-1003.json.gz");
}

/// Old game 3445 at 129: OP07-017 Dragon Breath used as a [Trigger]: the sim shows the K.O.'d OP17-084 (-310) on the field
/// while it asks for the Stage, and the [Trigger] card in the trash (D010). Both entries hold at once.
#[test]
fn a_triggers_k_o_d_character_on_the_sims_field_beside_d010() {
    let r = replays_with_d083("ko-dragon-trigger-3445.json.gz");
    assert!(r.excused.get("D010").copied().unwrap_or(0) > 0, "{:?}", r.excused);
}

/// Run 2 game 159 at 31: EB05-049 Special Hollow's "You may K.O. 1 of your {Thriller Bark Pirates} type Characters: Give up
/// to 1 of your opponent's Characters −3 cost" or "+4000 power": the sim lists the K.O.'d OP06-090 (130) among the cards
/// of step 2; the player picks another card. The listing is D083's: D068's look at the same game on the sim's own cards
/// would find it only through D083's own excuse there.
#[test]
fn a_later_step_that_lists_the_k_o_d_character_is_excused() {
    let r = replays_with_d083("ko-hollow-2-159.json.gz");
    // The one D068 use of the whole game is the [Counter] of EB05-048 Hedgehog Stinger at 34 ("Your Leader gains": the
    // sim also offers "Done choosing", rec-fix 8), not the listing of the K.O.'d card at 31: the game cut before 34 uses none.
    assert_eq!(r.excused.get("D068").copied(), Some(1), "{:?}", r.excused);
    let mut early = fixture("ko-hollow-2-159.json.gz");
    early.moves.truncate(34);
    (early.winner, early.reason) = (None, String::new());
    let r = run(&early);
    assert!(r.failure.is_none(), "{:?}", r.failure.map(|f| (f.decision, f.cause, f.detail)));
    assert!(r.excused.get("D083").copied().unwrap_or(0) > 0, "{:?}", r.excused);
    assert_eq!(r.excused.get("D068"), None, "{:?}", r.excused);
}

/// Run 6 (out2) game 72 at 66: the same Special Hollow, and the player picks the K.O.'d OP06-083 Oars (-120) itself,
/// which the recording's own step 1 took. In the rules it is in the trash and can't be chosen: the game left the rules
/// there (D084).
#[test]
fn a_recorded_pick_of_the_character_the_same_effect_k_o_d_leaves_the_rules() {
    let r = run(&fixture("ko-hollow-pick-6o2-72.json.gz"));
    assert!(r.failure.is_none(), "{:?}", r.failure.map(|f| (f.decision, f.cause, f.detail)));
    assert_eq!(r.left_rules, Some((66, "D084".to_owned())));
}
