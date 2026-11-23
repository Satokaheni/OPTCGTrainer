//! Final-review probe: at every decision of random games, world A is the game and world B is a
//! seat copy for each seat, so B differs from A only in the cards that seat can't know. Writes, per
//! decision, everything the bridge would hand the Python side (the full table, the new log lines,
//! the actor's options) for A and B, plus the engine's own record of which hand cards each seat
//! knows, for `probe_hidden.py`.

use std::fs;
use std::io::Write;

use optcg_cards::testing::{real_db, repo_path};
use optcg_core::bot::{RandomBot, first_player};
use optcg_core::save::parse_deck;
use optcg_core::{Game, Seat, ZoneKind};
use optcg_simfmt::{LogMemory, export_state, log_lines_tracked, to_sim_action};
use serde_json::json;

#[test]
#[ignore]
fn dump_worlds_for_the_python_view() {
    let db = real_db();
    let read = |f: &str| parse_deck(&fs::read_to_string(repo_path(f)).unwrap(), &db).unwrap();
    let decks = [read("decks/rocks.txt"), read("decks/buggy_user.txt")];
    let out = std::env::var("PROBE_OUT").expect("PROBE_OUT");
    let games: u64 = std::env::var("PROBE_GAMES").map_or(20, |s| s.parse().unwrap());
    let mut f = std::io::BufWriter::new(fs::File::create(&out).unwrap());
    let mut view_diffs = 0;
    for seed in 1..=games {
        let mut g = Game::new(db.clone(), decks.clone(), first_player(seed), seed).unwrap();
        let mut bots = RandomBot::pair(seed);
        let (mut seq, mut memory) = (0u32, LogMemory::new(&g));
        let mut lines: Vec<String> = Vec::new();
        for step in 0..1500u64 {
            if g.outcome().is_some() {
                break;
            }
            let actor = g.decision().actor;
            let known: Vec<Vec<String>> = Seat::BOTH
                .iter()
                .map(|&s| {
                    g.zone(s, ZoneKind::Hand)
                        .into_iter()
                        .filter(|&(u, _)| g.card(u).known[s.other().index()].identity)
                        .map(|(_, c)| db.def(c).id.clone())
                        .collect()
                })
                .collect();
            let mut worlds = Vec::new();
            for seat in Seat::BOTH {
                let b = g.seat_copy(seat, seed * 1_000_003 + step * 7 + seat.index() as u64);
                if g.view(seat) != b.view(seat) {
                    view_diffs += 1;
                }
                let opts = |w: &Game| -> Vec<serde_json::Value> {
                    if w.decision().actor == seat {
                        w.decision().options.iter().map(|a| to_sim_action(w, a)).collect()
                    } else {
                        Vec::new()
                    }
                };
                worlds.push(json!({"seat": seat.index(), "b": export_state(&b), "opts_a": opts(&g), "opts_b": opts(&b)}));
            }
            let rec = json!({
                "game": seed, "step": step, "actor": actor.index(), "lines": lines,
                "a": export_state(&g), "known": known, "worlds": worlds,
            });
            writeln!(f, "{rec}").unwrap();
            let view = g.view(actor);
            let options = g.decision().options.clone();
            let pick = bots[actor.index()].choose(&view, &options);
            let events = g.apply(&options[pick]).unwrap();
            lines = log_lines_tracked(&g, &events, &mut seq, &mut memory);
        }
    }
    println!("rust SeatView differences between a game and its seat copies: {view_diffs}");
}
