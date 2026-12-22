mod common;

use std::collections::BTreeMap;
use std::fs;

use common::*;
use optcg_core::{Action, ButtonKind, EndReason, Phase, Seat};
use optcg_simfmt::seat_rules::observe_move;
use optcg_simfmt::{
    SeatRules, TranslateError, from_sim_action, import_table, order_like_sim, to_sim_action,
};
use serde_json::{Value, json};

const NO_BLOCKER: Action = Action::Button {
    kind: ButtonKind::NoBlocker,
    choice: -1,
};
const FINALIZE: Action = Action::Button {
    kind: ButtonKind::FinalizeTopDeck,
    choice: -1,
};

fn recorded_actions(m: &Value) -> &Vec<Value> {
    m["actions"].as_array().expect("actions")
}

fn sorted(mut v: Vec<String>) -> Vec<String> {
    v.sort();
    v
}

#[test]
fn button_names_exact() {
    let home = std::env::var("HOME").expect("HOME");
    let path = format!("{home}/Work/optcg-recon/decompiled-1.45a/ButtonChoiceType.cs");
    let source = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("the sim's ButtonChoiceType.cs at {path}: {e}"));
    let names: Vec<&str> = source
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty())
        .collect();
    for kind in ButtonKind::ALL {
        assert!(
            names.contains(&kind.sim_name()),
            "{} is not a sim button",
            kind.sim_name()
        );
        assert_eq!(ButtonKind::from_sim_name(kind.sim_name()), Some(kind));
    }
}

#[test]
fn recorded_actions_round_trip_without_state() {
    let g = &saved_games()[0].start();
    let mut n = 0;
    for saved in saved_games() {
        for m in &saved.moves {
            for v in recorded_actions(m) {
                let a =
                    from_sim_action(g, v).unwrap_or_else(|e| panic!("game {}: {v}: {e}", saved.id));
                assert_eq!(&to_sim_action(g, &a), v, "game {}", saved.id);
                n += 1;
            }
        }
    }
    assert!(n > 15_000, "{n}");
}

/// Runs on the tables the engine can be built at (the replay in `optcg_conform` covers the rest).
/// Every recorded action round-trips, and the one chosen is among the options the engine offers.
fn card_id_on_table(table: &Value, uid: i64) -> Option<String> {
    let players = table["players"].as_array()?;
    players.iter().find_map(|p| {
        [
            "leader",
            "characters",
            "stage",
            "hand",
            "trash",
            "life",
            "deck",
        ]
        .iter()
        .find_map(|z| {
            let cards: Vec<&Value> = match &p[z] {
                Value::Array(a) => a.iter().collect(),
                Value::Null => vec![],
                one => vec![one],
            };
            cards
                .into_iter()
                .find(|c| c["uid"].as_i64() == Some(uid))
                .and_then(|c| c["id"].as_str().map(str::to_owned))
        })
    })
}

#[test]
fn every_recorded_action_round_trips() {
    let db = db();
    let (mut checked, mut offered, mut lowered) = (0, 0, 0);
    let mut refused = Vec::new();
    for saved in saved_games() {
        for m in &saved.moves {
            let Ok(game) = import_table(db.clone(), &m["state"], saved.first, 1) else {
                continue;
            };
            for v in recorded_actions(m) {
                let a = from_sim_action(&game, v).expect("a recorded action translates");
                assert_eq!(&to_sim_action(&game, &a), v, "game {}", saved.id);
            }
            let chosen = &recorded_actions(m)[m["chosen"].as_u64().unwrap() as usize];
            let pick = from_sim_action(&game, chosen).expect("the chosen action translates");
            if game.decision().options.contains(&pick) {
                offered += 1;
            } else {
                // An effect the engine doesn't run yet, or a move the sim lists and the rules refuse.
                let id = chosen["card"]
                    .as_i64()
                    .and_then(|u| card_id_on_table(&m["state"], u))
                    .unwrap_or_default();
                // A hand card an effect made cheaper this turn (Borsalino, ST33-004) was lowered by the
                // turn's history, which a table doesn't hold: the import can't pay for it.
                let cost_lowered = chosen["kind"] == "deploy"
                    && db.idx(&id).is_some_and(|i| {
                        let active = m["state"]["players"]
                            [m["state"]["actor"].as_u64().unwrap() as usize]["don_active"]
                            .as_i64();
                        active.is_some_and(|a| a < i64::from(db.def(i).cost))
                    });
                if cost_lowered {
                    lowered += 1;
                } else {
                    refused.push((
                        format!(
                            "game {} step {} {} {chosen}",
                            saved.id, m["step"], m["state"]["phase"]
                        ),
                        id,
                    ));
                }
            }
            checked += 1;
        }
    }
    assert!(checked > 2000, "{checked}");
    // What the engine doesn't offer is a card whose effect data it still refuses, never a supported one.
    println!(
        "{offered} chosen actions offered, {lowered} deploys of a card an effect made cheaper, {} of refused cards not offered",
        refused.len()
    );
    let supported: Vec<&(String, String)> = refused
        .iter()
        .filter(|(_, id)| db.idx(id).is_none_or(|i| db.def(i).unsupported.is_empty()))
        .collect();
    assert!(
        supported.is_empty(),
        "the engine refuses a pick of a card it runs: {supported:#?}"
    );
    assert!(offered > 2300, "{offered}");
}

#[test]
fn unknown_sim_button_is_a_translate_error() {
    let g = saved_games()[0].start();
    let v = json!({"kind": "button", "button": "TopDeckToBottom", "choice": -1});
    assert_eq!(
        from_sim_action(&g, &v),
        Err(TranslateError::UnknownButton("TopDeckToBottom".to_owned()))
    );
    assert_eq!(
        from_sim_action(&g, &json!({"kind": "concede"})),
        Err(TranslateError::UnknownKind("concede".to_owned()))
    );
    assert!(matches!(
        from_sim_action(&g, &json!({"kind": "deploy"})),
        Err(TranslateError::Missing { field: "card", .. })
    ));
}

#[test]
fn concede_is_a_game_method_not_an_action() {
    let mut g = saved_games()[0].start();
    assert!(
        g.decision()
            .options
            .iter()
            .all(|a| to_sim_action(&g, a)["kind"] != "concede")
    );
    g.concede(Seat::P0);
    let o = g.outcome().expect("the game is over");
    assert_eq!((o.winner, o.reason), (Some(Seat::P1), EndReason::Concede));
}

#[test]
fn mulligan_buttons_have_choice_minus_one() {
    for saved in saved_games() {
        let g = saved.start();
        let got: Vec<Value> = g
            .decision()
            .options
            .iter()
            .map(|a| to_sim_action(&g, a))
            .collect();
        assert_eq!(&got, recorded_actions(&saved.moves[0]), "game {}", saved.id);
        assert!(got.iter().all(|a| a["choice"] == -1));
    }
}

/// Every button the recordings hold, with its `choice`, is one the engine's own names carry.
#[test]
fn every_recorded_button_is_known_with_its_choice() {
    let g = saved_games()[0].start();
    let mut seen: BTreeMap<(String, i64), u32> = BTreeMap::new();
    for saved in saved_games() {
        for m in &saved.moves {
            for v in recorded_actions(m).iter().filter(|v| v["kind"] == "button") {
                let a = from_sim_action(&g, v).expect("every recorded button has an engine name");
                let Action::Button { kind, choice } = a else {
                    unreachable!()
                };
                assert_eq!(v["button"], kind.sim_name());
                *seen
                    .entry((kind.sim_name().to_owned(), i64::from(choice)))
                    .or_default() += 1;
            }
        }
    }
    println!("{seen:?}");
    // Mulligan and battle buttons are -1, target and choice buttons carry their index.
    for (name, choice) in seen.keys() {
        let indexed = matches!(
            name.as_str(),
            "SelectFriendlyTargets" | "SelectEnemyCharacters" | "SelectTargets" | "V3Choice"
        );
        assert_eq!(*choice != -1, indexed, "{name} {choice}");
    }
}

/// The bridge lists a main phase card by card (hand, Leader, Characters, Stage), then the DON!!
/// attaches, then End Turn; the engine lists by kind. Compared as sets they agree, and
/// `order_like_sim` puts them in the bridge's order.
#[test]
fn main_phase_options_listed_card_by_card() {
    let db = db();
    let (mut same_set, mut ordered, mut other) = (0, 0, 0);
    for saved in saved_games() {
        for m in &saved.moves {
            let s = &m["state"];
            if s["phase"] != "PlayerTurn_Action" {
                continue;
            }
            let Ok(game) = import_table(db.clone(), s, saved.first, 1) else {
                continue;
            };
            let engine = game.decision().options.clone();
            let recorded: Vec<Action> = recorded_actions(m)
                .iter()
                .map(|v| from_sim_action(&game, v).expect("translates"))
                .collect();
            let text = |v: &[Action]| sorted(v.iter().map(|a| format!("{a:?}")).collect());
            if text(&engine) != text(&recorded) {
                other += 1;
                continue;
            }
            same_set += 1;
            let theirs = order_like_sim(&game, &engine);
            assert_eq!(theirs, recorded, "game {} step {}", saved.id, m["step"]);
            ordered += 1;
        }
    }
    println!(
        "{same_set} main-phase decisions list the same options, {ordered} in the same order; {other} differ in the options"
    );
    assert!(ordered > 500, "{ordered}");
}

#[test]
fn lone_no_blocker_is_answered_for_both_seats() {
    for ai in [true, false] {
        let rules = SeatRules::new(ai);
        assert_eq!(rules.auto(&[NO_BLOCKER]), Some(NO_BLOCKER), "ai: {ai}");
        assert_eq!(
            rules.auto(&[NO_BLOCKER, Action::Pick(-30)]),
            None,
            "a Blocker can block, ai: {ai}"
        );
        assert_eq!(rules.auto(&[]), None);
    }
}

/// 136 recorded target picks go straight to the counter step: nobody could block, and the sim
/// answered "no block" itself. The engine asks, with a lone NoBlocker, and the rules answer it.
#[test]
fn recorded_target_to_counter_jumps_are_a_lone_no_blocker() {
    let db = db();
    let (mut jumps, mut lone, mut effect_first) = (0, 0, 0);
    for saved in saved_games() {
        for pair in saved.moves.windows(2) {
            if pair[0]["state"]["phase"] != "Attack_SelectingTarget"
                || pair[1]["state"]["phase"] != "Attack_WaitOnCounters"
            {
                continue;
            }
            jumps += 1;
            let mut game = import_table(db.clone(), &pair[0]["state"], saved.first, 1)
                .expect("a target pick imports");
            let pick = &recorded_actions(&pair[0])[pair[0]["chosen"].as_u64().unwrap() as usize];
            game.apply(&from_sim_action(&game, pick).expect("translates"))
                .expect("the recorded target");
            // An effect of the attack may ask first (Newgate's, which the sim skipped because the
            // table doesn't say it was used already this turn): that isn't a block question.
            if game.decision().options.contains(&Action::Button {
                kind: ButtonKind::Cancel,
                choice: -1,
            }) {
                effect_first += 1;
                continue;
            }
            assert_eq!(game.phase(), Phase::Blocker);
            let rules = SeatRules::new(false);
            let options = rules.filter(&game, &game.decision().options);
            let answer = rules.auto(&options);
            assert_eq!(
                answer,
                Some(NO_BLOCKER),
                "game {} step {}",
                saved.id,
                pair[0]["step"]
            );
            assert_eq!(SeatRules::new(true).auto(&options), answer);
            game.apply(&NO_BLOCKER).expect("no block");
            assert_eq!(game.phase(), Phase::Counter);
            lone += 1;
        }
    }
    println!("{jumps} jumps: {lone} a lone NoBlocker, {effect_first} an effect prompt first");
    assert_eq!(jumps, 136);
    assert_eq!(lone + effect_first, 136);
    assert!(lone >= 120, "{lone}");
}

/// Where a Blocker exists the sim shows the choice, so the recordings do, and nothing answers it.
#[test]
fn a_block_with_blockers_is_not_auto_answered() {
    let db = db();
    let mut asked = 0;
    for saved in saved_games() {
        for m in &saved.moves {
            let s = &m["state"];
            if s["phase"] != "Attack_WaitOnBlocker" || recorded_actions(m).len() < 2 {
                continue;
            }
            let Ok(game) = import_table(db.clone(), s, saved.first, 1) else {
                continue;
            };
            for ai in [true, false] {
                let rules = SeatRules::new(ai);
                let options = rules.filter(&game, &game.decision().options);
                assert_eq!(
                    rules.auto(&options),
                    None,
                    "game {} step {}",
                    saved.id,
                    m["step"]
                );
            }
            asked += 1;
        }
    }
    assert!(asked > 20, "{asked}");
}

/// Since 2026-11-14 the bridge lists an AI seat's put-back order, one click per unplaced card
/// (D003). A person's seat never lists it.
#[test]
fn ai_seat_keeps_ordering_picks_and_a_person_loses_them() {
    let g = saved_games()[0].start();
    let prompt = [Action::Pick(10), Action::Pick(20), FINALIZE];
    assert_eq!(SeatRules::new(true).filter(&g, &prompt), prompt.to_vec());
    assert_eq!(SeatRules::new(false).filter(&g, &prompt), vec![FINALIZE]);
    // The same picks with no Finalize button are an ordinary choice of a card.
    let pick_one = [
        Action::Pick(10),
        Action::Pick(20),
        Action::Button {
            kind: ButtonKind::SelectFriendlyTargets,
            choice: 0,
        },
    ];
    for ai in [true, false] {
        assert_eq!(SeatRules::new(ai).filter(&g, &pick_one), pick_one.to_vec());
    }
}

/// A recording made before the bridge listed the order has an AI seat that lists none.
#[test]
fn ai_seat_without_put_back_picks_lists_only_finalize() {
    let g = saved_games()[0].start();
    let mut rules = SeatRules::new(true);
    rules.put_back_picks = false;
    let prompt = [Action::Pick(10), Action::Pick(20), FINALIZE];
    assert_eq!(rules.filter(&g, &prompt), vec![FINALIZE]);
    let mut person = SeatRules::new(false);
    person.put_back_picks = true;
    assert_eq!(person.filter(&g, &prompt), prompt.to_vec());
}

/// Every recorded Finalize prompt lists Finalize alone, whoever's seat it is.
#[test]
fn recorded_finalize_prompts_list_finalize_alone() {
    let mut n = 0;
    for saved in saved_games() {
        for m in &saved.moves {
            let acts = recorded_actions(m);
            if acts.iter().any(|a| a["button"] == "FinalizeTopDeck") {
                assert_eq!(acts.len(), 1, "game {} step {}", saved.id, m["step"]);
                n += 1;
            }
        }
    }
    assert!(n >= 62, "{n}");
}

#[test]
fn ai_single_option_is_played_unsent() {
    let ai = SeatRules::new(true);
    let person = SeatRules::new(false);
    assert_eq!(ai.auto(&[FINALIZE]), Some(FINALIZE));
    assert_eq!(
        person.auto(&[FINALIZE]),
        None,
        "the person's single option was recorded"
    );
    assert_eq!(ai.auto(&[FINALIZE, Action::EndTurn]), None);
}

#[test]
fn cancelled_ability_is_hidden_until_something_else_happens() {
    let g = saved_games()[0].start();
    let ability = Action::Activate {
        card: 40,
        choice: 0,
    };
    let other = Action::Activate {
        card: 40,
        choice: 1,
    };
    let cancel = Action::Button {
        kind: ButtonKind::Cancel,
        choice: -1,
    };
    let options = [ability, other, Action::EndTurn];

    let mut ai = SeatRules::new(true);
    ai.observe(&ability, false);
    assert_eq!(
        ai.filter(&g, &options),
        options.to_vec(),
        "not cancelled yet"
    );
    ai.observe(&cancel, false);
    assert_eq!(ai.filter(&g, &options), vec![other, Action::EndTurn]);
    ai.observe(&other, false);
    ai.observe(&cancel, false);
    assert_eq!(
        ai.filter(&g, &options),
        vec![Action::EndTurn],
        "both are hidden now"
    );
    ai.observe(&Action::AttachDon(1), false);
    assert_eq!(
        ai.filter(&g, &options),
        options.to_vec(),
        "something else happened"
    );

    ai.observe(&ability, true);
    assert_eq!(
        ai.filter(&g, &options),
        vec![other, Action::EndTurn],
        "an ability undone at once"
    );

    let mut person = SeatRules::new(false);
    person.observe(&ability, false);
    person.observe(&cancel, false);
    assert_eq!(
        person.filter(&g, &options),
        options.to_vec(),
        "the bridge filters only its own player"
    );
}

/// Game 955 (1.46b) moves 28 to 31: one seat's ability, cancelled at once, comes back after the
/// other seat plays anything but an ability or a Cancel. The bridge keeps one record for both AI
/// seats (`GameDriver.TrackCancelledAbility` runs for every move it performs), not one each.
#[test]
fn a_cancelled_ability_comes_back_after_the_other_ai_seat_acts() {
    let g = saved_games()[0].start();
    let ability = Action::Activate { card: 1, choice: 1 };
    let event = Action::Activate { card: 190, choice: 0 };
    let cancel = Action::Button { kind: ButtonKind::Cancel, choice: -1 };
    let options = [ability, Action::EndTurn];
    let mut rules = [SeatRules::new(true), SeatRules::new(true)];
    observe_move(&mut rules, Seat::P0, &ability, false);
    observe_move(&mut rules, Seat::P0, &cancel, false);
    assert_eq!(rules[0].filter(&g, &options), vec![Action::EndTurn]);
    observe_move(&mut rules, Seat::P0, &event, false);
    assert_eq!(rules[0].filter(&g, &options), vec![Action::EndTurn], "an ability of its own changes nothing");
    observe_move(&mut rules, Seat::P1, &Action::Pick(-160), false);
    assert_eq!(rules[0].filter(&g, &options), options.to_vec(), "the other seat acted");

    let mut with_person = [SeatRules::new(true), SeatRules::new(false)];
    observe_move(&mut with_person, Seat::P0, &ability, false);
    observe_move(&mut with_person, Seat::P0, &cancel, false);
    observe_move(&mut with_person, Seat::P1, &Action::Pick(-160), false);
    assert_eq!(with_person[0].filter(&g, &options), vec![Action::EndTurn], "a person's moves don't go through the bridge");
}

