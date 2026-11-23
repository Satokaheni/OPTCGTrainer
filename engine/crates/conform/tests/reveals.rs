mod common;

use std::collections::BTreeMap;
use std::io::Write;
use std::process::{Command, Stdio};

use common::*;
use optcg_conform::reveals::RevealTracker;

/// The real `RevealTracker` of `python/optcg_ai/reveals.py`, fed each game's log batches in turn:
/// after every batch, the cards each seat is known to hold in hand.
fn python_known(games: &[Vec<Vec<String>>]) -> Vec<Vec<[BTreeMap<String, i64>; 2]>> {
    let script = "import sys, json\n\
        from optcg_ai.reveals import RevealTracker\n\
        out = []\n\
        for game in json.load(sys.stdin):\n\
        \x20   t = RevealTracker()\n\
        \x20   seen = []\n\
        \x20   for batch in game:\n\
        \x20       t.feed(batch)\n\
        \x20       seen.append([dict(t.known_in_hand(0)), dict(t.known_in_hand(1))])\n\
        \x20   out.append(seen)\n\
        print(json.dumps(out))\n";
    let mut child = Command::new("uv")
        .args(["run", "--no-sync", "python", "-c", script])
        .current_dir(optcg_cards::repo_path("python"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("`uv` runs the project's python");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(serde_json::to_string(games).expect("json").as_bytes())
        .expect("python reads its input");
    let out = child.wait_with_output().expect("python finishes");
    assert!(out.status.success(), "reveals.py failed: {}", String::from_utf8_lossy(&out.stderr));
    serde_json::from_slice(&out.stdout).expect("python prints the known cards")
}

/// The port agrees with the Python after every batch of every saved game's log.
#[test]
fn port_matches_reveals_py_on_recorded_logs() {
    let games: Vec<Vec<Vec<String>>> = saved_games()
        .iter()
        .map(|g| g.moves.iter().map(|m| m.log.clone()).collect())
        .collect();
    let want = python_known(&games);
    let mut nonempty = 0;
    for (g, (batches, expected)) in saved_games().iter().zip(games.iter().zip(&want)) {
        let mut t = RevealTracker::default();
        for (i, (batch, e)) in batches.iter().zip(expected).enumerate() {
            t.feed(batch);
            let got = [t.known_in_hand(0), t.known_in_hand(1)];
            assert_eq!(&got, e, "game {} after batch {i}", g.game);
            nonempty += usize::from(got.iter().any(|m| !m.is_empty()));
        }
    }
    assert!(nonempty > 50, "the logs exercise the tracker: {nonempty}");
}

#[test]
fn counts_a_revealed_draw_either_order() {
    let draw = "RZ1|1|1|OP09-057|0|3|1|4|1|1|0|0|0|10";
    let reveal = "[You] X [<mark><link=\"OP09-056\">OP09-056</link></mark>]: <b>Reveal and Draw Cross Guild [<mark><link=\"OP09-057\">OP09-057</link></mark>]</b>";
    for lines in [[draw, reveal], [reveal, draw]] {
        let mut t = RevealTracker::default();
        t.feed(&lines.map(str::to_owned));
        assert_eq!(t.known_in_hand(0).get("OP09-057"), Some(&1), "{lines:?}");
        assert!(t.known_in_hand(1).is_empty());
    }
}

/// The engine's hand records carry who saw the card, so even a tracker that trusts the RZ1
/// visibility flags (as for a real two-player log) never claims a hand card the other seat hasn't
/// seen. The engine's own knowledge is the truth here.
#[test]
fn engine_logs_are_safe_to_read_with_trusted_visibility_flags() {
    use optcg_core::bot::{RandomBot, first_player};
    use optcg_core::{Seat, ZoneKind};
    use optcg_simfmt::{LogMemory, log_lines_tracked};

    let db = db();
    let deck = |f: &str| optcg_cards::load_deck(&optcg_cards::repo_path(f), &db).expect("the deck loads");
    let decks = [deck("decks/rocks.txt"), deck("decks/buggy_user.txt")];
    let mut claims = 0;
    for seed in 1..=20 {
        let mut g = optcg_core::Game::new(db.clone(), decks.clone(), first_player(seed), seed).expect("both decks pass");
        let mut bots = RandomBot::pair(seed);
        let (mut seq, mut memory) = (0, LogMemory::new(&g));
        let mut t = RevealTracker::new(true);
        for _ in 0..1500 {
            if g.outcome().is_some() {
                break;
            }
            let actor = g.decision().actor;
            let options = g.decision().options.clone();
            let pick = bots[actor.index()].choose(&g.view(actor), &options);
            let events = g.apply(&options[pick]).expect("an offered move");
            t.feed(&log_lines_tracked(&g, &events, &mut seq, &mut memory));
            for seat in Seat::BOTH {
                let mut seen: BTreeMap<String, i64> = BTreeMap::new();
                for (uid, card) in g.zone(seat, ZoneKind::Hand) {
                    if g.card(uid).known[seat.other().index()].identity {
                        *seen.entry(db.def(card).id.clone()).or_default() += 1;
                    }
                }
                for (card, n) in t.known_in_hand(seat.index()) {
                    claims += n;
                    let have = seen.get(&card).copied().unwrap_or(0);
                    assert!(n <= have, "game {seed}: the tracker claims {n} {card} in seat {seat:?}'s hand, the other seat saw {have}");
                }
            }
        }
    }
    assert!(claims > 0, "the tracker saw some hand cards");
}
