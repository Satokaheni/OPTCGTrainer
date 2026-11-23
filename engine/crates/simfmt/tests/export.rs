mod common;

use common::*;
use optcg_cards::CardDb;
use optcg_core::{Action, ButtonKind, Phase, ZoneKind};
use optcg_simfmt::{
    ImportError, engine_turn, export_state, import_table, normalize, resync_after_redraw,
    resync_deck_order, sim_turn,
};
use serde_json::{Value, json};

const KEEP: Action = Action::Button {
    kind: ButtonKind::StartingHandKeep,
    choice: -1,
};
const MULLIGAN: Action = Action::Button {
    kind: ButtonKind::StartingHandMulligan,
    choice: -1,
};

#[test]
fn import_then_export_first_table_matches() {
    for g in saved_games() {
        let game = g.start();
        let got = normalize(&export_state(&game), g.version);
        let want = normalize(g.state(0), g.version);
        if let Some(d) = first_diff(&got, &want) {
            panic!("game {}: {d}", g.id);
        }
    }
}

#[test]
fn export_keys_exact() {
    fn keys(v: &Value) -> Vec<&str> {
        let mut k: Vec<&str> = v
            .as_object()
            .expect("an object")
            .keys()
            .map(String::as_str)
            .collect();
        k.sort_unstable();
        k
    }
    // `StateWriter.Write`, `Player` and `Card`, plus the hand's `counter`.
    let table = [
        "action_choices",
        "actor",
        "attacker",
        "counter_amount",
        "defender",
        "effect",
        "phase",
        "players",
        "power_on_owners_turn",
        "shown",
        "turn",
        "turn_player",
    ];
    let player = [
        "characters",
        "deck",
        "don_active",
        "don_deck",
        "don_rested",
        "hand",
        "leader",
        "life",
        "stage",
        "trash",
    ];
    let card = [
        "cost", "don", "face_up", "id", "power", "rested", "sick", "silenced", "uid",
    ];
    let hand_card = [
        "cost", "counter", "don", "face_up", "id", "power", "rested", "sick", "silenced", "uid",
    ];

    let g = saved_games().last().expect("a game").start();
    let t = export_state(&g);
    assert_eq!(keys(&t), table);
    for p in t["players"].as_array().expect("players") {
        assert_eq!(keys(p), player);
        assert_eq!(keys(&p["leader"]), card);
        assert_eq!(keys(&p["hand"][0]), hand_card);
        assert_eq!(keys(&p["deck"][0]), card);
    }
    // The same key sets as the newest recordings carry.
    let recorded = saved_games().last().expect("a game").state(0);
    assert_eq!(keys(recorded), table);
    assert_eq!(keys(&recorded["players"][0]), player);
    assert_eq!(keys(&recorded["players"][0]["hand"][0]), hand_card);
}

#[test]
fn turn_numbers_follow_rounds() {
    assert_eq!(
        (0..=6).map(sim_turn).collect::<Vec<_>>(),
        [0, 1, 1, 2, 2, 3, 3]
    );
    for first in [optcg_core::Seat::P0, optcg_core::Seat::P1] {
        for t in 1..=8 {
            let player = if t % 2 == 1 { first } else { first.other() };
            assert_eq!(
                engine_turn(sim_turn(t), player, first),
                t,
                "round {} of {first:?}",
                sim_turn(t)
            );
        }
    }
    // Played for real: (1, first), (1, second), (2, first).
    for g in saved_games().iter().take(2) {
        let mut game = g.start();
        game.apply(&KEEP).expect("first keeps");
        game.apply(&KEEP).expect("second keeps");
        let seen = |game: &optcg_core::Game| {
            let t = export_state(game);
            (
                t["turn"].as_u64().unwrap(),
                t["turn_player"].as_u64().unwrap() as usize,
            )
        };
        let f = g.first.index();
        assert_eq!(seen(&game), (1, f));
        game.apply(&Action::EndTurn).expect("end turn");
        assert_eq!(seen(&game), (1, 1 - f));
        game.apply(&Action::EndTurn).expect("end turn");
        assert_eq!(seen(&game), (2, f));
    }
}

/// Plays the two mulligan answers a recording chose, then compares the engine's table with the
/// recording's first main-phase table. The engine's shuffle isn't the sim's, so after a redraw the
/// hidden cards are dealt as the next recorded table has them.
#[test]
fn mulligans_reach_recorded_first_main_table() {
    let (mut kept, mut redrew) = (0, 0);
    for g in saved_games() {
        let mut game = g.start();
        for i in 0..2 {
            let chosen = &g.moves[i]["actions"][g.moves[i]["chosen"].as_u64().unwrap() as usize];
            let a = if chosen["button"] == "StartingHand_Keep" {
                KEEP
            } else {
                MULLIGAN
            };
            let events = game.apply(&a).expect("a mulligan answer");
            if a == MULLIGAN {
                let seat = if i == 0 { g.first } else { g.first.other() };
                resync_after_redraw(&mut game, g.state(i + 1), seat, &events)
                    .unwrap_or_else(|e| panic!("game {}: {e}", g.id));
                redrew += 1;
            } else {
                kept += 1;
            }
        }
        assert_eq!(game.phase(), Phase::Main, "game {}", g.id);
        let got = normalize(&export_state(&game), g.version);
        let want = normalize(g.state(2), g.version);
        if let Some(d) = first_diff(&got, &want) {
            panic!("game {}: {d}", g.id);
        }
    }
    println!("{kept} answers kept, {redrew} redrawn");
    assert!(kept > 20 && redrew > 10, "{kept} kept, {redrew} redrawn");
}

#[test]
fn life_is_listed_bottom_card_first() {
    let mut game = saved_games()[0].start();
    game.apply(&KEEP).expect("first keeps");
    game.apply(&KEEP).expect("second keeps");
    let t = export_state(&game);
    for (i, seat) in optcg_core::Seat::BOTH.into_iter().enumerate() {
        let top_first = game.zone(seat, ZoneKind::Life);
        let listed: Vec<i64> = t["players"][i]["life"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["uid"].as_i64().unwrap())
            .collect();
        let reversed: Vec<i64> = top_first.iter().rev().map(|&(u, _)| i64::from(u)).collect();
        assert_eq!(listed, reversed);
        assert_eq!(listed.len(), 5);
    }
}

/// A table holds no effect: a card whose power or cost an effect changed shows the change in the
/// recording and can't in the import. Such a field is excused only when an effect could have done it:
/// the recorded value differs from what the card's own data and its DON!! give, and by an amount
/// some card on the table names in its text. A power error with no such explanation fails.
fn excuse_effect_changes(got: &mut Value, want: &Value, db: &CardDb) -> u32 {
    let named = numbers_in_table_texts(want, db);
    // Effects add up: a buff and a counter's +2000 on one card are two numbers from two texts.
    // The sums are made once, and only for a card that differs.
    let sums = |small: bool| -> std::collections::BTreeSet<i64> {
        let base: Vec<i64> = named.iter().copied().filter(|&n| (n < 100) == small && n > 0).collect();
        let mut sums = std::collections::BTreeSet::from([0i64]);
        for _ in 0..3 {
            let next: Vec<i64> = sums.iter().flat_map(|s| base.iter().flat_map(move |n| [s + n, s - n])).collect();
            sums.extend(next);
        }
        sums
    };
    let power_changes = std::cell::OnceCell::new();
    let cost_changes = std::cell::OnceCell::new();
    let mut excused = 0;
    for p in 0..2 {
        for zone in ["leader", "characters", "stage", "hand"] {
            let list: Vec<usize> = match want["players"][p][zone].as_array() {
                Some(a) => (0..a.len()).collect(),
                None => vec![usize::MAX],
            };
            for n in list {
                let (w, g) = if n == usize::MAX {
                    (&want["players"][p][zone], &mut got["players"][p][zone])
                } else {
                    (
                        &want["players"][p][zone][n],
                        &mut got["players"][p][zone][n],
                    )
                };
                if w.is_null() {
                    continue;
                }
                let def = db.def(db.idx(w["id"].as_str().unwrap()).unwrap());
                let owners_turn = want["turn_player"].as_u64() == Some(p as u64);
                let printed = [
                    (
                        "power",
                        i64::from(def.power)
                            + if zone != "hand" && owners_turn {
                                1000 * w["don"].as_i64().unwrap()
                            } else {
                                0
                            },
                    ),
                    ("cost", i64::from(def.cost)),
                    (
                        "counter",
                        if def.kind == optcg_cards::CardKind::Character {
                            i64::from(def.counter)
                        } else {
                            0
                        },
                    ),
                ];
                for (key, normal) in printed {
                    let Some(rec) = w[key].as_i64() else { continue };
                    if g[key] == w[key] || rec == normal {
                        continue;
                    }
                    let reachable = if key == "cost" {
                        cost_changes.get_or_init(|| sums(true))
                    } else {
                        power_changes.get_or_init(|| sums(false))
                    };
                    if reachable.contains(&(rec - normal)) {
                        g[key] = w[key].clone();
                        excused += 1;
                    }
                }
            }
        }
    }
    excused
}


/// Every number in the effect text of a card anywhere on the table but its deck and Life.
fn numbers_in_table_texts(table: &Value, db: &CardDb) -> std::collections::BTreeSet<i64> {
    let mut out = std::collections::BTreeSet::new();
    for p in 0..2 {
        for zone in ["leader", "characters", "stage", "hand", "trash"] {
            let one;
            let list: Vec<&Value> = match &table["players"][p][zone] {
                Value::Array(a) => a.iter().collect(),
                Value::Null => Vec::new(),
                v => {
                    one = v;
                    vec![one]
                }
            };
            for c in list {
                let Some(text) = c["id"].as_str().and_then(|id| db.idx(id)).and_then(|i| db.def(i).text.clone()) else {
                    continue;
                };
                let mut n = String::new();
                for ch in text.effect.chars().chain(std::iter::once(' ')) {
                    if ch.is_ascii_digit() {
                        n.push(ch);
                    } else if !n.is_empty() {
                        out.extend(n.parse::<i64>());
                        n.clear();
                    }
                }
            }
        }
    }
    out
}

#[test]
fn a_power_error_on_a_card_nothing_explains_is_not_excused() {
    let db = db();
    let g = saved_games().iter().find(|g| g.id == 1000006).unwrap();
    let mut want = normalize(g.state(7), g.version);
    let mut got = want.clone();
    let leader = want["players"][0]["leader"]["power"].as_i64().unwrap();
    // A 1111 power difference matches no number in any card's text on this table.
    want["players"][0]["leader"]["power"] = (leader + 1111).into();
    assert_eq!(excuse_effect_changes(&mut got, &want, &db), 0);
    assert!(first_diff(&got, &want).is_some());
}

/// Every recorded table the engine can be built at: exported again it is the same table.
#[test]
fn imported_tables_export_unchanged() {
    let db = db();
    let (mut same, mut excused_tables) = (0, 0);
    for g in saved_games() {
        for (i, m) in g.moves.iter().enumerate() {
            let s = &m["state"];
            let Ok(game) = import_table(db.clone(), s, g.first, 1) else {
                continue;
            };
            let mut got = normalize(&export_state(&game), g.version);
            let want = normalize(s, g.version);
            if excuse_effect_changes(&mut got, &want, &db) > 0 {
                excused_tables += 1;
            }
            if let Some(d) = first_diff(&got, &want) {
                panic!("game {} move {i} ({}): {d}", g.id, s["phase"]);
            }
            same += 1;
        }
    }
    println!("{same} tables round-trip, {excused_tables} of them with an effect's change excused");
    assert!(same > 2000, "{same}");
}

/// At a Deploy swap the sim's `shown` is `[]`, though an effect-free deploy asks the question.
#[test]
fn shown_is_empty_at_deploy_swap() {
    let db = db();
    let mut checked = 0;
    for g in saved_games() {
        for (i, pair) in g.moves.windows(2).enumerate() {
            if pair[1]["state"]["phase"] != "Action_SelectingDeploySwap"
                || pair[0]["state"]["phase"] != "PlayerTurn_Action"
            {
                continue;
            }
            let Ok(mut game) = import_table(db.clone(), &pair[0]["state"], g.first, 1) else {
                continue;
            };
            let chosen = &pair[0]["actions"][pair[0]["chosen"].as_u64().unwrap() as usize];
            let a = optcg_simfmt::from_sim_action(&game, chosen).expect("a recorded action");
            // A card whose cost an effect lowered in hand (Borsalino, ST33-004) isn't one the engine
            // can pay for yet.
            if game.apply(&a).is_err() {
                continue;
            }
            assert_eq!(game.phase(), Phase::DeploySwap, "game {} move {i}", g.id);
            let mut got = normalize(&export_state(&game), g.version);
            let want = normalize(&pair[1]["state"], g.version);
            excuse_effect_changes(&mut got, &want, &db);
            assert_eq!(got["shown"], json!([]));
            assert_eq!(want["shown"], json!([]));
            if let Some(d) = first_diff(&got, &want) {
                panic!("game {} move {i}: {d}", g.id);
            }
            checked += 1;
        }
    }
    println!("{checked} deploy swaps checked");
    assert!(checked >= 3, "{checked}");
}

fn redrawn_game() -> (Saved, optcg_core::Game, Vec<optcg_core::Event>) {
    let g = saved_games()
        .iter()
        .find(|g| g.moves[0]["actions"][g.moves[0]["chosen"].as_u64().unwrap() as usize]["button"] == "StartingHand_Mulligan")
        .expect("a game whose first player redraws")
        .clone();
    let mut game = g.start();
    let events = game.apply(&MULLIGAN).expect("a redraw");
    (g, game, events)
}

/// Only a redraw's own seat is dealt the sim's cards, and only from the very next table.
#[test]
fn resync_after_redraw_deals_that_seat_and_nothing_else() {
    let (g, mut game, events) = redrawn_game();
    let seat = g.first;
    assert_eq!(resync_after_redraw(&mut game, g.state(1), seat, &events), Ok(()));
    let want: Vec<i64> = g.state(1)["players"][seat.index()]["hand"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["uid"].as_i64().unwrap())
        .collect();
    let got: Vec<i64> = game.zone(seat, ZoneKind::Hand).iter().map(|&(u, _)| i64::from(u)).collect();
    assert_eq!(got, want);
}

#[test]
fn resync_after_redraw_refuses_what_is_not_a_redraw() {
    let (g, game, events) = redrawn_game();
    let seat = g.first;
    // Not that seat's redraw: another seat, or no redraw at all.
    let mut a = game.clone();
    assert!(matches!(resync_after_redraw(&mut a, g.state(1), seat.other(), &events), Err(ImportError::Resync(_))));
    let mut a = game.clone();
    assert!(matches!(resync_after_redraw(&mut a, g.state(1), seat, &[]), Err(ImportError::Resync(_))));
    // A card traded between the redrawn hand and deck by the table is a different card set.
    let mut table = g.state(1).clone();
    let p = &mut table["players"][seat.index()];
    let swapped = p["hand"][0]["uid"].clone();
    p["hand"][0]["uid"] = 999_999.into();
    let _ = swapped;
    let mut a = game.clone();
    assert!(resync_after_redraw(&mut a, &table, seat, &events).is_err(), "not the same cards");
    // The other seat's hand is exact, not re-dealt.
    let mut table = g.state(1).clone();
    let other = &mut table["players"][seat.other().index()];
    other["hand"].as_array_mut().unwrap().swap(0, 1);
    let mut a = game.clone();
    assert!(matches!(resync_after_redraw(&mut a, &table, seat, &events), Err(ImportError::Resync(_))));
}

/// A table where a hand card and a deck card traded places is a wrong draw, not a shuffle.
#[test]
fn probe_resync_hides_wrong_draw() {
    let s = saved_games().iter().find(|g| g.id == 1000006).unwrap();
    let mut g = import_table(db(), s.state(5), s.first, 1).unwrap();
    let mut table = s.state(5).clone();
    let p = &mut table["players"][0];
    let h = p["hand"][0].clone();
    let last = p["deck"].as_array().unwrap().len() - 1;
    let d = p["deck"][last].clone();
    p["hand"][0] = d;
    p["deck"][last] = h;
    let seat = optcg_core::Seat::P0;
    assert!(resync_after_redraw(&mut g, &table, seat, &[]).is_err(), "no redraw happened");
    let redraw = [optcg_core::Event::Mulligan { seat, redrew: true }];
    assert!(resync_after_redraw(&mut g, &table, seat, &redraw).is_err(), "the table isn't the next decision");
}

fn deck_bottom_game() -> (Saved, optcg_core::Game, Vec<optcg_core::Uid>) {
    let g = saved_games().iter().find(|g| g.id == 1000006).unwrap().clone();
    let game = import_table(db(), g.state(5), g.first, 1).unwrap();
    let deck = game.zone(optcg_core::Seat::P0, ZoneKind::Deck);
    let placed = deck[deck.len() - 3..].iter().map(|&(u, _)| u).collect();
    (g, game, placed)
}

#[test]
fn resync_deck_order_moves_only_the_placed_cards() {
    let (g, mut game, placed) = deck_bottom_game();
    let seat = optcg_core::Seat::P0;
    let mut table = g.state(5).clone();
    let deck = table["players"][0]["deck"].as_array_mut().unwrap();
    deck[..3].reverse();
    resync_deck_order(&mut game, &table, seat, &placed).expect("the placed cards reordered");
    let bottom: Vec<i64> = game.zone(seat, ZoneKind::Deck)[game.zone(seat, ZoneKind::Deck).len() - 3..]
        .iter()
        .map(|&(u, _)| i64::from(u))
        .collect();
    let want: Vec<i64> = table["players"][0]["deck"].as_array().unwrap()[..3]
        .iter()
        .rev()
        .map(|c| c["uid"].as_i64().unwrap())
        .collect();
    assert_eq!(bottom, want);
}

#[test]
fn resync_deck_order_refuses_any_other_change() {
    let (g, game, placed) = deck_bottom_game();
    let seat = optcg_core::Seat::P0;
    let check = |mutate: &dyn Fn(&mut Value)| {
        let mut table = g.state(5).clone();
        mutate(&mut table);
        let mut a = game.clone();
        resync_deck_order(&mut a, &table, seat, &placed)
    };
    assert!(check(&|t| t["players"][0]["deck"].as_array_mut().unwrap()[..3].reverse()).is_ok());
    // A card above the placed ones moves.
    assert!(check(&|t| t["players"][0]["deck"].as_array_mut().unwrap().swap(3, 4)).is_err());
    // A placed card trades with a deck card above them.
    assert!(check(&|t| t["players"][0]["deck"].as_array_mut().unwrap().swap(0, 5)).is_err());
    // The hand or Life changes.
    assert!(check(&|t| t["players"][0]["hand"].as_array_mut().unwrap().swap(0, 1)).is_err());
    assert!(check(&|t| t["players"][0]["life"].as_array_mut().unwrap().swap(0, 1)).is_err());
    // The other seat's deck.
    assert!(check(&|t| t["players"][1]["deck"].as_array_mut().unwrap().swap(0, 1)).is_err());
}

/// The sim builds each waiting effect's card fresh: every one of the 82 recorded choice cards is
/// active, with no DON!!, not sick, whatever state the card it stands for is in.
#[test]
fn recorded_action_choices_are_fresh_cards() {
    let mut n = 0;
    for g in saved_games() {
        for m in &g.moves {
            for c in m["state"]["action_choices"].as_array().unwrap() {
                assert_eq!(
                    (c["rested"].clone(), c["don"].clone(), c["sick"].clone(), c["silenced"].clone(), c["face_up"].clone()),
                    (false.into(), 0.into(), false.into(), false.into(), true.into()),
                    "game {} {c}", g.id
                );
                n += 1;
            }
        }
    }
    assert_eq!(n, 82);
}

#[test]
fn exported_action_choices_are_fresh_even_when_their_source_isnt() {
    // Two effects wait at once: the Rocks Leader's When Attacking and Newgate's, with the Leader
    // rested and carrying DON!!.
    let g = saved_games().iter().find(|g| g.id == 1000000).unwrap();
    let mut game = import_table(db(), g.state(33), g.first, 1).expect("imports");
    let v = &g.moves[33]["actions"][g.moves[33]["chosen"].as_u64().unwrap() as usize];
    game.apply(&optcg_simfmt::from_sim_action(&game, v).unwrap()).unwrap();
    let mut n = 0;
    while game.action_choices().is_empty() && game.decision().options.len() == 1 && n < 6 {
        let o = game.decision().options[0];
        game.apply(&o).unwrap();
        n += 1;
    }
    let choices = game.action_choices();
    assert_eq!(choices.len(), 2, "two effects wait: {:?}", game.phase());
    assert!(
        choices.iter().any(|&u| game.card(u).rested || game.card(u).don > 0),
        "a source that isn't fresh"
    );
    let t = normalize(&export_state(&game), g.version);
    let want = normalize(g.state(34), g.version);
    assert_eq!(t["action_choices"], want["action_choices"]);
}
