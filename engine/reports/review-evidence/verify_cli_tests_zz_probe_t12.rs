use std::fmt::Write;
use std::fs;

use optcg_cards::repo_path;
use optcg_cards::testing::real_db;
use optcg_core::bot::{RandomBot, first_player};
use optcg_core::save::SavedGame;
use optcg_core::{Game, Seat, ZoneKind};
use optcg_simfmt::export_state;

fn snapshot(g: &Game) -> String {
    let mut out = String::new();
    for seat in Seat::BOTH {
        for z in ZoneKind::ALL {
            for (uid, card) in g.zone(seat, z) {
                writeln!(out, "{seat:?} {z:?} {uid} {card:?} {:?}", g.card(uid)).unwrap();
            }
        }
        writeln!(out, "{seat:?} don {:?} view {:?}", g.don(seat), g.view(seat)).unwrap();
    }
    writeln!(out, "turn {} {:?} {:?} {:?} {:?} rng {:?}", g.turn(), g.turn_player(), g.phase(), g.outcome(), g.decision(), g.rng()).unwrap();
    writeln!(out, "export {}", export_state(g)).unwrap();
    out
}

#[test]
fn replay_matches_after_every_step_200_games() {
    let db = real_db();
    let deck = |f: &str| fs::read_to_string(repo_path(f)).unwrap();
    let pairs = [("rocks", "buggy_user"), ("buggy_user", "rocks"), ("rocks", "rocks"), ("buggy_user", "buggy_user")];
    let mut total_steps = 0usize;
    let mut finished = 0;
    for n in 0..200u64 {
        let (a, b) = pairs[(n % 4) as usize];
        let seed = 77_000 + n * 13;
        let first = first_player(seed);
        let decks = [deck(&format!("decks/{a}.txt")), deck(&format!("decks/{b}.txt"))];
        let mut saved = SavedGame::new(&db, decks, first, seed);
        let mut live = saved.replay(db.clone()).unwrap();
        let mut bots = RandomBot::pair(seed);
        let mut snaps = vec![snapshot(&live)];
        while live.outcome().is_none() && saved.choices.len() < 1500 {
            let actor = live.decision().actor;
            let view = live.view(actor);
            let options = live.decision().options.clone();
            let pick = bots[actor.index()].choose(&view, &options);
            live.apply(&options[pick]).unwrap();
            saved.choices.push(pick as u32);
            snaps.push(snapshot(&live));
        }
        finished += live.outcome().is_some() as usize;
        total_steps += saved.choices.len();
        let json = serde_json::to_string(&saved).unwrap();
        let loaded: SavedGame = serde_json::from_str(&json).unwrap();
        assert_eq!(loaded, saved);
        for k in 0..=loaded.choices.len() {
            let part = SavedGame { choices: loaded.choices[..k].to_vec(), ..loaded.clone() };
            let again = part.replay(db.clone()).unwrap();
            assert_eq!(snaps[k], snapshot(&again), "game {n} seed {seed} step {k}");
        }
    }
    eprintln!("PROBE_T12 games 200 finished {finished} total_steps {total_steps}");
}
