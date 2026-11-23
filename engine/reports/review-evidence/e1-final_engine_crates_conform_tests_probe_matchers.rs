//! Final-review probe: at every real decision where a matcher fires, change one unrelated field of
//! the recorded table and ask the same matcher again.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::Mutex;

use optcg_cards::testing::{real_db, repo_path};
use optcg_conform::differences::{Differences, LeftOut, MATCHERS, MatchCtx, Matcher, Site};
use optcg_conform::load::load_games;
use optcg_conform::replay::{ReplayOptions, replay_all};
use optcg_conform::run::expand_globs;
use serde_json::Value;

static TALLY: Mutex<BTreeMap<String, u64>> = Mutex::new(BTreeMap::new());
static NOTES: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn bump(k: String) {
    *TALLY.lock().unwrap().entry(k).or_default() += 1;
}

fn orig(id: &str) -> Matcher {
    MATCHERS.iter().find(|(i, _)| *i == id).unwrap().1
}

fn site_name(s: &Site) -> &'static str {
    match s {
        Site::RecordedExtra { .. } => "RecordedExtra",
        Site::Forbidden { .. } => "Forbidden",
        Site::OrderingPicksDropped => "OrderingPicksDropped",
        Site::Table => "Table",
        Site::LeftOut(LeftOut::OffFieldSick) => "LeftOut(sick)",
        Site::LeftOut(LeftOut::BattleBoosts) => "LeftOut(boosts)",
        Site::EngineOnlyDecision => "EngineOnly",
        Site::RecordedOnly => "RecordedOnly",
        Site::NoEffectPick => "NoEffectPick",
        Site::Outcome { .. } => "Outcome",
        Site::WholeDecision => "WholeDecision",
    }
}

fn same_site<'a>(s: &Site<'a>) -> Site<'a> {
    match s {
        Site::RecordedExtra { action } => Site::RecordedExtra { action },
        Site::Forbidden { action } => Site::Forbidden { action },
        Site::OrderingPicksDropped => Site::OrderingPicksDropped,
        Site::Table => Site::Table,
        Site::LeftOut(w) => Site::LeftOut(*w),
        Site::EngineOnlyDecision => Site::EngineOnlyDecision,
        Site::RecordedOnly => Site::RecordedOnly,
        Site::NoEffectPick => Site::NoEffectPick,
        Site::Outcome { recorded_winner } => Site::Outcome { recorded_winner: *recorded_winner },
        Site::WholeDecision => Site::WholeDecision,
    }
}

/// Unrelated changes: a DON!! deck count, and an opposing field Character's power.
fn perturbations(t: &Value) -> Vec<(&'static str, Value)> {
    let mut out = Vec::new();
    if t["players"][0]["don_deck"].is_u64() {
        let mut p = t.clone();
        p["players"][0]["don_deck"] = (t["players"][0]["don_deck"].as_u64().unwrap() + 1).into();
        out.push(("don_deck+1", p));
    }
    for seat in 0..2 {
        if let Some(c) = t["players"][seat]["characters"].as_array().and_then(|a| a.first()) {
            if let Some(pw) = c["power"].as_i64() {
                let mut p = t.clone();
                p["players"][seat]["characters"][0]["power"] = (pw + 1000).into();
                out.push(("char_power+1000", p));
                let mut q = t.clone();
                q["players"][seat]["characters"][0]["sick"] = (!c["sick"].as_bool().unwrap_or(false)).into();
                out.push(("on_field_sick_flip", q));
                break;
            }
        }
    }
    out
}

fn probe(id: &str, ctx: &MatchCtx, m: Matcher) {
    let site = site_name(&ctx.site);
    bump(format!("fired {id} {site}"));
    if !ctx.recorded_table.is_object() {
        return;
    }
    for (what, p) in perturbations(ctx.recorded_table) {
        let pctx = MatchCtx { recorded_table: &p, site: same_site(&ctx.site), ..*ctx };
        let still = m(&pctx);
        let caught_later = match &ctx.site {
            Site::LeftOut(w) => still && w.adjust(&pctx) != p,
            _ => false,
        };
        let verdict = match (still, &ctx.site) {
            (false, _) => "refused",
            (true, Site::LeftOut(_)) if caught_later => "fires, but the rest is still compared",
            (true, Site::LeftOut(_)) => "HIDES IT",
            (true, _) => "STILL EXCUSES",
        };
        bump(format!("{id} {site} {what}: {verdict}"));
        if verdict == "HIDES IT" {
            NOTES.lock().unwrap().push(format!("{id} {site} {what} {verdict} game {} decision {}", ctx.rec.game, ctx.index));
        }
    }
    if id == "D015" {
        sick_stats(ctx);
    }
    if id == "D020" || id == "D021" {
        let strip = |t: &Value| {
            let mut t = t.clone();
            for k in ["phase", "actor", "effect", "shown", "action_choices"] {
                t[k] = Value::Null;
            }
            for s in 0..2 {
                for z in ["hand", "trash", "deck", "stage"] {
                    if let Some(a) = t["players"][s][z].as_array_mut() {
                        for c in a {
                            c["sick"] = Value::Null;
                        }
                    }
                }
            }
            t
        };
        let (r, e) = (strip(ctx.recorded_table), strip(ctx.engine_table));
        let mut diffs = Vec::new();
        for s in 0..2 {
            for (k, v) in r["players"][s].as_object().unwrap() {
                if e["players"][s][k] != *v {
                    let ids = |x: &Value| x.as_array().map(|a| a.iter().map(|c| format!("{}:{}", c["id"].as_str().unwrap_or("?"), c["uid"])).collect::<Vec<_>>().join(",")).unwrap_or_default();
                    let n = if k == "deck" { 3 } else { 9 };
                    let short = |x: &Value| ids(x).split(',').take(n).collect::<Vec<_>>().join(",");
                    diffs.push(format!("p{s}.{k} rec[{}] eng[{}]", short(v), short(&e["players"][s][k])));
                }
            }
        }
        for k in ["turn", "turn_player", "attacker", "defender", "counter_amount"] {
            if r[k] != e[k] {
                diffs.push(k.to_owned());
            }
        }
        NOTES.lock().unwrap().push(format!("{id} game {} decision {} engine-vs-recorded differences outside the prompt: {diffs:?}", ctx.rec.game, ctx.index));
    }
}

fn sick_stats(ctx: &MatchCtx) {
    for seat in 0..2 {
        for zone in ["stage", "hand", "life", "trash", "deck"] {
            let (r, e) = (&ctx.recorded_table["players"][seat][zone], &ctx.engine_table["players"][seat][zone]);
            let (Some(r), Some(e)) = (r.as_array(), e.as_array()) else { continue };
            for (rc, ec) in r.iter().zip(e) {
                if rc["uid"] == ec["uid"] && rc["sick"] != ec["sick"] {
                    bump(format!("D015 sick diff zone={zone} rec={} eng={}", rc["sick"], ec["sick"]));
                }
            }
        }
    }
}

macro_rules! wrap {
    ($($name:ident = $id:literal),*) => {
        $(fn $name(ctx: &MatchCtx) -> bool {
            let m = orig($id);
            let r = m(ctx);
            if r { probe($id, ctx, m); }
            r
        })*
        const WRAPPED: &[(&str, Matcher)] = &[$(($id, $name)),*];
    };
}

wrap!(w001 = "D001", w002 = "D002", w003 = "D003", w004 = "D004", w006 = "D006", w007 = "D007",
      w008 = "D008", w010 = "D010", w011 = "D011", w012 = "D012", w013 = "D013", w015 = "D015",
      w016 = "D016", w018 = "D018", w019 = "D019", w020 = "D020", w021 = "D021", w022 = "D022");

#[test]
#[ignore]
fn probe_every_matcher_against_unrelated_changes() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let entries: Vec<Value> = serde_json::from_str(&fs::read_to_string(docs.join("known_differences.json")).unwrap()).unwrap();
    let md = fs::read_to_string(docs.join("differences.md")).unwrap();
    let diffs = Differences::from_parts(entries, &md, WRAPPED.to_vec()).unwrap();
    let rec = repo_path("engine/recordings");
    let pats = vec![
        format!("{}/*.json.gz", rec.display()),
        format!("{}/*/human_games/*.json", repo_path("runs").display()),
    ];
    let files = expand_globs(&pats).unwrap();
    let loaded = load_games(&files);
    let reports = replay_all(real_db(), &loaded.games, &diffs, &ReplayOptions::default(), 8);
    let failed = reports.iter().filter(|r| r.failure.is_some()).count();
    println!("games {} failed {failed}", reports.len());
    for (k, v) in TALLY.lock().unwrap().iter() {
        println!("{v:>8}  {k}");
    }
    for n in NOTES.lock().unwrap().iter() {
        println!("NOTE {n}");
    }
}
