mod common;
use common::*;
use optcg_simfmt::{export_state, import_table, normalize};
use serde_json::Value;
use std::collections::BTreeMap;

const INTEREST: &[&str] = &["OP09-048","OP17-044","OP17-045","OP17-048","OP17-054","OP17-118","P-084","ST25-001","ST25-002","ST25-003","ST25-005","ST33-004","OP17-046","OP17-040","OP09-056"];

#[test]
fn probe_raw_diffs() {
    let db = db();
    let mut imported = 0; let mut total = 0;
    let mut diffs: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut checked: BTreeMap<String, usize> = BTreeMap::new();
    for g in saved_games() {
        for (i, m) in g.moves.iter().enumerate() {
            total += 1;
            let s = &m["state"];
            let Ok(game) = import_table(db.clone(), s, g.first, 1) else { continue };
            imported += 1;
            let got = normalize(&export_state(&game), g.version);
            let want = normalize(s, g.version);
            for p in 0..2 {
                for zone in ["leader", "characters", "hand"] {
                    let wl: Vec<&Value> = match &want["players"][p][zone] { Value::Array(a)=>a.iter().collect(), v if v.is_null()=>vec![], v=>vec![v]};
                    let gl: Vec<&Value> = match &got["players"][p][zone] { Value::Array(a)=>a.iter().collect(), v if v.is_null()=>vec![], v=>vec![v]};
                    for (w, gg) in wl.iter().zip(gl.iter()) {
                        let id = w["id"].as_str().unwrap();
                        let interesting = INTEREST.contains(&id);
                        if interesting { *checked.entry(format!("{id}/{zone}")).or_default() += 1; }
                        for key in ["power","cost","counter"] {
                            if w[key] != gg[key] && !(w[key].is_null()) {
                                diffs.entry(format!("{id}/{zone}/{key}")).or_default().push(format!("g{} m{} p{} rec={} eng={}", g.id, i, p, w[key], gg[key]));
                            }
                        }
                        if interesting { for key in ["rested","sick","silenced"] { if w[key]!=gg[key] { diffs.entry(format!("{id}/{zone}/{key}")).or_default().push(format!("g{} m{}", g.id, i)); } } }
                    }
                }
            }
        }
    }
    println!("imported {imported} of {total}");
    for (k,v) in &checked { println!("checked {k}: {v}"); }
    for (k, v) in &diffs { println!("DIFF {k}: {} e.g. {:?}", v.len(), &v[..v.len().min(3)]); }
}

#[test]
fn probe_kyo_game_1000018() {
    let db = db();
    let g = saved_games().iter().find(|g| g.id == 1000018).unwrap();
    let start = 84usize;
    let mut game = import_table(db.clone(), g.state(start), g.first, 1).expect("import");
    for i in start..start + 3 {
        let m = &g.moves[i];
        let chosen = &m["actions"][m["chosen"].as_u64().unwrap() as usize];
        let a = optcg_simfmt::from_sim_action(&game, chosen).expect("translate");
        let ch: Vec<_> = game.zone(optcg_core::Seat::P1, optcg_core::ZoneKind::Characters).into_iter().map(|(u, _)| (u, game.card(u).card)).collect();
        println!("move {i}: apply {a:?}; P1 chars {ch:?}; P1 hand {}", game.zone(optcg_core::Seat::P1, optcg_core::ZoneKind::Hand).len());
        game.apply(&a).expect("legal");
        println!("   -> actor {:?} effect {:?} opts {:?}", game.decision().actor, game.effect(), game.decision().options);
    }
}
