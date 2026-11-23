mod common;

use common::*;
use optcg_core::{Event, Game, Seat, ZoneKind};
use optcg_simfmt::{export_state, from_sim_action, import_table, log_lines, normalize, resync_hidden};
use serde_json::Value;

fn saved(id: i64) -> &'static Saved {
    saved_games().iter().find(|g| g.id == id).unwrap()
}

fn lines(m: &Value) -> Vec<String> {
    m["log"].as_array().unwrap().iter().map(|l| l.as_str().unwrap().to_owned()).collect()
}

/// Real engine: Mr.3's pick into hand. Does the engine write the sim's "Reveal and Draw" line?
#[test]
fn probe_mr3_real_engine_reveal_line() {
    let s = saved(1000006);
    let mut g = import_table(db(), s.state(2), s.first, 1).unwrap();
    let mut seq = 126;
    let a = from_sim_action(&g, &s.moves[2]["actions"][s.moves[2]["chosen"].as_u64().unwrap() as usize]).unwrap();
    let ev = g.apply(&a).unwrap();
    let l1 = log_lines(&g, &ev, &mut seq);
    println!("after deploy events {ev:?}\nlines {l1:#?}");
    let t3 = normalize(&export_state(&g), s.version);
    let w3 = normalize(s.state(3), s.version);
    println!("export vs move 3 diff: {:?}", first_diff(&t3, &w3));
    println!("engine effect {} shown {}", t3["effect"], t3["shown"]);
    println!("sim    effect {} shown {}", w3["effect"], w3["shown"]);
    println!("options {:?}", g.decision().options);
    let v = &s.moves[3]["actions"][s.moves[3]["chosen"].as_u64().unwrap() as usize];
    println!("recorded pick {v}, all {}", s.moves[3]["actions"]);
    let a = from_sim_action(&g, v).unwrap();
    let ev = g.apply(&a).unwrap();
    let l2 = log_lines(&g, &ev, &mut seq);
    println!("after pick events {ev:?}\nlines {l2:#?}");
    let t4 = normalize(&export_state(&g), s.version);
    let w4 = normalize(s.state(4), s.version);
    println!("export vs move 4 diff: {:?}", first_diff(&t4, &w4));
    let ours = python_known_in_hand(&[l1.clone(), l2.clone()]);
    let theirs = python_known_in_hand(&[lines(&s.moves[3]), lines(&s.moves[4])]);
    println!("tracker engine {ours:?}\ntracker sim    {theirs:?}");
}

/// Real engine: two pending effects (Rocks leader attack + Newgate). Do action_choices match?
#[test]
fn probe_action_choices_export() {
    let s = saved(1000000);
    let mut g = import_table(db(), s.state(33), s.first, 1).unwrap();
    let v = &s.moves[33]["actions"][s.moves[33]["chosen"].as_u64().unwrap() as usize];
    g.apply(&from_sim_action(&g, v).unwrap()).unwrap();
    let mut n = 0;
    while g.export_choices_len() == 0 && g.decision().options.len() == 1 && n < 5 {
        let o = g.decision().options[0];
        g.apply(&o).unwrap();
        n += 1;
    }
    let t = export_state(&g);
    println!("phase {:?} options {:?}", g.phase(), g.decision().options);
    println!("engine ac {}", t["action_choices"]);
    println!("sim    ac {}", s.state(34)["action_choices"]);
    let t = normalize(&t, s.version);
    let w = normalize(s.state(34), s.version);
    println!("diff {:?}", first_diff(&t, &w));
}

trait Len {
    fn export_choices_len(&self) -> usize;
}
impl Len for Game {
    fn export_choices_len(&self) -> usize {
        self.action_choices().len()
    }
}

/// resync_hidden accepts a table where a hand card and a deck card traded places: a wrong draw.
#[test]
fn probe_resync_hides_wrong_draw() {
    let s = saved(1000006);
    let mut g = import_table(db(), s.state(5), s.first, 1).unwrap();
    let mut table = s.state(5).clone();
    let p = &mut table["players"][0];
    let h = p["hand"][0].clone();
    let last = p["deck"].as_array().unwrap().len() - 1;
    let d = p["deck"][last].clone();
    p["hand"][0] = d.clone();
    p["deck"][last] = h.clone();
    let before: Vec<_> = g.zone(Seat::P0, ZoneKind::Hand);
    let r = resync_hidden(&mut g, &table);
    println!("resync after swapping hand {} with deck top {}: {r:?}", h["id"], d["id"]);
    println!("hand before {before:?}\nhand after  {:?}", g.zone(Seat::P0, ZoneKind::Hand));
    // Mid-game: Life cards moved into hand too.
    let mut table = s.state(5).clone();
    let p = &mut table["players"][0];
    let h = p["hand"][0].clone();
    let l = p["life"][0].clone();
    p["hand"][0] = l;
    p["life"][0] = h;
    let mut g = import_table(db(), s.state(5), s.first, 1).unwrap();
    println!("life<->hand swap: {:?}", resync_hidden(&mut g, &table));
}

#[test]
fn probe_import_errors() {
    let s = saved(1000006);
    let base = s.state(5).clone();
    let try_ = |t: &Value| import_table(db(), t, s.first, 1).map(|_| ());
    let mut t = base.clone();
    t["players"][0]["deck"][0]["uid"] = t["players"][0]["deck"][1]["uid"].clone();
    println!("dup uid: {:?}", try_(&t));
    let mut t = base.clone();
    t["players"][0]["deck"].as_array_mut().unwrap().pop();
    println!("49-card deck: {:?}", try_(&t));
    let mut t = base.clone();
    t["players"][0]["deck"].as_array_mut().unwrap().clear();
    println!("empty deck: {:?}", try_(&t));
    let mut t = base.clone();
    t["players"][0]["hand"][0].as_object_mut().unwrap().remove("uid");
    println!("missing uid: {:?}", try_(&t));
    let mut t = base.clone();
    t["players"][0]["don_deck"] = 3.into();
    println!("don total: {:?}", try_(&t));
    let mut t = base.clone();
    t["players"][1]["leader"] = Value::Null;
    println!("no leader: {:?}", try_(&t));
    let mut t = base.clone();
    let x = t["players"][0]["hand"][0].clone();
    t["players"][1]["hand"].as_array_mut().unwrap().push(x);
    println!("uid in both hands: {:?}", try_(&t));
    // A battle step whose attacker is a hand card.
    let mut t = base.clone();
    t["phase"] = "Attack_WaitOnCounters".into();
    t["attacker"] = t["players"][0]["hand"][0]["uid"].clone();
    t["defender"] = t["players"][1]["leader"]["uid"].clone();
    let r = std::panic::catch_unwind(|| try_(&t));
    println!("attacker in hand: {:?}", r.map_err(|_| "PANIC"));
    let mut t = base.clone();
    t["phase"] = "Attack_WaitOnBlocker".into();
    t["attacker"] = 99999.into();
    t["defender"] = t["players"][1]["leader"]["uid"].clone();
    println!("unknown attacker: {:?}", try_(&t));
    let mut t = base.clone();
    t["turn"] = 0.into();
    t["phase"] = "PlayerTurn_Action".into();
    let r = std::panic::catch_unwind(|| try_(&t));
    println!("main at turn 0: {:?}", r.map_err(|_| "PANIC"));
}

/// Which cards reveal several top-deck cards to the opponent, and what lines does the engine write
/// for that reveal before any card goes to hand?
#[test]
fn probe_multi_reveal_cards() {
    let db = db();
    for i in 0..db.len() {
        let idx = optcg_cards::CardIdx(i as u16);
        let def = db.def(idx);
        if def.name.to_lowercase().contains("reveal") {
            println!("NAME HAS REVEAL: {} {}", def.id, def.name);
        }
        for a in &def.actions {
            for st in &a.steps {
                if st.effect.reveal_top_deck_to_opponent {
                    println!("{} {} start_top_deck {}", def.id, def.name, st.effect.start_top_deck);
                }
            }
        }
    }
    let _ = Event::BattleEnded;
}

/// Real engine: Rocks leader attack, trash 1, reveal top, draw 2.
#[test]
fn probe_rocks_real_engine() {
    let s = saved(1000006);
    let mut g = import_table(db(), s.state(18), s.first, 1).unwrap();
    let mut seq = 190;
    let mut all = Vec::new();
    for mi in [18usize, 19] {
        let v = &s.moves[mi]["actions"][s.moves[mi]["chosen"].as_u64().unwrap() as usize];
        let a = from_sim_action(&g, v).unwrap();
        let ev = g.apply(&a).unwrap();
        let l = log_lines(&g, &ev, &mut seq);
        println!("move {mi} {a:?} events {ev:?}\n lines {l:#?}");
        all.push(l);
        let mut n = 0;
        while g.decision().options.len() == 1 && n < 5 {
            let o = g.decision().options[0];
            let ev = g.apply(&o).unwrap();
            let l = log_lines(&g, &ev, &mut seq);
            println!("  auto {o:?} events {ev:?}\n lines {l:#?}");
            all.push(l);
            n += 1;
        }
        println!("  now {:?} options {:?}", g.phase(), g.decision().options);
    }
    let t = normalize(&export_state(&g), s.version);
    let w = normalize(s.state(20), s.version);
    println!("export vs move 20: {:?}", first_diff(&t, &w));
    let flat: Vec<String> = all.concat();
    println!("tracker engine {:?}", python_known_in_hand(&[flat]));
    println!("tracker sim    {:?}", python_known_in_hand(&[lines(&s.moves[19]), lines(&s.moves[20])]));
}

/// Zach's seat at Mr.3's deck-bottom step: what does SeatRules list vs the recording?
#[test]
fn probe_human_seat_ordering_options() {
    let s = saved(1000006);
    let mut g = import_table(db(), s.state(2), s.first, 1).unwrap();
    for mi in [2usize, 3] {
        let v = &s.moves[mi]["actions"][s.moves[mi]["chosen"].as_u64().unwrap() as usize];
        g.apply(&from_sim_action(&g, v).unwrap()).unwrap();
    }
    let human = optcg_simfmt::SeatRules::new(false);
    let listed: Vec<Value> = human
        .filter(&g, &g.decision().options)
        .iter()
        .map(|a| optcg_simfmt::to_sim_action(&g, a))
        .collect();
    println!("engine lists for the human seat: {listed:?}");
    println!("recorded: {}", s.moves[4]["actions"]);
}

#[test]
fn probe_look_list_deploy_cards() {
    let db = db();
    for i in 0..db.len() {
        let def = db.def(optcg_cards::CardIdx(i as u16));
        for a in &def.actions {
            let look = a.steps.iter().any(|s| s.effect.start_top_deck > 0);
            let deploy = a.steps.iter().any(|s| s.effect.deploy_character);
            if look && deploy {
                println!("LOOKDEPLOY {} {}", def.id, def.name);
            }
        }
    }
    // The rule log.rs applies: a revealed card still on the deck gets a reveal line.
    let s = saved(1000006);
    let g = import_table(db.clone(), s.state(2), s.first, 1).unwrap();
    let mr3 = g.zone(Seat::P0, ZoneKind::Hand).into_iter().find(|&(_, c)| db.def(c).id == "OP09-056").unwrap().0;
    let top = g.zone(Seat::P0, ZoneKind::Deck)[0].0;
    let mut seq = 0;
    println!("deck-swap-style reveal: {:?}", log_lines(&g, &[Event::EffectStarted { uid: mr3, action: 0 }, Event::Revealed { uid: top }], &mut seq));
}
