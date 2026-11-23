use std::collections::BTreeMap;
use std::fs;

use optcg_cards::repo_path;
use optcg_cards::testing::real_db;
use optcg_conform::reveals::RevealTracker;
use optcg_core::bot::{RandomBot, first_player};
use optcg_core::{Game, Seat};
use optcg_simfmt::{LogMemory, log, log_old};

type Known = [BTreeMap<String, i64>; 2];
fn known(t: &RevealTracker) -> Known {
    [t.known_in_hand(0), t.known_in_hand(1)]
}

#[test]
fn default_tracker_unchanged_by_new_flags() {
    let db = real_db();
    let deck = |f: &str| fs::read_to_string(repo_path(f)).unwrap();
    let pairs = [("rocks", "buggy_user"), ("buggy_user", "rocks"), ("rocks", "rocks"), ("buggy_user", "buggy_user")];
    let (mut steps, mut diff_lines, mut lines_total, mut revealed_lines) = (0u64, 0u64, 0u64, 0u64);
    let (mut trust_new_over, mut trust_old_over, mut trust_new_ne_default) = (0u64, 0u64, 0u64);
    for n in 0..150u64 {
        let (a, b) = pairs[(n % 4) as usize];
        let seed = 5_000 + n * 7;
        let texts = [deck(&format!("decks/{a}.txt")), deck(&format!("decks/{b}.txt"))];
        let parse = |t: &str| optcg_cards::parse_deck(t, &db).unwrap();
        let mut g = Game::new(db.clone(), [parse(&texts[0]), parse(&texts[1])], first_player(seed), seed).unwrap();
        let mut bots = RandomBot::pair(seed);
        let (mut seq_n, mut seq_o) = (0u32, 0u32);
        let (mut mem_n, mut mem_o) = (LogMemory::new(&g), log_old::LogMemory::new(&g));
        let mut trk = [RevealTracker::new(false), RevealTracker::new(false)];
        let mut trust = [RevealTracker::new(true), RevealTracker::new(true)];
        while g.outcome().is_none() {
            let actor = g.decision().actor;
            let view = g.view(actor);
            let options = g.decision().options.clone();
            let pick = bots[actor.index()].choose(&view, &options);
            let events = g.apply(&options[pick]).unwrap();
            let ln = log::log_lines_tracked(&g, &events, &mut seq_n, &mut mem_n);
            let lo = log_old::log_lines_tracked(&g, &events, &mut seq_o, &mut mem_o);
            lines_total += ln.len() as u64;
            revealed_lines += ln.iter().filter(|l| l.to_lowercase().contains("reveal")).count() as u64;
            assert_eq!(ln.len(), lo.len(), "game {n}: line counts");
            for (x, y) in ln.iter().zip(&lo) {
                if x != y {
                    diff_lines += 1;
                    let (fx, fy): (Vec<&str>, Vec<&str>) = (x.split('|').collect(), y.split('|').collect());
                    assert!(x.starts_with("RZ1|") && fx.len() == fy.len(), "non-record line differs: {x:?} vs {y:?}");
                    for (i, (p, q)) in fx.iter().zip(&fy).enumerate() {
                        if p != q {
                            assert!(i == 8 || i == 9, "field {i} differs: {x:?} vs {y:?}");
                        }
                    }
                }
            }
            trk[0].feed(&ln);
            trk[1].feed(&lo);
            assert_eq!(known(&trk[0]), known(&trk[1]), "game {n} step {steps}: default tracker differs");
            trust[0].feed(&ln);
            trust[1].feed(&lo);
            for (k, t) in trust.iter().enumerate() {
                for seat in Seat::BOTH {
                    let mut truth: BTreeMap<String, i64> = BTreeMap::new();
                    for (uid, card) in g.zone(seat, optcg_core::ZoneKind::Hand) {
                        if g.card(uid).known[seat.other().index()].identity {
                            *truth.entry(optcg_core::import::card_db(&g).def(card).id.clone()).or_default() += 1;
                        }
                    }
                    let got = t.known_in_hand(seat.index());
                    if got.iter().any(|(c, n)| truth.get(c).copied().unwrap_or(0) < *n) {
                        if k == 0 {
                            trust_new_over += 1
                        } else {
                            trust_old_over += 1
                        }
                    }
                }
            }
            if known(&trust[0]) != known(&trk[0]) {
                trust_new_ne_default += 1;
            }
            steps += 1;
        }
    }
    eprintln!(
        "PROBE_FLAGS steps {steps} lines {lines_total} reveal_lines {revealed_lines} lines_differing_only_in_flags {diff_lines} trust_overclaim_new {trust_new_over} trust_overclaim_old {trust_old_over} steps_where_trust_differs_from_default_new {trust_new_ne_default}"
    );
}
