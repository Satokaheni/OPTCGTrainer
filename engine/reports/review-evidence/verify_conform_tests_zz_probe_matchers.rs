use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::Mutex;

use optcg_cards::repo_path;
use optcg_cards::testing::real_db;
use optcg_conform::differences::{Differences, MATCHERS, MatchCtx, Matcher, Site, order_click};
use optcg_conform::load::{RecordedGame, load_games};
use optcg_conform::replay::{GameReport, ReplayOptions, replay, replay_all};
use optcg_conform::run::expand_globs;
use optcg_core::Action;
use serde_json::{Value, json};

#[derive(Clone, Debug)]
struct Fired {
    id: &'static str,
    game_pos: usize,
    source: String,
    index: usize,
    site: &'static str,
    picks: Vec<i32>,
}

static FIRED: Mutex<Vec<Fired>> = Mutex::new(Vec::new());

fn orig(id: &str) -> Matcher {
    MATCHERS.iter().find(|(i, _)| *i == id).unwrap().1
}

fn site_name(s: &Site) -> &'static str {
    match s {
        Site::RecordedOnly => "RecordedOnly",
        Site::EngineOnlyDecision => "EngineOnly",
        Site::Table => "Table",
        _ => "other",
    }
}

macro_rules! wrap {
    ($($name:ident = $id:literal),*) => {
        $(fn $name(ctx: &MatchCtx) -> bool {
            let r = orig($id)(ctx);
            if r {
                let picks = ctx.engine_options.iter().filter_map(|o| if let Action::Pick(u) = o { Some(*u) } else { None }).collect();
                FIRED.lock().unwrap().push(Fired { id: $id, game_pos: 0, source: ctx.rec.source.clone(), index: ctx.index, site: site_name(&ctx.site), picks });
            }
            r
        })*
        const WRAPPED: &[(&str, Matcher)] = &[$(($id, $name)),*];
    };
}
wrap!(w001 = "D001", w002 = "D002", w003 = "D003", w004 = "D004", w006 = "D006", w007 = "D007",
      w008 = "D008", w010 = "D010", w011 = "D011", w012 = "D012", w013 = "D013", w015 = "D015",
      w016 = "D016", w018 = "D018", w019 = "D019", w020 = "D020", w021 = "D021", w022 = "D022");

fn docs() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs")
}

fn real_diffs() -> Differences {
    Differences::load(&docs().join("known_differences.json")).unwrap()
}

fn wrapped_diffs() -> Differences {
    let entries: Vec<Value> = serde_json::from_str(&fs::read_to_string(docs().join("known_differences.json")).unwrap()).unwrap();
    let md = fs::read_to_string(docs().join("differences.md")).unwrap();
    Differences::from_parts(entries, &md, WRAPPED.to_vec()).unwrap()
}

fn load_all() -> Vec<RecordedGame> {
    let pats = vec![
        format!("{}/engine/recordings/*.json.gz", repo_path(".").display()),
        format!("{}/runs/*/human_games/*.json", repo_path(".").display()),
    ];
    let files = expand_globs(&pats).unwrap();
    load_games(&files).games
}

fn opts() -> ReplayOptions {
    ReplayOptions::default()
}

fn small() -> ReplayOptions {
    ReplayOptions { search_depth: 3, search_nodes: 300, ..ReplayOptions::default() }
}

struct Job {
    label: String,
    game: RecordedGame,
}

fn run_jobs(jobs: Vec<Job>, diffs: &Differences) -> Vec<(String, GameReport)> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out: Vec<Mutex<Option<GameReport>>> = jobs.iter().map(|_| Mutex::new(None)).collect();
    std::thread::scope(|sc| {
        for _ in 0..8 {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let Some(j) = jobs.get(i) else { break };
                let r = replay(real_db(), &j.game, diffs, &small());
                *out[i].lock().unwrap() = Some(r);
            });
        }
    });
    jobs.into_iter().zip(out).map(|(j, o)| (j.label, o.into_inner().unwrap().unwrap())).collect()
}

fn verdict(r: &GameReport) -> String {
    match (&r.failure, &r.left_rules) {
        (Some(f), _) => format!("FAIL({:?}: {})", f.what, f.cause),
        (None, Some((i, id))) => format!("left_rules({id}@{i})"),
        _ => "pass".to_owned(),
    }
}



/// Seat that holds `uid` in its recorded deck.
fn deck_seat(state: &Value, uid: i64) -> Option<(usize, usize)> {
    (0..2).find_map(|s| state["players"][s]["deck"].as_array()?.iter().position(|c| c["uid"].as_i64() == Some(uid)).map(|p| (s, p)))
}

#[test]
#[ignore]
fn probe_matchers() {
    let games = load_all();
    let diffs = wrapped_diffs();
    let reports = replay_all(real_db(), &games, &diffs, &opts(), 8);
    println!("games {} failed {}", games.len(), reports.iter().filter(|r| r.failure.is_some()).count());
    let fired = FIRED.lock().unwrap().clone();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for f in &fired {
        *tally.entry(format!("{} {}", f.id, f.site)).or_default() += 1;
    }
    println!("fired: {tally:?}");
    let real = real_diffs();
    let by_source: BTreeMap<&str, &RecordedGame> = games.iter().map(|g| (g.source.as_str(), g)).collect();

    // baselines under the small search budget
    let mut sources: Vec<&str> = fired.iter().filter(|f| ["D013", "D016", "D018", "D020"].contains(&f.id)).map(|f| f.source.as_str()).collect();
    sources.sort();
    sources.dedup();
    let base: BTreeMap<String, GameReport> = run_jobs(sources.iter().map(|s| Job { label: s.to_string(), game: by_source[s].clone() }).collect(), &real).into_iter().collect();
    println!("baselines under the small search budget: {} games, clean {}", base.len(), base.values().filter(|r| r.failure.is_none()).count());

    // ---------------- D013 ----------------
    println!("\n=== D013 corruptions ===");
    let mut d013: Vec<&Fired> = fired.iter().filter(|f| f.id == "D013" && f.site == "EngineOnly").collect();
    d013.dedup_by_key(|f| (f.source.clone(), f.index));
    let mut jobs = Vec::new();
    let mut skipped = 0;
    let names = ["reverse the placed block", "swap a placed card with the top deck card", "drop a placed card from the deck (count differs)", "move the top deck card between the placed cards", "replace a placed card by another deck card's entry (new uid)"];
    for f in &d013 {
        let g = by_source[f.source.as_str()];
        let state = &g.moves[f.index].state;
        let picks: Vec<i64> = f.picks.iter().map(|&u| i64::from(u)).collect();
        let located: Vec<(usize, usize)> = picks.iter().filter_map(|&u| deck_seat(state, u)).collect();
        if located.len() < 2 || located.iter().any(|(s, _)| *s != located[0].0) || base[&f.source].failure.is_some() {
            skipped += 1;
            continue;
        }
        let seat = located[0].0;
        let mut p: Vec<usize> = located.iter().map(|(_, p)| *p).collect();
        p.sort();
        for (k, name) in names.iter().enumerate() {
            let mut g2 = g.clone();
            let mut d = g2.moves[f.index].state["players"][seat]["deck"].as_array().unwrap().clone();
            match k {
                0 => {
                    let b: Vec<Value> = p.iter().map(|&i| d[i].clone()).collect();
                    for (j, &i) in p.iter().enumerate() { d[i] = b[b.len() - 1 - j].clone(); }
                    let uids: Vec<Option<i64>> = p.iter().map(|&i| b[p.iter().position(|&x| x == i).unwrap()]["uid"].as_i64()).collect();
                    for m in f.index + 1..g2.moves.len() {
                        let mut dm = g2.moves[m].state["players"][seat]["deck"].as_array().unwrap().clone();
                        if p.iter().any(|&i| i >= dm.len()) || p.iter().zip(&uids).any(|(&i, u)| dm[i]["uid"].as_i64() != *u) { break; }
                        let bm: Vec<Value> = p.iter().map(|&i| dm[i].clone()).collect();
                        for (j, &i) in p.iter().enumerate() { dm[i] = bm[bm.len() - 1 - j].clone(); }
                        g2.moves[m].state["players"][seat]["deck"] = Value::Array(dm);
                    }
                }
                1 => { let n = d.len(); d.swap(p[0], n - 1); }
                2 => { d.remove(p[0]); }
                3 => { let top = d.pop().unwrap(); d.insert(p[0] + 1, top); }
                _ => { let mut c = d[d.len() - 1].clone(); c["uid"] = json!(987654); d[p[0]] = c; }
            }
            g2.moves[f.index].state["players"][seat]["deck"] = Value::Array(d);
            jobs.push(Job { label: format!("{}|{}|{}", k, f.source, f.index), game: g2 });
        }
    }
    let results = run_jobs(jobs, &real);
    let mut outcome: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut outcome_at: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for (label, r) in &results {
        let k: usize = label.split('|').next().unwrap().parse().unwrap();
        let at = label.rsplit('|').next().unwrap().parse::<u32>().unwrap();
        let v = verdict(r);
        if let Some(fm) = &r.failure { let e = outcome_at.entry(names[k].to_owned()).or_default(); if fm.decision == at { e.0 += 1 } else { e.1 += 1 } }
        let expect_pass = k == 0;
        let ok = if expect_pass { v == "pass" } else { v.starts_with("FAIL") };
        let e = outcome.entry(names[k].to_owned()).or_default();
        if ok { e.0 += 1 } else { e.1 += 1; println!("  UNEXPECTED {label}: {v}"); }
    }
    println!("  D013 sites {} (skipped {skipped}: placed cards not all in one recorded deck)", d013.len());
    for (n, (ok, bad)) in &outcome {
        println!("  {n}: as expected {ok}, unexpected {bad}");
    }
    for (n, (a, b)) in &outcome_at { println!("  {n}: failure reported at the ordering decision itself {a}, later {b}"); }
    if let Some((l, r)) = results.iter().find(|(l, _)| l.starts_with("1|")) {
        println!("  sample of a rejected corruption: {l}: {}", verdict(r));
    }

    // ---------------- D016 / D018 / D020 ----------------
    println!("\n=== D016/D018/D020 skipped prompts ===");
    let mut skips: Vec<&Fired> = fired.iter().filter(|f| ["D016", "D018", "D020"].contains(&f.id) && f.site == "RecordedOnly").collect();
    skips.dedup_by_key(|f| (f.source.clone(), f.index, f.id));
    let mut jobs = Vec::new();
    let mut spans = BTreeMap::new();
    for (n, f) in skips.iter().enumerate() {
        let g = by_source[f.source.as_str()];
        if base[&f.source].failure.is_some() { continue; }
        let mut j = f.index;
        if order_click(&g.moves[j]).is_some() { j += 1; }
        let saver = g.moves[j].state["effect"]["card"].as_i64();
        let mut end = j;
        while end < g.moves.len() && g.moves[end].state["effect"]["card"].as_i64() == saver { end += 1; }
        let seat = g.moves[j].actor.index();
        spans.insert(n, (f.index, end));
        let mutate_hand = |gm: &mut RecordedGame, k: usize| {
            let hand = gm.moves[k].state["players"][seat]["hand"].as_array().cloned().unwrap_or_default();
            if hand.is_empty() {
                let c = gm.moves[k].state["players"][seat]["don_active"].as_u64().unwrap_or(0);
                gm.moves[k].state["players"][seat]["don_active"] = json!(c + 1);
            } else {
                gm.moves[k].state["players"][seat]["hand"] = Value::Array(hand[1..].to_vec());
            }
        };
        let mut ga = g.clone();
        for k in f.index..end { mutate_hand(&mut ga, k); }
        jobs.push(Job { label: format!("{n}|a"), game: ga });
        for k in end..(end + 4).min(g.moves.len()) {
            let mut gb = g.clone();
            mutate_hand(&mut gb, k);
            jobs.push(Job { label: format!("{n}|b|{}", k - end), game: gb });
        }
        let last = end - 1;
        let m = &g.moves[last];
        if m.actions.len() > 1 {
            let mut gc = g.clone();
            gc.moves[last].chosen = (0..m.actions.len()).find(|&i| i != m.chosen).unwrap();
            jobs.push(Job { label: format!("{n}|c"), game: gc });
        }
    }
    let results = run_jobs(jobs, &real);
    let mut res: BTreeMap<String, usize> = BTreeMap::new();
    for (n, f) in skips.iter().enumerate() {
        if !spans.contains_key(&n) { continue; }
        let mine: Vec<&(String, GameReport)> = results.iter().filter(|(l, _)| l.starts_with(&format!("{n}|"))).collect();
        let basev = verdict(&base[&f.source]);
        for (l, r) in &mine {
            if l.ends_with("|a") {
                *res.entry(format!("{} (a) corrupt the skipped tables themselves -> {}", f.id, verdict(r).split('(').next().unwrap())).or_default() += 1;
            }
            if l.ends_with("|c") {
                *res.entry(format!("{} (c) last skipped pick changed away from Cancel -> {}", f.id, verdict(r).split(':').next().unwrap().split('@').next().unwrap())).or_default() += 1;
            }
        }
        let bs: Vec<_> = mine.iter().filter(|(l, _)| l.contains("|b|")).collect();
        let caught = bs.iter().find(|(_, r)| r.failure.is_some()).map(|(l, _)| l.rsplit('|').next().unwrap().parse::<usize>().unwrap());
        if caught.is_none() && basev == "pass" { println!("  NOT CAUGHT: {} {} index {} span ends {}", f.id, f.source, f.index, spans[&n].1); }
        *res.entry(format!("{} (b) persisting hand change in a later table (base: {}) -> {}", f.id, basev.split('@').next().unwrap(), match caught { Some(0) => "caught at the first table after the span".to_owned(), Some(k) => format!("caught {k} tables after the span"), None => "not caught within 4 tables".to_owned() })).or_default() += 1;
    }
    for (k, v) in &res {
        println!("  {v:>4}  {k}");
    }

    // ---------------- why 8 prompts moved D016 -> D018 ----------------
    println!("\n=== D018 prompts that an old D016 with no covered_waiting check would also have matched ===");
    let mut n_old = 0;
    for f in skips.iter().filter(|f| f.id == "D018") {
        let g = by_source[f.source.as_str()];
        let mut j = f.index;
        if order_click(&g.moves[j]).is_some() { j += 1; }
        let t = &g.moves[j].state;
        let saver = t["effect"]["card"].as_i64().unwrap();
        let Some((seat, card)) = (0..2).find_map(|s| {
            t["players"][s]["characters"].as_array()?.iter().find(|c| c["uid"].as_i64() == Some(saver)).map(|c| (s, c.clone()))
        }) else { continue };
        let hand = t["players"][seat]["hand"].as_array().unwrap().len();
        if card["id"] == "OP17-045" && hand < 2 {
            n_old += 1;
            println!("  game {} (source {}) decision {}: Kyo uid {saver} seat {seat}, hand {hand}, recorded effect.targets (the sim's save queue) {}", g.game, f.source, f.index, t["effect"]["targets"]);
        }
    }
    println!("  D018 prompts that are Kyo with fewer than 2 in hand: {n_old}");
    println!("  skips by id: D016 {} D018 {} D020 {}", skips.iter().filter(|f| f.id == "D016").count(), skips.iter().filter(|f| f.id == "D018").count(), skips.iter().filter(|f| f.id == "D020").count());
    for f in skips.iter().filter(|f| f.id == "D016").take(3) {
        let g = by_source[f.source.as_str()];
        let mut j = f.index;
        if order_click(&g.moves[j]).is_some() { j += 1; }
        let t = &g.moves[j].state;
        let s = g.moves[j].actor.index();
        println!("  D016 sample game {} decision {}: effect {} hand {}", g.game, f.index, t["effect"], t["players"][s]["hand"].as_array().map_or(0, |a| a.len()));
    }
}
